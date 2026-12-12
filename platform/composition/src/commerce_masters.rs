//! Composition binds for the native Commerce masters router
//! (`POST commerce/products|parties[/{id}]`): session (Holding work
//! authorizer, via the posting-prerequisites adapter, same D1 reuse as
//! `commerce_invoicing`), company posting-settings currency, and the
//! serializable owner unit behind the owner-local save services.
//!
//! Money-snapshot seam (flagged, not hidden): TS `saveMaster` posts a
//! `commerceMoney` snapshot step (`commerce_product_revision` /
//! `commerce_party_revision`) inside the command unit before the owner
//! write. The Rust owner services own replay + receipt + row write;
//! the snapshot step is not yet bound here. Permission and settings
//! gates mirror TS order: schema parse, `allowed(...)`, then the unit.
use erpx_commerce_server::public::commerce_masters::{
    parse_party_master, save_party_master, save_product_master,
};
use erpx_commerce_server::public::commerce_masters_http::{
    CommerceMastersHttpBackend, CommerceMastersHttpFuture, CommerceMastersHttpRequest,
    CommerceMastersHttpTarget, commerce_masters_http_router,
};
use erpx_finance_server::public::native_r3_posting_prereq::PostingPrereqSessionPort;
use erpx_identity_access_server::public::AccountPolicy;
use erpx_identity_access_server::public::effective_authority::HoldingWorkAuthorizer;
use erpx_platform_runtime_server::public::http_support::Router;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind};
use serde_json::Value;
use sqlx::{PgConnection, Row};
use std::sync::Arc;

type PgResult<T> = Result<T, PgTransactionError<BusinessError>>;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "COMMERCE_MASTER_UNAVAILABLE",
        "The Commerce master catalogue is unavailable.",
    )
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn permission_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PERMISSION_REQUIRED",
        "Your selected role does not grant this permission.",
    )
}

fn setup_required() -> PgTransactionError<BusinessError> {
    PgTransactionError::Business(BusinessError::new(
        FailureKind::Conflict,
        "COMMERCE_SETUP_REQUIRED",
        "Configure the company posting accounts before processing orders.",
    ))
}

fn command_key(request: &CommerceMastersHttpRequest<'_>) -> Result<String, BusinessError> {
    request
        .key
        .map(|key| key.as_str().to_owned())
        .ok_or_else(|| {
            BusinessError::invalid(
                "COMMAND_KEY_REQUIRED",
                "Use a valid Idempotency-Key for this action.",
            )
        })
}

/// TS `settings(write, actor)`: the Company posting currency; no row
/// fails closed with `COMMERCE_SETUP_REQUIRED`.
async fn settings_currency(connection: &mut PgConnection, company_id: &str) -> PgResult<String> {
    let row = sqlx::query("SELECT currency FROM commerce_settings WHERE company_id=$1")
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    match row {
        Some(row) => Ok(row.try_get::<String, _>("currency")?),
        None => Err(setup_required()),
    }
}

/// Commerce masters backend for one Holding pool.
pub(crate) struct CommerceMastersBackend {
    pool: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
    sessions: Arc<dyn PostingPrereqSessionPort>,
}

impl CommerceMastersBackend {
    pub(crate) fn new(
        pool: DatabasePool,
        clock: Arc<dyn Clock + Send + Sync>,
        sessions: Arc<dyn PostingPrereqSessionPort>,
    ) -> Self {
        Self {
            pool,
            clock,
            sessions,
        }
    }
}

impl CommerceMastersHttpBackend for CommerceMastersBackend {
    fn save_product<'a>(
        &'a self,
        request: CommerceMastersHttpRequest<'a>,
    ) -> CommerceMastersHttpFuture<'a, Value> {
        Box::pin(async move {
            let raw = request.body.cloned().unwrap_or(Value::Null);
            let key = command_key(&request)?;
            let session = self
                .sessions
                .resolve(request.host, request.holding_slug, request.headers)
                .await?;
            // TS: products require `allowed(actor, "stock")`.
            if !session.has_permission("inventory.prepare") {
                return Err(permission_required());
            }
            let company_id = session.actor.company_id.clone();
            let actor_id = session.actor.user_id.clone();
            let id = request.id.map(str::to_owned);
            let now = self.clock.now().get();
            PgUnitOfWork::new(self.pool.clone())
                .run::<Value, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let company_id = company_id.clone();
                    let actor_id = actor_id.clone();
                    let id = id.clone();
                    let raw = raw.clone();
                    let key = key.clone();
                    Box::pin(async move {
                        // TS `settings()` gate runs before the kind branch.
                        let _currency = settings_currency(connection, &company_id).await?;
                        save_product_master(
                            connection,
                            &company_id,
                            &actor_id,
                            id.as_deref(),
                            &raw,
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

    fn save_party<'a>(
        &'a self,
        request: CommerceMastersHttpRequest<'a>,
    ) -> CommerceMastersHttpFuture<'a, Value> {
        Box::pin(async move {
            let raw = request.body.cloned().unwrap_or(Value::Null);
            // TS parses the schema before `allowed(actor, kind)`.
            let input = parse_party_master(&raw)?;
            let key = command_key(&request)?;
            let session = self
                .sessions
                .resolve(request.host, request.holding_slug, request.headers)
                .await?;
            // TS: supplier -> purchase, otherwise sales.
            let required = if input.kind == "supplier" {
                "commerce.purchase"
            } else {
                "commerce.sales"
            };
            if !session.has_permission(required) {
                return Err(permission_required());
            }
            let company_id = session.actor.company_id.clone();
            let actor_id = session.actor.user_id.clone();
            let id = request.id.map(str::to_owned);
            let now = self.clock.now().get();
            PgUnitOfWork::new(self.pool.clone())
                .run::<Value, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let company_id = company_id.clone();
                    let actor_id = actor_id.clone();
                    let id = id.clone();
                    let raw = raw.clone();
                    let key = key.clone();
                    Box::pin(async move {
                        let currency = settings_currency(connection, &company_id).await?;
                        save_party_master(
                            connection,
                            &company_id,
                            &actor_id,
                            &currency,
                            id.as_deref(),
                            &raw,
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
}

pub(crate) fn commerce_masters_backend(
    pool: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
    authorizer: Arc<HoldingWorkAuthorizer>,
    policy: Arc<AccountPolicy>,
) -> Arc<CommerceMastersBackend> {
    Arc::new(CommerceMastersBackend::new(
        pool,
        clock,
        // D1: reuse the finance prerequisites session bind as-is.
        Arc::new(crate::posting_prereq_bind::PostingPrereqSessionAdapter::new(authorizer, policy)),
    ))
}

pub fn commerce_masters_composed_router(
    host: impl Into<String>,
    holding_slug: impl Into<String>,
    origin: impl Into<String>,
    pool: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
    authorizer: Arc<HoldingWorkAuthorizer>,
    policy: Arc<AccountPolicy>,
) -> Result<Router, BusinessError> {
    commerce_masters_http_router(vec![CommerceMastersHttpTarget {
        host: host.into(),
        holding_slug: holding_slug.into(),
        origin: origin.into(),
        backend: commerce_masters_backend(pool, clock, authorizer, policy),
    }])
}
