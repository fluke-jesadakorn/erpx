//! Owner-local HTTP ingress for the native Finance payments list read.
//!
//! Transport facts only: registered Host/Holding target, exact origin and
//! an empty exact query (the TS payments route takes no selector and uses
//! the default limit; the Company scope comes from the WorkContext). The
//! Account session, `finance.read` permission, `finance.banking` purchase
//! gate, Company scope and the serializable owner unit (including
//! `lock_downstream_read_sources` and `read_payments_list` in
//! `downstream_reads`) remain composition responsibilities supplied
//! through the backend trait; the router never mints a session, actor,
//! Company scope or permission.
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, get, header, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

pub type FinancePaymentsListHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct FinancePaymentsListHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
}

/// Composition-owned session, authority and owner-unit adapter. The backend
/// resolves the full selected WorkContext (including `finance.read`, the
/// `finance.banking` purchase gate and the Company scope), locks the
/// downstream read sources, and runs `read_payments_list` on that unit.
/// Rows are the route's bare `data` array, newest first.
pub trait FinancePaymentsListHttpBackend: Send + Sync {
    fn payments_list<'a>(
        &'a self,
        request: FinancePaymentsListHttpRequest<'a>,
    ) -> FinancePaymentsListHttpFuture<'a, Vec<Value>>;
}

pub struct FinancePaymentsListHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn FinancePaymentsListHttpBackend>,
}

/// Explicit trusted configuration about the frontend runtime's NODE_ENV.
/// Supplied by composition, never inferred from Host or headers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinancePaymentsOriginPolicy {
    Production,
    NonProduction,
}

pub struct FinancePaymentsListHttpState {
    targets: BTreeMap<(String, String), FinancePaymentsListHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a FinancePaymentsListHttpTarget,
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
        "FINANCE_PAYMENTS_QUERY_INVALID",
        "The payments list uses the current Company without a query selector.",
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

fn valid_origin(origin: &str, host: &str, policy: FinancePaymentsOriginPolicy) -> bool {
    if origin == format!("https://{host}") {
        return true;
    }
    policy == FinancePaymentsOriginPolicy::NonProduction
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

impl FinancePaymentsListHttpState {
    pub fn new(
        targets: Vec<FinancePaymentsListHttpTarget>,
    ) -> Result<Self, BusinessError> {
        Self::new_with_origin_policy(targets, FinancePaymentsOriginPolicy::Production)
    }

    pub fn new_with_origin_policy(
        targets: Vec<FinancePaymentsListHttpTarget>,
        policy: FinancePaymentsOriginPolicy,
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
                    "FINANCE_PAYMENTS_HTTP_CONFIGURATION_INVALID",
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
    pub async fn payments_list(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Response {
        match self.payments_list_inner(headers, holding_slug, query_raw).await {
            Ok(data) => bounded(serde_json::json!({"data": data})),
            Err(error) => error_response(error),
        }
    }

    async fn payments_list_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Result<Vec<Value>, BusinessError> {
        let target = self.target(headers, holding_slug)?;
        parse_query(query_raw)?;
        target
            .target
            .backend
            .payments_list(FinancePaymentsListHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                headers,
            })
            .await
    }
}

async fn payments_list_handler(
    State(state): State<Arc<FinancePaymentsListHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    state
        .payments_list(&parts.headers, &slug, parts.uri.query())
        .await
}

/// Owner-local router; composition mounts it on the private native API.
pub fn finance_payments_list_http_router(
    targets: Vec<FinancePaymentsListHttpTarget>,
) -> Result<Router, BusinessError> {
    finance_payments_list_http_router_with_origin_policy(
        targets,
        FinancePaymentsOriginPolicy::Production,
    )
}

pub fn finance_payments_list_http_router_with_origin_policy(
    targets: Vec<FinancePaymentsListHttpTarget>,
    policy: FinancePaymentsOriginPolicy,
) -> Result<Router, BusinessError> {
    let state = FinancePaymentsListHttpState::new_with_origin_policy(targets, policy)?;
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/finance/payments",
            get(payments_list_handler),
        )
        .with_state(Arc::new(state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_query_accepts_only_the_empty_query() {
        assert!(parse_query(None).is_ok());
        assert!(parse_query(Some("")).is_ok());
        for raw in ["chartId=chart-1", "status=open", "bogus=1", "a=1&b=2"] {
            let error = parse_query(Some(raw)).unwrap_err();
            assert_eq!(error.code, "FINANCE_PAYMENTS_QUERY_INVALID", "{raw}");
        }
    }

    #[test]
    fn state_rejects_duplicate_and_misorigined_targets() {
        struct Backend;
        impl FinancePaymentsListHttpBackend for Backend {
            fn payments_list<'a>(
                &'a self,
                _request: FinancePaymentsListHttpRequest<'a>,
            ) -> FinancePaymentsListHttpFuture<'a, Vec<Value>> {
                Box::pin(async { Ok(Vec::new()) })
            }
        }
        let target = || FinancePaymentsListHttpTarget {
            host: "acme.jesadakorn.com".to_owned(),
            holding_slug: "acme".to_owned(),
            origin: "https://acme.jesadakorn.com".to_owned(),
            backend: Arc::new(Backend),
        };
        assert!(FinancePaymentsListHttpState::new(vec![target()]).is_ok());
        let duplicate = match FinancePaymentsListHttpState::new(vec![target(), target()]) {
            Ok(_) => panic!("duplicate target accepted"),
            Err(error) => error,
        };
        assert_eq!(duplicate.code, "FINANCE_PAYMENTS_HTTP_CONFIGURATION_INVALID");
        let mut misorigined = target();
        misorigined.origin = "https://other.example.com".to_owned();
        let error = match FinancePaymentsListHttpState::new(vec![misorigined]) {
            Ok(_) => panic!("misorigined target accepted"),
            Err(error) => error,
        };
        assert_eq!(error.code, "FINANCE_PAYMENTS_HTTP_CONFIGURATION_INVALID");
    }
}
