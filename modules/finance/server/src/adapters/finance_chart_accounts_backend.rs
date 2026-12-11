//! Owner-local `FinanceChartAccountsHttpBackend` for the native Finance
//! chart accounts GET read and POST account creation.
//!
//! Composition supplies the Account session through
//! [`FinanceChartAccountsSessionPort`] and the Holding pool; this backend
//! owns the gates and the serializable unit. Gate order is fail-closed at
//! every step: an unresolved session, a missing permission or a
//! non-Company scope stops the request before any owner function runs.
//! The read requires `finance.read`; creation requires `finance.write`
//! (a read-only actor can never create). Company scope mirrors
//! `finance_setup::require_company`: a Company assignment with no branch
//! or department narrowing. The unit then runs
//! `lock_finance_setup_sources` followed by `read_chart_accounts` or
//! `create_account` from `finance_setup` on one serializable transaction.
//! `PgUnitOfWork` may retry a retryable persistence failure; creation is
//! replay-safe because `create_account` deduplicates on the
//! Idempotency-Key receipt inside the same unit.
//!
//! Until composition supplies a real session port and pool, mount
//! [`FinanceChartAccountsBackend::fail_closed`]: every request fails with
//! `503 FINANCE_CHART_ACCOUNTS_UNAVAILABLE` and no owner function runs.
use super::finance_chart_accounts_http::{
    FinanceChartAccountsCreateHttpRequest, FinanceChartAccountsHttpBackend,
    FinanceChartAccountsHttpFuture, FinanceChartAccountsHttpRequest,
};
use super::finance_setup::{
    AccountResult, FinanceChartAccounts, create_account, lock_finance_setup_sources,
    read_chart_accounts,
};
use super::sales_invoice_create::SalesInvoiceCommandActor;
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

pub type FinanceChartAccountsSessionFuture<'a> =
    Pin<Box<dyn Future<Output = Result<FinanceChartAccountsSession, BusinessError>> + Send + 'a>>;

/// Resolved Account session for one chart accounts request: the command
/// actor composition proved from the retained Account/Holding session, plus
/// the current effective permission list the gates check. Composition maps
/// its selected-work actor onto this projection; this backend never mints
/// an actor, a Company or a permission.
#[derive(Clone, Debug)]
pub struct FinanceChartAccountsSession {
    pub actor: SalesInvoiceCommandActor,
    pub permissions: Vec<String>,
}

impl FinanceChartAccountsSession {
    pub fn new(actor: SalesInvoiceCommandActor, permissions: Vec<String>) -> Self {
        Self { actor, permissions }
    }

    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|value| value == permission)
    }
}

/// Session port supplied by composition. `host` and `holding_slug` are the
/// registered target the router already proved; `headers` carry the Account
/// session proof. An unresolvable session is an error, never a default
/// actor.
pub trait FinanceChartAccountsSessionPort: Send + Sync {
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> FinanceChartAccountsSessionFuture<'a>;
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FINANCE_CHART_ACCOUNTS_UNAVAILABLE",
        "The Finance chart accounts service is unavailable.",
    )
}

fn to_business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

/// Fail-closed session port: no session, no actor, no owner call.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableFinanceChartAccountsSessionPort;

impl FinanceChartAccountsSessionPort for UnavailableFinanceChartAccountsSessionPort {
    fn resolve<'a>(
        &'a self,
        _host: &'a str,
        _holding_slug: &'a str,
        _headers: &'a HeaderMap,
    ) -> FinanceChartAccountsSessionFuture<'a> {
        Box::pin(async move { Err(unavailable()) })
    }
}

fn require_permission(
    session: &FinanceChartAccountsSession,
    permission: &str,
) -> Result<(), BusinessError> {
    if session.has_permission(permission) {
        return Ok(());
    }
    Err(BusinessError::new(
        FailureKind::Forbidden,
        "PERMISSION_REQUIRED",
        "Your selected role does not grant this permission.",
    ))
}

/// Company scope gate, mirroring `finance_setup::require_company`.
fn require_company(session: &FinanceChartAccountsSession) -> Result<(), BusinessError> {
    let actor = &session.actor;
    if actor.company_id.is_empty()
        || actor.user_id.is_empty()
        || actor.assignment_id.is_empty()
        || actor.branch_id.is_some()
        || actor.department_id.is_some()
    {
        return Err(BusinessError::new(
            FailureKind::Forbidden,
            "COMPANY_SCOPE_REQUIRED",
            "Use a Company Finance assignment for Finance setup.",
        ));
    }
    Ok(())
}

fn system_now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| i64::try_from(duration.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

/// Finance owner backend for the chart accounts GET and account POST
/// routes. Compose with a real [`FinanceChartAccountsSessionPort`] and the
/// Holding pool, or use [`Self::fail_closed`] until composition wires them.
pub struct FinanceChartAccountsBackend {
    sessions: Arc<dyn FinanceChartAccountsSessionPort>,
    pool: Option<DatabasePool>,
    now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
}

impl FinanceChartAccountsBackend {
    pub fn new(
        pool: DatabasePool,
        sessions: Arc<dyn FinanceChartAccountsSessionPort>,
        now_ms: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Self {
        Self {
            sessions,
            pool: Some(pool),
            now_ms,
        }
    }

    pub fn with_system_clock(
        pool: DatabasePool,
        sessions: Arc<dyn FinanceChartAccountsSessionPort>,
    ) -> Self {
        Self::new(pool, sessions, Arc::new(system_now_ms))
    }

    /// Every request fails closed with `503
    /// FINANCE_CHART_ACCOUNTS_UNAVAILABLE` before any session, permission
    /// or owner function is trusted.
    pub fn fail_closed() -> Self {
        Self {
            sessions: Arc::new(UnavailableFinanceChartAccountsSessionPort),
            pool: None,
            now_ms: Arc::new(|| 0),
        }
    }

    fn unit(&self) -> Result<PgUnitOfWork, BusinessError> {
        self.pool
            .clone()
            .map(PgUnitOfWork::new)
            .ok_or_else(unavailable)
    }

    async fn resolve(
        &self,
        request: &FinanceChartAccountsHttpRequest<'_>,
        permission: &str,
    ) -> Result<FinanceChartAccountsSession, BusinessError> {
        let session = self
            .sessions
            .resolve(request.host, request.holding_slug, request.headers)
            .await?;
        require_permission(&session, permission)?;
        require_company(&session)?;
        Ok(session)
    }
}

impl FinanceChartAccountsHttpBackend for FinanceChartAccountsBackend {
    fn chart_accounts<'a>(
        &'a self,
        request: FinanceChartAccountsHttpRequest<'a>,
    ) -> FinanceChartAccountsHttpFuture<'a, FinanceChartAccounts> {
        Box::pin(async move {
            let session = self.resolve(&request, "finance.read").await?;
            let company = session.actor.company_id.clone();
            let chart_id = request.chart_id.to_owned();
            self.unit()?
                .run::<FinanceChartAccounts, BusinessError, _>(
                    TransactionOptions::default(),
                    move |connection| {
                        let company = company.clone();
                        let chart_id = chart_id.clone();
                        Box::pin(async move {
                            lock_finance_setup_sources(connection).await?;
                            read_chart_accounts(connection, &company, &chart_id).await
                        })
                    },
                )
                .await
                .map_err(to_business)
        })
    }

    fn create_account<'a>(
        &'a self,
        request: FinanceChartAccountsCreateHttpRequest<'a>,
    ) -> FinanceChartAccountsHttpFuture<'a, AccountResult> {
        Box::pin(async move {
            let view = FinanceChartAccountsHttpRequest {
                host: request.host,
                holding_slug: request.holding_slug,
                chart_id: request.chart_id,
                headers: request.headers,
            };
            let session = self.resolve(&view, "finance.write").await?;
            if request.input.chart_id != request.chart_id {
                return Err(BusinessError::invalid(
                    "FINANCE_CHART_ACCOUNT_CREATE_INVALID",
                    "Use an account code, name, category and control kind in the path chart.",
                ));
            }
            let actor = session.actor.clone();
            let key = request.key.clone();
            let input = request.input.clone();
            let now = (self.now_ms)();
            self.unit()?
                .run::<AccountResult, BusinessError, _>(
                    TransactionOptions::default(),
                    move |connection| {
                        let actor = actor.clone();
                        let key = key.clone();
                        let input = input.clone();
                        Box::pin(async move {
                            lock_finance_setup_sources(connection).await?;
                            create_account(connection, &actor, &key, &input, now).await
                        })
                    },
                )
                .await
                .map_err(to_business)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::HeaderMap;
    use erpx_platform_shared_server::public::CommandKey;

    fn actor() -> SalesInvoiceCommandActor {
        SalesInvoiceCommandActor {
            user_id: "user-1".to_owned(),
            assignment_id: "assignment-1".to_owned(),
            role: "finance".to_owned(),
            session_id: "session-1".to_owned(),
            revision: 1,
            assignment_version: 1,
            company_id: "company-1".to_owned(),
            branch_id: None,
            department_id: None,
            scope_kind: "holding".to_owned(),
            scope_node_id: "company-1".to_owned(),
            iam_json: "{}".to_owned(),
        }
    }

    fn session(permissions: &[&str]) -> FinanceChartAccountsSession {
        FinanceChartAccountsSession::new(
            actor(),
            permissions.iter().map(|value| value.to_string()).collect(),
        )
    }

    struct FixedSession(FinanceChartAccountsSession);

    impl FinanceChartAccountsSessionPort for FixedSession {
        fn resolve<'a>(
            &'a self,
            _host: &'a str,
            _holding_slug: &'a str,
            _headers: &'a HeaderMap,
        ) -> FinanceChartAccountsSessionFuture<'a> {
            let session = self.0.clone();
            Box::pin(async move { Ok(session) })
        }
    }

    fn backend(session: FinanceChartAccountsSession) -> FinanceChartAccountsBackend {
        // No pool: a request that passes every gate still fails closed at
        // the unit, which keeps these gate tests free of any database.
        FinanceChartAccountsBackend {
            sessions: Arc::new(FixedSession(session)),
            pool: None,
            now_ms: Arc::new(|| 1_700_000_000_000),
        }
    }

    fn headers() -> HeaderMap {
        HeaderMap::new()
    }

    fn read_request<'a>(headers: &'a HeaderMap) -> FinanceChartAccountsHttpRequest<'a> {
        FinanceChartAccountsHttpRequest {
            host: "acme.jesadakorn.com",
            holding_slug: "acme",
            chart_id: "chart-1",
            headers,
        }
    }

    fn create_request<'a>(
        headers: &'a HeaderMap,
        key: &'a CommandKey,
        chart_id: &'a str,
    ) -> FinanceChartAccountsCreateHttpRequest<'a> {
        FinanceChartAccountsCreateHttpRequest {
            host: "acme.jesadakorn.com",
            holding_slug: "acme",
            chart_id,
            headers,
            key,
            input: super::super::finance_setup::CreateAccountInput {
                chart_id: chart_id.to_owned(),
                code: "1000".to_owned(),
                name: "Cash".to_owned(),
                category: "asset".to_owned(),
                parent_id: None,
                currency: None,
                is_control: false,
                control_kind: "none".to_owned(),
            },
        }
    }

    #[test]
    fn has_permission_matches_exact_strings_only() {
        let session = session(&["finance.read"]);
        assert!(session.has_permission("finance.read"));
        assert!(!session.has_permission("finance.write"));
        assert!(!session.has_permission("finance.read "));
        assert!(!session.has_permission(""));
    }

    #[test]
    fn to_business_passes_business_errors_through() {
        let business = to_business(PgTransactionError::Business(BusinessError::invalid(
            "ACCOUNT_CODE_EXISTS",
            "duplicate",
        )));
        assert_eq!(business.code, "ACCOUNT_CODE_EXISTS");
        assert_eq!(business.kind, FailureKind::InvalidInput);
        let persistence = to_business(PgTransactionError::Persistence(
            erpx_platform_runtime_server::public::postgres::PersistenceError::new("PROBE"),
        ));
        assert_eq!(persistence.code, "FINANCE_CHART_ACCOUNTS_UNAVAILABLE");
        assert_eq!(persistence.kind, FailureKind::Unavailable);
    }

    #[tokio::test]
    async fn fail_closed_default_rejects_read_and_create() {
        let backend = FinanceChartAccountsBackend::fail_closed();
        let headers = headers();
        let error = backend
            .chart_accounts(read_request(&headers))
            .await
            .unwrap_err();
        assert_eq!(error.code, "FINANCE_CHART_ACCOUNTS_UNAVAILABLE");
        assert_eq!(error.kind, FailureKind::Unavailable);
        let key = CommandKey::new("acct-key-0001").unwrap();
        let error = backend
            .create_account(create_request(&headers, &key, "chart-1"))
            .await
            .unwrap_err();
        assert_eq!(error.code, "FINANCE_CHART_ACCOUNTS_UNAVAILABLE");
        assert_eq!(error.kind, FailureKind::Unavailable);
    }

    #[tokio::test]
    async fn unavailable_session_port_never_resolves() {
        let port = UnavailableFinanceChartAccountsSessionPort;
        let headers = headers();
        let error = port
            .resolve("acme.jesadakorn.com", "acme", &headers)
            .await
            .unwrap_err();
        assert_eq!(error.code, "FINANCE_CHART_ACCOUNTS_UNAVAILABLE");
    }

    #[tokio::test]
    async fn read_requires_exactly_finance_read() {
        let headers = headers();
        for permissions in [&[][..], &["finance.write"][..], &["other"][..]] {
            let backend = backend(session(permissions));
            let error = backend
                .chart_accounts(read_request(&headers))
                .await
                .unwrap_err();
            assert_eq!(error.code, "PERMISSION_REQUIRED", "{permissions:?}");
            assert_eq!(error.kind, FailureKind::Forbidden);
        }
    }

    #[tokio::test]
    async fn create_requires_finance_write_not_read() {
        let headers = headers();
        let key = CommandKey::new("acct-key-0001").unwrap();
        for permissions in [&[][..], &["finance.read"][..]] {
            let backend = backend(session(permissions));
            let error = backend
                .create_account(create_request(&headers, &key, "chart-1"))
                .await
                .unwrap_err();
            assert_eq!(error.code, "PERMISSION_REQUIRED", "{permissions:?}");
            assert_eq!(error.kind, FailureKind::Forbidden);
        }
    }

    #[tokio::test]
    async fn non_company_scope_is_forbidden_on_both_paths() {
        let headers = headers();
        let key = CommandKey::new("acct-key-0001").unwrap();
        for narrow in [Some("branch-1".to_owned()), Some("department-1".to_owned())] {
            let mut scoped = actor();
            if narrow
                .as_deref()
                .is_some_and(|value| value.starts_with("branch"))
            {
                scoped.branch_id = narrow.clone();
            } else {
                scoped.department_id = narrow.clone();
            }
            let backend = backend(FinanceChartAccountsSession::new(
                scoped.clone(),
                vec!["finance.read".to_owned(), "finance.write".to_owned()],
            ));
            let error = backend
                .chart_accounts(read_request(&headers))
                .await
                .unwrap_err();
            assert_eq!(error.code, "COMPANY_SCOPE_REQUIRED", "{narrow:?}");
            let error = backend
                .create_account(create_request(&headers, &key, "chart-1"))
                .await
                .unwrap_err();
            assert_eq!(error.code, "COMPANY_SCOPE_REQUIRED", "{narrow:?}");
            let _ = scoped;
        }
        let mut empty_company = actor();
        empty_company.company_id = String::new();
        let backend = backend(FinanceChartAccountsSession::new(
            empty_company,
            vec!["finance.read".to_owned()],
        ));
        let error = backend
            .chart_accounts(read_request(&headers))
            .await
            .unwrap_err();
        assert_eq!(error.code, "COMPANY_SCOPE_REQUIRED");
    }

    #[tokio::test]
    async fn gated_requests_fail_closed_without_a_pool() {
        let headers = headers();
        let key = CommandKey::new("acct-key-0001").unwrap();
        let backend = backend(session(&["finance.read", "finance.write"]));
        let error = backend
            .chart_accounts(read_request(&headers))
            .await
            .unwrap_err();
        assert_eq!(error.code, "FINANCE_CHART_ACCOUNTS_UNAVAILABLE");
        let error = backend
            .create_account(create_request(&headers, &key, "chart-1"))
            .await
            .unwrap_err();
        assert_eq!(error.code, "FINANCE_CHART_ACCOUNTS_UNAVAILABLE");
    }

    #[tokio::test]
    async fn create_rejects_a_body_chart_that_differs_from_the_path() {
        let headers = headers();
        let key = CommandKey::new("acct-key-0001").unwrap();
        let backend = backend(session(&["finance.write"]));
        let mut request = create_request(&headers, &key, "chart-1");
        request.input.chart_id = "chart-2".to_owned();
        let error = backend.create_account(request).await.unwrap_err();
        assert_eq!(error.code, "FINANCE_CHART_ACCOUNT_CREATE_INVALID");
        assert_eq!(error.kind, FailureKind::InvalidInput);
    }
}
