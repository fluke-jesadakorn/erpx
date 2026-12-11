//! Owner-local pool-capturing [`RfqWriteStaging`] for `PgRfqHttpBackend`.
//!
//! Same-connection staging is not constructible today without a trait or
//! factory change: `RfqWriteStaging` methods receive no connection,
//! `PgRfqHttpBackend::staging_of` mints staging as `Fn(&RfqActor) -> S`
//! with no connection argument, `PgUnitOfWork` exposes no pool accessor,
//! and the repository plus staging cannot both hold the one
//! `&mut PgConnection` the unit callback yields. This staging therefore
//! captures a [`DatabasePool`] and runs every hook on its own pooled
//! connection in its own SERIALIZABLE transaction.
//!
//! Atomicity verdict, explicitly against the retained TypeScript
//! semantics (`withProcurementPurchasedCommand` plus one commit batch):
//! the TS unit holds purchase admission, Records source, Files evidence,
//! the RFQ writes, notification and the command receipt in ONE Holding
//! transaction, so any failure rolls every effect back together. Here
//! the RFQ writes and receipt stay in the backend serializable unit,
//! but each staging hook commits its own short transaction, so a later
//! main-unit failure cannot roll staging reads back (harmless) nor
//! staging writes back (unsafe). Read-only hooks (`admit`,
//! `quotation_source`, `prepare_source`, `stage_source_authority`
//! revalidation) are therefore sound apart from a snapshot race: the
//! own-connection snapshot can differ from the main unit's snapshot, so
//! the main unit's retained guards remain the authority. Write hooks
//! (`prepare_evidence`/`stage_evidence_*`, `notify_rfq`) cannot be made
//! correct on a second connection (the uncommitted RFQ row is invisible
//! there and an independently committed insert would orphan on main
//! rollback), so they fail loud with `Unavailable` instead of silently
//! dropping evidence or notification. Lead bind next action: add a
//! connection argument to the staging factory or trait, then move the
//! evidence and notification hooks onto the backend connection and
//! retire the fail-loud arms.
use crate::adapters::rfq_request_allocations::{
    read_rfq_request_allocations, RfqRequestAllocation,
};
use crate::application::native_r3_rfq::{
    RfqEvidenceBinding, RfqFuture, RfqSourceAuthority, RfqWriteStaging,
};
use crate::domain::native_r3_rfq::{
    RfqActor, RfqSource, RfqSourceItem, RfqSourceRequest,
};
use crate::domain::supplier_bill_command::quantity_milli;
use erpx_commerce_server::public::order_flow::{
    CommerceEnforcementMode, CommercePurchaseAccessPort, CommercePurchasedAccess,
};
use erpx_platform_runtime_server::public::postgres::{DatabasePool, PgTransactionError};
use erpx_platform_shared_server::public::{BusinessError, FailureKind, TimestampMillis};
use erpx_records_server::public::employee_request_source::{
    EmployeeRequestGuard, EmployeeRequestRow, EmployeeRequestScope, EmployeeRequestSourcePort,
    PgEmployeeRequestSource, prepare_quotation_source,
};
use sqlx::Connection;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

type Error = PgTransactionError<BusinessError>;

const CAPABILITY: &str = "supply.purchasing";

fn now_millis() -> TimestampMillis {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis())
        .unwrap_or(0);
    TimestampMillis::new(i64::try_from(millis).unwrap_or(0))
}

fn source_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "REQUEST_SOURCE_INVALID",
        "The request source is not available.",
    )
}

fn evidence_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "PROCUREMENT_RFQ_EVIDENCE_PORT_UNAVAILABLE",
        "Supplier quotation evidence binding requires the same-transaction Files port.",
    )
    .into()
}

fn notification_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "PROCUREMENT_RFQ_NOTIFICATION_PORT_UNAVAILABLE",
        "RFQ notification requires the same-transaction Collaboration port.",
    )
    .into()
}

/// Retained TS purpose mapping: create and non-cancel acts are `new-work`;
/// a cancel settles the existing RFQ.
fn purpose_allows(access: &CommercePurchasedAccess, operation: &str) -> bool {
    if operation == "procurement.rfq.cancel" {
        access.settle_existing
    } else {
        access.new_work
    }
}

fn purchase_denied(access: Option<&CommercePurchasedAccess>) -> Error {
    let code = access
        .and_then(|access| access.history_denial)
        .map(|denial| denial.as_code())
        .unwrap_or("PACKAGE_REQUIRED");
    BusinessError::new(
        FailureKind::Forbidden,
        code,
        "The Company purchase does not permit this capability purpose.",
    )
    .into()
}

fn purchase_port_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "PROCUREMENT_RFQ_PURCHASE_PORT_UNAVAILABLE",
        "Quotation commands require the commercial purchase reader.",
    )
    .into()
}

fn allocated_milli(decimal: &str) -> Result<i64, BusinessError> {
    decimal
        .parse::<i64>()
        .or_else(|_| decimal.parse::<f64>().map(|value| value.round() as i64))
        .map_err(|_| source_invalid())
}

/// Retained `requestQuotationSource` item projection: requested milli from
/// the row's `items_json` quantity, allocated milli from the
/// Procurement-owned allocation rows, remaining clamped at zero, and the
/// retained `unit || "each"` fallback.
fn build_source(
    row: &EmployeeRequestRow,
    allocations: &[RfqRequestAllocation],
) -> Result<RfqSource, BusinessError> {
    let items: Vec<serde_json::Value> =
        serde_json::from_str(&row.items_json).map_err(|_| source_invalid())?;
    let mut projected = Vec::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        let quantity = item.get("quantity").and_then(serde_json::Value::as_str).unwrap_or("");
        let requested_milli = quantity_milli(quantity).map_err(|_| source_invalid())?;
        let allocated = allocations
            .iter()
            .find(|allocation| allocation.ordinal == i32::try_from(index).ok())
            .map(|allocation| allocated_milli(&allocation.allocated_milli_decimal))
            .transpose()?
            .unwrap_or(0);
        let unit = item
            .get("unit")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        projected.push(RfqSourceItem {
            quantity: quantity.to_owned(),
            unit: if unit.is_empty() { "each".to_owned() } else { unit.to_owned() },
            requested_milli,
            allocated_milli: allocated,
            remaining_milli: (requested_milli - allocated).max(0),
        });
    }
    Ok(RfqSource {
        request: RfqSourceRequest {
            id: row.id.clone(),
            branch_id: row.branch_id.clone().unwrap_or_default(),
            department_id: row.department_id.clone(),
            needed_date: row.needed_date.clone(),
            currency: row.currency.clone(),
            state: row.state.clone(),
            version: row.version,
            evidence_version: row.evidence_version,
            items_json: row.items_json.clone(),
        },
        items: projected,
    })
}

/// Pool-capturing RFQ write staging. Composition clones the same
/// [`DatabasePool`] into the backend unit and into this staging, binds
/// the commercial purchase reader behind
/// [`CommercePurchaseAccessPort`] (the commerce crate deliberately
/// carries no Commercial dependency), and supplies the enforcement
/// mode the retained purchase boundary reads. The actor scope and
/// Companies always come from the proof-derived [`RfqActor`], never from
/// the request.
pub struct PgRfqWriteStaging {
    pool: DatabasePool,
    purchase: Option<Arc<dyn CommercePurchaseAccessPort>>,
    mode: CommerceEnforcementMode,
    guard: Option<EmployeeRequestGuard>,
    company_id: Option<String>,
}

impl PgRfqWriteStaging {
    pub fn new(
        pool: DatabasePool,
        purchase: Option<Arc<dyn CommercePurchaseAccessPort>>,
        mode: CommerceEnforcementMode,
    ) -> Self {
        Self { pool, purchase, mode, guard: None, company_id: None }
    }
}

impl RfqWriteStaging for PgRfqWriteStaging {
    type Error = Error;

    fn admit<'a>(
        &'a mut self,
        actor: &'a RfqActor,
        operation: &'a str,
        _key: &'a str,
    ) -> RfqFuture<'a, (), Self::Error> {
        Box::pin(async move {
            // Retained disabled mode runs the command with no purchase
            // query at all (`commercePackageEnforcementMode` disabled).
            if self.mode == CommerceEnforcementMode::Disabled {
                return Ok(());
            }
            let purchase = self.purchase.clone().ok_or_else(purchase_port_unavailable)?;
            let mut connection = self.pool.raw().acquire().await?;
            let mut transaction = connection
                .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
                .await?;
            let accesses = purchase
                .purchased_accesses(
                    &mut *transaction,
                    actor.company_id.as_str(),
                    &[CAPABILITY],
                    self.mode,
                    now_millis(),
                )
                .await?;
            let access = accesses.get(CAPABILITY);
            if !access.is_some_and(|access| purpose_allows(access, operation)) {
                return Err(purchase_denied(access));
            }
            transaction.commit().await?;
            Ok(())
        })
    }

    fn quotation_source<'a>(
        &'a mut self,
        actor: &'a RfqActor,
        request_id: &'a str,
    ) -> RfqFuture<'a, RfqSource, Self::Error> {
        Box::pin(async move {
            let scope = EmployeeRequestScope {
                company_id: actor.company_id.as_str().to_owned(),
                branch_id: actor.branch_id.clone(),
                department_id: actor.department_id.clone(),
            };
            let mut connection = self.pool.raw().acquire().await?;
            let mut transaction = connection
                .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
                .await?;
            let prepared = {
                let mut port = PgEmployeeRequestSource::new(&mut *transaction);
                prepare_quotation_source(&mut port, &scope, &actor.user_id, request_id).await?
            };
            let (row, guard) = prepared.into_parts();
            let allocations = read_rfq_request_allocations(&mut *transaction, request_id).await?;
            transaction.commit().await?;
            let source = build_source(&row, &allocations)?;
            self.company_id = Some(row.company_id.clone());
            self.guard = Some(guard);
            Ok(source)
        })
    }

    fn prepare_source<'a>(
        &'a mut self,
        source: &'a RfqSource,
        _key: &'a str,
    ) -> RfqFuture<'a, RfqSourceAuthority, Self::Error> {
        Box::pin(async move {
            let company_id = self.company_id.clone().ok_or_else(source_invalid)?;
            Ok(RfqSourceAuthority {
                request_id: source.request.id.clone(),
                company_id,
                version: source.request.version,
                state: source.request.state.clone(),
                evidence_version: source.request.evidence_version,
            })
        })
    }

    fn stage_source_authority<'a>(
        &'a mut self,
        authority: &'a RfqSourceAuthority,
    ) -> RfqFuture<'a, (), Self::Error> {
        Box::pin(async move {
            let guard = self.guard.clone().ok_or_else(source_invalid)?;
            if guard.id != authority.request_id
                || guard.company_id != authority.company_id
                || guard.version != authority.version
                || guard.state != authority.state
                || guard.evidence_version != authority.evidence_version
            {
                return Err(source_invalid().into());
            }
            let mut connection = self.pool.raw().acquire().await?;
            let mut transaction = connection
                .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
                .await?;
            {
                let mut port = PgEmployeeRequestSource::new(&mut *transaction);
                port.require_current(&guard).await?;
            }
            transaction.commit().await?;
            Ok(())
        })
    }

    fn prepare_evidence<'a>(
        &'a mut self,
        binding: &'a RfqEvidenceBinding,
    ) -> RfqFuture<'a, RfqEvidenceBinding, Self::Error> {
        Box::pin(async move {
            if binding.attachment_set_ids.is_empty() {
                let value = binding.clone();
                return Ok(value);
            }
            Err(evidence_unavailable())
        })
    }

    fn stage_evidence_guards<'a>(
        &'a mut self,
        _binding: &'a RfqEvidenceBinding,
    ) -> RfqFuture<'a, (), Self::Error> {
        Box::pin(async move { Err(evidence_unavailable()) })
    }

    fn stage_evidence_steps<'a>(
        &'a mut self,
        _binding: &'a RfqEvidenceBinding,
    ) -> RfqFuture<'a, (), Self::Error> {
        Box::pin(async move { Err(evidence_unavailable()) })
    }

    fn notify_rfq<'a>(
        &'a mut self,
        _actor: &'a RfqActor,
        _rfq_id: &'a str,
        _key: &'a str,
    ) -> RfqFuture<'a, (), Self::Error> {
        Box::pin(async move { Err(notification_unavailable()) })
    }
}

/// Bind [`PgRfqHttpBackend`](crate::adapters::native_r3_rfq_http::PgRfqHttpBackend)
/// with pool-capturing staging over the same pool the unit may use for
/// its own connections. Each staging hook still runs on its own pooled
/// connection; see the module atomicity verdict.
pub fn pg_rfq_http_backend_with_pool_staging<A>(
    unit: erpx_platform_runtime_server::public::postgres::PgUnitOfWork,
    actor_of: A,
    pool: DatabasePool,
    purchase: Option<Arc<dyn CommercePurchaseAccessPort>>,
    mode: CommerceEnforcementMode,
) -> crate::adapters::native_r3_rfq_http::PgRfqHttpBackend<
    A,
    impl Fn(&RfqActor) -> PgRfqWriteStaging + Send + Sync + 'static,
    PgRfqWriteStaging,
>
where
    A: Fn(&crate::adapters::native_r3_rfq_http::RfqHttpRequest<'_>) -> Result<RfqActor, BusinessError>
        + Send
        + Sync,
{
    crate::adapters::native_r3_rfq_http::PgRfqHttpBackend::new(unit, actor_of, move |_actor| {
        PgRfqWriteStaging::new(pool.clone(), purchase.clone(), mode)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(items_json: &str) -> EmployeeRequestRow {
        EmployeeRequestRow {
            id: "req-1".into(),
            company_id: "company".into(),
            branch_id: Some("branch".into()),
            department_id: None,
            kind: "purchase".into(),
            category: "it".into(),
            state: "in_progress".into(),
            version: 3,
            evidence_version: 2,
            items_json: items_json.into(),
            approval_json: "{\"decision\":\"approved\"}".into(),
            title: "Cables".into(),
            currency: "THB".into(),
            requester_user_id: "requester".into(),
            created_by: "creator".into(),
            team_id: None,
            assignee_user_id: Some("owner".into()),
            purchase_order_id: None,
            updated_at: 42,
            needed_date: Some("2027-02-01".into()),
            blocked_reason: None,
        }
    }

    #[test]
    fn build_source_maps_requested_allocated_and_remaining() {
        let source = build_source(
            &row("[{\"quantity\":\"10\",\"unit\":\"\"},{\"quantity\":\"2.5\",\"unit\":\"box\"}]"),
            &[
                RfqRequestAllocation { ordinal: Some(0), allocated_milli_decimal: "4000".into() },
                RfqRequestAllocation { ordinal: Some(1), allocated_milli_decimal: "9999999".into() },
            ],
        )
        .unwrap();
        assert_eq!(source.request.id, "req-1");
        assert_eq!(source.request.branch_id, "branch");
        assert_eq!(source.request.version, 3);
        assert_eq!(source.items[0].unit, "each");
        assert_eq!(source.items[0].requested_milli, 10_000);
        assert_eq!(source.items[0].allocated_milli, 4_000);
        assert_eq!(source.items[0].remaining_milli, 6_000);
        assert_eq!(source.items[1].unit, "box");
        assert_eq!(source.items[1].requested_milli, 2_500);
        assert_eq!(source.items[1].remaining_milli, 0);
    }

    #[test]
    fn build_source_rejects_malformed_items() {
        assert_eq!(build_source(&row("not-json"), &[]).unwrap_err().code, "REQUEST_SOURCE_INVALID");
        assert_eq!(
            build_source(&row("[{\"quantity\":\"0\"}]"), &[]).unwrap_err().code,
            "REQUEST_SOURCE_INVALID"
        );
    }

    #[test]
    fn purpose_mapping_matches_retained_ts() {
        let access = CommercePurchasedAccess {
            new_work: true,
            settle_existing: false,
            history: true,
            history_denial: None,
        };
        assert!(purpose_allows(&access, "procurement.rfq.create"));
        assert!(purpose_allows(&access, "procurement.rfq.offer"));
        assert!(!purpose_allows(&access, "procurement.rfq.cancel"));
    }

    #[test]
    fn write_hooks_fail_loud_with_stable_codes() {
        let PgTransactionError::Business(error) = evidence_unavailable() else {
            panic!("evidence hook must fail as a business error");
        };
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "PROCUREMENT_RFQ_EVIDENCE_PORT_UNAVAILABLE");
        let PgTransactionError::Business(error) = notification_unavailable() else {
            panic!("notification hook must fail as a business error");
        };
        assert_eq!(error.code, "PROCUREMENT_RFQ_NOTIFICATION_PORT_UNAVAILABLE");
    }
}
