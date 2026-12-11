//! Native Records request-page options HTTP ingress.
//!
//! Records slice of the retained work-intake read: transport facts only —
//! a registered Host/Holding target and one bounded `kind` query. Session
//! resolution, intake capability admission and the organization/commerce
//! node and currency reads remain composition responsibilities behind
//! [`RequestPageHttpBackend`]; the router never mints an actor or scope.
use crate::domain::record_search::valid_slug;
use crate::domain::request_page::{
    RequestPageFacts, configuration_invalid, intake_kind_invalid, options_wire, request_invalid,
    validate_kind,
};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

pub type RequestPageHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct RequestPageHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub kind: &'a str,
}

/// Composition-owned session, capability and owner-facts adapter. It
/// resolves the current actor and returns the organization nodes, the
/// Commerce currency and any service-workspace scope for shaping here.
pub trait RequestPageHttpBackend: Send + Sync {
    fn facts<'a>(
        &'a self,
        request: RequestPageHttpRequest<'a>,
    ) -> RequestPageHttpFuture<'a, RequestPageFacts>;
}

pub struct RequestPageHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn RequestPageHttpBackend>,
}

struct RequestPageHttpState {
    targets: BTreeMap<(String, String), RequestPageHttpTarget>,
}

const QUERY_LIMIT: usize = 1_024;

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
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
        !rest.is_empty()
            && !rest
                .bytes()
                .any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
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
    state: &'a RequestPageHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a RequestPageHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}
fn percent_decode(value: &str) -> Result<String, BusinessError> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' => {
                let high = bytes
                    .get(index + 1)
                    .and_then(|value| (*value as char).to_digit(16))
                    .ok_or_else(request_invalid)?;
                let low = bytes
                    .get(index + 2)
                    .and_then(|value| (*value as char).to_digit(16))
                    .ok_or_else(request_invalid)?;
                out.push((high * 16 + low) as u8);
                index += 3;
            }
            value => {
                out.push(value);
                index += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| request_invalid())
}

/// Accept only `?kind=` with one value, and only kinds this slice serves.
fn intake_kind(query: Option<&str>) -> Result<String, BusinessError> {
    let raw = query.unwrap_or_default();
    if raw.len() > QUERY_LIMIT {
        return Err(intake_kind_invalid());
    }
    let mut kind = None;
    for pair in raw.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').ok_or_else(intake_kind_invalid)?;
        if percent_decode(key)? != "kind" || kind.is_some() {
            return Err(intake_kind_invalid());
        }
        kind = Some(percent_decode(value)?);
    }
    let kind = kind.ok_or_else(intake_kind_invalid)?;
    validate_kind(&kind)?;
    Ok(kind)
}
async fn ensure_empty_body(request: Request) -> Result<(), BusinessError> {
    let bytes = to_bytes(request.into_body(), 0)
        .await
        .map_err(|_| request_invalid())?;
    if bytes.is_empty() {
        Ok(())
    } else {
        Err(request_invalid())
    }
}

/// Pure target check, exercised without a live pool.
pub fn validate_targets(targets: &[RequestPageHttpTarget]) -> Result<(), BusinessError> {
    let mut seen = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || !valid_origin(&target.origin)
            || seen
                .insert((&target.host, &target.holding_slug), ())
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    if targets.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(())
}

pub fn request_page_http_router(
    targets: Vec<RequestPageHttpTarget>,
) -> Result<Router, BusinessError> {
    validate_targets(&targets)?;
    let configured = targets
        .into_iter()
        .map(|target| ((target.host.clone(), target.holding_slug.clone()), target))
        .collect();
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/work/intake",
            get(read_options),
        )
        .with_state(Arc::new(RequestPageHttpState {
            targets: configured,
        })))
}

async fn read_options(
    State(state): State<Arc<RequestPageHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result = async move {
        let target = target(&state, &headers, &slug)?;
        let kind = intake_kind(request.uri().query())?;
        ensure_empty_body(request).await?;
        let facts = target
            .backend
            .facts(RequestPageHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                kind: &kind,
            })
            .await?;
        Ok::<_, BusinessError>(serde_json::json!({
            "data": options_wire(&kind, &facts)?,
        }))
    }
    .await;
    match result {
        Ok(body) => bounded(body),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoopBackend;

    impl RequestPageHttpBackend for NoopBackend {
        fn facts<'a>(
            &'a self,
            _request: RequestPageHttpRequest<'a>,
        ) -> RequestPageHttpFuture<'a, RequestPageFacts> {
            Box::pin(async { Err(crate::domain::request_page::request_invalid()) })
        }
    }

    fn target(host: &str, slug: &str) -> RequestPageHttpTarget {
        RequestPageHttpTarget {
            host: host.into(),
            holding_slug: slug.into(),
            origin: "https://acme.jesadakorn.com".into(),
            backend: Arc::new(NoopBackend),
        }
    }

    #[test]
    fn intake_query_accepts_only_served_kinds() {
        assert_eq!(
            intake_kind(Some("kind=purchase_request")).unwrap(),
            "purchase_request"
        );
        assert_eq!(
            intake_kind(Some("kind=service%5Frequest")).unwrap(),
            "service_request"
        );
        for bad in [
            None,
            Some(""),
            Some("kind=expense"),
            Some("kind=leave"),
            Some("kind=purchase_request&kind=service_request"),
            Some("kind=purchase_request&extra=1"),
            Some("other=purchase_request"),
        ] {
            assert_eq!(intake_kind(bad).unwrap_err().code, "INTAKE_KIND", "{bad:?}");
        }
    }

    #[test]
    fn target_configuration_requires_exact_distinct_hosts() {
        assert!(validate_targets(&[target("acme.jesadakorn.com", "acme")]).is_ok());
        assert_eq!(
            validate_targets(&[target("acme.jesadakorn.com", "BAD SLUG")])
                .unwrap_err()
                .code,
            "NATIVE_RECORDS_REQUEST_PAGE_CONFIG_INVALID"
        );
        assert!(validate_targets(&[]).is_err());
    }
}
