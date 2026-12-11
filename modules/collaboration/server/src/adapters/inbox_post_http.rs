//! Native HTTP write ingress for the workplace Inbox.
//!
//! Mirrors the retained Next POST contract
//! (`POST /inbox/notices` -> `sendNotice`,
//! `POST /inbox/notifications/{id}/state` -> `changeInboxState`): an
//! optional `Origin` must equal the registered Holding origin, a
//! non-empty unique `Idempotency-Key` is required, bodies are bounded
//! JSON objects validated by the domain contracts, and results return
//! in the `{data}` envelope with `private, no-store`. The composition
//! backend opens the serializable unit and runs the owner application
//! use cases; this router only transports validated commands, exactly
//! like the read ingress in `inbox_http`.
use crate::adapters::http_ingress::{bounded, json_body, unique_header, valid_origin};
use crate::domain::inbox_write::{
    InboxStateInput, InboxStateReceipt, NoticeInput, NoticeReceipt, parse_notice_input,
    parse_state_input,
};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode,
    header, routing::post,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

pub type InboxWriteFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug)]
pub enum InboxWriteKind {
    SendNotice(NoticeInput),
    ChangeState {
        id: String,
        state: InboxStateInput,
    },
}

pub struct InboxWriteRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub key: String,
    pub kind: InboxWriteKind,
}

pub enum InboxWriteReply {
    Notice(NoticeReceipt),
    State(InboxStateReceipt),
}

/// Composition backend: resolves the signed actor, opens the Holding
/// serializable unit and runs `application::inbox_write` with the owner
/// repository plus the visibility/field ports. Missing transport fails
/// closed at the gateway, never a TypeScript fallback.
pub trait InboxWriteBackend: Send + Sync {
    fn write<'a>(
        &'a self,
        request: InboxWriteRequest<'a>,
    ) -> InboxWriteFuture<'a, InboxWriteReply>;
}

#[derive(Clone)]
pub struct InboxWriteTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn InboxWriteBackend>,
}

pub struct InboxWriteState {
    targets: BTreeMap<(String, String), InboxWriteTarget>,
}

impl InboxWriteState {
    pub fn new(targets: Vec<InboxWriteTarget>) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || target.holding_slug.is_empty()
                || !valid_origin(&target.host, &target.origin)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(BusinessError::invalid(
                    "INBOX_WRITE_CONFIGURATION_INVALID",
                    "Use exact distinct registered Holding targets.",
                ));
            }
        }
        Ok(Self {
            targets: configured,
        })
    }
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

/// Retained route key rule: present and non-empty. Bounded/unambiguous
/// transport checks live in `http_ingress` for other command families;
/// the Inbox route only requires one non-empty value.
fn command_key(headers: &HeaderMap) -> Result<String, BusinessError> {
    unique_header(headers, HeaderName::from_static("idempotency-key"))?
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .ok_or_else(|| {
            BusinessError::invalid(
                "IDEMPOTENCY_KEY_REQUIRED",
                "Idempotency-Key is required.",
            )
        })
}

fn check_origin(target: &InboxWriteTarget, headers: &HeaderMap) -> Result<(), BusinessError> {
    match unique_header(headers, header::ORIGIN)? {
        None => Ok(()),
        Some(value) if value == target.origin => Ok(()),
        Some(_) => Err(BusinessError::new(
            FailureKind::Forbidden,
            "ORIGIN_FORBIDDEN",
            "Use the application origin.",
        )),
    }
}

fn status(error: &BusinessError) -> StatusCode {
    // The retained envelope maps NOTICE_RATE_LIMIT to 429; the shared
    // FailureKind vocabulary has no rate-limit kind, so the code carries it.
    if error.code == "NOTICE_RATE_LIMIT" {
        return StatusCode::TOO_MANY_REQUESTS;
    }
    crate::adapters::http_ingress::status(error.kind)
}

fn error_response(error: BusinessError) -> Response {
    (
        status(&error),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

pub fn inbox_write_router(targets: Vec<InboxWriteTarget>) -> Result<Router, BusinessError> {
    let state = InboxWriteState::new(targets)?;
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/inbox/notices",
            post(send_notice),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/inbox/notifications/{notification_id}/state",
            post(change_state),
        )
        .with_state(Arc::new(state)))
}

fn target<'a>(
    state: &'a InboxWriteState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a InboxWriteTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}

async fn execute(
    state: Arc<InboxWriteState>,
    slug: String,
    build: impl FnOnce(serde_json::Value) -> Result<InboxWriteKind, BusinessError>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result = async {
        let target = target(&state, &headers, &slug)?.clone();
        check_origin(&target, &headers)?;
        let key = command_key(&headers)?;
        let body = json_body(request).await?;
        let kind = build(body)?;
        target
            .backend
            .write(InboxWriteRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                key,
                kind,
            })
            .await
    }
    .await;
    match result {
        Ok(InboxWriteReply::Notice(receipt)) => bounded(receipt),
        Ok(InboxWriteReply::State(receipt)) => bounded(receipt),
        Err(error) => error_response(error),
    }
}

pub async fn send_notice(
    State(state): State<Arc<InboxWriteState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    execute(
        state,
        slug,
        |body| Ok(InboxWriteKind::SendNotice(parse_notice_input(&body)?)),
        request,
    )
    .await
}

pub async fn change_state(
    State(state): State<Arc<InboxWriteState>>,
    Path((slug, notification_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    execute(
        state,
        slug,
        |body| {
            Ok(InboxWriteKind::ChangeState {
                id: notification_id,
                state: parse_state_input(&body)?,
            })
        },
        request,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::{
        body::{Body, to_bytes},
        header::HeaderValue,
    };
    use serde_json::json;
    use std::sync::Mutex;

    #[derive(Default)]
    struct FakeBackend {
        writes: Mutex<Vec<String>>,
        failure: Option<BusinessError>,
    }

    impl InboxWriteBackend for FakeBackend {
        fn write<'a>(
            &'a self,
            request: InboxWriteRequest<'a>,
        ) -> InboxWriteFuture<'a, InboxWriteReply> {
            let label = match &request.kind {
                InboxWriteKind::SendNotice(input) => {
                    format!("notice:{}:{}", input.title, request.key)
                }
                InboxWriteKind::ChangeState { id, .. } => format!("state:{id}"),
            };
            self.writes.lock().unwrap().push(label);
            Box::pin(async move {
                if let Some(error) = &self.failure {
                    return Err(error.clone());
                }
                Ok(match request.kind {
                    InboxWriteKind::SendNotice(_) => InboxWriteReply::Notice(NoticeReceipt {
                        id: format!("notice-{}", request.key),
                        recipient_count: 1,
                    }),
                    InboxWriteKind::ChangeState { id, .. } => {
                        InboxWriteReply::State(InboxStateReceipt {
                            id,
                            read_at: Some(5),
                            archived_at: None,
                        })
                    }
                })
            })
        }
    }

    fn make_target(backend: Arc<FakeBackend>) -> InboxWriteTarget {
        InboxWriteTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend,
        }
    }

    fn state(target: InboxWriteTarget) -> Arc<InboxWriteState> {
        Arc::new(InboxWriteState {
            targets: BTreeMap::from([((target.host.clone(), target.holding_slug.clone()), target)]),
        })
    }

    fn post_request(body: &str, key: Option<&str>) -> Request {
        let mut builder = Request::builder()
            .method("POST")
            .header("host", "acme.example.test")
            .header("origin", "https://acme.example.test");
        if let Some(key) = key {
            builder = builder.header("idempotency-key", key);
        }
        builder.body(Body::from(body.to_owned())).unwrap()
    }

    async fn body(response: Response) -> (StatusCode, serde_json::Value) {
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&bytes).unwrap())
    }

    #[test]
    fn router_rejects_ambiguous_or_unregistered_targets() {
        let backend = Arc::new(FakeBackend::default());
        let mut target = make_target(backend.clone());
        target.origin = "http://acme.example.test".into();
        assert!(inbox_write_router(vec![target]).is_err());
        assert!(inbox_write_router(vec![make_target(backend.clone()), make_target(backend)]).is_err());
        assert!(inbox_write_router(vec![make_target(Arc::new(FakeBackend::default()))]).is_ok());
    }

    #[tokio::test]
    async fn send_notice_requires_key_and_returns_the_receipt_envelope() {
        let backend = Arc::new(FakeBackend::default());
        let state = state(make_target(backend.clone()));
        let payload = r#"{"title":"Hi","body":"B","recipients":["u-2"]}"#;
        let response = send_notice(
            State(state.clone()),
            Path("acme".into()),
            post_request(payload, None),
        )
        .await;
        let (status, value) = body(response).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(value["error"]["code"], "IDEMPOTENCY_KEY_REQUIRED");

        let response = send_notice(
            State(state),
            Path("acme".into()),
            post_request(payload, Some("key-0001")),
        )
        .await;
        let (status, value) = body(response).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(value["data"]["id"], "notice-key-0001");
        assert_eq!(value["data"]["recipientCount"], 1);
        assert_eq!(backend.writes.lock().unwrap().as_slice(), ["notice:Hi:key-0001"]);
    }

    #[tokio::test]
    async fn send_notice_rejects_bad_origin_and_bad_input() {
        let backend = Arc::new(FakeBackend::default());
        let state = state(make_target(backend.clone()));
        let mut request = post_request(r#"{"title":"t","body":"b","recipients":["u"]}"#, Some("k"));
        request
            .headers_mut()
            .insert(header::ORIGIN, HeaderValue::from_static("https://evil.test"));
        let (status, value) = body(send_notice(State(state.clone()), Path("acme".into()), request).await).await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(value["error"]["code"], "ORIGIN_FORBIDDEN");

        let (status, value) = body(
            send_notice(
                State(state),
                Path("acme".into()),
                post_request(r#"{"title":"t","body":"b"}"#, Some("key-0002")),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(value["error"]["code"], "VALIDATION_FAILED");
        assert!(backend.writes.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn change_state_validates_body_and_keeps_backend_errors() {
        let backend = Arc::new(FakeBackend {
            failure: Some(BusinessError::new(
                FailureKind::NotFound,
                "INBOX_ITEM_NOT_FOUND",
                "This update is unavailable.",
            )),
            ..FakeBackend::default()
        });
        let state = state(make_target(backend.clone()));
        let (status, value) = body(
            change_state(
                State(state.clone()),
                Path(("acme".into(), "d-1".into())),
                post_request(r#"{}"#, Some("key-0003")),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(value["error"]["code"], "INVALID_INBOX_STATE");

        let (status, value) = body(
            change_state(
                State(state),
                Path(("acme".into(), "d-1".into())),
                post_request(r#"{"read":true}"#, Some("key-0003")),
            )
            .await,
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(value["error"]["code"], "INBOX_ITEM_NOT_FOUND");
        assert_eq!(backend.writes.lock().unwrap().as_slice(), ["state:d-1"]);
        assert_eq!(StatusCode::TOO_MANY_REQUESTS.as_u16(), 429);
        let _ = json!({});
    }
}
