//! Field record-purchases use cases (native successor of the retired
//! TypeScript `adapters/record-purchases.ts`).
//!
//! The retained composition was:
//! - `serviceSourceReadScope(database, actor, "records")` ignored the
//!   database and actor and returned the partition fragment
//!   `(workspace_records.module_id<>'field_service' AND NOT EXISTS(<scope
//!   probe>))` with no binds. The probe is the owner-fixed
//!   `sourceReadScopeProbe` statement (`adapters::record_probe`); no SQL
//!   is rendered here beyond the fixed wrapper in the domain policy.
//! - `requireServiceWorkspaceRecordRead(database, actor, moduleId, id)`
//!   ignored the actor, short-circuited on `moduleId === "field_service"`
//!   (the probe was not executed), otherwise executed the fixed
//!   `workspaceRecordProbe` with binds `[id]` on the caller's unit, and
//!   threw 503 `FIELD_RECORD_SOURCE_NATIVE_UNIT_REQUIRED` on either
//!   match. The short-circuit order is preserved exactly.
//! - `serviceMetricHistoryAccess(database, actor)` ignored the database
//!   and returned the retained `nativeFieldReportAccess(actor)` outcome
//!   under all three metric keys. That outcome is executive-access
//!   resolution (accessOnly report availability; 403
//!   `PERMISSION_REQUIRED`/`MODULE_FORBIDDEN` collapse to `false`), so it
//!   stays a composition-bound port here ([`FieldReportAccessPort`]),
//!   exactly as the Talent purchase port stays composition-bound to the
//!   Commercial resolution. This crate carries no executive-transport or
//!   Commercial dependency for it.
//!
//! Binding state: no Records command-plan kind exists for Field yet (no
//! `records_frag_field_*` / `records_rd_field_*` in the Records registry),
//! so the retained Records TypeScript callsites cannot consume this port
//! through the plan route until the lead registers those kinds and binds
//! them. Same-unit native composition consumes the ports directly and
//! executes the owner-fixed probes on its already-open unit through the
//! Postgres adapter; this module invents no kind and no SQL.

use crate::domain::record_purchases::{
    FieldMetricHistory, FieldRecordScopeSurface, FieldSourceReadScope,
    is_native_module, native_unit_required, partition_where, require_fail_closed,
    service_metric_history,
};
use erpx_platform_shared_server::public::BusinessError;
use std::future::Future;
use std::pin::Pin;

pub type FieldRecordPurchasesFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Owner-fixed probe access for the generic Records partition.
/// Implementations execute the closed probe statements from
/// `record-probe-sources.json` on the caller's already-open Holding unit;
/// a caller never supplies SQL or a relation name.
pub trait FieldRecordPurchasesRead: Send + Sync {
    /// The `sourceReadScopeProbe` statement text (binds: none; it
    /// correlates on `workspace_records.id` at the splice site).
    fn source_read_scope_probe(&self) -> &'static str;
    /// Whether `workspaceRecordProbe` matches `id` (binds `[id]`) on the
    /// caller's unit: an actual Field order/agreement id.
    fn workspace_record_probe_matched<'a>(
        &'a mut self,
        id: &'a str,
    ) -> FieldRecordPurchasesFuture<'a, bool>;
}

/// Executive history-access resolution for the captured actor
/// (composition-bound; the binding captures the selected work context,
/// so no actor DTO crosses this port). Implementations resolve the
/// retained `nativeFieldReportAccess` outcome: accessOnly availability,
/// with 403 `PERMISSION_REQUIRED` / `MODULE_FORBIDDEN` answered as
/// `false` and every other failure propagated.
pub trait FieldReportAccessPort: Send + Sync {
    fn report_accessible<'a>(&'a mut self) -> FieldRecordPurchasesFuture<'a, bool>;
}

/// The retained `serviceSourceReadScope` answer: the fixed partition
/// fragment with no binds, on the Records surface only.
pub fn service_source_read_scope<R: FieldRecordPurchasesRead>(
    repository: &R,
    surface: FieldRecordScopeSurface,
) -> FieldSourceReadScope {
    match surface {
        FieldRecordScopeSurface::Records => {}
    }
    FieldSourceReadScope {
        where_clause: partition_where(repository.source_read_scope_probe()),
        args: Vec::new(),
    }
}

/// The retained `requireServiceWorkspaceRecordRead` gate, order-exact:
/// a `field_service` module fails closed without executing the probe;
/// any other module executes the fixed probe once and fails closed
/// only on a match.
pub async fn require_service_workspace_record_read<R: FieldRecordPurchasesRead>(
    repository: &mut R,
    module_id: &str,
    id: &str,
) -> Result<(), BusinessError> {
    if is_native_module(module_id) {
        return Err(native_unit_required());
    }
    let matched = repository.workspace_record_probe_matched(id).await?;
    require_fail_closed(module_id, matched)
}

/// The retained `serviceMetricHistoryAccess` answer: one resolved
/// executive-access outcome under all three metric keys.
pub async fn service_metric_history_access<P: FieldReportAccessPort>(
    port: &mut P,
) -> Result<FieldMetricHistory, BusinessError> {
    let allowed = port.report_accessible().await?;
    Ok(service_metric_history(allowed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::record_purchases::{
        FIELD_RECORD_NATIVE_UNIT_CODE, FieldMetricHistory, FieldRecordScopeSurface,
    };
    use erpx_platform_shared_server::public::{BusinessError, FailureKind};
    use std::sync::Mutex;

    /// Records every probe execution and report resolution; `probe_error`
    /// / `report_error` fail the corresponding port call.
    struct Fake {
        probe: &'static str,
        matched: bool,
        report: bool,
        probe_error: Option<BusinessError>,
        report_error: Option<BusinessError>,
        probe_calls: Mutex<Vec<String>>,
        report_calls: Mutex<usize>,
    }

    impl Fake {
        fn new(matched: bool, report: bool) -> Self {
            Self {
                probe: "SELECT 1 /*owner-fixed-probe*/",
                matched,
                report,
                probe_error: None,
                report_error: None,
                probe_calls: Mutex::new(Vec::new()),
                report_calls: Mutex::new(0),
            }
        }
        fn probing_fails(error: BusinessError) -> Self {
            Self {
                probe_error: Some(error),
                ..Self::new(false, true)
            }
        }
        fn reporting_fails(error: BusinessError) -> Self {
            Self {
                report_error: Some(error),
                ..Self::new(false, true)
            }
        }
    }

    impl FieldRecordPurchasesRead for Fake {
        fn source_read_scope_probe(&self) -> &'static str {
            self.probe
        }
        fn workspace_record_probe_matched<'a>(
            &'a mut self,
            id: &'a str,
        ) -> FieldRecordPurchasesFuture<'a, bool> {
            self.probe_calls.lock().unwrap().push(id.to_owned());
            let result = match &self.probe_error {
                Some(error) => Err(BusinessError::new(
                    error.kind,
                    error.code,
                    error.message,
                )),
                None => Ok(self.matched),
            };
            Box::pin(async move { result })
        }
    }

    impl FieldReportAccessPort for Fake {
        fn report_accessible<'a>(&'a mut self) -> FieldRecordPurchasesFuture<'a, bool> {
            *self.report_calls.lock().unwrap() += 1;
            let result = match &self.report_error {
                Some(error) => Err(BusinessError::new(
                    error.kind,
                    error.code,
                    error.message,
                )),
                None => Ok(self.report),
            };
            Box::pin(async move { result })
        }
    }

    #[test]
    fn scope_is_the_fixed_partition_fragment_with_no_binds() {
        let fake = Fake::new(false, true);
        let scope = service_source_read_scope(&fake, FieldRecordScopeSurface::Records);
        assert_eq!(
            scope.where_clause,
            "(workspace_records.module_id<>'field_service' AND NOT EXISTS(SELECT 1 /*owner-fixed-probe*/))"
        );
        assert!(scope.args.is_empty());
        assert!(fake.probe_calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn native_module_fails_closed_without_executing_the_probe() {
        let mut fake = Fake::new(false, true);
        let error =
            require_service_workspace_record_read(&mut fake, "field_service", "order-1")
                .await
                .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, FIELD_RECORD_NATIVE_UNIT_CODE);
        assert!(fake.probe_calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn cross_module_probe_match_fails_closed_and_unmatched_admits() {
        let mut fake = Fake::new(true, true);
        let error = require_service_workspace_record_read(&mut fake, "projects", "native-1")
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, FIELD_RECORD_NATIVE_UNIT_CODE);
        assert_eq!(*fake.probe_calls.lock().unwrap(), vec!["native-1".to_owned()]);

        let mut fake = Fake::new(false, true);
        require_service_workspace_record_read(&mut fake, "projects", "generic-1")
            .await
            .unwrap();
        assert_eq!(*fake.probe_calls.lock().unwrap(), vec!["generic-1".to_owned()]);
    }

    #[tokio::test]
    async fn probe_failure_propagates_instead_of_admitting() {
        let failure = BusinessError::new(
            FailureKind::Unavailable,
            "FIELD_RECORD_PURCHASES_UNAVAILABLE",
            "The Field record probe is unavailable.",
        );
        let mut fake = Fake::probing_fails(failure.clone());
        assert_eq!(
            require_service_workspace_record_read(&mut fake, "projects", "order-1").await,
            Err(failure)
        );
        assert_eq!(*fake.probe_calls.lock().unwrap(), vec!["order-1".to_owned()]);
    }

    #[tokio::test]
    async fn metric_history_answers_one_outcome_under_all_three_keys() {
        let mut fake = Fake::new(false, true);
        assert_eq!(
            service_metric_history_access(&mut fake).await.unwrap(),
            FieldMetricHistory {
                open_service_orders: true,
                service_billing_releases: true,
                field_visit_completion: true,
            }
        );
        assert_eq!(*fake.report_calls.lock().unwrap(), 1);

        let mut fake = Fake::new(false, false);
        assert_eq!(
            service_metric_history_access(&mut fake).await.unwrap(),
            FieldMetricHistory {
                open_service_orders: false,
                service_billing_releases: false,
                field_visit_completion: false,
            }
        );
        assert_eq!(*fake.report_calls.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn report_failure_propagates() {
        let failure = BusinessError::new(
            FailureKind::Unavailable,
            "NATIVE_FIELD_REPORT_UNAVAILABLE",
            "The native Field report is unavailable.",
        );
        let mut fake = Fake::reporting_fails(failure.clone());
        assert_eq!(service_metric_history_access(&mut fake).await, Err(failure));
        assert_eq!(*fake.report_calls.lock().unwrap(), 1);
    }
}
