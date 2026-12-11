//! Native Field Service workspace/detail axum ingress (owner-local port).
//!
//! Exact paths (composition mounts the router; retained Next routes are not
//! deleted by this crate):
//! - `GET /api/v1/holdings/{holding_slug}/field-service/workspace`
//! - `GET /api/v1/holdings/{holding_slug}/field-service/orders/{id}/detail`
//!
//! Transport facts only: exact registered Host/Holding pair, exact browser
//! Origin when present, closed order identifier, no query string, empty body,
//! and error mapping — mirroring `reservation_read_http`. The backend is the
//! composition port: it resolves the Account session/current Company scope and
//! executes the existing owner SQL on a serializable unit —
//! `lock_workspace_sources` + `read_workspace_rows` for workspace, and
//! `lock_detail_sources` + `read_detail_rows` for detail
//! ([`crate::adapters::workspace`], [`crate::adapters::detail`]). No SQL, plan
//! or TypeScript fallback is accepted from the wire. Returned payload keeps
//! the retained `{context,data}` envelope; detail additionally pins
//! `data.order.id` to the path id (the retired TS reader made the same check).
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router,
    State, StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

pub type FieldWorkspaceDetailFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct FieldWorkspaceRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub holding_id: &'a str,
    pub headers: &'a HeaderMap,
}
pub struct FieldDetailRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub holding_id: &'a str,
    pub order_id: &'a str,
    pub headers: &'a HeaderMap,
}

/// Composition executes the owner SQL reads above and returns the exact
/// `{context,data}` payload the retained routes returned.
pub trait FieldWorkspaceDetailBackend: Send + Sync {
    fn workspace<'a>(
        &'a self,
        request: FieldWorkspaceRequest<'a>,
    ) -> FieldWorkspaceDetailFuture<'a, Value>;
    fn detail<'a>(
        &'a self,
        request: FieldDetailRequest<'a>,
    ) -> FieldWorkspaceDetailFuture<'a, Value>;
}

pub struct FieldWorkspaceDetailTarget {
    pub host: String,
    pub holding_slug: String,
    pub holding_id: String,
    pub origin: String,
    pub backend: Arc<dyn FieldWorkspaceDetailBackend>,
}

pub struct FieldWorkspaceDetailState {
    targets: BTreeMap<(String, String), FieldWorkspaceDetailTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "FIELD_SERVICE_WORKSPACE_DETAIL_INVALID",
        "Use one bounded Field workspace or detail read.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "FIELD_SERVICE_WORKSPACE_DETAIL_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}
fn source_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FIELD_SERVICE_WORKSPACE_DETAIL_SOURCE_INVALID",
        "The native Field workspace response is unavailable.",
    )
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
fn bounded(value: Value) -> Response {
    let mut response = (StatusCode::OK, Json(value)).into_response();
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
fn unique_header<'a>(
    headers: &'a HeaderMap,
    name: HeaderName,
) -> Result<Option<&'a str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(malformed());
    }
    first
        .map(|value| value.to_str().map_err(|_| malformed()))
        .transpose()
}
fn valid_origin(origin: &str) -> bool {
    origin.strip_prefix("https://").is_some_and(|rest| {
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        };
        !host.is_empty()
            && !host
                .bytes()
                .any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|port| {
                (1..=5).contains(&port.len())
                    && port.bytes().all(|byte| byte.is_ascii_digit())
                    && port.parse::<u16>().is_ok_and(|value| value > 0)
            })
    })
}
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}
/// Closed order id: same admission as the retired detail reader
/// (non-empty, no `/` or `\`); control characters are also refused.
fn valid_order_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 2 * 1024 * 1024
        && !id.contains('/')
        && !id.contains('\\')
        && !id.chars().any(char::is_control)
}
/// Pin the `{context,data}` envelope; for detail, `data.order.id` must equal
/// the path id. Returns the payload unchanged when valid.
pub fn project_workspace_detail(
    value: Value,
    order_id: Option<&str>,
) -> Result<Value, BusinessError> {
    let object = value.as_object().ok_or_else(source_invalid)?;
    if !object.get("context").is_some_and(Value::is_object)
        || !object.get("data").is_some_and(Value::is_object)
    {
        return Err(source_invalid());
    }
    if let Some(order_id) = order_id {
        let data_order_id = value
            .get("data")
            .and_then(|data| data.get("order"))
            .and_then(|order| order.get("id"))
            .and_then(Value::as_str);
        if data_order_id != Some(order_id) {
            return Err(source_invalid());
        }
    }
    Ok(value)
}

impl FieldWorkspaceDetailState {
    pub fn new(targets: Vec<FieldWorkspaceDetailTarget>) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || !valid_slug(&target.holding_slug)
                || target.holding_id.is_empty()
                || target.holding_id.len() > 200
                || !valid_origin(&target.origin)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(configuration_invalid());
            }
        }
        Ok(Self { targets: configured })
    }

    fn target<'a>(
        &'a self,
        headers: &'a HeaderMap,
        slug: &str,
    ) -> Result<&'a FieldWorkspaceDetailTarget, BusinessError> {
        let host = unique_header(headers, header::HOST)?
            .filter(|value| !value.is_empty())
            .ok_or_else(missing)?;
        let target = self
            .targets
            .get(&(host.to_owned(), slug.to_owned()))
            .ok_or_else(missing)?;
        if unique_header(headers, header::ORIGIN)?.is_some_and(|origin| origin != target.origin) {
            return Err(BusinessError::new(
                FailureKind::Forbidden,
                "ORIGIN_FORBIDDEN",
                "Use the application origin.",
            ));
        }
        Ok(target)
    }

    /// Socket-free dispatch used by the axum handlers and parity tests.
    pub async fn workspace(&self, headers: &HeaderMap, slug: &str) -> Response {
        match self.workspace_inner(headers, slug).await {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }
    async fn workspace_inner(
        &self,
        headers: &HeaderMap,
        slug: &str,
    ) -> Result<Value, BusinessError> {
        let target = self.target(headers, slug)?;
        let value = target
            .backend
            .workspace(FieldWorkspaceRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                holding_id: &target.holding_id,
                headers,
            })
            .await?;
        project_workspace_detail(value, None)
    }

    pub async fn detail(&self, headers: &HeaderMap, slug: &str, order_id: &str) -> Response {
        match self.detail_inner(headers, slug, order_id).await {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }
    async fn detail_inner(
        &self,
        headers: &HeaderMap,
        slug: &str,
        order_id: &str,
    ) -> Result<Value, BusinessError> {
        if !valid_order_id(order_id) {
            return Err(missing());
        }
        let target = self.target(headers, slug)?;
        let value = target
            .backend
            .detail(FieldDetailRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                holding_id: &target.holding_id,
                order_id,
                headers,
            })
            .await?;
        project_workspace_detail(value, Some(order_id))
    }
}

/// Build the exact Holding-target workspace/detail router. Every target must
/// be a distinct registered host/slug pair with a valid browser Origin and a
/// non-empty Holding identifier.
pub fn field_workspace_detail_router(
    targets: Vec<FieldWorkspaceDetailTarget>,
) -> Result<Router, BusinessError> {
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/field-service/workspace",
            get(read_workspace),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/field-service/orders/{id}/detail",
            get(read_detail),
        )
        .with_state(Arc::new(FieldWorkspaceDetailState::new(targets)?)))
}

async fn read_workspace(
    State(state): State<Arc<FieldWorkspaceDetailState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    if request.uri().query().is_some() {
        return error_response(malformed());
    }
    let headers = request.headers().clone();
    if to_bytes(request.into_body(), 0).await.is_err() {
        return error_response(malformed());
    }
    state.workspace(&headers, &slug).await
}

async fn read_detail(
    State(state): State<Arc<FieldWorkspaceDetailState>>,
    Path((slug, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    if request.uri().query().is_some() {
        return error_response(malformed());
    }
    let headers = request.headers().clone();
    if to_bytes(request.into_body(), 0).await.is_err() {
        return error_response(malformed());
    }
    state.detail(&headers, &slug, &id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_slug_and_order_admission_is_closed() {
        assert!(valid_origin("https://acme.jesadakorn.com"));
        assert!(!valid_origin("http://acme.jesadakorn.com"));
        assert!(!valid_origin("https://acme.jesadakorn.com/path"));
        assert!(valid_slug("acme"));
        assert!(!valid_slug("Acme"));
        assert!(valid_order_id("order-1"));
        assert!(!valid_order_id(""));
        assert!(!valid_order_id("a/b"));
        assert!(!valid_order_id("a\\b"));
        assert!(!valid_order_id("a\nb"));
    }

    #[test]
    fn projection_pins_envelope_and_detail_order() {
        let workspace = serde_json::json!({"context":{},"data":{"orders":[]}});
        assert!(project_workspace_detail(workspace, None).is_ok());
        let detail = serde_json::json!({"context":{},"data":{"order":{"id":"o1"}}});
        assert!(project_workspace_detail(detail.clone(), Some("o1")).is_ok());
        assert!(project_workspace_detail(detail, Some("o2")).is_err());
        assert!(project_workspace_detail(serde_json::json!({"data":{}}), None).is_err());
        assert!(project_workspace_detail(serde_json::json!([]), None).is_err());
    }

    struct Noop;
    impl FieldWorkspaceDetailBackend for Noop {
        fn workspace<'a>(
            &'a self,
            _: FieldWorkspaceRequest<'a>,
        ) -> FieldWorkspaceDetailFuture<'a, Value> {
            Box::pin(async {
                Err(BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found."))
            })
        }
        fn detail<'a>(
            &'a self,
            _: FieldDetailRequest<'a>,
        ) -> FieldWorkspaceDetailFuture<'a, Value> {
            Box::pin(async {
                Err(BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found."))
            })
        }
    }

    #[test]
    fn configured_targets_must_be_distinct() {
        let target = || FieldWorkspaceDetailTarget {
            host: "acme.jesadakorn.com".into(),
            holding_slug: "acme".into(),
            holding_id: "holding".into(),
            origin: "https://acme.jesadakorn.com".into(),
            backend: Arc::new(Noop),
        };
        assert!(FieldWorkspaceDetailState::new(vec![target()]).is_ok());
        assert!(FieldWorkspaceDetailState::new(vec![target(), target()]).is_err());
        let mut bad = target();
        bad.origin = "http://acme.jesadakorn.com".into();
        assert!(FieldWorkspaceDetailState::new(vec![bad]).is_err());
    }
}
