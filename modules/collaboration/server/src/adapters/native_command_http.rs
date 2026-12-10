//! Owner-local axum ingress for native Collaboration write commands.
//!
//! Transport facts only: exact registered Holding host/origin, one bounded
//! Idempotency-Key, a typed allow-listed command with a full-parity positional
//! payload and a bounded JSON body. Every kind and follow-up is admitted against
//! the Collaboration owner allow-list before the backend is called. The router
//! never opens a transaction, mints authority or holds caller SQL.
use crate::application::native_command::admit;
use crate::domain::native_command::NativeCommand;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 64 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");
const KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

pub type NativeCommandHttpFuture<'a> =
    Pin<Box<dyn Future<Output = Result<NativeCommandHttpResponse, BusinessError>> + Send + 'a>>;

pub struct NativeCommandHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub command: &'a NativeCommand,
    pub key: &'a CommandKey,
}

#[derive(Clone, Debug)]
pub struct NativeCommandHttpResponse {
    pub data: serde_json::Value,
    pub context: serde_json::Value,
}

impl NativeCommandHttpResponse {
    pub fn value(self) -> serde_json::Value {
        serde_json::json!({"data": self.data, "context": self.context})
    }
}

/// Composition-owned actor/authority/transaction adapter.
pub trait NativeCommandHttpBackend: Send + Sync {
    fn execute<'a>(&'a self, request: NativeCommandHttpRequest<'a>) -> NativeCommandHttpFuture<'a>;

    /// Plan-only admission: validate and return the admitted statements
    /// (business family + receipt/audit/outbox ledger) without executing,
    /// for callers that already hold the transaction. The default refuses;
    /// backends opt in explicitly.
    fn plan<'a>(&'a self, _request: NativeCommandHttpRequest<'a>) -> NativeCommandHttpFuture<'a> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "COLLABORATION_NATIVE_PLAN_UNAVAILABLE",
                "This backend does not admit caller-transaction plans.",
            ))
        })
    }
}

#[derive(Clone)]
pub struct NativeCommandHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn NativeCommandHttpBackend>,
}

struct AppState {
    targets: BTreeMap<(String, String), NativeCommandHttpTarget>,
    companies: BTreeMap<String, Arc<dyn NativeCommandHttpBackend>>,
}

fn invalid() -> BusinessError {
    crate::domain::native_command::invalid()
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the registered application origin.",
    )
}

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "COLLABORATION_NATIVE_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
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

fn valid_origin(origin: &str) -> bool {
    origin.starts_with("https://")
        && origin.len() > 8
        && !origin.ends_with('/')
        && !origin[8..].contains('/')
        && !origin.contains('@')
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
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

fn bounded(value: serde_json::Value) -> Response {
    let mut response = (StatusCode::OK, Json(value)).into_response();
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
    state: &'a AppState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a NativeCommandHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?
        .split(':')
        .next()
        .unwrap_or_default()
        .to_owned();
    let target = state
        .targets
        .get(&(host, slug.to_owned()))
        .ok_or_else(missing)?;
    match unique_header(headers, ORIGIN_HEADER)? {
        Some(origin) if origin == target.origin => Ok(()),
        _ => Err(forbidden()),
    }
    .map(|()| target)
}

fn mutation_key(headers: &HeaderMap) -> Result<CommandKey, BusinessError> {
    unique_header(headers, KEY_HEADER)?
        .ok_or_else(|| {
            BusinessError::invalid(
                "COMMAND_KEY_REQUIRED",
                "Use a valid Idempotency-Key for this action.",
            )
        })
        .and_then(CommandKey::new)
}

async fn bounded_body(request: Request) -> Result<NativeCommand, BusinessError> {
    if request.uri().query().is_some() {
        return Err(invalid());
    }
    let bytes = to_bytes(request.into_body(), BODY_LIMIT)
        .await
        .map_err(|_| invalid())?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
    if !value.is_object() {
        return Err(invalid());
    }
    let command = NativeCommand::parse(&value)?;
    // Admit the whole family before any backend I/O: unknown kinds or a wrong
    // bind arity can never reach the transaction.
    admit(&command)?;
    Ok(command)
}

async fn command(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result = async {
        let target = target(&state, &headers, &slug)?;
        let key = mutation_key(&headers)?;
        let command = bounded_body(request).await?;
        target
            .backend
            .execute(NativeCommandHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                command: &command,
                key: &key,
            })
            .await
            .map(|reply| reply.value())
    }
    .await;
    match result {
        Ok(value) => bounded(value),
        Err(error) => error_response(error),
    }
}

async fn command_plan(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result = async {
        let target = target(&state, &headers, &slug)?;
        let key = mutation_key(&headers)?;
        let command = bounded_body(request).await?;
        target
            .backend
            .plan(NativeCommandHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                command: &command,
                key: &key,
            })
            .await
            .map(|reply| reply.value())
    }
    .await;
    match result {
        Ok(value) => bounded(value),
        Err(error) => error_response(error),
    }
}

async fn company_command_plan(
    State(state): State<Arc<AppState>>,
    Path(company_id): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let backend = state
            .companies
            .get(&company_id)
            .ok_or_else(missing)?
            .clone();
        let headers = request.headers().clone();
        let key = mutation_key(&headers)?;
        let command = bounded_body(request).await?;
        backend
            .plan(NativeCommandHttpRequest {
                host: "",
                holding_slug: "",
                headers: &headers,
                command: &command,
                key: &key,
            })
            .await
            .map(|reply| reply.value())
    }
    .await;
    match result {
        Ok(value) => bounded(value),
        Err(error) => error_response(error),
    }
}

async fn company_command(
    State(state): State<Arc<AppState>>,
    Path(company_id): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let backend = state
            .companies
            .get(&company_id)
            .ok_or_else(missing)?
            .clone();
        let headers = request.headers().clone();
        let key = mutation_key(&headers)?;
        let command = bounded_body(request).await?;
        backend
            .execute(NativeCommandHttpRequest {
                host: "",
                holding_slug: "",
                headers: &headers,
                command: &command,
                key: &key,
            })
            .await
            .map(|reply| reply.value())
    }
    .await;
    match result {
        Ok(value) => bounded(value),
        Err(error) => error_response(error),
    }
}

/// Browser-facing router: exact registered Holding host/origin + one key.
pub fn native_command_router(
    targets: Vec<NativeCommandHttpTarget>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        let host = target.host.split(':').next().unwrap_or_default().to_owned();
        if host.is_empty()
            || !valid_slug(&target.holding_slug)
            || !valid_origin(&target.origin)
            || configured
                .insert((host, target.holding_slug.clone()), target)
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
            "/api/v1/holdings/{holding_slug}/collaboration/native-command",
            post(command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/collaboration/native-command-plan",
            post(command_plan),
        )
        .with_state(Arc::new(AppState {
            targets: configured,
            companies: BTreeMap::new(),
        })))
}

/// Private system router keyed by exact Company id.
pub fn native_command_company_router(
    pairs: Vec<(String, Arc<dyn NativeCommandHttpBackend>)>,
) -> Result<Router, BusinessError> {
    let mut companies = BTreeMap::new();
    for (company, backend) in pairs {
        if company.is_empty() || companies.insert(company, backend).is_some() {
            return Err(configuration_invalid());
        }
    }
    Ok(Router::new()
        .route(
            "/api/v1/companies/{company_id}/collaboration/native-command",
            post(company_command),
        )
        .route(
            "/api/v1/companies/{company_id}/collaboration/native-command-plan",
            post(company_command_plan),
        )
        .with_state(Arc::new(AppState {
            targets: BTreeMap::new(),
            companies,
        })))
}

/// Ready mount function for the lead: one router for all registered Holdings.
pub fn collaboration_native_command_router(
    targets: Vec<(String, String, String, Arc<dyn NativeCommandHttpBackend>)>,
) -> Result<Router, BusinessError> {
    native_command_router(
        targets
            .into_iter()
            .map(|(host, slug, origin, backend)| NativeCommandHttpTarget {
                host,
                holding_slug: slug,
                origin,
                backend,
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::{StatusCode as Code, body::Body};
    use serde_json::json;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Probe {
        seen: Mutex<Vec<String>>,
    }

    impl NativeCommandHttpBackend for Probe {
        fn execute<'a>(&'a self, request: NativeCommandHttpRequest<'a>) -> NativeCommandHttpFuture<'a> {
            self.seen
                .lock()
                .unwrap()
                .push(request.command.kind.clone());
            Box::pin(async {
                Ok(NativeCommandHttpResponse {
                    data: json!({"id":"ok"}),
                    context: json!({"companyId":"c-1"}),
                })
            })
        }
    }

    fn post_request(body: &str, host: &str, origin: &str, key: Option<&str>) -> Request {
        let mut builder = Request::builder()
            .method("POST")
            .uri("/api/v1/holdings/acme/collaboration/native-command")
            .header(header::HOST, host)
            .header(header::ORIGIN, origin)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(key) = key {
            builder = builder.header(KEY_HEADER, key);
        }
        builder.body(Body::from(body.to_owned())).unwrap()
    }

    #[tokio::test]
    async fn forwards_admitted_command_and_key() {
        let probe = Arc::new(Probe::default());
        let state = Arc::new(AppState {
            targets: [(
                ("acme.example.test".to_owned(), "acme".to_owned()),
                NativeCommandHttpTarget {
                    host: "acme.example.test".into(),
                    holding_slug: "acme".into(),
                    origin: "https://acme.example.test".into(),
                    backend: probe.clone(),
                },
            )]
            .into_iter()
            .collect(),
            companies: BTreeMap::new(),
        });
        let response = command(
            State(state),
            Path("acme".into()),
            post_request(
                &json!({"kind":"msg_room_insert","values":["a","b","c","d","e","f","g"]}).to_string(),
                "acme.example.test",
                "https://acme.example.test",
                Some("collab-key-0001"),
            ),
        )
        .await;
        assert_eq!(response.status(), Code::OK);
        assert_eq!(*probe.seen.lock().unwrap(), vec!["msg_room_insert"]);
    }

    #[tokio::test]
    async fn rejects_unknown_kind_before_backend() {
        let probe = Arc::new(Probe::default());
        let state = Arc::new(AppState {
            targets: [(
                ("acme.example.test".to_owned(), "acme".to_owned()),
                NativeCommandHttpTarget {
                    host: "acme.example.test".into(),
                    holding_slug: "acme".into(),
                    origin: "https://acme.example.test".into(),
                    backend: probe.clone(),
                },
            )]
            .into_iter()
            .collect(),
            companies: BTreeMap::new(),
        });
        let response = command(
            State(state),
            Path("acme".into()),
            post_request(
                &json!({"kind":"not_real","values":["a"]}).to_string(),
                "acme.example.test",
                "https://acme.example.test",
                Some("collab-key-0002"),
            ),
        )
        .await;
        assert_eq!(response.status(), Code::UNPROCESSABLE_ENTITY);
        assert!(probe.seen.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn requires_a_mutation_key() {
        let probe = Arc::new(Probe::default());
        let state = Arc::new(AppState {
            targets: [(
                ("acme.example.test".to_owned(), "acme".to_owned()),
                NativeCommandHttpTarget {
                    host: "acme.example.test".into(),
                    holding_slug: "acme".into(),
                    origin: "https://acme.example.test".into(),
                    backend: probe.clone(),
                },
            )]
            .into_iter()
            .collect(),
            companies: BTreeMap::new(),
        });
        let response = command(
            State(state),
            Path("acme".into()),
            post_request(
                &json!({"kind":"msg_room_insert","values":["a","b","c","d","e","f","g"]}).to_string(),
                "acme.example.test",
                "https://acme.example.test",
                None,
            ),
        )
        .await;
        assert_eq!(response.status(), Code::UNPROCESSABLE_ENTITY);
        assert!(probe.seen.lock().unwrap().is_empty());
    }
}
