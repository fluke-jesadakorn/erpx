//! Native customer-portal quick-access HTTP ingress.
//!
//! Transport facts only: exact registered Host/Holding targets and the one
//! retired portal-product path. The verified customer session, the Holding
//! binding id, the portal items and the preference store remain composition
//! responsibilities behind the application ports; this router never resolves
//! a cookie, mints a session or falls back to TypeScript.
use crate::application::portal_quick_access::{
    PortalQuickAccessAuthority, PortalQuickAccessPreferences, PortalQuickAccessReadRequest,
    PortalQuickAccessSaveRequest, PortalQuickAccessSource, portal_quick_access_get,
    portal_quick_access_post,
};
use crate::domain::portal_quick_access::{BODY_LIMIT, QuickAccessPreferenceWire, valid_slug};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::collections::BTreeMap;
use std::sync::Arc;

const KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

/// One registered portal target. `origin` is the exact public origin checked
/// on POST; `context_key` is the Holding binding id the preference owner is
/// scoped to (composition must register the same binding its authority
/// verifies).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalQuickAccessTarget {
    pub host: String,
    pub origin: String,
    pub holding_slug: String,
    pub context_key: String,
}

struct Entry {
    origin: String,
}

struct PortalQuickAccessHttpState {
    targets: BTreeMap<(String, String), Entry>,
    authority: Arc<dyn PortalQuickAccessAuthority>,
    source: Arc<dyn PortalQuickAccessSource>,
    preferences: Arc<dyn PortalQuickAccessPreferences>,
}

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "CUSTOMER_PORTAL_QUICK_ACCESS_CONFIGURATION_INVALID",
        "Use exact distinct registered portal targets.",
    )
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
fn key_required() -> BusinessError {
    BusinessError::invalid("COMMAND_KEY_REQUIRED", "A command key is required.")
}
fn too_large() -> BusinessError {
    BusinessError::invalid("INPUT_TOO_LARGE", "Shorten the content before saving.")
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
fn private_json(value: serde_json::Value) -> Response {
    let mut response = (StatusCode::OK, Json(value)).into_response();
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response
}
fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(missing());
    }
    first
        .map(|value| value.to_str().map_err(|_| missing()))
        .transpose()
}
fn target<'a>(
    state: &'a PortalQuickAccessHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<(String, &'a Entry), BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    let entry = state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)?;
    Ok((host.to_owned(), entry))
}

async fn quick_read(
    State(state): State<Arc<PortalQuickAccessHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result: Result<QuickAccessPreferenceWire, BusinessError> = async {
        let (host, _) = target(&state, &headers, &slug)?;
        portal_quick_access_get(
            state.authority.as_ref(),
            state.preferences.as_ref(),
            PortalQuickAccessReadRequest {
                host: &host,
                holding_slug: &slug,
                headers: &headers,
            },
        )
        .await
    }
    .await;
    match result {
        Ok(preference) => private_json(serde_json::json!({"data": preference})),
        Err(error) => error_response(error),
    }
}

async fn quick_command(
    State(state): State<Arc<PortalQuickAccessHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result: Result<QuickAccessPreferenceWire, BusinessError> = async {
        let (host, entry) = target(&state, &headers, &slug)?;
        if unique_header(&headers, header::ORIGIN)? != Some(entry.origin.as_str()) {
            return Err(origin_forbidden());
        }
        let key = unique_header(&headers, KEY_HEADER.clone())?
            .filter(|value| !value.is_empty())
            .ok_or_else(key_required)?;
        let bytes = to_bytes(request.into_body(), BODY_LIMIT + 1)
            .await
            .map_err(|_| too_large())?;
        portal_quick_access_post(
            state.authority.as_ref(),
            state.source.as_ref(),
            state.preferences.as_ref(),
            PortalQuickAccessSaveRequest {
                host: &host,
                holding_slug: &slug,
                headers: &headers,
                body: &bytes,
                key,
            },
        )
        .await
    }
    .await;
    match result {
        Ok(preference) => private_json(serde_json::json!({"data": preference})),
        Err(error) => error_response(error),
    }
}

/// Build the owner router for the exact retired portal-product quick-access
/// path. Composition supplies the verified authority, the portal-item source
/// and the existing preference owner; duplicate or malformed targets are
/// rejected before any route is installed.
pub fn customer_portal_quick_access_http_router(
    targets: Vec<PortalQuickAccessTarget>,
    authority: Arc<dyn PortalQuickAccessAuthority>,
    source: Arc<dyn PortalQuickAccessSource>,
    preferences: Arc<dyn PortalQuickAccessPreferences>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.context_key.is_empty()
            || !valid_origin(&target.origin)
            || !valid_slug(&target.holding_slug)
            || configured
                .insert(
                    (target.host, target.holding_slug),
                    Entry {
                        origin: target.origin,
                    },
                )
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
            "/api/customer-portal/{holding_slug}/quick-access",
            get(quick_read).post(quick_command),
        )
        .with_state(Arc::new(PortalQuickAccessHttpState {
            targets: configured,
            authority,
            source,
            preferences,
        })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::portal_quick_access::{
        PortalQuickAccessActor, PortalQuickAccessFuture, PortalQuickAccessSaveInput,
        PortalQuickAccessVerified, PortalQuickAccessVerifyRequest,
    };
    use crate::domain::portal_quick_access::PortalItemWire;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const HOST: &str = "acme.example.test";
    const ORIGIN: &str = "https://acme.example.test";
    const SLUG: &str = "acme";

    fn target() -> PortalQuickAccessTarget {
        PortalQuickAccessTarget {
            host: HOST.into(),
            origin: ORIGIN.into(),
            holding_slug: SLUG.into(),
            context_key: "binding-1".into(),
        }
    }

    struct Authority;
    impl PortalQuickAccessAuthority for Authority {
        fn verify<'a>(
            &'a self,
            _: PortalQuickAccessVerifyRequest<'a>,
        ) -> PortalQuickAccessFuture<'a, PortalQuickAccessVerified> {
            Box::pin(async move {
                Ok(PortalQuickAccessVerified {
                    actor: PortalQuickAccessActor {
                        user_id: "u1".into(),
                        email: "reader@example.test".into(),
                        session_id: "s1".into(),
                    },
                    context_key: "binding-1".into(),
                    audience: None,
                    environment: None,
                })
            })
        }
    }

    struct Source;
    impl PortalQuickAccessSource for Source {
        fn items<'a>(
            &'a self,
            _: &'a PortalQuickAccessActor,
            _: &'a str,
        ) -> PortalQuickAccessFuture<'a, Vec<PortalItemWire>> {
            Box::pin(async move {
                Ok(vec![PortalItemWire {
                    binding_id: "b-9".into(),
                    ..PortalItemWire::default()
                }])
            })
        }
    }

    struct Preferences;
    impl PortalQuickAccessPreferences for Preferences {
        fn read<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
        ) -> PortalQuickAccessFuture<'a, QuickAccessPreferenceWire> {
            Box::pin(async move {
                Ok(QuickAccessPreferenceWire {
                    pinned_ids: None,
                    version: 0,
                })
            })
        }
        fn save<'a>(
            &'a self,
            input: &'a PortalQuickAccessSaveInput,
        ) -> PortalQuickAccessFuture<'a, QuickAccessPreferenceWire> {
            Box::pin(async move {
                Ok(QuickAccessPreferenceWire {
                    pinned_ids: input.pinned_ids.clone(),
                    version: input.expected_version + 1,
                })
            })
        }
    }

    fn router(targets: Vec<PortalQuickAccessTarget>) -> Result<Router, BusinessError> {
        customer_portal_quick_access_http_router(
            targets,
            Arc::new(Authority),
            Arc::new(Source),
            Arc::new(Preferences),
        )
    }

    #[test]
    fn router_configuration_fails_closed_on_duplicates_and_bad_targets() {
        assert!(router(vec![target()]).is_ok());
        assert!(router(vec![target(), target()]).is_err());
        assert!(router(vec![]).is_err());
        assert!(
            router(vec![PortalQuickAccessTarget {
                host: String::new(),
                ..target()
            }])
            .is_err()
        );
        assert!(
            router(vec![PortalQuickAccessTarget {
                holding_slug: "Bad".into(),
                ..target()
            }])
            .is_err()
        );
        assert!(
            router(vec![PortalQuickAccessTarget {
                origin: "http://acme.example.test".into(),
                ..target()
            }])
            .is_err()
        );
        assert!(
            router(vec![PortalQuickAccessTarget {
                context_key: String::new(),
                ..target()
            }])
            .is_err()
        );
    }

    #[tokio::test]
    async fn actual_router_serves_quick_access_and_enforces_origin_and_key() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let addr = listener.local_addr().expect("addr");
        let _server = tokio::spawn(async move {
            let _ = erpx_platform_runtime_server::public::http_support::serve(
                listener,
                router(vec![target()]).expect("router"),
            )
            .await;
        });
        async fn raw(addr: std::net::SocketAddr, request: String) -> String {
            let mut stream = tokio::net::TcpStream::connect(addr).await.expect("connect");
            stream.write_all(request.as_bytes()).await.expect("write");
            let mut bytes = Vec::new();
            stream.read_to_end(&mut bytes).await.expect("read");
            String::from_utf8_lossy(&bytes).into_owned()
        }
        let path = format!("/api/customer-portal/{SLUG}/quick-access");
        let get = raw(
            addr,
            format!("GET {path} HTTP/1.1\r\nHost: {HOST}\r\nConnection: close\r\n\r\n"),
        )
        .await;
        assert!(get.starts_with("HTTP/1.1 200"), "{get}");
        assert!(get.contains("cache-control: private, no-store"), "{get}");
        assert!(get.contains(r#""pinnedIds":null"#), "{get}");

        let payload = r#"{"pinnedIds":["order:b-9"],"expectedVersion":0}"#;
        let post = raw(
            addr,
            format!(
                "POST {path} HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\nIdempotency-Key: cmd-1\r\ncontent-type: application/json\r\ncontent-length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            ),
        )
        .await;
        assert!(post.starts_with("HTTP/1.1 200"), "{post}");
        assert!(post.contains(r#""pinnedIds":["order:b-9"]"#), "{post}");
        assert!(post.contains(r#""version":1"#), "{post}");

        let bad_origin = raw(
            addr,
            format!(
                "POST {path} HTTP/1.1\r\nHost: {HOST}\r\nOrigin: https://evil.example.test\r\nIdempotency-Key: cmd-1\r\ncontent-length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            ),
        )
        .await;
        assert!(bad_origin.starts_with("HTTP/1.1 403"), "{bad_origin}");
        assert!(bad_origin.contains("ORIGIN_FORBIDDEN"), "{bad_origin}");

        let no_key = raw(
            addr,
            format!(
                "POST {path} HTTP/1.1\r\nHost: {HOST}\r\nOrigin: {ORIGIN}\r\ncontent-length: {}\r\nConnection: close\r\n\r\n{payload}",
                payload.len()
            ),
        )
        .await;
        assert!(no_key.starts_with("HTTP/1.1 422"), "{no_key}");
        assert!(no_key.contains("COMMAND_KEY_REQUIRED"), "{no_key}");
    }
}
