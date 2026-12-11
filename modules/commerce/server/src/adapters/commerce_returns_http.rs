//! Owner-local HTTP ingress for native Commerce returns
//! (`fulfillments/{id}/returns`, `returns/{id}/approve|reject|complete`
//! successor). Transport facts only: exact registered Host/Holding
//! target, exact origin, no query string, one Idempotency-Key, bounded
//! exact JSON body. Session, independent-approver, Finance/inventory
//! journal, attachment and purchased-capability gates remain
//! composition responsibilities supplied through the backend trait.
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 16 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");
const KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

pub type CommerceReturnsHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct CommerceReturnsHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub body: Option<&'a Value>,
    pub key: Option<&'a CommandKey>,
    pub id: &'a str,
}

pub trait CommerceReturnsHttpBackend: Send + Sync {
    fn request_return<'a>(&'a self, request: CommerceReturnsHttpRequest<'a>) -> CommerceReturnsHttpFuture<'a, Value>;
    fn decide_return<'a>(&'a self, approve: bool, request: CommerceReturnsHttpRequest<'a>) -> CommerceReturnsHttpFuture<'a, Value>;
    fn complete_return<'a>(&'a self, request: CommerceReturnsHttpRequest<'a>) -> CommerceReturnsHttpFuture<'a, Value>;
}

pub struct CommerceReturnsHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn CommerceReturnsHttpBackend>,
}

struct State2 {
    targets: BTreeMap<(String, String), CommerceReturnsHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "COMMERCE_RETURN_REQUEST_INVALID",
        "Use one bounded Commerce return request.",
    )
}
fn forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the registered application origin.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "COMMERCE_RETURN_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(malformed());
    }
    first.map(|v| v.to_str().map_err(|_| malformed())).transpose()
}

fn valid_origin(origin: &str) -> bool {
    origin.strip_prefix("https://").is_some_and(|rest| {
        let (host, port) = match rest.rsplit_once(':') {
            Some((h, p)) => (h, Some(p)),
            None => (rest, None),
        };
        !host.is_empty()
            && !host.bytes().any(|b| matches!(b, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|p| {
                (1..=5).contains(&p.len())
                    && p.bytes().all(|b| b.is_ascii_digit())
                    && p.parse::<u16>().is_ok_and(|v| v > 0)
            })
    })
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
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
    (
        status(error.kind),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

fn bounded(body: Value) -> Response {
    let mut response = (StatusCode::OK, Json(serde_json::json!({"data": body}))).into_response();
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response.headers_mut().insert(name, HeaderValue::from_static(value));
    }
    response
}

pub fn commerce_returns_http_router(
    targets: Vec<CommerceReturnsHttpTarget>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || !valid_origin(&target.origin)
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    if configured.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(Router::new()
        .route("/api/v1/holdings/{holding_slug}/commerce/fulfillments/{id}/returns", post(request_return))
        .route("/api/v1/holdings/{holding_slug}/commerce/returns/{id}/approve", post(approve))
        .route("/api/v1/holdings/{holding_slug}/commerce/returns/{id}/reject", post(reject))
        .route("/api/v1/holdings/{holding_slug}/commerce/returns/{id}/complete", post(complete))
        .with_state(Arc::new(State2 { targets: configured })))
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    Request,
    Approve,
    Reject,
    Complete,
}

async fn run(state: Arc<State2>, slug: String, id: String, request: Request, op: Op) -> Response {
    let result = async move {
        if request.uri().query().is_some() {
            return Err(malformed());
        }
        let headers = request.headers().clone();
        let host = unique_header(&headers, header::HOST)?
            .filter(|v| !v.is_empty())
            .ok_or_else(missing)?
            .to_owned();
        let target = state.targets.get(&(host, slug.clone())).ok_or_else(missing)?;
        let origin = unique_header(&headers, ORIGIN_HEADER)?.ok_or_else(forbidden)?;
        if origin != target.origin {
            return Err(forbidden());
        }
        let key = unique_header(&headers, KEY_HEADER)?
            .ok_or_else(|| {
                BusinessError::invalid(
                    "COMMAND_KEY_REQUIRED",
                    "Use a valid Idempotency-Key for this action.",
                )
            })
            .and_then(CommandKey::new)?;
        let backend = target.backend.clone();
        let host_owned = target.host.clone();
        let slug_owned = target.holding_slug.clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| malformed())?;
        let body: Value = serde_json::from_slice(&bytes).map_err(|_| malformed())?;
        if !body.is_object() {
            return Err(malformed());
        }
        let req = CommerceReturnsHttpRequest {
            host: &host_owned,
            holding_slug: &slug_owned,
            headers: &headers,
            body: Some(&body),
            key: Some(&key),
            id: &id,
        };
        match op {
            Op::Request => backend.request_return(req).await,
            Op::Approve => backend.decide_return(true, req).await,
            Op::Reject => backend.decide_return(false, req).await,
            Op::Complete => backend.complete_return(req).await,
        }
    }
    .await;
    match result {
        Ok(v) => bounded(v),
        Err(e) => error_response(e),
    }
}

async fn request_return(
    State(state): State<Arc<State2>>,
    Path((slug, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    run(state, slug, id, request, Op::Request).await
}
async fn approve(
    State(state): State<Arc<State2>>,
    Path((slug, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    run(state, slug, id, request, Op::Approve).await
}
async fn reject(
    State(state): State<Arc<State2>>,
    Path((slug, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    run(state, slug, id, request, Op::Reject).await
}
async fn complete(
    State(state): State<Arc<State2>>,
    Path((slug, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    run(state, slug, id, request, Op::Complete).await
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Noop;
    impl CommerceReturnsHttpBackend for Noop {
        fn request_return<'a>(&'a self, _: CommerceReturnsHttpRequest<'a>) -> CommerceReturnsHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
        fn decide_return<'a>(&'a self, _: bool, _: CommerceReturnsHttpRequest<'a>) -> CommerceReturnsHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
        fn complete_return<'a>(&'a self, _: CommerceReturnsHttpRequest<'a>) -> CommerceReturnsHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
    }

    #[test]
    fn target_configuration_requires_distinct_exact_holdings() {
        let backend: Arc<dyn CommerceReturnsHttpBackend> = Arc::new(Noop);
        let target = || CommerceReturnsHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend: backend.clone(),
        };
        assert!(commerce_returns_http_router(vec![target()]).is_ok());
        assert!(commerce_returns_http_router(vec![target(), target()]).is_err());
        assert!(
            commerce_returns_http_router(vec![CommerceReturnsHttpTarget {
                origin: "http://acme.example.test".into(),
                ..target()
            }])
            .is_err()
        );
    }
}
