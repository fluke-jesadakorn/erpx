//! Native Identity Access assignment HTTP ingress.
//!
//! Transport facts only: a registered Host/Holding target, one bounded
//! assignment path, one strict JSON command and business-error mapping. Normal
//! Account session resolution, selected Company/branch/department scope,
//! current IAM authority and the serializable owner unit remain composition
//! responsibilities behind [`IamAssignmentHttpBackend`].
use crate::domain::assignment::{AssignmentRevocation, request_invalid};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode,
    body::to_bytes,
    header,
    routing::{get, post},
    serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind, RecordId};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 32 * 1024;

pub type IamAssignmentHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug)]
pub enum IamAssignmentHttpCommand {
    Workspace,
    Revoke {
        assignment_id: String,
        input: AssignmentRevocation,
        idempotency_key: String,
    },
}

pub struct IamAssignmentHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub command: IamAssignmentHttpCommand,
}

#[derive(Clone, Debug)]
pub struct IamAssignmentHttpResponse {
    /// Owner data. The backend adds the validated current context.
    pub data: Value,
    pub context: Value,
}

impl IamAssignmentHttpResponse {
    pub fn value(self) -> Value {
        serde_json::json!({"data": self.data, "context": self.context})
    }
}

/// Composition-owned Account session, scope and owner-unit adapter. The router
/// never mints a session, actor, Company, permission or role.
pub trait IamAssignmentHttpBackend: Send + Sync {
    fn execute<'a>(
        &'a self,
        request: IamAssignmentHttpRequest<'a>,
    ) -> IamAssignmentHttpFuture<'a, IamAssignmentHttpResponse>;
}

pub struct IamAssignmentHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn IamAssignmentHttpBackend>,
}

struct IamAssignmentHttpState {
    targets: BTreeMap<(String, String), IamAssignmentHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    request_invalid()
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "IAM_ASSIGNMENT_CONFIGURATION_INVALID",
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
fn valid_id(value: &str) -> bool {
    RecordId::new(value.to_owned()).is_ok()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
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
    state: &'a IamAssignmentHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a IamAssignmentHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}
fn ensure_no_query(request: &Request) -> Result<(), BusinessError> {
    match request.uri().query() {
        None | Some("") => Ok(()),
        Some(_) => Err(malformed()),
    }
}
async fn ensure_empty_body(request: Request) -> Result<(), BusinessError> {
    let bytes = to_bytes(request.into_body(), 0)
        .await
        .map_err(|_| malformed())?;
    if bytes.is_empty() {
        Ok(())
    } else {
        Err(malformed())
    }
}
async fn strict_body(request: Request) -> Result<Value, BusinessError> {
    let content_type =
        unique_header(request.headers(), header::CONTENT_TYPE)?.ok_or_else(malformed)?;
    if content_type.split(';').next().map(str::trim) != Some("application/json") {
        return Err(malformed());
    }
    let bytes = to_bytes(request.into_body(), BODY_LIMIT)
        .await
        .map_err(|_| malformed())?;
    if bytes.is_empty() {
        return Err(malformed());
    }
    let value: Value = serde_json::from_slice(&bytes).map_err(|_| malformed())?;
    if !value.is_object() {
        return Err(malformed());
    }
    Ok(value)
}
fn strict_key(headers: &HeaderMap) -> Result<String, BusinessError> {
    let value =
        unique_header(headers, HeaderName::from_static("idempotency-key"))?.ok_or_else(|| {
            BusinessError::invalid(
                "COMMAND_KEY_REQUIRED",
                "Idempotency-Key is required for this assignment command.",
            )
        })?;
    CommandKey::new(value.to_owned())?;
    Ok(value.to_owned())
}

pub fn iam_assignment_http_router(
    targets: Vec<IamAssignmentHttpTarget>,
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
            "/api/v1/holdings/{holding_slug}/iam/assignments",
            get(read_workspace),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/iam/assignments/{assignment_id}/revoke",
            post(revoke),
        )
        .with_state(Arc::new(IamAssignmentHttpState {
            targets: configured,
        })))
}

async fn read_workspace(
    State(state): State<Arc<IamAssignmentHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        ensure_no_query(&request)?;
        let headers = request.headers().clone();
        ensure_empty_body(request).await?;
        target
            .backend
            .execute(IamAssignmentHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                command: IamAssignmentHttpCommand::Workspace,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn revoke(
    State(state): State<Arc<IamAssignmentHttpState>>,
    Path((slug, assignment_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        ensure_no_query(&request)?;
        if !valid_id(&assignment_id) {
            return Err(missing());
        }
        let key = strict_key(request.headers())?;
        let headers = request.headers().clone();
        let body = strict_body(request).await?;
        let input: AssignmentRevocation = serde_json::from_value(body).map_err(|_| malformed())?;
        target
            .backend
            .execute(IamAssignmentHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                command: IamAssignmentHttpCommand::Revoke {
                    assignment_id,
                    input,
                    idempotency_key: key,
                },
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::body::Body;
    use tower::ServiceExt as _;

    struct Stub;

    impl IamAssignmentHttpBackend for Stub {
        fn execute<'a>(
            &'a self,
            request: IamAssignmentHttpRequest<'a>,
        ) -> IamAssignmentHttpFuture<'a, IamAssignmentHttpResponse> {
            Box::pin(async move {
                let data = match &request.command {
                    IamAssignmentHttpCommand::Workspace => {
                        serde_json::json!({"probe": "workspace"})
                    }
                    IamAssignmentHttpCommand::Revoke { assignment_id, .. } => {
                        serde_json::json!({"id": assignment_id})
                    }
                };
                Ok(IamAssignmentHttpResponse {
                    data,
                    context: serde_json::json!({"userId": "actor"}),
                })
            })
        }
    }

    fn stub_router() -> Router {
        iam_assignment_http_router(vec![IamAssignmentHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend: Arc::new(Stub),
        }])
        .unwrap()
    }

    async fn call(request: Request<Body>) -> (StatusCode, HeaderMap, String) {
        let response = stub_router().oneshot(request).await.unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        (status, headers, String::from_utf8(bytes.to_vec()).unwrap())
    }

    fn request(
        method: &str,
        uri: &str,
        headers: &[(&str, &str)],
        body: &'static str,
    ) -> Request<Body> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::HOST, "acme.example.test");
        for (name, value) in headers {
            builder = builder.header(*name, *value);
        }
        builder.body(Body::from(body)).unwrap()
    }

    const WORKSPACE: &str = "/api/v1/holdings/acme/iam/assignments";
    const REVOKE: &str = "/api/v1/holdings/acme/iam/assignments/assignment-1/revoke";
    const MALFORMED: &str = "{\"error\":{\"code\":\"IAM_ASSIGNMENT_REQUEST_INVALID\",\"message\":\"Review the assignment request and try again.\"}}";

    #[tokio::test]
    async fn wrong_methods_and_trailing_slash_keep_empty_axum_rejections() {
        let (status, headers, body) = call(request("POST", WORKSPACE, &[], "{}")).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(body, "");
        assert_eq!(headers[header::ALLOW], "GET,HEAD");

        let (status, headers, body) = call(request("GET", REVOKE, &[], "")).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(body, "");
        assert_eq!(headers[header::ALLOW], "POST");

        let (status, _, body) = call(request("GET", &format!("{WORKSPACE}/"), &[], "")).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body, "");
    }

    #[tokio::test]
    async fn errors_pin_exact_bytes_for_unknown_and_malformed_targets() {
        let (status, _, body) = call(request(
            "GET",
            "/api/v1/holdings/other/iam/assignments",
            &[],
            "",
        ))
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(
            body,
            "{\"error\":{\"code\":\"NOT_FOUND\",\"message\":\"Not found.\"}}"
        );

        let duplicate_host = Request::builder()
            .method("GET")
            .uri(WORKSPACE)
            .header(header::HOST, "acme.example.test")
            .header(header::HOST, "acme.example.test")
            .body(Body::empty())
            .unwrap();
        let (status, _, body) = call(duplicate_host).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body, MALFORMED);

        let (status, _, body) = call(request(
            "POST",
            REVOKE,
            &[
                ("content-type", "application/json"),
                ("idempotency-key", "assignment-key-1"),
            ],
            "{\"expectedVersion\":1,\"reason\":\"Withdraw\",\"extra\":true}",
        ))
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body, MALFORMED);
    }

    #[tokio::test]
    async fn successes_pin_json_private_headers_and_reject_oversized_bodies() {
        let (status, headers, body) = call(request("GET", WORKSPACE, &[], "")).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers[header::CONTENT_TYPE], "application/json");
        assert_eq!(headers[header::CACHE_CONTROL], "private, no-store");
        assert_eq!(headers[header::REFERRER_POLICY], "no-referrer");
        assert_eq!(headers[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
        let value: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            value,
            serde_json::json!({"data": {"probe": "workspace"}, "context": {"userId": "actor"}})
        );

        let oversized = request(
            "POST",
            REVOKE,
            &[
                ("content-type", "application/json"),
                ("idempotency-key", "assignment-key-2"),
            ],
            "",
        );
        let oversized = oversized.map(|_| Body::from("x".repeat(BODY_LIMIT + 1)));
        let (status, _, body) = call(oversized).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(body, MALFORMED);
    }
}
