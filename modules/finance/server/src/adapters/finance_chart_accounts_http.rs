//! Owner-local HTTP ingress for the native Finance chart accounts read.
//!
//! Transport facts only: registered Host/Holding target, exact origin, the
//! `{chart_id}` path selector and an empty exact query (the TS
//! `charts/{chartId}/accounts` route takes no query selector; the Company
//! scope comes from the WorkContext). The `?view=setup` setup-workspace
//! variant is a different read and is not served here. The Account
//! session, `finance.read` permission, Company scope and the serializable
//! owner unit (including `lock_finance_setup_sources` and
//! `read_chart_accounts` in `finance_setup`) remain composition
//! responsibilities supplied through the backend trait; the router never
//! mints a session, actor, Company scope or permission. The `data`
//! envelope is the full `FinanceChartAccounts` object (chart, accounts,
//! periods), as the TS route returns it.
use crate::adapters::finance_setup::FinanceChartAccounts;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, get, header, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

pub type FinanceChartAccountsHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct FinanceChartAccountsHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub chart_id: &'a str,
    pub headers: &'a HeaderMap,
}

/// Composition-owned session, authority and owner-unit adapter. The backend
/// resolves the full selected WorkContext (including `finance.read` and the
/// Company scope), locks the setup sources, and runs `read_chart_accounts`
/// on that unit.
pub trait FinanceChartAccountsHttpBackend: Send + Sync {
    fn chart_accounts<'a>(
        &'a self,
        request: FinanceChartAccountsHttpRequest<'a>,
    ) -> FinanceChartAccountsHttpFuture<'a, FinanceChartAccounts>;
}

pub struct FinanceChartAccountsHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn FinanceChartAccountsHttpBackend>,
}

/// Explicit trusted configuration about the frontend runtime's NODE_ENV.
/// Supplied by composition, never inferred from Host or headers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinanceChartAccountsOriginPolicy {
    Production,
    NonProduction,
}

pub struct FinanceChartAccountsHttpState {
    targets: BTreeMap<(String, String), FinanceChartAccountsHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a FinanceChartAccountsHttpTarget,
    host: &'a str,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin.",
    )
}

fn query_invalid() -> BusinessError {
    BusinessError::invalid(
        "FINANCE_CHART_ACCOUNTS_QUERY_INVALID",
        "The chart accounts read uses the chart in the path without a query selector.",
    )
}

fn unique_header<'a>(
    headers: &'a HeaderMap,
    name: &str,
) -> Result<Option<&'a str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(query_invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| query_invalid()))
        .transpose()
}

fn valid_origin(origin: &str, host: &str, policy: FinanceChartAccountsOriginPolicy) -> bool {
    if origin == format!("https://{host}") {
        return true;
    }
    policy == FinanceChartAccountsOriginPolicy::NonProduction
        && origin == format!("https://{host}:3443")
        && host.ends_with(".erpx.localhost")
}

fn parse_query(raw: Option<&str>) -> Result<(), BusinessError> {
    match raw {
        None | Some("") => Ok(()),
        Some(_) => Err(query_invalid()),
    }
}

fn status_code(kind: FailureKind) -> StatusCode {
    match kind {
        FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY,
        FailureKind::Unauthenticated => StatusCode::UNAUTHORIZED,
        FailureKind::Forbidden => StatusCode::FORBIDDEN,
        FailureKind::NotFound => StatusCode::NOT_FOUND,
        FailureKind::Conflict => StatusCode::CONFLICT,
        FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
    }
}

fn error_response(error: BusinessError) -> Response {
    (
        status_code(error.kind),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

fn bounded(body: impl serde::Serialize) -> Response {
    let mut response = (StatusCode::OK, Json(body)).into_response();
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}

impl FinanceChartAccountsHttpState {
    pub fn new(
        targets: Vec<FinanceChartAccountsHttpTarget>,
    ) -> Result<Self, BusinessError> {
        Self::new_with_origin_policy(targets, FinanceChartAccountsOriginPolicy::Production)
    }

    pub fn new_with_origin_policy(
        targets: Vec<FinanceChartAccountsHttpTarget>,
        policy: FinanceChartAccountsOriginPolicy,
    ) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || target.holding_slug.is_empty()
                || target.holding_slug.len() > 128
                || !target.holding_slug.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-')
                })
                || target.host.contains('/')
                || target.host.contains(':')
                || !valid_origin(&target.origin, &target.host, policy)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(BusinessError::invalid(
                    "FINANCE_CHART_ACCOUNTS_HTTP_CONFIGURATION_INVALID",
                    "Use exact distinct registered Holding targets.",
                ));
            }
        }
        Ok(Self {
            targets: configured,
        })
    }

    fn target<'a>(
        &'a self,
        headers: &'a HeaderMap,
        holding_slug: &str,
    ) -> Result<ParsedTarget<'a>, BusinessError> {
        let host = unique_header(headers, "host")?
            .filter(|value| !value.is_empty())
            .ok_or_else(missing)?;
        let target = self
            .targets
            .get(&(host.to_owned(), holding_slug.to_owned()))
            .ok_or_else(missing)?;
        let origin = unique_header(headers, "origin")?;
        if origin.is_some_and(|value| value != target.origin) {
            return Err(origin_forbidden());
        }
        Ok(ParsedTarget { target, host })
    }

    /// Exact GET handler used by both the Router and owner tests.
    pub async fn chart_accounts(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        chart_id: &str,
        query_raw: Option<&str>,
    ) -> Response {
        match self
            .chart_accounts_inner(headers, holding_slug, chart_id, query_raw)
            .await
        {
            Ok(data) => bounded(serde_json::json!({"data": data})),
            Err(error) => error_response(error),
        }
    }

    async fn chart_accounts_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        chart_id: &str,
        query_raw: Option<&str>,
    ) -> Result<FinanceChartAccounts, BusinessError> {
        let target = self.target(headers, holding_slug)?;
        parse_query(query_raw)?;
        target
            .target
            .backend
            .chart_accounts(FinanceChartAccountsHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                chart_id,
                headers,
            })
            .await
    }
}

async fn chart_accounts_handler(
    State(state): State<Arc<FinanceChartAccountsHttpState>>,
    Path((slug, chart_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    state
        .chart_accounts(&parts.headers, &slug, &chart_id, parts.uri.query())
        .await
}

/// Owner-local router; composition mounts it on the private native API.
pub fn finance_chart_accounts_http_router(
    targets: Vec<FinanceChartAccountsHttpTarget>,
) -> Result<Router, BusinessError> {
    finance_chart_accounts_http_router_with_origin_policy(
        targets,
        FinanceChartAccountsOriginPolicy::Production,
    )
}

pub fn finance_chart_accounts_http_router_with_origin_policy(
    targets: Vec<FinanceChartAccountsHttpTarget>,
    policy: FinanceChartAccountsOriginPolicy,
) -> Result<Router, BusinessError> {
    let state = FinanceChartAccountsHttpState::new_with_origin_policy(targets, policy)?;
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/finance/charts/{chart_id}/accounts",
            get(chart_accounts_handler),
        )
        .with_state(Arc::new(state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_accounts() -> FinanceChartAccounts {
        FinanceChartAccounts {
            chart: serde_json::json!({"id": "chart-1", "name": "Main"}),
            accounts: vec![serde_json::json!({"id": "account-1", "code": "1000"})],
            periods: vec![serde_json::json!({"id": "period-1"})],
        }
    }

    #[test]
    fn parse_query_accepts_only_the_empty_query() {
        assert!(parse_query(None).is_ok());
        assert!(parse_query(Some("")).is_ok());
        for raw in ["view=setup", "chartId=chart-1", "bogus=1", "a=1&b=2"] {
            let error = parse_query(Some(raw)).unwrap_err();
            assert_eq!(error.code, "FINANCE_CHART_ACCOUNTS_QUERY_INVALID", "{raw}");
        }
    }

    #[test]
    fn sample_accounts_serialize_chart_accounts_and_periods() {
        let value = serde_json::to_value(sample_accounts()).unwrap();
        assert_eq!(value["chart"]["id"], "chart-1");
        assert_eq!(value["accounts"][0]["code"], "1000");
        assert_eq!(value["periods"][0]["id"], "period-1");
    }

    #[test]
    fn state_rejects_duplicate_and_misorigined_targets() {
        struct Backend;
        impl FinanceChartAccountsHttpBackend for Backend {
            fn chart_accounts<'a>(
                &'a self,
                _request: FinanceChartAccountsHttpRequest<'a>,
            ) -> FinanceChartAccountsHttpFuture<'a, FinanceChartAccounts> {
                Box::pin(async { Ok(sample_accounts()) })
            }
        }
        let target = || FinanceChartAccountsHttpTarget {
            host: "acme.jesadakorn.com".to_owned(),
            holding_slug: "acme".to_owned(),
            origin: "https://acme.jesadakorn.com".to_owned(),
            backend: Arc::new(Backend),
        };
        assert!(FinanceChartAccountsHttpState::new(vec![target()]).is_ok());
        let duplicate = match FinanceChartAccountsHttpState::new(vec![target(), target()]) {
            Ok(_) => panic!("duplicate target accepted"),
            Err(error) => error,
        };
        assert_eq!(
            duplicate.code,
            "FINANCE_CHART_ACCOUNTS_HTTP_CONFIGURATION_INVALID"
        );
        let mut misorigined = target();
        misorigined.origin = "https://other.example.com".to_owned();
        let error = match FinanceChartAccountsHttpState::new(vec![misorigined]) {
            Ok(_) => panic!("misorigined target accepted"),
            Err(error) => error,
        };
        assert_eq!(
            error.code,
            "FINANCE_CHART_ACCOUNTS_HTTP_CONFIGURATION_INVALID"
        );
    }
}
