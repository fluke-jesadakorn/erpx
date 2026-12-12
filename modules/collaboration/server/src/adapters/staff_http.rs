//! Native HTTP ingress for the Workplace staff catch-all reads.
//!
//! Census of the retained TypeScript `staffHandler` (Work Projection
//! `application/staff-api.ts`, resource `"staff"` bound at
//! `/api/v1/holdings/{holdingSlug}/staff/[[...path]]`):
//!
//! - GET `staff/notifications` — native here (`listStaffNotifications`).
//! - GET `staff/people?departmentId=&levelId=` — native here; the
//!   `activeStaff` gate runs before the people read, as in TS.
//! - GET `staff/settings` — native here (`staffSettings`).
//! - Every other GET subpath — 404 `NOT_FOUND` "Staff resource not found.",
//!   exactly as TS.
//!
//! Writes stay with the retained TS handler and are not routed here:
//! POST `staff/notifications/{id}/read`, and (other catch-alls, other
//! owners) projects create/save, milestone save/transition, work-log
//! save/review, and approvals reroute.
//!
//! Transport facts only: exact registered Host/Holding target and the
//! `{data}` envelope with `Cache-Control: private, no-store`. Work-context
//! resolution and each owner read belong to the composition backend
//! implementing [`StaffHttpBackend`]; the router never mints an actor.
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Query, Request, Response, Router,
    State, StatusCode,
    header,
    routing::get,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

pub type StaffHttpFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug)]
pub enum StaffReadKind {
    Notifications,
    People {
        department_id: Option<String>,
        level_id: Option<String>,
    },
    Settings,
}

pub struct StaffHttpReadRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub kind: StaffReadKind,
}

/// Composition-owned Work context, gate and owner reads. `require_active_staff`
/// mirrors the TS `activeStaff(companyId, userId)` await that precedes the
/// people list; the router calls it before the people read and never after.
pub trait StaffHttpBackend: Send + Sync {
    fn require_active_staff<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> StaffHttpFuture<'a, ()>;
    fn read<'a>(
        &'a self,
        request: StaffHttpReadRequest<'a>,
    ) -> StaffHttpFuture<'a, Value>;
}

#[derive(Clone)]
pub struct StaffHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub backend: Arc<dyn StaffHttpBackend>,
}

struct StaffHttpState {
    targets: BTreeMap<(String, String), StaffHttpTarget>,
}

#[derive(Deserialize, Default)]
struct ReadQuery {
    #[serde(default, rename = "departmentId")]
    department_id: Option<String>,
    #[serde(default, rename = "levelId")]
    level_id: Option<String>,
}

fn staff_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "NOT_FOUND",
        "Staff resource not found.",
    )
}

fn request_invalid() -> BusinessError {
    BusinessError::invalid(
        "STAFF_REQUEST_INVALID",
        "Use one unambiguous request header value.",
    )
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

pub fn staff_router(targets: Vec<StaffHttpTarget>) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(BusinessError::invalid(
                "STAFF_HTTP_CONFIGURATION_INVALID",
                "Use exact distinct registered Holding targets.",
            ));
        }
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/staff",
            get(read_staff_bare),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/staff/{*path}",
            get(read_staff),
        )
        .with_state(Arc::new(StaffHttpState {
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
        Json(json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

fn bounded(body: Value) -> Response {
    let mut response = (StatusCode::OK, Json(json!({ "data": body }))).into_response();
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
    state: &'a StaffHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a StaffHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(staff_not_found)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(staff_not_found)
}

/// Dispatch on the first catch-all segment only, mirroring the TS
/// `p[0] === "notifications" | "people" | "settings"` checks (later segments
/// do not change the GET answer).
async fn dispatch(
    state: &StaffHttpState,
    headers: &HeaderMap,
    slug: &str,
    first: Option<&str>,
    query: &ReadQuery,
) -> Result<Value, BusinessError> {
    let target = target(state, headers, slug)?;
    match first {
        Some("notifications") => {
            target
                .backend
                .read(StaffHttpReadRequest {
                    host: &target.host,
                    holding_slug: &target.holding_slug,
                    headers,
                    kind: StaffReadKind::Notifications,
                })
                .await
        }
        Some("people") => {
            target
                .backend
                .require_active_staff(&target.host, &target.holding_slug, headers)
                .await?;
            target
                .backend
                .read(StaffHttpReadRequest {
                    host: &target.host,
                    holding_slug: &target.holding_slug,
                    headers,
                    kind: StaffReadKind::People {
                        department_id: query.department_id.clone(),
                        level_id: query.level_id.clone(),
                    },
                })
                .await
        }
        Some("settings") => {
            target
                .backend
                .read(StaffHttpReadRequest {
                    host: &target.host,
                    holding_slug: &target.holding_slug,
                    headers,
                    kind: StaffReadKind::Settings,
                })
                .await
        }
        _ => Err(staff_not_found()),
    }
}

async fn read_staff_bare(
    State(state): State<Arc<StaffHttpState>>,
    Path(slug): Path<String>,
    Query(query): Query<ReadQuery>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    match dispatch(&state, &headers, &slug, None, &query).await {
        Ok(value) => bounded(value),
        Err(error) => error_response(error),
    }
}

async fn read_staff(
    State(state): State<Arc<StaffHttpState>>,
    Path((slug, path)): Path<(String, String)>,
    Query(query): Query<ReadQuery>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let first = path.split('/').next().filter(|segment| !segment.is_empty());
    match dispatch(&state, &headers, &slug, first, &query).await {
        Ok(value) => bounded(value),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::body::{Body, to_bytes};
    use std::sync::Mutex;

    #[derive(Default)]
    struct FakeBackend {
        calls: Mutex<Vec<String>>,
        failure: Option<BusinessError>,
        gate_failure: Option<BusinessError>,
    }

    impl StaffHttpBackend for FakeBackend {
        fn require_active_staff<'a>(
            &'a self,
            _host: &'a str,
            _holding_slug: &'a str,
            _headers: &'a HeaderMap,
        ) -> StaffHttpFuture<'a, ()> {
            self.calls.lock().unwrap().push("gate".into());
            Box::pin(async move {
                match &self.gate_failure {
                    Some(error) => Err(error.clone()),
                    None => Ok(()),
                }
            })
        }

        fn read<'a>(
            &'a self,
            request: StaffHttpReadRequest<'a>,
        ) -> StaffHttpFuture<'a, Value> {
            let label = match &request.kind {
                StaffReadKind::Notifications => "notifications".to_owned(),
                StaffReadKind::People {
                    department_id,
                    level_id,
                } => format!(
                    "people:{}:{}",
                    department_id.as_deref().unwrap_or("-"),
                    level_id.as_deref().unwrap_or("-")
                ),
                StaffReadKind::Settings => "settings".to_owned(),
            };
            self.calls.lock().unwrap().push(label);
            Box::pin(async move {
                match &self.failure {
                    Some(error) => Err(error.clone()),
                    None => Ok(json!({"ok": true})),
                }
            })
        }
    }

    fn state(backend: Arc<FakeBackend>) -> Arc<StaffHttpState> {
        Arc::new(StaffHttpState {
            targets: BTreeMap::from([(
                ("acme.example.test".into(), "acme".into()),
                StaffHttpTarget {
                    host: "acme.example.test".into(),
                    holding_slug: "acme".into(),
                    backend,
                },
            )]),
        })
    }

    fn get() -> Request {
        Request::builder()
            .method("GET")
            .header("host", "acme.example.test")
            .body(Body::empty())
            .unwrap()
    }

    async fn body(response: Response) -> (StatusCode, Value) {
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[test]
    fn router_rejects_duplicate_or_empty_targets() {
        let backend = Arc::new(FakeBackend::default());
        let target = |backend: Arc<dyn StaffHttpBackend>| StaffHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            backend,
        };
        assert!(staff_router(vec![
            target(backend.clone()),
            target(backend.clone())
        ])
        .is_err());
        assert!(staff_router(vec![StaffHttpTarget {
            host: String::new(),
            ..target(backend)
        }])
        .is_err());
    }

    #[tokio::test]
    async fn notifications_read_returns_bounded_envelope() {
        let backend = Arc::new(FakeBackend::default());
        let response = read_staff(
            State(state(backend.clone())),
            Path(("acme".into(), "notifications".into())),
            Query(ReadQuery::default()),
            get(),
        )
        .await;
        assert_eq!(
            response.headers()[header::CACHE_CONTROL],
            "private, no-store"
        );
        let (status, value) = body(response).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(value["data"]["ok"], true);
        assert_eq!(backend.calls.lock().unwrap().as_slice(), ["notifications"]);
    }

    #[tokio::test]
    async fn people_read_gates_first_and_passes_query_filters() {
        let backend = Arc::new(FakeBackend::default());
        let response = read_staff(
            State(state(backend.clone())),
            Path(("acme".into(), "people".into())),
            Query(ReadQuery {
                department_id: Some("dept-1".into()),
                level_id: None,
            }),
            get(),
        )
        .await;
        assert_eq!(body(response).await.0, StatusCode::OK);
        assert_eq!(
            backend.calls.lock().unwrap().as_slice(),
            ["gate", "people:dept-1:-"]
        );
    }

    #[tokio::test]
    async fn people_gate_failure_short_circuits_the_read() {
        let backend = Arc::new(FakeBackend {
            gate_failure: Some(BusinessError::new(
                FailureKind::Forbidden,
                "STAFF_NOT_ACTIVE",
                "inactive",
            )),
            ..FakeBackend::default()
        });
        let response = read_staff(
            State(state(backend.clone())),
            Path(("acme".into(), "people".into())),
            Query(ReadQuery::default()),
            get(),
        )
        .await;
        let (status, value) = body(response).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(value["error"]["code"], "STAFF_NOT_ACTIVE");
        assert_eq!(backend.calls.lock().unwrap().as_slice(), ["gate"]);
    }

    #[tokio::test]
    async fn settings_and_unknown_subpaths_match_ts_answers() {
        let backend = Arc::new(FakeBackend::default());
        let shared = state(backend.clone());
        let response = read_staff(
            State(shared.clone()),
            Path(("acme".into(), "settings".into())),
            Query(ReadQuery::default()),
            get(),
        )
        .await;
        assert_eq!(body(response).await.0, StatusCode::OK);

        for path in ["levels", "notifications2"] {
            let response = read_staff(
                State(shared.clone()),
                Path(("acme".into(), path.into())),
                Query(ReadQuery::default()),
                get(),
            )
            .await;
            let (status, value) = body(response).await;
            assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
            assert_eq!(value["error"]["code"], "NOT_FOUND", "{path}");
            assert_eq!(value["error"]["message"], "Staff resource not found.", "{path}");
        }

        let response = read_staff_bare(
            State(shared),
            Path("acme".into()),
            Query(ReadQuery::default()),
            get(),
        )
        .await;
        assert_eq!(body(response).await.0, StatusCode::NOT_FOUND);
        assert_eq!(backend.calls.lock().unwrap().as_slice(), ["settings"]);
    }

    #[tokio::test]
    async fn unregistered_host_or_slug_is_staff_not_found() {
        let backend = Arc::new(FakeBackend::default());
        let shared = state(backend.clone());
        let response = read_staff(
            State(shared.clone()),
            Path(("other".into(), "notifications".into())),
            Query(ReadQuery::default()),
            get(),
        )
        .await;
        assert_eq!(body(response).await.0, StatusCode::NOT_FOUND);
        let mut wrong_host = get();
        wrong_host
            .headers_mut()
            .insert("host", HeaderValue::from_static("other.test"));
        let response = read_staff(
            State(shared),
            Path(("acme".into(), "notifications".into())),
            Query(ReadQuery::default()),
            wrong_host,
        )
        .await;
        assert_eq!(body(response).await.0, StatusCode::NOT_FOUND);
        assert!(backend.calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn backend_failure_maps_through_error_envelope() {
        let backend = Arc::new(FakeBackend {
            failure: Some(BusinessError::new(
                FailureKind::Unavailable,
                "STAFF_READ_UNAVAILABLE",
                "down",
            )),
            ..FakeBackend::default()
        });
        let response = read_staff(
            State(state(backend)),
            Path(("acme".into(), "notifications".into())),
            Query(ReadQuery::default()),
            get(),
        )
        .await;
        let (status, value) = body(response).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(value["error"]["code"], "STAFF_READ_UNAVAILABLE");
    }
}
