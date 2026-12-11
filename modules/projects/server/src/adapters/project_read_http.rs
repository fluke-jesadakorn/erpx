//! Owner-local HTTP ingress for the native Projects staff reads.
//!
//! Covers the browser families the retained staff handler still serves for
//! the `projects` resource: `GET .../projects` (visible list),
//! `GET .../projects/{project_id}` (visible point read; composition merges
//! the member roster and Operations task list) and
//! `GET .../projects/{project_id}/milestones`. Transport facts only: exact
//! Host/Holding target, bounded Company and user context headers, project
//! identity and query rejection. Account/session resolution, selected-context
//! checks, purchase admission and the project read policy are composition
//! responsibilities supplied through the backend trait; the SQL is executed
//! by this crate's sqlx adapter over the validated scope.

use crate::domain::project_read::ProjectRow;
use crate::domain::project_wbs::MilestoneRow;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind, RecordId};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");

pub type ProjectReadHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct ProjectReadHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub company: &'a str,
    pub user: &'a str,
    /// `None` only for the list read.
    pub project_id: Option<&'a str>,
    pub headers: &'a HeaderMap,
}

pub trait ProjectReadHttpBackend: Send + Sync {
    /// Resolve the session and read policy, then run the owner query through
    /// `PgProjectRead`. A missing or invisible point read fails with
    /// `PROJECT_NOT_FOUND`, mirroring the retained `getProject`.
    fn list_projects<'a>(
        &'a self,
        request: ProjectReadHttpRequest<'a>,
    ) -> ProjectReadHttpFuture<'a, Vec<ProjectRow>>;
    fn read_project<'a>(
        &'a self,
        request: ProjectReadHttpRequest<'a>,
    ) -> ProjectReadHttpFuture<'a, ProjectRow>;
    fn list_milestones<'a>(
        &'a self,
        request: ProjectReadHttpRequest<'a>,
    ) -> ProjectReadHttpFuture<'a, Vec<MilestoneRow>>;
}

pub struct ProjectReadHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding.
    pub origin: String,
    pub backend: Arc<dyn ProjectReadHttpBackend>,
}

struct ProjectReadHttpState {
    targets: BTreeMap<(String, String), ProjectReadHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn request_invalid() -> BusinessError {
    BusinessError::invalid(
        "PROJECTS_REQUEST_INVALID",
        "Use one unambiguous Projects read request.",
    )
}

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "PROJECTS_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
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

/// `GET /api/v1/holdings/{holding_slug}/projects`,
/// `GET /api/v1/holdings/{holding_slug}/projects/{project_id}` and
/// `GET /api/v1/holdings/{holding_slug}/projects/{project_id}/milestones`.
pub fn projects_read_router(targets: Vec<ProjectReadHttpTarget>) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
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
            "/api/v1/holdings/{holding_slug}/projects",
            get(list_projects),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/projects/{project_id}",
            get(read_project),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/projects/{project_id}/milestones",
            get(list_milestones),
        )
        .with_state(Arc::new(ProjectReadHttpState {
            targets: configured,
        })))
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

fn bounded(data: serde_json::Value) -> Response {
    let mut response = (StatusCode::OK, Json(serde_json::json!({"data": data}))).into_response();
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
        return Err(request_invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| request_invalid()))
        .transpose()
}

fn required_context(headers: &HeaderMap, name: HeaderName) -> Result<String, BusinessError> {
    let value = unique_header(headers, name)?
        .filter(|value| RecordId::new(*value).is_ok())
        .ok_or_else(request_invalid)?;
    Ok(value.to_owned())
}

fn target<'a>(
    state: &'a ProjectReadHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a ProjectReadHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}

struct Resolved {
    target_index: (String, String),
    company: String,
    user: String,
    project_id: Option<String>,
}

fn resolve(
    state: &ProjectReadHttpState,
    request: &Request,
    slug: &str,
    project_id: Option<&str>,
) -> Result<Resolved, BusinessError> {
    if request.uri().query().is_some() {
        return Err(request_invalid());
    }
    let target = target(state, request.headers(), slug)?;
    let company = required_context(request.headers(), CONTEXT_COMPANY)?;
    let user = required_context(request.headers(), CONTEXT_USER)?;
    let project_id = project_id
        .map(|value| RecordId::new(value).map(|id| id.as_str().to_owned()))
        .transpose()
        .map_err(|_| request_invalid())?;
    Ok(Resolved {
        target_index: (target.host.clone(), target.holding_slug.clone()),
        company,
        user,
        project_id,
    })
}

fn backend<'a>(
    state: &'a ProjectReadHttpState,
    resolved: &'a Resolved,
    request: &'a Request,
) -> (ProjectReadHttpRequest<'a>, &'a ProjectReadHttpTarget) {
    let target = state
        .targets
        .get(&resolved.target_index)
        .expect("resolved target stays registered");
    (
        ProjectReadHttpRequest {
            host: &target.host,
            holding_slug: &target.holding_slug,
            company: &resolved.company,
            user: &resolved.user,
            project_id: resolved.project_id.as_deref(),
            headers: request.headers(),
        },
        target,
    )
}

async fn list_projects(
    State(state): State<Arc<ProjectReadHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let resolved = resolve(&state, &request, &slug, None)?;
        let (http_request, target) = backend(&state, &resolved, &request);
        let rows = target.backend.list_projects(http_request).await?;
        Ok(serde_json::to_value(rows).map_err(|_| request_invalid())?)
    }
    .await;
    match result {
        Ok(data) => bounded(data),
        Err(error) => error_response(error),
    }
}

async fn read_project(
    State(state): State<Arc<ProjectReadHttpState>>,
    Path((slug, project_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let result = async move {
        let resolved = resolve(&state, &request, &slug, Some(&project_id))?;
        let (http_request, target) = backend(&state, &resolved, &request);
        let row = target.backend.read_project(http_request).await?;
        Ok(serde_json::to_value(row).map_err(|_| request_invalid())?)
    }
    .await;
    match result {
        Ok(data) => bounded(data),
        Err(error) => error_response(error),
    }
}

async fn list_milestones(
    State(state): State<Arc<ProjectReadHttpState>>,
    Path((slug, project_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let result = async move {
        let resolved = resolve(&state, &request, &slug, Some(&project_id))?;
        let (http_request, target) = backend(&state, &resolved, &request);
        let rows = target.backend.list_milestones(http_request).await?;
        Ok(serde_json::to_value(rows).map_err(|_| request_invalid())?)
    }
    .await;
    match result {
        Ok(data) => bounded(data),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Empty;
    impl ProjectReadHttpBackend for Empty {
        fn list_projects<'a>(
            &'a self,
            _: ProjectReadHttpRequest<'a>,
        ) -> ProjectReadHttpFuture<'a, Vec<ProjectRow>> {
            Box::pin(async { Ok(Vec::new()) })
        }

        fn read_project<'a>(
            &'a self,
            _: ProjectReadHttpRequest<'a>,
        ) -> ProjectReadHttpFuture<'a, ProjectRow> {
            Box::pin(async {
                Err(BusinessError::new(
                    FailureKind::NotFound,
                    "PROJECT_NOT_FOUND",
                    "Project not found.",
                ))
            })
        }

        fn list_milestones<'a>(
            &'a self,
            _: ProjectReadHttpRequest<'a>,
        ) -> ProjectReadHttpFuture<'a, Vec<MilestoneRow>> {
            Box::pin(async { Ok(Vec::new()) })
        }
    }

    fn target() -> ProjectReadHttpTarget {
        ProjectReadHttpTarget {
            host: "acme.jesadakorn.com".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.jesadakorn.com".into(),
            backend: Arc::new(Empty) as Arc<dyn ProjectReadHttpBackend>,
        }
    }

    #[test]
    fn duplicate_targets_are_refused() {
        assert_eq!(
            projects_read_router(vec![target(), target()])
                .err()
                .unwrap()
                .code,
            "PROJECTS_CONFIGURATION_INVALID"
        );
    }

    #[test]
    fn only_exact_https_origins_are_registered() {
        assert!(valid_origin("https://acme.jesadakorn.com"));
        assert!(valid_origin("https://acme.jesadakorn.com:8443"));
        assert!(!valid_origin("http://acme.jesadakorn.com"));
        assert!(!valid_origin("https://acme.jesadakorn.com/path"));
        assert!(!valid_origin("https://acme.jesadakorn.com:0"));
    }

    #[test]
    fn duplicate_company_context_is_rejected() {
        let mut headers = HeaderMap::new();
        headers.append(CONTEXT_COMPANY, HeaderValue::from_static("company"));
        headers.append(CONTEXT_COMPANY, HeaderValue::from_static("company"));
        assert_eq!(
            required_context(&headers, CONTEXT_COMPANY)
                .unwrap_err()
                .code,
            "PROJECTS_REQUEST_INVALID"
        );
    }

    #[test]
    fn empty_list_has_exact_data_envelope() {
        let response = bounded(serde_json::json!([]));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response
                .headers()
                .get(header::CACHE_CONTROL)
                .unwrap()
                .to_str()
                .unwrap(),
            "private, no-store"
        );
    }
}
