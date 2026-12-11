//! Native Records self-service summary HTTP ingress.
//!
//! Transport facts only: a registered Host/Holding target, no query, an
//! empty body and the retained `X-ERPX-Work-Count` reply header. Session
//! resolution, the four owner source reads and the domain assembly input
//! remain composition responsibilities behind [`SelfServiceHttpBackend`];
//! the router never mints a session, actor, Company or permission.
use crate::domain::record_search::valid_slug;
use crate::domain::self_service::{SelfServiceSummary, configuration_invalid, request_invalid};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

pub type SelfServiceHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Composition-owned session and owner-source adapter. It resolves the
/// current WorkContext, settles the schedule/leave/overtime/work sources,
/// and returns the domain-assembled summary.
pub trait SelfServiceHttpBackend: Send + Sync {
    fn summary<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> SelfServiceHttpFuture<'a, SelfServiceSummary>;
}

pub struct SelfServiceHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn SelfServiceHttpBackend>,
}

struct SelfServiceHttpState {
    targets: BTreeMap<(String, String), SelfServiceHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    request_invalid()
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
fn bounded(body: Value, work_count: Option<usize>) -> Response {
    let mut response = (StatusCode::OK, Json(body)).into_response();
    let count = work_count.map_or("unknown".to_owned(), |count| count.to_string());
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    if let Ok(value) = HeaderValue::from_str(&count) {
        response
            .headers_mut()
            .insert(HeaderName::from_static("x-erpx-work-count"), value);
    }
    response
}
fn target<'a>(
    state: &'a SelfServiceHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a SelfServiceHttpTarget, BusinessError> {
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

/// Pure target check, exercised without a live pool.
pub fn validate_targets(targets: &[SelfServiceHttpTarget]) -> Result<(), BusinessError> {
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

pub fn self_service_http_router(
    targets: Vec<SelfServiceHttpTarget>,
) -> Result<Router, BusinessError> {
    validate_targets(&targets)?;
    let configured = targets
        .into_iter()
        .map(|target| ((target.host.clone(), target.holding_slug.clone()), target))
        .collect();
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/self-service/summary",
            get(read_summary),
        )
        .with_state(Arc::new(SelfServiceHttpState {
            targets: configured,
        })))
}

async fn read_summary(
    State(state): State<Arc<SelfServiceHttpState>>,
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
            .summary(&target.host, &target.holding_slug, &headers)
            .await
    }
    .await;
    match result {
        Ok(summary) => {
            let work_count = summary.work_count;
            bounded(summary.value(), work_count)
        }
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NoopBackend;

    impl SelfServiceHttpBackend for NoopBackend {
        fn summary<'a>(
            &'a self,
            _host: &'a str,
            _holding_slug: &'a str,
            _headers: &'a HeaderMap,
        ) -> SelfServiceHttpFuture<'a, SelfServiceSummary> {
            Box::pin(async {
                Ok(SelfServiceSummary {
                    data: serde_json::json!({}),
                    work_count: None,
                })
            })
        }
    }

    fn target(host: &str, slug: &str) -> SelfServiceHttpTarget {
        SelfServiceHttpTarget {
            host: host.into(),
            holding_slug: slug.into(),
            origin: "https://acme.jesadakorn.com".into(),
            backend: Arc::new(NoopBackend),
        }
    }

    #[test]
    fn target_configuration_requires_exact_distinct_hosts() {
        assert!(validate_targets(&[target("acme.jesadakorn.com", "acme")]).is_ok());
        assert_eq!(
            validate_targets(&[target("acme.jesadakorn.com", "BAD SLUG")])
                .unwrap_err()
                .code,
            "NATIVE_RECORDS_SELF_SERVICE_CONFIG_INVALID"
        );
        assert!(
            validate_targets(&[
                target("acme.jesadakorn.com", "acme"),
                target("acme.jesadakorn.com", "acme"),
            ])
            .is_err()
        );
        assert!(validate_targets(&[]).is_err());
    }
}
