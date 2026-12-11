//! Owner-local axum ingress for `POST /assistant` (the retained ask route).
//! Transport facts only, mirroring the Next route: exact Host/Holding
//! target, registered Origin, `Idempotency-Key` 8..100 unreserved chars, a
//! 24_000-byte body cap and the `{data}` envelope. Authority, governance,
//! generation and SQL stay behind `AssistantAskHttpBackend`.
use crate::domain::assistant_ask::{AssistantAskRequest, parse_ask_body};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 24_000;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");
const IDEMPOTENCY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

pub type AssistantAskHttpFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Value, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssistantAskHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub holding_id: &'a str,
    pub headers: &'a HeaderMap,
    pub ask: &'a AssistantAskRequest,
    pub key: &'a str,
}

pub trait AssistantAskHttpBackend: Send + Sync {
    fn ask<'a>(&'a self, request: AssistantAskHttpRequest<'a>) -> AssistantAskHttpFuture<'a>;
}

pub struct AssistantAskHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub holding_id: String,
    pub origin: String,
    pub backend: Arc<dyn AssistantAskHttpBackend>,
}

struct StateData {
    targets: BTreeMap<(String, String), AssistantAskHttpTarget>,
}

fn invalid(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::invalid(code, message)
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
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "AI_ASK_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}
fn origin_host(value: &str) -> Option<&str> {
    let host = value.strip_prefix("https://")?;
    let (host, port) = match host.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (host, None),
    };
    if host.is_empty()
        || host
            .bytes()
            .any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
    {
        return None;
    }
    if port.is_some_and(|port| {
        !(1..=5).contains(&port.len())
            || !port.bytes().all(|byte| byte.is_ascii_digit())
            || port.parse::<u16>().is_err()
    }) {
        return None;
    }
    Some(host)
}
fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(invalid(
            "VALIDATION_FAILED",
            "Use a valid assistant question.",
        ));
    }
    first
        .map(|value| {
            value
                .to_str()
                .map_err(|_| invalid("VALIDATION_FAILED", "Use a valid assistant question."))
        })
        .transpose()
}
fn valid_key(value: &str) -> bool {
    (8..=100).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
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
fn respond(result: Result<Value, BusinessError>) -> Response {
    match result {
        Ok(data) => {
            let mut response =
                (StatusCode::OK, Json(serde_json::json!({ "data": data }))).into_response();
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
        Err(error) => (
            status(error.kind),
            Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
        )
            .into_response(),
    }
}

async fn ask(
    State(state): State<Arc<StateData>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let body = match to_bytes(request.into_body(), BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => {
            return respond(Err(invalid(
                "VALIDATION_FAILED",
                "Use a valid assistant question.",
            )));
        }
    };
    let result: Result<Value, BusinessError> = async {
        let host = unique_header(&headers, header::HOST)?
            .filter(|value| !value.is_empty())
            .ok_or_else(missing)?;
        let target = state
            .targets
            .get(&(host.to_owned(), slug.clone()))
            .ok_or_else(missing)?;
        let origin = unique_header(&headers, ORIGIN_HEADER.clone())?;
        if origin != Some(target.origin.as_str()) {
            return Err(origin_forbidden());
        }
        let key = unique_header(&headers, IDEMPOTENCY_HEADER.clone())?
            .filter(|value| valid_key(value))
            .ok_or_else(|| invalid("COMMAND_KEY_REQUIRED", "Use a valid Idempotency-Key."))?;
        if unique_header(&headers, header::CONTENT_TYPE)?
            .is_none_or(|value| !value.starts_with("application/json"))
        {
            return Err(invalid(
                "VALIDATION_FAILED",
                "Use a valid assistant question.",
            ));
        }
        let value: Value = serde_json::from_slice(&body)
            .map_err(|_| invalid("VALIDATION_FAILED", "Use valid JSON."))?;
        let ask = parse_ask_body(&value)?;
        target
            .backend
            .ask(AssistantAskHttpRequest {
                host,
                holding_slug: &slug,
                holding_id: &target.holding_id,
                headers: &headers,
                ask: &ask,
                key,
            })
            .await
    }
    .await;
    respond(result)
}

/// Build the exact POST router from distinct registered Holding targets.
pub fn assistant_ask_router_for_holdings(
    targets: Vec<AssistantAskHttpTarget>,
) -> Result<Router, BusinessError> {
    let mut map = BTreeMap::new();
    let mut holding_ids = BTreeSet::new();
    for target in targets {
        if target.host.is_empty()
            || target.host.len() > 255
            || target.host != origin_host(&target.origin).unwrap_or("")
            || !valid_slug(&target.holding_slug)
            || target.holding_id.is_empty()
            || target.holding_id.len() > 200
            || !origin_host(&target.origin).is_some()
            || !holding_ids.insert(target.holding_id.clone())
            || map
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    Ok(Router::new()
        .route("/api/v1/holdings/{holding_slug}/assistant", post(ask))
        .with_state(Arc::new(StateData { targets: map })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idempotency_key_matches_the_retained_route() {
        assert!(valid_key("12345678"));
        assert!(valid_key("AbZ09_-uuid-value"));
        assert!(!valid_key("short"));
        assert!(!valid_key("has space in key"));
        assert!(!valid_key(&"x".repeat(101)));
    }

    struct Noop;
    impl AssistantAskHttpBackend for Noop {
        fn ask<'a>(&'a self, _: AssistantAskHttpRequest<'a>) -> AssistantAskHttpFuture<'a> {
            Box::pin(async { Ok(serde_json::json!({"id": "x"})) })
        }
    }

    fn target() -> AssistantAskHttpTarget {
        AssistantAskHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            holding_id: "holding-1".into(),
            origin: "https://acme.example.test".into(),
            backend: Arc::new(Noop),
        }
    }

    #[test]
    fn configuration_requires_exact_distinct_targets() {
        assert!(assistant_ask_router_for_holdings(vec![target()]).is_ok());
        assert!(assistant_ask_router_for_holdings(vec![target(), target()]).is_err());
        assert!(
            assistant_ask_router_for_holdings(vec![AssistantAskHttpTarget {
                origin: "http://acme.example.test".into(),
                ..target()
            }])
            .is_err()
        );
    }
}
