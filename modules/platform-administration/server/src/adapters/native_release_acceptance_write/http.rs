//! Owner-local axum ingress for the native release-acceptance writes.
//!
//! Transport facts only: exact registered Holding Host/Origin, one bounded
//! JSON body, one strict Idempotency-Key, and business-error mapping. The
//! composition backend resolves the Account session, Company scope and the
//! serializable owner unit behind [`ReleaseAcceptanceWriteHttpBackend`];
//! this router never mints an actor and contains no SQL. Routes mirror the
//! retained Next route under `business-readiness/releases`; the GET read
//! stays with `native_release_acceptance_read`.

use crate::adapters::native_release_acceptance_write::application::{
    OP_EVIDENCE, OP_REVIEW, OP_REVOKE, OP_SUBMIT,
};
use crate::adapters::native_release_acceptance_write::domain::valid_id;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router,
    State, StatusCode, body::to_bytes, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 256 * 1024;
const KEY_LIMIT: usize = 180;

pub type ReleaseAcceptanceWriteHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// The four retained write commands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseAcceptanceWriteKind {
    Submit,
    Review,
    Revoke,
    Evidence,
}

impl ReleaseAcceptanceWriteKind {
    pub fn operation(self) -> &'static str {
        match self {
            Self::Submit => OP_SUBMIT,
            Self::Review => OP_REVIEW,
            Self::Revoke => OP_REVOKE,
            Self::Evidence => OP_EVIDENCE,
        }
    }
}

/// One release-acceptance write command transported to the backend.
#[derive(Clone, Debug)]
pub struct ReleaseAcceptanceWriteCommand {
    pub kind: ReleaseAcceptanceWriteKind,
    /// Release id; `None` only for submit, which mints it in the backend unit.
    pub id: Option<String>,
    pub input: Value,
    pub idempotency_key: String,
}

pub struct ReleaseAcceptanceWriteHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub command: ReleaseAcceptanceWriteCommand,
}

#[derive(Clone, Debug, Default)]
pub struct ReleaseAcceptanceWriteHttpResponse {
    pub data: Value,
    pub context: Value,
}

impl ReleaseAcceptanceWriteHttpResponse {
    pub fn value(self) -> Value {
        serde_json::json!({"data": self.data, "context": self.context})
    }
}

/// Composition-owned session/scope/owner-unit adapter.
pub trait ReleaseAcceptanceWriteHttpBackend: Send + Sync {
    fn execute<'a>(
        &'a self,
        request: ReleaseAcceptanceWriteHttpRequest<'a>,
    ) -> ReleaseAcceptanceWriteHttpFuture<'a, ReleaseAcceptanceWriteHttpResponse>;
}

pub struct ReleaseAcceptanceWriteHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn ReleaseAcceptanceWriteHttpBackend>,
}

struct ReleaseAcceptanceWriteHttpState {
    targets: BTreeMap<(String, String), ReleaseAcceptanceWriteHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "RELEASE_ACCEPTANCE_WRITE_REQUEST_INVALID",
        "Invalid release acceptance request.",
    )
}
fn key_required() -> BusinessError {
    BusinessError::new(
        FailureKind::InvalidInput,
        "COMMAND_KEY_REQUIRED",
        "Idempotency-Key is required.",
    )
}
fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "RELEASE_ACCEPTANCE_WRITE_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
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
fn valid_key(key: &str) -> bool {
    (8..=KEY_LIMIT).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'.' | b'-'))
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
        Json(serde_json::json!({"error": {"code": error.code, "message": error.message}})),
    )
        .into_response()
}
fn bounded_headers(response: &mut Response) {
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
}
fn respond(result: Result<ReleaseAcceptanceWriteHttpResponse, BusinessError>) -> Response {
    match result {
        Ok(response) => {
            let mut out = (StatusCode::OK, Json(response.value())).into_response();
            bounded_headers(&mut out);
            out
        }
        Err(error) => error_response(error),
    }
}
fn target<'a>(
    state: &'a ReleaseAcceptanceWriteHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a ReleaseAcceptanceWriteHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}
fn require_origin(
    target: &ReleaseAcceptanceWriteHttpTarget,
    headers: &HeaderMap,
) -> Result<(), BusinessError> {
    if unique_header(headers, header::ORIGIN)?.is_some_and(|value| value != target.origin) {
        return Err(origin_forbidden());
    }
    Ok(())
}
async fn command_body(request: Request) -> Result<(HeaderMap, String, Value), Response> {
    let headers = request.headers().clone();
    let body = match to_bytes(request.into_body(), BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => return Err(error_response(malformed())),
    };
    let key = match unique_header(&headers, HeaderName::from_static("idempotency-key")) {
        Ok(Some(key)) if valid_key(key) => key.to_owned(),
        _ => return Err(error_response(key_required())),
    };
    match unique_header(&headers, header::CONTENT_TYPE) {
        Ok(Some(value)) if value.starts_with("application/json") => {}
        _ => return Err(error_response(malformed())),
    }
    let value: Value = match serde_json::from_slice::<Value>(&body) {
        Ok(value) if value.is_object() => value,
        _ => return Err(error_response(malformed())),
    };
    Ok((headers, key, value))
}
async fn run(
    state: &ReleaseAcceptanceWriteHttpState,
    slug: &str,
    headers: &HeaderMap,
    command: ReleaseAcceptanceWriteCommand,
) -> Result<ReleaseAcceptanceWriteHttpResponse, BusinessError> {
    if command.id.as_deref().is_some_and(|id| !valid_id(id)) {
        return Err(malformed());
    }
    let found = target(state, headers, slug)?;
    require_origin(found, headers)?;
    let host = unique_header(headers, header::HOST)?.ok_or_else(missing)?.to_owned();
    found
        .backend
        .execute(ReleaseAcceptanceWriteHttpRequest {
            host: &host,
            holding_slug: slug,
            headers,
            command,
        })
        .await
}

macro_rules! release_command {
    ($name:ident, $kind:expr) => {
        async fn $name(
            State(state): State<Arc<ReleaseAcceptanceWriteHttpState>>,
            Path((slug, id)): Path<(String, String)>,
            request: Request,
        ) -> Response {
            let (headers, key, value) = match command_body(request).await {
                Ok(parts) => parts,
                Err(response) => return response,
            };
            respond(
                run(
                    &state,
                    &slug,
                    &headers,
                    ReleaseAcceptanceWriteCommand {
                        kind: $kind,
                        id: Some(id),
                        input: value,
                        idempotency_key: key,
                    },
                )
                .await,
            )
        }
    };
}

release_command!(review_release, ReleaseAcceptanceWriteKind::Review);
release_command!(revoke_release, ReleaseAcceptanceWriteKind::Revoke);
release_command!(evidence_release, ReleaseAcceptanceWriteKind::Evidence);

async fn submit_release(
    State(state): State<Arc<ReleaseAcceptanceWriteHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let (headers, key, value) = match command_body(request).await {
        Ok(parts) => parts,
        Err(response) => return response,
    };
    respond(
        run(
            &state,
            &slug,
            &headers,
            ReleaseAcceptanceWriteCommand {
                kind: ReleaseAcceptanceWriteKind::Submit,
                id: None,
                input: value,
                idempotency_key: key,
            },
        )
        .await,
    )
}

/// Router for the four retained release-acceptance write POST routes.
pub fn release_acceptance_write_router(
    targets: Vec<ReleaseAcceptanceWriteHttpTarget>,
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
    let base = "/api/v1/holdings/{holding_slug}/business-readiness/releases";
    Ok(Router::new()
        .route(base, post(submit_release))
        .route(&format!("{base}/{{release_id}}/review"), post(review_release))
        .route(&format!("{base}/{{release_id}}/revoke"), post(revoke_release))
        .route(&format!("{base}/{{release_id}}/evidence"), post(evidence_release))
        .with_state(Arc::new(ReleaseAcceptanceWriteHttpState {
            targets: configured,
        })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    struct Probe {
        seen: Mutex<Vec<String>>,
    }

    impl ReleaseAcceptanceWriteHttpBackend for Probe {
        fn execute<'a>(
            &'a self,
            request: ReleaseAcceptanceWriteHttpRequest<'a>,
        ) -> ReleaseAcceptanceWriteHttpFuture<'a, ReleaseAcceptanceWriteHttpResponse> {
            self.seen.lock().unwrap().push(format!(
                "{}:{}:{}",
                request.command.kind.operation(),
                request.command.id.as_deref().unwrap_or("-"),
                request.command.idempotency_key
            ));
            Box::pin(async {
                Ok(ReleaseAcceptanceWriteHttpResponse {
                    data: serde_json::json!({"id": "release-1", "version": 2}),
                    context: serde_json::json!({"companyId": "c-1"}),
                })
            })
        }
    }

    fn target() -> ReleaseAcceptanceWriteHttpTarget {
        ReleaseAcceptanceWriteHttpTarget {
            host: "erpx-internal.example.test".into(),
            holding_slug: "erpx".into(),
            origin: "https://erpx-internal.example.test".into(),
            backend: Arc::new(Probe {
                seen: Mutex::new(Vec::new()),
            }),
        }
    }

    #[test]
    fn router_targets_are_exact_and_distinct() {
        assert!(release_acceptance_write_router(vec![target()]).is_ok());
        assert!(release_acceptance_write_router(vec![target(), target()]).is_err());
        assert!(release_acceptance_write_router(vec![]).is_err());
        assert!(release_acceptance_write_router(vec![ReleaseAcceptanceWriteHttpTarget {
            holding_slug: "Bad Slug".into(),
            ..target()
        }])
        .is_err());
        assert_eq!(ReleaseAcceptanceWriteKind::Review.operation(), "release.acceptance.review");
    }
}
