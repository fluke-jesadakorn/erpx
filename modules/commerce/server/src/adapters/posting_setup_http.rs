//! Owner-local HTTP ingress for native Commerce posting setup and Sales
//! goods posting setup. Transport facts only: exact registered
//! Host/Holding target, exact origin, no query string, one
//! Idempotency-Key on POST, bounded exact JSON body. Session, Finance
//! authority, purchased-capability leases, charts/accounts enumeration
//! and the serializable owner unit remain composition responsibilities
//! supplied through the backend trait.
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, get, header, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");
const KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

pub type PostingSetupHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct PostingSetupHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub body: Option<&'a Value>,
    pub key: Option<&'a CommandKey>,
}

pub trait PostingSetupHttpBackend: Send + Sync {
    fn get_posting<'a>(&'a self, request: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value>;
    fn init_posting<'a>(&'a self, request: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value>;
    fn get_sales_goods<'a>(&'a self, request: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value>;
    fn init_sales_goods<'a>(&'a self, request: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value>;
}

pub struct PostingSetupHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn PostingSetupHttpBackend>,
}

struct State2 {
    targets: BTreeMap<(String, String), PostingSetupHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "COMMERCE_POSTING_SETUP_REQUEST_INVALID",
        "Use one bounded posting setup request.",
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
        "COMMERCE_POSTING_SETUP_CONFIGURATION_INVALID",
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

pub fn commerce_posting_setup_http_router(
    targets: Vec<PostingSetupHttpTarget>,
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
        .route(
            "/api/v1/holdings/{holding_slug}/commerce/posting-setup",
            get(get_posting).post(init_posting),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/commerce/sales-goods-posting-setup",
            get(get_sales_goods).post(init_sales_goods),
        )
        .with_state(Arc::new(State2 { targets: configured })))
}

async fn resolve(
    state: Arc<State2>,
    slug: String,
    request: Request,
    is_post: bool,
) -> Result<(Arc<dyn PostingSetupHttpBackend>, HeaderMap, Option<Value>, Option<CommandKey>, PostingSetupHttpTarget), BusinessError> {
    if request.uri().query().is_some() {
        return Err(malformed());
    }
    let headers = request.headers().clone();
    let host = unique_header(&headers, header::HOST)?
        .filter(|v| !v.is_empty())
        .ok_or_else(missing)?
        .to_owned();
    let target = state
        .targets
        .get(&(host, slug))
        .ok_or_else(missing)?;
    let origin = unique_header(&headers, ORIGIN_HEADER)?;
    if is_post {
        if origin != Some(target.origin.as_str()) {
            return Err(forbidden());
        }
    } else if origin.is_some_and(|v| v != target.origin) {
        return Err(forbidden());
    }
    let backend = target.backend.clone();
    let target_clone = PostingSetupHttpTarget {
        host: target.host.clone(),
        holding_slug: target.holding_slug.clone(),
        origin: target.origin.clone(),
        backend: backend.clone(),
    };
    if !is_post {
        return Ok((backend, headers, None, None, target_clone));
    }
    let key = unique_header(&headers, KEY_HEADER)?
        .ok_or_else(|| {
            BusinessError::invalid(
                "COMMAND_KEY_REQUIRED",
                "Use a valid Idempotency-Key for this action.",
            )
        })
        .and_then(CommandKey::new)?;
    let bytes = to_bytes(request.into_body(), BODY_LIMIT)
        .await
        .map_err(|_| malformed())?;
    let body: Value = serde_json::from_slice(&bytes).map_err(|_| malformed())?;
    if !body.is_object() {
        return Err(malformed());
    }
    Ok((backend, headers, Some(body), Some(key), target_clone))
}

#[derive(Clone, Copy, PartialEq)]
enum Op {
    GetPosting,
    InitPosting,
    GetSalesGoods,
    InitSalesGoods,
}

async fn handle(state: Arc<State2>, slug: String, request: Request, op: Op) -> Response {
    let is_post = matches!(op, Op::InitPosting | Op::InitSalesGoods);
    let result = async move {
        let (backend, headers, body, key, _target) = resolve(state, slug, request, is_post).await?;
        // Rebuild owned target view for request lifetimes.
        let target_backend = backend;
        let req_body = body;
        let req_key = key;
        let host_owned = _target.host.clone();
        let slug_owned = _target.holding_slug.clone();
        let request = PostingSetupHttpRequest {
            host: &host_owned,
            holding_slug: &slug_owned,
            headers: &headers,
            body: req_body.as_ref(),
            key: req_key.as_ref(),
        };
        match op {
            Op::GetPosting => target_backend.get_posting(request).await,
            Op::InitPosting => target_backend.init_posting(request).await,
            Op::GetSalesGoods => target_backend.get_sales_goods(request).await,
            Op::InitSalesGoods => target_backend.init_sales_goods(request).await,
        }
    }
    .await;
    match result {
        Ok(v) => bounded(v),
        Err(e) => error_response(e),
    }
}

async fn get_posting(State(state): State<Arc<State2>>, Path(slug): Path<String>, request: Request) -> Response {
    handle(state, slug, request, Op::GetPosting).await
}
async fn init_posting(State(state): State<Arc<State2>>, Path(slug): Path<String>, request: Request) -> Response {
    handle(state, slug, request, Op::InitPosting).await
}
async fn get_sales_goods(State(state): State<Arc<State2>>, Path(slug): Path<String>, request: Request) -> Response {
    handle(state, slug, request, Op::GetSalesGoods).await
}
async fn init_sales_goods(State(state): State<Arc<State2>>, Path(slug): Path<String>, request: Request) -> Response {
    handle(state, slug, request, Op::InitSalesGoods).await
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Noop;
    impl PostingSetupHttpBackend for Noop {
        fn get_posting<'a>(&'a self, _: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
        fn init_posting<'a>(&'a self, _: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
        fn get_sales_goods<'a>(&'a self, _: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
        fn init_sales_goods<'a>(&'a self, _: PostingSetupHttpRequest<'a>) -> PostingSetupHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
    }

    #[test]
    fn target_configuration_requires_distinct_exact_holdings() {
        let backend: Arc<dyn PostingSetupHttpBackend> = Arc::new(Noop);
        let target = || PostingSetupHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend: backend.clone(),
        };
        assert!(commerce_posting_setup_http_router(vec![target()]).is_ok());
        assert!(commerce_posting_setup_http_router(vec![target(), target()]).is_err());
        assert!(
            commerce_posting_setup_http_router(vec![PostingSetupHttpTarget {
                origin: "http://acme.example.test".into(),
                ..target()
            }])
            .is_err()
        );
    }
}
