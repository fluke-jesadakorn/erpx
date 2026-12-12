//! Owner-local `CommerceReturnsHttpBackend`: the retained TS
//! `requestCommerceReturn` / `decideCommerceReturn` /
//! `completeCommerceReturn` steps (`application/commerce.ts`) behind the
//! returns HTTP trait, delegating Commerce-owned state to
//! `crate::adapters::commerce_returns` on one serializable unit.
//!
//! The router owns only transport facts. This backend owns the remaining
//! TS steps behind three composition ports, each fail-closed by default:
//! - session: resolve the WorkContext actor (company/branch/department
//!   scope plus `commerce.sales` / `commerce.purchase` / `commerce.approve`
//!   / `finance.approve` permission facts). No actor -> 401.
//! - journals (approve only): the Finance stock/credit journal ids the TS
//!   approve path posts in the same unit. No credit journal -> unavailable.
//!   Stock/lot moves and Quality holds for an approved return also remain
//!   composition effects in the mount unit (see the service doc).
//! - invoice (complete only): the carried base credit and invoice
//!   outstanding amounts the TS completion reads from the posted credit
//!   journal and invoice. No facts -> unavailable.
//!
//! Kind permission (`sales`/`purchase`), independent-approver
//! (`commerce.approve` + different person) and independent finance review
//! (`finance.approve` + different person) are rechecked here against the
//! locked return/fulfillment row inside the transaction, mirroring the TS
//! `allowed(...)` / `samePerson(...)` guards. Attachment bindings,
//! purchased-capability admission and production module enablement remain
//! composition responsibilities in the mount unit.
//!
//! Binding map for the lead mount:
//! - `session`: `requireWorkContext(holdingSlug)` + permission facts.
//! - `journals`: prepare the return stock/credit journals in the same
//!   serializable unit and return their ids.
//! - `invoice`: read the credit-journal control carry and invoice
//!   outstanding/base-outstanding for the return's invoice.
//! - pool: the Holding write pool; [`PgCommerceReturnsTx`] runs the
//!   retained `request_return` / `decide_return` / `complete_return`
//!   services on one serializable unit per operation.
use crate::adapters::commerce_returns::{complete_return, decide_return, request_return};
use crate::adapters::commerce_returns_http::{
    CommerceReturnsHttpBackend, CommerceReturnsHttpFuture, CommerceReturnsHttpRequest,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use sqlx::PgConnection;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub type CommerceReturnsBackendFuture<'a, T> =
    std::pin::Pin<Box<dyn std::future::Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub fn session_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "COMMERCE_RETURN_SESSION_REQUIRED",
        "Use a current Commerce work session.",
    )
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "COMMERCE_RETURN_UNAVAILABLE",
        "The Commerce return service is unavailable.",
    )
}

fn forbidden(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::Forbidden, code, message)
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

/// Resolved WorkContext facts for one return command. Composition builds
/// this from the session; the backend never mints it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommerceReturnsActor {
    pub user_id: String,
    /// Aliases of the same person (TS `samePerson` compares the actor's
    /// person ids against `requested_by`).
    pub person_user_ids: Vec<String>,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub sales: bool,
    pub purchase: bool,
    pub approve: bool,
    pub finance_approve: bool,
}

impl CommerceReturnsActor {
    fn same_person(&self, user_id: &str) -> bool {
        self.user_id == user_id || self.person_user_ids.iter().any(|id| id == user_id)
    }
}

fn valid_actor(actor: &CommerceReturnsActor) -> bool {
    !actor.user_id.is_empty()
        && actor.user_id.len() <= 200
        && !actor.company_id.is_empty()
        && actor.company_id.len() <= 200
        && !actor.user_id.chars().any(char::is_control)
        && !actor.company_id.chars().any(char::is_control)
}

/// Session port: TS `requireWorkContext` + permission facts. The default
/// fails closed.
pub trait CommerceReturnsSessionPort: Send + Sync {
    fn resolve<'a>(
        &'a self,
        _request: CommerceReturnsHttpRequest<'a>,
    ) -> CommerceReturnsBackendFuture<'a, CommerceReturnsActor> {
        Box::pin(async { Err(session_required()) })
    }
}

/// Fail-closed session port: the trait default, verbatim.
#[derive(Clone, Copy, Debug, Default)]
pub struct DenyCommerceReturnsSession;

impl CommerceReturnsSessionPort for DenyCommerceReturnsSession {}

/// Approve journal port: `(stockJournalId, creditJournalId)` for the TS
/// approve path. The default fails closed; a missing credit journal also
/// fails closed in the backend.
pub trait CommerceReturnsJournalPort: Send + Sync {
    fn approve_journals<'a>(
        &'a self,
        _company_id: &'a str,
        _return_id: &'a str,
        _key: &'a str,
        _now: i64,
    ) -> CommerceReturnsBackendFuture<'a, (Option<String>, Option<String>)> {
        Box::pin(async { Err(unavailable()) })
    }
}

/// Fail-closed journal port: the trait default, verbatim.
#[derive(Clone, Copy, Debug, Default)]
pub struct DenyCommerceReturnsJournals;

impl CommerceReturnsJournalPort for DenyCommerceReturnsJournals {}

/// Complete carrying port: `(carriedBaseCreditMinor,
/// invoiceOutstandingMinor, invoiceBaseOutstandingMinor)` for the TS
/// completion reconciliation. The default fails closed.
pub trait CommerceReturnsInvoicePort: Send + Sync {
    fn carrying<'a>(
        &'a self,
        _company_id: &'a str,
        _return_id: &'a str,
    ) -> CommerceReturnsBackendFuture<'a, (i64, i64, i64)> {
        Box::pin(async { Err(unavailable()) })
    }
}

/// Fail-closed invoice port: the trait default, verbatim.
#[derive(Clone, Copy, Debug, Default)]
pub struct DenyCommerceReturnsInvoice;

impl CommerceReturnsInvoicePort for DenyCommerceReturnsInvoice {}

/// Owner transaction port: the retained serializable return services on
/// the caller's Holding pool, with the TS permission guards applied
/// against the locked rows inside the same unit.
pub trait CommerceReturnsTx: Send + Sync {
    fn request_return<'a>(
        &'a self,
        actor: &'a CommerceReturnsActor,
        fulfillment_id: &'a str,
        body: &'a Value,
        key: &'a str,
        now: i64,
    ) -> CommerceReturnsBackendFuture<'a, Value>;
    fn decide_return<'a>(
        &'a self,
        actor: &'a CommerceReturnsActor,
        return_id: &'a str,
        approve: bool,
        body: &'a Value,
        key: &'a str,
        now: i64,
        stock_journal_id: Option<&'a str>,
        credit_journal_id: Option<&'a str>,
    ) -> CommerceReturnsBackendFuture<'a, Value>;
    fn complete_return<'a>(
        &'a self,
        actor: &'a CommerceReturnsActor,
        return_id: &'a str,
        body: &'a Value,
        key: &'a str,
        now: i64,
        carried_base_credit_minor: i64,
        invoice_outstanding_minor: i64,
        invoice_base_outstanding_minor: i64,
    ) -> CommerceReturnsBackendFuture<'a, Value>;
}

/// Fail-closed transaction port: no pool, no rows.
#[derive(Clone, Copy, Debug, Default)]
pub struct DenyCommerceReturnsTx;

impl CommerceReturnsTx for DenyCommerceReturnsTx {
    fn request_return<'a>(
        &'a self,
        _actor: &'a CommerceReturnsActor,
        _fulfillment_id: &'a str,
        _body: &'a Value,
        _key: &'a str,
        _now: i64,
    ) -> CommerceReturnsBackendFuture<'a, Value> {
        Box::pin(async { Err(unavailable()) })
    }
    fn decide_return<'a>(
        &'a self,
        _actor: &'a CommerceReturnsActor,
        _return_id: &'a str,
        _approve: bool,
        _body: &'a Value,
        _key: &'a str,
        _now: i64,
        _stock_journal_id: Option<&'a str>,
        _credit_journal_id: Option<&'a str>,
    ) -> CommerceReturnsBackendFuture<'a, Value> {
        Box::pin(async { Err(unavailable()) })
    }
    fn complete_return<'a>(
        &'a self,
        _actor: &'a CommerceReturnsActor,
        _return_id: &'a str,
        _body: &'a Value,
        _key: &'a str,
        _now: i64,
        _carried_base_credit_minor: i64,
        _invoice_outstanding_minor: i64,
        _invoice_base_outstanding_minor: i64,
    ) -> CommerceReturnsBackendFuture<'a, Value> {
        Box::pin(async { Err(unavailable()) })
    }
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(business) => business,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

/// TS `allowed(actor, purchase|sales)` by fulfillment kind: purchase
/// fulfillments need `commerce.purchase`, all others `commerce.sales`.
async fn require_return_kind(
    c: &mut PgConnection,
    actor: &CommerceReturnsActor,
    fulfillment_id: &str,
) -> Result<(), PgTransactionError<BusinessError>> {
    let kind: Option<String> = sqlx::query_scalar(
        "SELECT f.kind FROM commerce_fulfillments f \
         JOIN commerce_orders o ON o.id=f.order_id \
         WHERE f.id=$1 AND o.company_id=$2 AND ($3::text IS NULL OR o.branch_id=$3) \
           AND ($4::text IS NULL OR o.department_id=$4)",
    )
    .bind(fulfillment_id)
    .bind(&actor.company_id)
    .bind(actor.branch_id.as_deref())
    .bind(actor.department_id.as_deref())
    .fetch_optional(&mut *c)
    .await?;
    if let Some(kind) = kind {
        let allowed = if kind == "purchase" {
            actor.purchase
        } else {
            actor.sales
        };
        if !allowed {
            return Err(forbidden(
                "PERMISSION_REQUIRED",
                "Use a Commerce sales or purchase assignment for this action.",
            )
            .into());
        }
    }
    Ok(())
}

async fn requested_by(
    c: &mut PgConnection,
    actor: &CommerceReturnsActor,
    return_id: &str,
) -> Result<Option<String>, PgTransactionError<BusinessError>> {
    Ok(sqlx::query_scalar(
        "SELECT r.requested_by FROM commerce_returns r WHERE r.id=$1 AND r.company_id=$2 \
         AND ($3::text IS NULL OR r.branch_id=$3)",
    )
    .bind(return_id)
    .bind(&actor.company_id)
    .bind(actor.branch_id.as_deref())
    .fetch_optional(&mut *c)
    .await?)
}

/// PostgreSQL transaction runner: one serializable unit per operation.
pub struct PgCommerceReturnsTx {
    pool: DatabasePool,
}

impl PgCommerceReturnsTx {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl CommerceReturnsTx for PgCommerceReturnsTx {
    fn request_return<'a>(
        &'a self,
        actor: &'a CommerceReturnsActor,
        fulfillment_id: &'a str,
        body: &'a Value,
        key: &'a str,
        now: i64,
    ) -> CommerceReturnsBackendFuture<'a, Value> {
        let actor = actor.clone();
        let fulfillment_id = fulfillment_id.to_owned();
        let body = body.clone();
        let key = key.to_owned();
        let unit = PgUnitOfWork::new(self.pool.clone());
        Box::pin(async move {
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let actor = actor.clone();
                let fulfillment_id = fulfillment_id.clone();
                let body = body.clone();
                let key = key.clone();
                Box::pin(async move {
                    require_return_kind(&mut *connection, &actor, &fulfillment_id).await?;
                    request_return(
                        &mut *connection,
                        &actor.company_id,
                        &actor.user_id,
                        &fulfillment_id,
                        &body,
                        &key,
                        now,
                    )
                    .await
                })
            })
            .await
            .map_err(business)
        })
    }

    fn decide_return<'a>(
        &'a self,
        actor: &'a CommerceReturnsActor,
        return_id: &'a str,
        approve: bool,
        body: &'a Value,
        key: &'a str,
        now: i64,
        stock_journal_id: Option<&'a str>,
        credit_journal_id: Option<&'a str>,
    ) -> CommerceReturnsBackendFuture<'a, Value> {
        let actor = actor.clone();
        let return_id = return_id.to_owned();
        let body = body.clone();
        let key = key.to_owned();
        let stock_journal_id = stock_journal_id.map(str::to_owned);
        let credit_journal_id = credit_journal_id.map(str::to_owned);
        let unit = PgUnitOfWork::new(self.pool.clone());
        Box::pin(async move {
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let actor = actor.clone();
                let return_id = return_id.clone();
                let body = body.clone();
                let key = key.clone();
                let stock_journal_id = stock_journal_id.clone();
                let credit_journal_id = credit_journal_id.clone();
                Box::pin(async move {
                    if let Some(requested_by) =
                        requested_by(&mut *connection, &actor, &return_id).await?
                    {
                        if !actor.approve || actor.same_person(&requested_by) {
                            return Err(forbidden(
                                "INDEPENDENT_APPROVER_REQUIRED",
                                "A different commerce manager must review the return.",
                            )
                            .into());
                        }
                    }
                    decide_return(
                        &mut *connection,
                        &actor.company_id,
                        &actor.user_id,
                        &return_id,
                        approve,
                        &body,
                        &key,
                        now,
                        stock_journal_id.as_deref(),
                        credit_journal_id.as_deref(),
                    )
                    .await
                })
            })
            .await
            .map_err(business)
        })
    }

    fn complete_return<'a>(
        &'a self,
        actor: &'a CommerceReturnsActor,
        return_id: &'a str,
        body: &'a Value,
        key: &'a str,
        now: i64,
        carried_base_credit_minor: i64,
        invoice_outstanding_minor: i64,
        invoice_base_outstanding_minor: i64,
    ) -> CommerceReturnsBackendFuture<'a, Value> {
        let actor = actor.clone();
        let return_id = return_id.to_owned();
        let body = body.clone();
        let key = key.to_owned();
        let unit = PgUnitOfWork::new(self.pool.clone());
        Box::pin(async move {
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let actor = actor.clone();
                let return_id = return_id.clone();
                let body = body.clone();
                let key = key.clone();
                Box::pin(async move {
                    if let Some(requested_by) =
                        requested_by(&mut *connection, &actor, &return_id).await?
                    {
                        if !actor.finance_approve || actor.same_person(&requested_by) {
                            return Err(forbidden(
                                "INDEPENDENT_FINANCE_REVIEW_REQUIRED",
                                "A different finance approver must complete the credit or debit note.",
                            )
                            .into());
                        }
                    }
                    complete_return(
                        &mut *connection,
                        &actor.company_id,
                        &actor.user_id,
                        &return_id,
                        &body,
                        &key,
                        now,
                        carried_base_credit_minor,
                        invoice_outstanding_minor,
                        invoice_base_outstanding_minor,
                    )
                    .await
                })
            })
            .await
            .map_err(business)
        })
    }
}

/// Owner-local backend behind the returns router trait. Composition pairs
/// one instance with each registered Holding target; `fail_closed()` is
/// safe to mount before any port exists.
pub struct CommerceReturnsBackend {
    tx: Arc<dyn CommerceReturnsTx>,
    session: Arc<dyn CommerceReturnsSessionPort>,
    journals: Arc<dyn CommerceReturnsJournalPort>,
    invoice: Arc<dyn CommerceReturnsInvoicePort>,
}

impl CommerceReturnsBackend {
    /// Production wiring: PostgreSQL serializable runner plus the three
    /// composition gate ports.
    pub fn new(
        pool: DatabasePool,
        session: Arc<dyn CommerceReturnsSessionPort>,
        journals: Arc<dyn CommerceReturnsJournalPort>,
        invoice: Arc<dyn CommerceReturnsInvoicePort>,
    ) -> Self {
        Self::with_tx(
            Arc::new(PgCommerceReturnsTx::new(pool)),
            session,
            journals,
            invoice,
        )
    }

    /// Injected transaction runner (owner tests, single-pool mounts).
    pub fn with_tx(
        tx: Arc<dyn CommerceReturnsTx>,
        session: Arc<dyn CommerceReturnsSessionPort>,
        journals: Arc<dyn CommerceReturnsJournalPort>,
        invoice: Arc<dyn CommerceReturnsInvoicePort>,
    ) -> Self {
        Self {
            tx,
            session,
            journals,
            invoice,
        }
    }

    /// No pool and deny-by-default ports: every path fails closed.
    pub fn fail_closed() -> Self {
        Self::with_tx(
            Arc::new(DenyCommerceReturnsTx),
            Arc::new(DenyCommerceReturnsSession),
            Arc::new(DenyCommerceReturnsJournals),
            Arc::new(DenyCommerceReturnsInvoice),
        )
    }

    async fn resolve_actor(
        &self,
        request: CommerceReturnsHttpRequest<'_>,
    ) -> Result<CommerceReturnsActor, BusinessError> {
        let actor = self.session.resolve(request).await?;
        if !valid_actor(&actor) {
            return Err(session_required());
        }
        Ok(actor)
    }
}

fn request_key(request: &CommerceReturnsHttpRequest<'_>) -> Result<String, BusinessError> {
    request.key.map(|k| k.as_str().to_owned()).ok_or_else(|| {
        BusinessError::invalid(
            "COMMAND_KEY_REQUIRED",
            "Use a valid Idempotency-Key for this action.",
        )
    })
}

fn request_body(request: &CommerceReturnsHttpRequest<'_>) -> Result<Value, BusinessError> {
    request.body.cloned().ok_or_else(|| {
        BusinessError::invalid(
            "COMMERCE_RETURN_REQUEST_INVALID",
            "Use one bounded Commerce return request.",
        )
    })
}

impl CommerceReturnsHttpBackend for CommerceReturnsBackend {
    fn request_return<'a>(
        &'a self,
        request: CommerceReturnsHttpRequest<'a>,
    ) -> CommerceReturnsHttpFuture<'a, Value> {
        Box::pin(async move {
            let key = request_key(&request)?;
            let body = request_body(&request)?;
            let id = request.id;
            let actor = self.resolve_actor(request).await?;
            self.tx
                .request_return(&actor, id, &body, &key, now_millis())
                .await
        })
    }

    fn decide_return<'a>(
        &'a self,
        approve: bool,
        request: CommerceReturnsHttpRequest<'a>,
    ) -> CommerceReturnsHttpFuture<'a, Value> {
        Box::pin(async move {
            let key = request_key(&request)?;
            let body = request_body(&request)?;
            let id = request.id;
            let actor = self.resolve_actor(request).await?;
            let (stock_journal_id, credit_journal_id) = if approve {
                let journals = self
                    .journals
                    .approve_journals(&actor.company_id, id, &key, now_millis())
                    .await?;
                if journals.1.is_none() {
                    return Err(unavailable());
                }
                journals
            } else {
                (None, None)
            };
            self.tx
                .decide_return(
                    &actor,
                    id,
                    approve,
                    &body,
                    &key,
                    now_millis(),
                    stock_journal_id.as_deref(),
                    credit_journal_id.as_deref(),
                )
                .await
        })
    }

    fn complete_return<'a>(
        &'a self,
        request: CommerceReturnsHttpRequest<'a>,
    ) -> CommerceReturnsHttpFuture<'a, Value> {
        Box::pin(async move {
            let key = request_key(&request)?;
            let body = request_body(&request)?;
            let id = request.id;
            let actor = self.resolve_actor(request).await?;
            let (carried, outstanding, base_outstanding) = self
                .invoice
                .carrying(&actor.company_id, id)
                .await?;
            self.tx
                .complete_return(
                    &actor,
                    id,
                    &body,
                    &key,
                    now_millis(),
                    carried,
                    outstanding,
                    base_outstanding,
                )
                .await
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::HeaderMap;
    use erpx_platform_shared_server::public::CommandKey;

    fn actor() -> CommerceReturnsActor {
        CommerceReturnsActor {
            user_id: "user-1".into(),
            person_user_ids: Vec::new(),
            company_id: "company-1".into(),
            branch_id: None,
            department_id: None,
            sales: true,
            purchase: true,
            approve: true,
            finance_approve: true,
        }
    }

    struct FixedSession;
    impl CommerceReturnsSessionPort for FixedSession {
        fn resolve<'a>(
            &'a self,
            _request: CommerceReturnsHttpRequest<'a>,
        ) -> CommerceReturnsBackendFuture<'a, CommerceReturnsActor> {
            Box::pin(async move { Ok(actor()) })
        }
    }

    fn request<'a>(
        headers: &'a HeaderMap,
        key: &'a CommandKey,
        body: &'a Value,
    ) -> CommerceReturnsHttpRequest<'a> {
        CommerceReturnsHttpRequest {
            host: "acme.example.test",
            holding_slug: "acme",
            headers,
            body: Some(body),
            key: Some(key),
            id: "return-1",
        }
    }

    #[tokio::test]
    async fn fail_closed_backend_requires_session_on_every_op() {
        let backend = CommerceReturnsBackend::fail_closed();
        let headers = HeaderMap::new();
        let key = CommandKey::new("return-key-0001").unwrap();
        let body = serde_json::json!({"expectedVersion":1});
        for error in [
            backend.request_return(request(&headers, &key, &body)).await.unwrap_err(),
            backend.decide_return(true, request(&headers, &key, &body)).await.unwrap_err(),
            backend.complete_return(request(&headers, &key, &body)).await.unwrap_err(),
        ] {
            assert_eq!(error.code, "COMMERCE_RETURN_SESSION_REQUIRED");
            assert_eq!(error.kind, FailureKind::Unauthenticated);
        }
    }

    #[tokio::test]
    async fn resolved_actor_still_fails_closed_at_journal_and_invoice_ports() {
        let backend = CommerceReturnsBackend::with_tx(
            Arc::new(DenyCommerceReturnsTx),
            Arc::new(FixedSession),
            Arc::new(DenyCommerceReturnsJournals),
            Arc::new(DenyCommerceReturnsInvoice),
        );
        let headers = HeaderMap::new();
        let key = CommandKey::new("return-key-0002").unwrap();
        let body = serde_json::json!({"expectedVersion":1,"reason":"Checked the returned goods"});
        // Approve stops at the deny journal port; complete at the deny
        // invoice port; reject reaches the deny tx port. All unavailable.
        for error in [
            backend.decide_return(true, request(&headers, &key, &body)).await.unwrap_err(),
            backend.complete_return(request(&headers, &key, &body)).await.unwrap_err(),
            backend.decide_return(false, request(&headers, &key, &body)).await.unwrap_err(),
        ] {
            assert_eq!(error.code, "COMMERCE_RETURN_UNAVAILABLE");
            assert_eq!(error.kind, FailureKind::Unavailable);
        }
    }
}
