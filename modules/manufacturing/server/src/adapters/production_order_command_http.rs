//! Owner-local HTTP ingress for the native Manufacturing production order
//! command route (`POST /production`).
//!
//! Transport facts only: registered Host/Holding target, the retained exact
//! browser-origin guard (absent allowed, present must equal), the retained
//! `Idempotency-Key` guard, bounded private JSON, the `{data}` envelope at
//! 200 and business-error mapping. Account session, Company/branch scope,
//! purchased-package admission, replay/commit, posting preparation and the
//! owner writes remain composition responsibilities supplied through the
//! backend trait. The router never mints or executes any of those facts.
//!
//! The retained route dispatches `issue`/`pass-qc`/`cancel`/`scrap` and the
//! planning/specification/accounting entities to other native owners before
//! this command; composition keeps that dispatch. This router owns the
//! retained TypeScript application actions (`reserve`, `report`, `fail-qc`,
//! `rework`, `complete-operation`) and fails native-owned actions closed in
//! the application layer, exactly as the retained application does.
use crate::domain::production_order_command::{OrderCommand, parse_order_command, request_invalid};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode,
    body::to_bytes, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 64 * 1024;
const MAX_KEY: usize = 200;

pub type ProductionOrderHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug)]
pub struct ProductionOrderHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
}

/// The retained route returns only `{data}` (plus `Cache-Control`). The
/// retained `canonicalDestinationLinks` wrapper rewrites only href-like
/// string values, which the order-command result never carries.
#[derive(Clone, Debug)]
pub struct ProductionOrderHttpResponse {
    pub data: Value,
}

impl ProductionOrderHttpResponse {
    pub fn value(self) -> Value {
        serde_json::json!({"data": self.data})
    }
}

pub trait ProductionOrderHttpBackend: Send + Sync {
    fn change_order<'a>(
        &'a self,
        request: ProductionOrderHttpRequest<'a>,
        command: &'a OrderCommand,
        input: Value,
        key: &'a str,
    ) -> ProductionOrderHttpFuture<'a, Value>;
}

pub struct ProductionOrderHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding.
    pub origin: String,
    pub backend: Arc<dyn ProductionOrderHttpBackend>,
}

struct ProductionOrderHttpState {
    targets: BTreeMap<(String, String), ProductionOrderHttpTarget>,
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

fn command_key_required() -> BusinessError {
    BusinessError::new(FailureKind::InvalidInput, "COMMAND_KEY_REQUIRED", "Idempotency-Key is required.")
}

fn unique_header<'a>(headers: &'a HeaderMap, name: &str) -> Result<Option<&'a str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(request_invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| request_invalid()))
        .transpose()
}

fn valid_origin(origin: &str) -> bool {
    origin.strip_prefix("https://").is_some_and(|rest| {
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        };
        !host.is_empty()
            && !host.bytes().any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|port| {
                (1..=5).contains(&port.len())
                    && port.bytes().all(|byte| byte.is_ascii_digit())
                    && port.parse::<u16>().is_ok_and(|value| value > 0)
            })
    })
}

/// Exact TS POST origin guard: an absent origin is allowed, a present one must
/// equal the registered public origin.
fn check_origin(headers: &HeaderMap, expected: &str) -> Result<(), BusinessError> {
    match unique_header(headers, "origin")? {
        Some(origin) if origin != expected => Err(origin_forbidden()),
        _ => Ok(()),
    }
}

fn require_key(headers: &HeaderMap) -> Result<String, BusinessError> {
    let key = unique_header(headers, "idempotency-key")?
        .filter(|value| !value.is_empty())
        .ok_or_else(command_key_required)?;
    if key.len() > MAX_KEY {
        return Err(request_invalid());
    }
    Ok(key.to_owned())
}

pub fn production_order_command_router(
    targets: Vec<ProductionOrderHttpTarget>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || !valid_origin(&target.origin)
            || configured.insert((target.host.clone(), target.holding_slug.clone()), target).is_some()
        {
            return Err(BusinessError::invalid(
                "MANUFACTURING_CONFIGURATION_INVALID",
                "Use exact distinct registered Holding targets.",
            ));
        }
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/production",
            post(change_order),
        )
        .with_state(Arc::new(ProductionOrderHttpState { targets: configured })))
}

fn status(kind: FailureKind) -> StatusCode {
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
    let mut response = (
        status(error.kind),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-store"));
    response
}

fn bounded(value: Value, status: StatusCode) -> Response {
    let mut response = (status, Json(value)).into_response();
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response.headers_mut().insert(name, HeaderValue::from_static(value));
    }
    response
}

fn target<'a>(
    state: &'a ProductionOrderHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a ProductionOrderHttpTarget, BusinessError> {
    let host = unique_header(headers, "host")?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state.targets.get(&(host.to_owned(), slug.to_owned())).ok_or_else(missing)
}

async fn input(request: Request) -> Result<Value, BusinessError> {
    let bytes = to_bytes(request.into_body(), BODY_LIMIT).await.map_err(|_| request_invalid())?;
    serde_json::from_slice(&bytes).map_err(|_| request_invalid())
}

async fn change_order(
    State(state): State<Arc<ProductionOrderHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let (host, origin, holding_slug) = (target.host.clone(), target.origin.clone(), target.holding_slug.clone());
        check_origin(request.headers(), &origin)?;
        let key = require_key(request.headers())?;
        let body = input(request).await?;
        let command = parse_order_command(&body)?;
        let backend = state
            .targets
            .get(&(host.clone(), slug.clone()))
            .ok_or_else(missing)?;
        backend
            .backend
            .change_order(
                ProductionOrderHttpRequest { host: &host, holding_slug: &holding_slug },
                &command,
                body,
                &key,
            )
            .await
    }
    .await;
    match result {
        Ok(data) => bounded(ProductionOrderHttpResponse { data }.value(), StatusCode::OK),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn envelope_is_exactly_data() {
        assert_eq!(
            ProductionOrderHttpResponse { data: json!({"id": "order-1"}) }.value(),
            json!({"data": {"id": "order-1"}})
        );
    }

    #[test]
    fn origin_and_key_guards_match_the_retained_route() {
        let headers = HeaderMap::new();
        assert!(check_origin(&headers, "https://acme.jesadakorn.com").is_ok());
        assert_eq!(require_key(&headers).unwrap_err().code, "COMMAND_KEY_REQUIRED");
        let mut headers = HeaderMap::new();
        headers.insert("origin", HeaderValue::from_static("https://evil.example"));
        assert_eq!(
            check_origin(&headers, "https://acme.jesadakorn.com").unwrap_err().code,
            "ORIGIN_FORBIDDEN"
        );
        assert!(!valid_origin("http://acme.jesadakorn.com"));
        assert!(valid_origin("https://acme.jesadakorn.com"));
    }
}
