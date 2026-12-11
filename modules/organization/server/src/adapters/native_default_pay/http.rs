//! Owner-local axum ingress for the native position pay-default save.

use crate::adapters::native_default_pay::application::{DefaultPayStore, handle};
use crate::adapters::native_default_pay::domain::{
    DefaultPayInput, DefaultPayQuery, invalid, valid_id,
};
use crate::adapters::native_default_pay::postgres::PgDefaultPay;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, header, routing::post, serde_json, to_bytes,
};
use erpx_platform_runtime_server::public::postgres::DatabasePool;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::collections::BTreeMap;
use std::sync::Arc;

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const CONTEXT_PERMISSIONS: HeaderName = HeaderName::from_static("x-erpx-context-permissions");
const CONTEXT_SCOPE: HeaderName = HeaderName::from_static("x-erpx-context-scope");
const CONTEXT_BRANCH: HeaderName = HeaderName::from_static("x-erpx-context-branch");
const CONTEXT_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-context-department");
const IDEMPOTENCY: HeaderName = HeaderName::from_static("idempotency-key");
const MAX_BODY: usize = 64 * 1024;

#[derive(Clone, Debug)]
pub struct LaneTarget {
    pub host: String,
    pub holding_slug: String,
}

struct LaneState {
    targets: BTreeMap<(String, String), Arc<dyn DefaultPayStore>>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "ORGANIZATION_DEFAULT_PAY_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

fn response_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ORGANIZATION_DEFAULT_PAY_RESPONSE_INVALID",
        "The native position pay-default save could not be encoded.",
    )
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_'))
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| invalid()))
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

fn values(headers: &HeaderMap, name: HeaderName) -> Result<Vec<String>, BusinessError> {
    match unique_header(headers, name)? {
        Some(value) => Ok(value
            .split(',')
            .map(|item| item.trim().to_owned())
            .filter(|item| !item.is_empty())
            .collect()),
        None => Ok(Vec::new()),
    }
}

fn actor(headers: &HeaderMap) -> Result<DefaultPayQuery, BusinessError> {
    let required = |name: HeaderName| {
        unique_header(headers, name)?
            .filter(|value| valid_id(value))
            .ok_or_else(invalid)
            .map(str::to_owned)
    };
    Ok(DefaultPayQuery {
        company: required(CONTEXT_COMPANY)?,
        user: required(CONTEXT_USER)?,
        assignment: required(CONTEXT_ASSIGNMENT)?,
        permissions: values(headers, CONTEXT_PERMISSIONS)?,
        scope: required(CONTEXT_SCOPE)?,
        branch: unique_header(headers, CONTEXT_BRANCH)?.map(str::to_owned),
        department: unique_header(headers, CONTEXT_DEPARTMENT)?.map(str::to_owned),
    })
}

fn parse_input(body: &[u8]) -> Result<DefaultPayInput, BusinessError> {
    let value: serde_json::Value = serde_json::from_slice(body).map_err(|_| invalid())?;
    Ok(DefaultPayInput {
        pay_group_id: value
            .get("payGroupId")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(invalid)?
            .to_owned(),
        currency: value
            .get("currency")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(invalid)?
            .to_owned(),
        monthly_amount: value
            .get("monthlyAmount")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(invalid)?,
        expected_version: value
            .get("expectedVersion")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(invalid)?,
    })
}

fn router_with_stores(
    targets: Vec<(LaneTarget, Arc<dyn DefaultPayStore>)>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for (target, store) in targets {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), store)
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
            "/api/v1/holdings/{holding_slug}/people/organization/positions/{position_id}/default-pay",
            post(save),
        )
        .with_state(Arc::new(LaneState { targets: configured })))
}

pub fn router(pool: DatabasePool, targets: Vec<LaneTarget>) -> Result<Router, BusinessError> {
    let store: Arc<dyn DefaultPayStore> = Arc::new(PgDefaultPay::new(pool));
    router_with_stores(
        targets
            .into_iter()
            .map(|target| (target, store.clone()))
            .collect(),
    )
}

pub fn router_for_holdings(
    targets: Vec<(LaneTarget, DatabasePool)>,
) -> Result<Router, BusinessError> {
    router_with_stores(
        targets
            .into_iter()
            .map(|(target, pool)| {
                let store: Arc<dyn DefaultPayStore> = Arc::new(PgDefaultPay::new(pool));
                (target, store)
            })
            .collect(),
    )
}

async fn save(
    State(state): State<Arc<LaneState>>,
    Path((slug, position_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let result = async move {
        if request.uri().query().is_some() {
            return Err(invalid());
        }
        let host = unique_header(request.headers(), header::HOST)?
            .filter(|host| !host.is_empty())
            .ok_or_else(missing)?;
        let store = state
            .targets
            .get(&(host.to_owned(), slug.clone()))
            .ok_or_else(missing)?;
        let key = unique_header(request.headers(), IDEMPOTENCY)?
            .ok_or_else(invalid)?
            .to_owned();
        let query = actor(request.headers())?;
        let bytes = to_bytes(request.into_body(), MAX_BODY)
            .await
            .map_err(|_| invalid())?;
        let input = parse_input(&bytes)?;
        let envelope = handle(store.as_ref(), &query, &position_id, &input, &key).await?;
        serde_json::to_value(envelope).map_err(|_| response_invalid())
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
    use crate::adapters::native_default_pay::application::{SaveOutcome, StoreFuture};

    struct Stub;

    impl DefaultPayStore for Stub {
        fn save<'a>(
            &'a self,
            _: &'a DefaultPayQuery,
            _: &'a str,
            _: &'a DefaultPayInput,
            _: &'a str,
        ) -> StoreFuture<'a, SaveOutcome> {
            Box::pin(async move {
                Ok(SaveOutcome {
                    authority: true,
                    facts_ok: true,
                    guard_ok: true,
                })
            })
        }
    }

    fn router_with() -> Router {
        let store: Arc<dyn DefaultPayStore> = Arc::new(Stub);
        router_with_stores(vec![(
            LaneTarget {
                host: "acme.example.test".into(),
                holding_slug: "acme".into(),
            },
            store,
        )])
        .unwrap()
    }

    async fn http(addr: std::net::SocketAddr, raw: String) -> (u16, serde_json::Value) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        stream.write_all(raw.as_bytes()).await.unwrap();
        let mut bytes = Vec::new();
        tokio::time::timeout(
            std::time::Duration::from_secs(10),
            stream.read_to_end(&mut bytes),
        )
        .await
        .expect("native default-pay response timed out")
        .unwrap();
        let text = String::from_utf8_lossy(&bytes);
        let status = text
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|value| value.parse().ok())
            .unwrap();
        let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
        (
            status,
            serde_json::from_str(body).unwrap_or(serde_json::Value::Null),
        )
    }

    async fn spawn(router: Router) -> (std::net::SocketAddr, tokio::task::JoinHandle<()>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = erpx_platform_runtime_server::public::http_support::serve(listener, router).await;
        });
        (addr, server)
    }

    fn request(host: &str, permissions: &str, key: Option<&str>) -> String {
        let body = r#"{"payGroupId":"group-1","currency":"THB","monthlyAmount":5000000,"expectedVersion":1}"#;
        let key_header = key
            .map(|value| format!("idempotency-key: {value}\r\n"))
            .unwrap_or_default();
        format!(
            "POST /api/v1/holdings/acme/people/organization/positions/pos-1/default-pay HTTP/1.1\r\nHost: {host}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nx-erpx-context-company: acme-co\r\nx-erpx-context-user: user-1\r\nx-erpx-context-assignment: assignment-1\r\nx-erpx-context-permissions: {permissions}\r\nx-erpx-context-scope: holding\r\n{key_header}Connection: close\r\n\r\n{body}",
            body.len()
        )
    }

    #[tokio::test]
    async fn exact_holding_save_succeeds_and_failures_fail_closed() {
        let (addr, server) = spawn(router_with()).await;
        let full = "people.manage,people.compensation.read";
        let (status, body) = http(addr, request("acme.example.test", full, Some("command-key-1"))).await;
        assert_eq!(status, 200);
        assert_eq!(body["data"]["id"], "position-pay-command-key-1");
        assert_eq!(body["data"]["version"], 2);

        let wrong_host = http(addr, request("other.example.test", full, Some("command-key-1"))).await;
        assert_eq!(wrong_host.0, 404);
        let no_key = http(addr, request("acme.example.test", full, None)).await;
        assert_eq!(no_key.0, 422);
        let no_pay = http(addr, request("acme.example.test", "people.manage", Some("command-key-1"))).await;
        assert_eq!(no_pay.0, 403);
        assert_eq!(no_pay.1["error"]["code"], "PAY_ACCESS_REQUIRED");
        let _ = server.abort();
    }
}
