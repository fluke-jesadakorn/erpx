//! Owner-local HTTP ingress for native `change-plan` / `cancel-hosted` /
//! `withdraw`.
//!
//! Transport facts only: registered Host/Holding target, exact origin,
//! Idempotency-Key, bounded exact JSON. Session/authority/serializable
//! Control unit are composition backend responsibilities (nearest pattern:
//! `admin_command_http.rs`).
use crate::domain::command::request_invalid;
use crate::domain::enrollment_command::{CancelHosted, ChangePlan, EnrollmentCommand, Withdraw};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode,
    body::to_bytes, header, post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;

pub type BillingEnrollmentCommandHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug)]
pub enum BillingEnrollmentCommand {
    ChangePlan(ChangePlan),
    CancelHosted(CancelHosted),
    Withdraw(Withdraw),
}

impl BillingEnrollmentCommand {
    pub fn validate(&self) -> Result<(), BusinessError> {
        match self {
            Self::ChangePlan(c) => {
                EnrollmentCommand::ChangePlan(c.clone()).validate()?;
                Ok(())
            }
            Self::CancelHosted(c) => {
                EnrollmentCommand::CancelHosted(c.clone()).validate()?;
                Ok(())
            }
            Self::Withdraw(c) => {
                EnrollmentCommand::Withdraw(c.clone()).validate()?;
                Ok(())
            }
        }
    }
}

impl From<BillingEnrollmentCommand> for EnrollmentCommand {
    fn from(command: BillingEnrollmentCommand) -> Self {
        match command {
            BillingEnrollmentCommand::ChangePlan(c) => Self::ChangePlan(c),
            BillingEnrollmentCommand::CancelHosted(c) => Self::CancelHosted(c),
            BillingEnrollmentCommand::Withdraw(c) => Self::Withdraw(c),
        }
    }
}

pub struct BillingEnrollmentCommandHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub command: BillingEnrollmentCommand,
    pub headers: &'a HeaderMap,
}

#[derive(Clone, Debug)]
pub struct BillingEnrollmentCommandHttpResponse {
    pub data: Value,
    pub context: Value,
}

pub trait BillingEnrollmentCommandHttpBackend: Send + Sync {
    fn command<'a>(
        &'a self,
        request: BillingEnrollmentCommandHttpRequest<'a>,
    ) -> BillingEnrollmentCommandHttpFuture<'a, BillingEnrollmentCommandHttpResponse>;
}

pub struct BillingEnrollmentCommandHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn BillingEnrollmentCommandHttpBackend>,
}

pub struct BillingEnrollmentCommandHttpState {
    targets: BTreeMap<(String, String), BillingEnrollmentCommandHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a BillingEnrollmentCommandHttpTarget,
    host: &'a str,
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

fn command_key_required() -> BusinessError {
    BusinessError::invalid(
        "COMMAND_KEY_REQUIRED",
        "Use a valid Idempotency-Key for this action.",
    )
}

fn source_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "BILLING_ENROLLMENT_SOURCE_INVALID",
        "The native Billing enrollment response is unavailable.",
    )
}

fn unique_header<'a>(headers: &'a HeaderMap, name: &str) -> Result<Option<&'a str>, BusinessError> {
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
    }) || origin
        .strip_prefix("http://127.0.0.1:")
        .is_some_and(|port| {
            !port.is_empty() && port.len() <= 5 && port.bytes().all(|byte| byte.is_ascii_digit())
        })
}

fn secured(mut response: Response) -> Response {
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    response.headers_mut().insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

fn json_response(status: StatusCode, value: Value) -> Response {
    let mut response = (status, Json(value)).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    secured(response)
}

fn error_response(error: BusinessError) -> Response {
    let status = match error.kind {
        FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY,
        FailureKind::Unauthenticated => StatusCode::UNAUTHORIZED,
        FailureKind::Forbidden => StatusCode::FORBIDDEN,
        FailureKind::NotFound => StatusCode::NOT_FOUND,
        FailureKind::Conflict => StatusCode::CONFLICT,
        FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
    };
    json_response(
        status,
        json!({"error": {"code": error.code, "message": error.message}}),
    )
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ChangePlanBody {
    version: i64,
    reason: String,
    plan_id: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct EnrollmentBody {
    version: i64,
    reason: String,
}

#[derive(Clone, Copy)]
enum Kind {
    Change,
    Cancel,
    Withdraw,
}

impl BillingEnrollmentCommandHttpState {
    pub fn new(targets: Vec<BillingEnrollmentCommandHttpTarget>) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || target.holding_slug.is_empty()
                || target.holding_slug.len() > 128
                || !target.holding_slug.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-')
                })
                || !valid_origin(&target.origin)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(BusinessError::invalid(
                    "BILLING_ENROLLMENT_HTTP_CONFIGURATION_INVALID",
                    "Use exact distinct registered Holding targets.",
                ));
            }
        }
        Ok(Self { targets: configured })
    }

    fn target<'a>(
        &'a self,
        headers: &'a HeaderMap,
        holding_slug: &str,
    ) -> Result<ParsedTarget<'a>, BusinessError> {
        let host = unique_header(headers, "host")?.ok_or_else(missing)?;
        let target = self
            .targets
            .get(&(host.to_owned(), holding_slug.to_owned()))
            .ok_or_else(missing)?;
        if unique_header(headers, "origin")?.is_some_and(|value| value != target.origin) {
            return Err(origin_forbidden());
        }
        Ok(ParsedTarget { target, host })
    }

    pub async fn change_plan(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        self.dispatch(headers, holding_slug, query, body, Kind::Change)
            .await
    }

    pub async fn cancel_hosted(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        self.dispatch(headers, holding_slug, query, body, Kind::Cancel)
            .await
    }

    pub async fn withdraw(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        self.dispatch(headers, holding_slug, query, body, Kind::Withdraw)
            .await
    }

    async fn dispatch(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
        kind: Kind,
    ) -> Response {
        match self.dispatch_inner(headers, holding_slug, query, body, kind).await {
            Ok(response) => response,
            Err(error) => error_response(error),
        }
    }

    async fn dispatch_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
        kind: Kind,
    ) -> Result<Response, BusinessError> {
        if query.is_some() {
            return Err(request_invalid());
        }
        let target = self.target(headers, holding_slug)?;
        let content_type = unique_header(headers, "content-type")?
            .unwrap_or_default()
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if content_type != "application/json" {
            return Err(request_invalid());
        }
        let key = unique_header(headers, "idempotency-key")?
            .filter(|value| !value.is_empty())
            .ok_or_else(command_key_required)?;
        if !(8..=180).contains(&key.len())
            || !key.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'.' | b'-')
            })
        {
            return Err(command_key_required());
        }
        if body.len() > BODY_LIMIT {
            return Err(request_invalid());
        }
        let key = CommandKey::new(key)?;
        let command = match kind {
            Kind::Change => {
                let parsed = serde_json::from_slice::<ChangePlanBody>(body)
                    .map_err(|_| request_invalid())?;
                BillingEnrollmentCommand::ChangePlan(ChangePlan {
                    key,
                    expected_version: parsed.version,
                    reason: parsed.reason,
                    plan_id: parsed.plan_id,
                })
            }
            Kind::Cancel => {
                let parsed = serde_json::from_slice::<EnrollmentBody>(body)
                    .map_err(|_| request_invalid())?;
                BillingEnrollmentCommand::CancelHosted(CancelHosted {
                    key,
                    expected_version: parsed.version,
                    reason: parsed.reason,
                })
            }
            Kind::Withdraw => {
                let parsed = serde_json::from_slice::<EnrollmentBody>(body)
                    .map_err(|_| request_invalid())?;
                BillingEnrollmentCommand::Withdraw(Withdraw {
                    key,
                    expected_version: parsed.version,
                    reason: parsed.reason,
                })
            }
        };
        command.validate()?;
        let response = target
            .target
            .backend
            .command(BillingEnrollmentCommandHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                command,
                headers,
            })
            .await?;
        if response.data != json!({"ok": true}) {
            return Err(source_invalid());
        }
        Ok(json_response(
            StatusCode::OK,
            json!({"data": {"ok": true}, "context": response.context}),
        ))
    }
}

async fn change_handler(
    State(state): State<Arc<BillingEnrollmentCommandHttpState>>,
    Path(holding_slug): Path<String>,
    request: Request,
) -> Response {
    let query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    let body = match to_bytes(request.into_body(), BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => return error_response(request_invalid()),
    };
    state
        .change_plan(&headers, &holding_slug, query.as_deref(), &body)
        .await
}

async fn cancel_handler(
    State(state): State<Arc<BillingEnrollmentCommandHttpState>>,
    Path(holding_slug): Path<String>,
    request: Request,
) -> Response {
    let query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    let body = match to_bytes(request.into_body(), BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => return error_response(request_invalid()),
    };
    state
        .cancel_hosted(&headers, &holding_slug, query.as_deref(), &body)
        .await
}

async fn withdraw_handler(
    State(state): State<Arc<BillingEnrollmentCommandHttpState>>,
    Path(holding_slug): Path<String>,
    request: Request,
) -> Response {
    let query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    let body = match to_bytes(request.into_body(), BODY_LIMIT).await {
        Ok(body) => body,
        Err(_) => return error_response(request_invalid()),
    };
    state
        .withdraw(&headers, &holding_slug, query.as_deref(), &body)
        .await
}

pub fn billing_enrollment_command_router(
    targets: Vec<BillingEnrollmentCommandHttpTarget>,
) -> Result<Router, BusinessError> {
    let state = Arc::new(BillingEnrollmentCommandHttpState::new(targets)?);
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/billing/plans/change",
            post(change_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/billing/hosted/cancel",
            post(cancel_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/billing/hosted/withdraw",
            post(withdraw_handler),
        )
        .with_state(state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Fake {
        seen: Mutex<Vec<String>>,
    }

    impl BillingEnrollmentCommandHttpBackend for Fake {
        fn command<'a>(
            &'a self,
            request: BillingEnrollmentCommandHttpRequest<'a>,
        ) -> BillingEnrollmentCommandHttpFuture<'a, BillingEnrollmentCommandHttpResponse> {
            Box::pin(async move {
                let label = match &request.command {
                    BillingEnrollmentCommand::ChangePlan(c) => format!(
                        "change-plan:{}",
                        c.plan_id.as_deref().unwrap_or_default()
                    ),
                    BillingEnrollmentCommand::CancelHosted(_) => "cancel-hosted".into(),
                    BillingEnrollmentCommand::Withdraw(_) => "withdraw".into(),
                };
                self.seen
                    .lock()
                    .unwrap()
                    .push(format!("{}:{}", request.holding_slug, label));
                Ok(BillingEnrollmentCommandHttpResponse {
                    data: json!({"ok": true}),
                    context: json!({"companyId": "acme-co"}),
                })
            })
        }
    }

    fn state() -> (BillingEnrollmentCommandHttpState, Arc<Fake>) {
        let fake = Arc::new(Fake {
            seen: Mutex::new(Vec::new()),
        });
        let state = BillingEnrollmentCommandHttpState::new(vec![
            BillingEnrollmentCommandHttpTarget {
                host: "holding.erpxbrowser.test:3102".into(),
                holding_slug: "acme".into(),
                origin: "http://127.0.0.1:3102".into(),
                backend: fake.clone(),
            },
        ])
        .unwrap();
        (state, fake)
    }

    fn headers(origin: Option<&str>, key: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("host", "holding.erpxbrowser.test:3102".parse().unwrap());
        if let Some(origin) = origin {
            headers.insert("origin", origin.parse().unwrap());
        }
        if let Some(key) = key {
            headers.insert("idempotency-key", key.parse().unwrap());
        }
        headers.insert("content-type", "application/json".parse().unwrap());
        headers
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    const CHANGE: &[u8] =
        br#"{"version":2,"reason":"Move to priority support","planId":"priority"}"#;
    const CANCEL: &[u8] = br#"{"version":2,"reason":"Cancel hosted service"}"#;
    const WITHDRAW: &[u8] = br#"{"version":2,"reason":"Withdraw pending change"}"#;

    #[test]
    fn change_plan_forwards_exact_plan() {
        let (state, fake) = state();
        let response = block_on(state.change_plan(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:change:1")),
            "acme",
            None,
            CHANGE,
        ));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["acme:change-plan:priority"]
        );
    }

    #[test]
    fn cancel_and_withdraw_forward_exact_actions() {
        let (state, fake) = state();
        let response = block_on(state.cancel_hosted(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:cancel:1")),
            "acme",
            None,
            CANCEL,
        ));
        assert_eq!(response.status(), StatusCode::OK);
        let response = block_on(state.withdraw(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:withdraw:1")),
            "acme",
            None,
            WITHDRAW,
        ));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["acme:cancel-hosted", "acme:withdraw"]
        );
    }

    #[test]
    fn rejects_wrong_origin_holding_key_and_body() {
        let (state, _) = state();
        for (origin, slug, key, body) in [
            (
                Some("https://evil.test"),
                "acme",
                Some("billing:change:1"),
                CHANGE,
            ),
            (
                Some("http://127.0.0.1:3102"),
                "other",
                Some("billing:change:1"),
                CHANGE,
            ),
            (Some("http://127.0.0.1:3102"), "acme", None, CHANGE),
            (
                Some("http://127.0.0.1:3102"),
                "acme",
                Some("billing:change:1"),
                br#"{"version":2,"reason":"Move to priority support","planId":"priority","extra":true}"#,
            ),
        ] {
            let response =
                block_on(state.change_plan(&headers(origin, key), slug, None, body));
            assert!(
                response.status().is_client_error(),
                "{origin:?} {slug} {key:?}"
            );
        }
        // `planId` is not part of the cancel/withdraw transport body.
        let response = block_on(state.withdraw(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:withdraw:2")),
            "acme",
            None,
            br#"{"version":2,"reason":"Withdraw pending change","planId":"standard"}"#,
        ));
        assert!(response.status().is_client_error());
    }

    #[test]
    fn rejects_missing_plan_and_short_reason() {
        let (state, _) = state();
        let missing = br#"{"version":2,"reason":"Move to priority support"}"#;
        let r = block_on(state.change_plan(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:change:2")),
            "acme",
            None,
            missing,
        ));
        assert_eq!(r.status(), StatusCode::CONFLICT);
        let short = br#"{"version":2,"reason":"no"}"#;
        let r = block_on(state.cancel_hosted(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:cancel:2")),
            "acme",
            None,
            short,
        ));
        assert!(r.status().is_client_error());
    }
}
