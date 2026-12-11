//! Owner-local HTTP ingress for the native Commerce Sales service-product
//! catalogue (`sales-service-products` successor). Transport facts only:
//! exact registered Host/Holding target, exact origin, no query string, one
//! Idempotency-Key on POST, bounded exact JSON body. Session, `commerce.read`
//! / `commerce.sales` / `inventory.prepare` permission, purchased-capability
//! and Sales-posting-defaults gates plus the serializable owner unit remain
//! composition responsibilities supplied through the backend trait.
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, get, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");
const KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

pub type SalesServiceProductsHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct SalesServiceProductsHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub body: Option<&'a Value>,
    pub key: Option<&'a CommandKey>,
}

pub trait SalesServiceProductsHttpBackend: Send + Sync {
    fn list<'a>(
        &'a self,
        request: SalesServiceProductsHttpRequest<'a>,
    ) -> SalesServiceProductsHttpFuture<'a, Value>;
    fn create<'a>(
        &'a self,
        request: SalesServiceProductsHttpRequest<'a>,
    ) -> SalesServiceProductsHttpFuture<'a, Value>;
}

pub struct SalesServiceProductsHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn SalesServiceProductsHttpBackend>,
}

struct State2 {
    targets: BTreeMap<(String, String), SalesServiceProductsHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "COMMERCE_SALES_SERVICE_PRODUCTS_REQUEST_INVALID",
        "Use one bounded Sales service product request.",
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
        "COMMERCE_SALES_SERVICE_PRODUCTS_CONFIGURATION_INVALID",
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
        && slug.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_')
        })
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

pub fn commerce_sales_service_products_http_router(
    targets: Vec<SalesServiceProductsHttpTarget>,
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
            "/api/v1/holdings/{holding_slug}/commerce/sales-service-products",
            get(list).post(create),
        )
        .with_state(Arc::new(State2 { targets: configured })))
}

async fn list(State(state): State<Arc<State2>>, Path(slug): Path<String>, request: Request) -> Response {
    let result = async move {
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
            .get(&(host, slug.clone()))
            .ok_or_else(missing)?;
        let origin = unique_header(&headers, ORIGIN_HEADER)?;
        if origin.is_some_and(|v| v != target.origin) {
            return Err(forbidden());
        }
        let backend = target.backend.clone();
        backend
            .list(SalesServiceProductsHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                body: None,
                key: None,
            })
            .await
    }
    .await;
    match result {
        Ok(v) => bounded(v),
        Err(e) => error_response(e),
    }
}

async fn create(State(state): State<Arc<State2>>, Path(slug): Path<String>, request: Request) -> Response {
    let result = async move {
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
            .get(&(host, slug.clone()))
            .ok_or_else(missing)?;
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
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| malformed())?;
        let body: Value = serde_json::from_slice(&bytes).map_err(|_| malformed())?;
        if !body.is_object() {
            return Err(malformed());
        }
        backend
            .create(SalesServiceProductsHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                body: Some(&body),
                key: Some(&key),
            })
            .await
    }
    .await;
    match result {
        Ok(v) => bounded(v),
        Err(e) => error_response(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Noop;
    impl SalesServiceProductsHttpBackend for Noop {
        fn list<'a>(&'a self, _: SalesServiceProductsHttpRequest<'a>) -> SalesServiceProductsHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
        fn create<'a>(&'a self, _: SalesServiceProductsHttpRequest<'a>) -> SalesServiceProductsHttpFuture<'a, Value> {
            Box::pin(async { Err(missing()) })
        }
    }

    #[test]
    fn target_configuration_requires_distinct_exact_holdings() {
        let backend = Arc::new(Noop);
        let target = || SalesServiceProductsHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend: backend.clone(),
        };
        assert!(commerce_sales_service_products_http_router(vec![target()]).is_ok());
        assert!(commerce_sales_service_products_http_router(vec![target(), target()]).is_err());
        assert!(
            commerce_sales_service_products_http_router(vec![SalesServiceProductsHttpTarget {
                origin: "http://acme.example.test".into(),
                ..target()
            }])
            .is_err()
        );
    }
}
