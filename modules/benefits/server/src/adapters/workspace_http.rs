//! Native Benefits enrollment workspace HTTP ingress.
//!
//! Transport facts only: a registered Host/Holding target, the optional
//! personal-view flag, no body, and business-error mapping. The bare
//! `GET .../benefits` path carries the retired Next route's exact query
//! dispatch: no query reads the workspace and one bounded `?id=<election>`
//! reads the election detail (the dev proxy still routes that form to the
//! native owner); the path form `GET .../benefits/{id}` stays query-free.
//! Normal Account session resolution, the selected
//! Company/branch/department scope, current package admission and the
//! serializable owner unit remain composition responsibilities behind
//! [`BenefitsWorkspaceHttpBackend`].
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const PERSONAL_HEADER: HeaderName = HeaderName::from_static("x-erpx-benefits-personal");

pub type BenefitsWorkspaceHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct BenefitsWorkspaceHttpReadRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub personal: bool,
}

pub struct BenefitsDetailHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub id: &'a str,
}

#[derive(Clone, Debug)]
pub struct BenefitsWorkspaceHttpResponse {
    /// Owner read data. The backend adds the validated current context.
    pub data: serde_json::Value,
    pub context: serde_json::Value,
}

impl BenefitsWorkspaceHttpResponse {
    pub fn value(self) -> serde_json::Value {
        serde_json::json!({"data": self.data, "context": self.context})
    }
}

/// Composition-owned Account session, scope and owner-unit adapter. The router
/// never mints a session, actor, Company, permission or package entitlement.
pub trait BenefitsWorkspaceHttpBackend: Send + Sync {
    fn read<'a>(
        &'a self,
        request: BenefitsWorkspaceHttpReadRequest<'a>,
    ) -> BenefitsWorkspaceHttpFuture<'a, BenefitsWorkspaceHttpResponse>;

    fn detail<'a>(
        &'a self,
        request: BenefitsDetailHttpRequest<'a>,
    ) -> BenefitsWorkspaceHttpFuture<'a, BenefitsWorkspaceHttpResponse>;
}

pub struct BenefitsWorkspaceHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn BenefitsWorkspaceHttpBackend>,
}

struct BenefitsWorkspaceHttpState {
    targets: BTreeMap<(String, String), BenefitsWorkspaceHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "BENEFITS_WORKSPACE_REQUEST_INVALID",
        "Use one bounded Benefits workspace request.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "BENEFITS_WORKSPACE_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}
fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(malformed());
    }
    first
        .map(|value| value.to_str().map_err(|_| malformed()))
        .transpose()
}
fn personal(headers: &HeaderMap) -> Result<bool, BusinessError> {
    match unique_header(headers, PERSONAL_HEADER)? {
        None => Ok(false),
        Some("1") => Ok(true),
        Some(_) => Err(malformed()),
    }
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
fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 128 && id.is_ascii() && !id.contains('/')
}
fn percent_decode(value: &str) -> Result<String, BusinessError> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'%' => {
                let hex = |byte: u8| -> Result<u8, BusinessError> {
                    match byte {
                        b'0'..=b'9' => Ok(byte - b'0'),
                        b'a'..=b'f' => Ok(byte - b'a' + 10),
                        b'A'..=b'F' => Ok(byte - b'A' + 10),
                        _ => Err(malformed()),
                    }
                };
                let high = bytes.get(index + 1).copied().ok_or_else(malformed)?;
                let low = bytes.get(index + 2).copied().ok_or_else(malformed)?;
                decoded.push(hex(high)? * 16 + hex(low)?);
                index += 3;
            }
            b'+' => {
                decoded.push(b' ');
                index += 1;
            }
            byte => {
                decoded.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(decoded).map_err(|_| malformed())
}
/// Exact retired-Next query dispatch on the bare workspace path: absent
/// query reads the workspace; one `id=<election>` pair reads the detail.
/// Any other key, a duplicate `id`, an empty query or an invalid id fails
/// closed with the shared malformed error.
fn query_detail_id(query: Option<&str>) -> Result<Option<String>, BusinessError> {
    let Some(query) = query else {
        return Ok(None);
    };
    let mut pairs = query.split('&');
    let pair = pairs.next().ok_or_else(malformed)?;
    if pairs.next().is_some() {
        return Err(malformed());
    }
    let (key, value) = pair.split_once('=').ok_or_else(malformed)?;
    if key != "id" {
        return Err(malformed());
    }
    let id = percent_decode(value)?;
    if !valid_id(&id) {
        return Err(malformed());
    }
    Ok(Some(id))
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
fn bounded(body: serde_json::Value) -> Response {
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
fn target<'a>(
    state: &'a BenefitsWorkspaceHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a BenefitsWorkspaceHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}

pub fn benefits_workspace_http_router(
    targets: Vec<BenefitsWorkspaceHttpTarget>,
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
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/benefits",
            get(read_workspace),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/benefits/{id}",
            get(read_detail),
        )
        .with_state(Arc::new(BenefitsWorkspaceHttpState {
            targets: configured,
        })))
}

async fn read_workspace(
    State(state): State<Arc<BenefitsWorkspaceHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let detail_id = query_detail_id(request.uri().query())?;
        let personal = personal(request.headers())?;
        if detail_id.is_some() && unique_header(request.headers(), PERSONAL_HEADER)?.is_some() {
            return Err(malformed());
        }
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| malformed())?;
        match detail_id {
            Some(id) => target
                .backend
                .detail(BenefitsDetailHttpRequest {
                    host: &target.host,
                    holding_slug: &target.holding_slug,
                    headers: &headers,
                    id: &id,
                })
                .await,
            None => target
                .backend
                .read(BenefitsWorkspaceHttpReadRequest {
                    host: &target.host,
                    holding_slug: &target.holding_slug,
                    headers: &headers,
                    personal,
                })
                .await,
        }
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn read_detail(
    State(state): State<Arc<BenefitsWorkspaceHttpState>>,
    Path((slug, id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        if request.uri().query().is_some() {
            return Err(malformed());
        }
        if !valid_id(&id) {
            return Err(malformed());
        }
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| malformed())?;
        target
            .backend
            .detail(BenefitsDetailHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                id: &id,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}
