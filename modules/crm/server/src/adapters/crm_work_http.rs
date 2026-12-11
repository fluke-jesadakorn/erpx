//! Native combined CRM work-queue GET ingress.
//!
//! Owner-local successor of the retained TypeScript `crmWork`
//! composition (`adapters/leads.ts` over `application/leads.ts`
//! `work()`): `GET /api/v1/holdings/{slug}/crm/work` returns the
//! WorkItem array combining `crm_lead` items (the
//! [`crate::domain::crm_work`] presenter over the scoped lead-records
//! read) and `crm_activity` items (the landed activity-workspace
//! work-rows read), in the retained concatenation order, with the
//! retained purchase stages (history gate, settle-existing drain,
//! per-record filter) applied owner-side behind the application
//! ports.
//!
//! Transport facts only: a registered Host/Holding target, no query
//! parameters, an empty body and business-error mapping. Current
//! Account session resolution, selected Company/branch/department
//! scope, current IAM authority, `sales.crm` purchase resolution and
//! the serializable owner unit remain composition responsibilities
//! behind [`CrmWorkHttpBackend`]; SQL stays in `PgCrmWork`,
//! `PgActivityWorkspace` and `PgCrmWorkFilter`. The router never
//! mints a session, actor, Company, permission or entitlement and
//! has no TypeScript fallback: an unregistered target, a malformed
//! request or an invalid reply fails closed. Mounting
//! [`DenyingCrmWorkHttpBackend`] is safe but leaks no work.
use crate::domain::crm_work::{CrmWorkEntry, source_invalid};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router,
    State, StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const QUERY_LIMIT: usize = 2 * 1024;

pub type CrmWorkHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct CrmWorkHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
}

/// Composition-owned Account session, scope, authority, purchase and
/// serializable owner-unit adapter returning the combined, already
/// purchase-filtered CRM work queue. The router never reads a
/// database.
pub trait CrmWorkHttpBackend: Send + Sync {
    fn work<'a>(
        &'a self,
        request: CrmWorkHttpRequest<'a>,
    ) -> CrmWorkHttpFuture<'a, Vec<CrmWorkEntry>>;
}

/// Fail-closed backend: every read is unavailable. Composition must
/// supply a real backend to serve work.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DenyingCrmWorkHttpBackend;

impl CrmWorkHttpBackend for DenyingCrmWorkHttpBackend {
    fn work<'a>(
        &'a self,
        _request: CrmWorkHttpRequest<'a>,
    ) -> CrmWorkHttpFuture<'a, Vec<CrmWorkEntry>> {
        Box::pin(async { Err(source_invalid()) })
    }
}

pub struct CrmWorkHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn CrmWorkHttpBackend>,
}

struct CrmWorkHttpState {
    targets: BTreeMap<(String, String), CrmWorkHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "CRM_WORK_REQUEST_INVALID",
        "Use one bounded CRM work read.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "CRM_WORK_CONFIGURATION_INVALID",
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
                (1..=5).contains(&port.len()) && port.bytes().all(|byte| byte.is_ascii_digit())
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
    state: &'a CrmWorkHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a CrmWorkHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}

/// The combined work read takes no query parameters, exactly like
/// the retained activity work read.
fn work_query(request: &Request) -> Result<(), BusinessError> {
    if let Some(raw) = request.uri().query() {
        if raw.len() > QUERY_LIMIT || !raw.is_empty() {
            return Err(malformed());
        }
    }
    Ok(())
}

pub fn crm_work_http_router(
    targets: Vec<CrmWorkHttpTarget>,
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
            "/api/v1/holdings/{holding_slug}/crm/work",
            get(read_work),
        )
        .with_state(Arc::new(CrmWorkHttpState {
            targets: configured,
        })))
}

async fn read_work(
    State(state): State<Arc<CrmWorkHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let found = target(&state, request.headers(), &slug)?;
        work_query(&request)?;
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| malformed())?;
        let host = found.host.clone();
        let holding_slug = found.holding_slug.clone();
        let entries = found
            .backend
            .work(CrmWorkHttpRequest {
                host: &host,
                holding_slug: &holding_slug,
                headers: &headers,
            })
            .await?;
        serde_json::to_value(&entries).map_err(|_| source_invalid())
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
    use erpx_platform_runtime_server::public::http_support::Body;

    fn target(host: &str, slug: &str, origin: &str) -> CrmWorkHttpTarget {
        CrmWorkHttpTarget {
            host: host.to_owned(),
            holding_slug: slug.to_owned(),
            origin: origin.to_owned(),
            backend: Arc::new(DenyingCrmWorkHttpBackend),
        }
    }

    #[test]
    fn router_accepts_exact_distinct_targets_only() {
        assert!(crm_work_http_router(vec![target(
            "acme.jesadakorn.com",
            "acme",
            "https://acme.jesadakorn.com"
        )])
        .is_ok());
        assert!(crm_work_http_router(vec![]).is_err());
        assert!(crm_work_http_router(vec![
            target("acme.jesadakorn.com", "acme", "https://acme.jesadakorn.com"),
            target("acme.jesadakorn.com", "acme", "https://acme.jesadakorn.com"),
        ])
        .is_err());
        assert!(crm_work_http_router(vec![target(
            "acme.jesadakorn.com",
            "acme",
            "http://acme.jesadakorn.com"
        )])
        .is_err());
        assert!(crm_work_http_router(vec![target(
            "acme.jesadakorn.com",
            "Acme",
            "https://acme.jesadakorn.com"
        )])
        .is_err());
    }

    #[test]
    fn work_read_rejects_any_query() {
        let request = |uri: &str| {
            Request::builder()
                .uri(uri)
                .body(Body::empty())
                .expect("request")
        };
        assert!(work_query(&request("/crm/work")).is_ok());
        assert!(work_query(&request("/crm/work?")).is_ok());
        assert_eq!(
            work_query(&request("/crm/work?view=all")).unwrap_err().code,
            "CRM_WORK_REQUEST_INVALID"
        );
        assert_eq!(
            work_query(&request("/crm/work?leadId=lead-1"))
                .unwrap_err()
                .code,
            "CRM_WORK_REQUEST_INVALID"
        );
    }

    #[test]
    fn denying_backend_fails_closed() {
        let backend = DenyingCrmWorkHttpBackend;
        let headers = HeaderMap::new();
        let request = CrmWorkHttpRequest {
            host: "acme.jesadakorn.com",
            holding_slug: "acme",
            headers: &headers,
        };
        let mut future = Box::pin(backend.work(request));
        use std::task::{Context, Poll, Waker};
        let mut cx = Context::from_waker(Waker::noop());
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(Err(error)) => assert_eq!(error, source_invalid()),
            other => panic!("denying backend must fail closed, got {other:?}"),
        }
    }
}
