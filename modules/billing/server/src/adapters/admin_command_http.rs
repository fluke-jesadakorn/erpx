//! Owner-local HTTP ingress for native `revise-plan` / `assign-target`.
//!
//! Transport facts only: registered Host/Holding target, exact origin,
//! Idempotency-Key, bounded exact JSON. Session/authority/serializable
//! Control unit are composition backend responsibilities (nearest pattern:
//! `target_rate_http.rs` / `billing_http.rs`).
use crate::domain::admin_command::{AssignTarget, RevisePlan};
use crate::domain::command::request_invalid;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode,
    body::to_bytes, header, post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;

pub type BillingAdminCommandHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

#[derive(Clone, Debug)]
pub enum BillingAdminCommand {
    RevisePlan(RevisePlan),
    AssignTarget(AssignTarget),
}

impl BillingAdminCommand {
    pub fn validate(&self) -> Result<(), BusinessError> {
        match self {
            Self::RevisePlan(c) => {
                c.validate()?;
                Ok(())
            }
            Self::AssignTarget(c) => {
                c.validate()?;
                Ok(())
            }
        }
    }
}

pub struct BillingAdminCommandHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub command: BillingAdminCommand,
    pub headers: &'a HeaderMap,
}

#[derive(Clone, Debug)]
pub struct BillingAdminCommandHttpResponse {
    pub data: Value,
    pub context: Value,
}

pub trait BillingAdminCommandHttpBackend: Send + Sync {
    fn command<'a>(
        &'a self,
        request: BillingAdminCommandHttpRequest<'a>,
    ) -> BillingAdminCommandHttpFuture<'a, BillingAdminCommandHttpResponse>;
}

pub struct BillingAdminCommandHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn BillingAdminCommandHttpBackend>,
}

pub struct BillingAdminCommandHttpState {
    targets: BTreeMap<(String, String), BillingAdminCommandHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a BillingAdminCommandHttpTarget,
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
        "BILLING_ADMIN_SOURCE_INVALID",
        "The native Billing admin response is unavailable.",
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
struct RevisePlanBody {
    version: i64,
    reason: String,
    plan_id: Option<String>,
    support_satang: Option<i64>,
    plan_revision: Option<i64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AssignTargetBody {
    version: i64,
    reason: String,
    target_month: String,
    target_mode: String,
    price_id: Option<String>,
}

#[derive(Clone, Copy)]
enum Kind {
    Revise,
    Assign,
}

impl BillingAdminCommandHttpState {
    pub fn new(targets: Vec<BillingAdminCommandHttpTarget>) -> Result<Self, BusinessError> {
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
                    "BILLING_ADMIN_HTTP_CONFIGURATION_INVALID",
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

    pub async fn revise_plan(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        self.dispatch(headers, holding_slug, query, body, Kind::Revise)
            .await
    }

    pub async fn assign_target(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        self.dispatch(headers, holding_slug, query, body, Kind::Assign)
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
            Kind::Revise => {
                let parsed = serde_json::from_slice::<RevisePlanBody>(body)
                    .map_err(|_| request_invalid())?;
                BillingAdminCommand::RevisePlan(RevisePlan {
                    key,
                    expected_version: parsed.version,
                    reason: parsed.reason,
                    plan_id: parsed.plan_id,
                    support_satang: parsed.support_satang,
                    plan_revision: parsed.plan_revision,
                })
            }
            Kind::Assign => {
                let parsed = serde_json::from_slice::<AssignTargetBody>(body)
                    .map_err(|_| request_invalid())?;
                BillingAdminCommand::AssignTarget(AssignTarget {
                    key,
                    expected_version: parsed.version,
                    reason: parsed.reason,
                    target_month: parsed.target_month,
                    target_mode: parsed.target_mode,
                    price_id: parsed.price_id,
                })
            }
        };
        command.validate()?;
        let response = target
            .target
            .backend
            .command(BillingAdminCommandHttpRequest {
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

async fn revise_handler(
    State(state): State<Arc<BillingAdminCommandHttpState>>,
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
        .revise_plan(&headers, &holding_slug, query.as_deref(), &body)
        .await
}

async fn assign_handler(
    State(state): State<Arc<BillingAdminCommandHttpState>>,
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
        .assign_target(&headers, &holding_slug, query.as_deref(), &body)
        .await
}

pub fn billing_admin_command_router(
    targets: Vec<BillingAdminCommandHttpTarget>,
) -> Result<Router, BusinessError> {
    let state = Arc::new(BillingAdminCommandHttpState::new(targets)?);
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/billing/plans/revise",
            post(revise_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/billing/target/assign",
            post(assign_handler),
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

    impl BillingAdminCommandHttpBackend for Fake {
        fn command<'a>(
            &'a self,
            request: BillingAdminCommandHttpRequest<'a>,
        ) -> BillingAdminCommandHttpFuture<'a, BillingAdminCommandHttpResponse> {
            Box::pin(async move {
                let label = match &request.command {
                    BillingAdminCommand::RevisePlan(c) => format!(
                        "revise:{}:{}:{}",
                        c.plan_id.as_deref().unwrap_or_default(),
                        c.support_satang.unwrap_or(-1),
                        c.plan_revision.unwrap_or(-1)
                    ),
                    BillingAdminCommand::AssignTarget(c) => format!(
                        "assign:{}:{}:{}",
                        c.target_month,
                        c.target_mode,
                        c.price_id.as_deref().unwrap_or_default()
                    ),
                };
                self.seen
                    .lock()
                    .unwrap()
                    .push(format!("{}:{}", request.holding_slug, label));
                Ok(BillingAdminCommandHttpResponse {
                    data: json!({"ok": true}),
                    context: json!({"companyId": "acme-co"}),
                })
            })
        }
    }

    fn state() -> (BillingAdminCommandHttpState, Arc<Fake>) {
        let fake = Arc::new(Fake {
            seen: Mutex::new(Vec::new()),
        });
        let state = BillingAdminCommandHttpState::new(vec![BillingAdminCommandHttpTarget {
            host: "holding.erpxbrowser.test:3102".into(),
            holding_slug: "acme".into(),
            origin: "http://127.0.0.1:3102".into(),
            backend: fake.clone(),
        }])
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

    const REVISE: &[u8] = br#"{"version":2,"reason":"Raise standard support price","planId":"standard","supportSatang":9900,"planRevision":3}"#;
    const ASSIGN: &[u8] = br#"{"version":2,"reason":"Assign shadow target price","targetMonth":"2027-01","targetMode":"shadow"}"#;

    #[test]
    fn revise_forwards_exact_plan_facts() {
        let (state, fake) = state();
        let response = block_on(state.revise_plan(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:revise:1")),
            "acme",
            None,
            REVISE,
        ));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["acme:revise:standard:9900:3"]
        );
    }

    #[test]
    fn assign_forwards_exact_target_facts() {
        let (state, fake) = state();
        let response = block_on(state.assign_target(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:assign:1")),
            "acme",
            None,
            ASSIGN,
        ));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["acme:assign:2027-01:shadow:"]
        );
    }

    #[test]
    fn rejects_wrong_origin_holding_key_and_body() {
        let (state, _) = state();
        for (origin, slug, key, body) in [
            (Some("https://evil.test"), "acme", Some("billing:revise:1"), REVISE),
            (Some("http://127.0.0.1:3102"), "other", Some("billing:revise:1"), REVISE),
            (Some("http://127.0.0.1:3102"), "acme", None, REVISE),
            (
                Some("http://127.0.0.1:3102"),
                "acme",
                Some("billing:revise:1"),
                br#"{"version":2,"reason":"Raise standard support price","planId":"standard","supportSatang":9900,"planRevision":3,"extra":true}"#,
            ),
        ] {
            let response = block_on(state.revise_plan(&headers(origin, key), slug, None, body));
            assert!(response.status().is_client_error(), "{origin:?} {slug} {key:?}");
        }
    }

    #[test]
    fn rejects_infrastructure_support_and_bad_month() {
        let (state, _) = state();
        let infra = br#"{"version":2,"reason":"Infrastructure must be zero","planId":"infrastructure","supportSatang":100,"planRevision":1}"#;
        let r = block_on(state.revise_plan(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:revise:2")),
            "acme",
            None,
            infra,
        ));
        assert_eq!(r.status(), StatusCode::CONFLICT);
        let bad = br#"{"version":2,"reason":"Assign shadow target price","targetMonth":"2027-13","targetMode":"shadow"}"#;
        let r = block_on(state.assign_target(
            &headers(Some("http://127.0.0.1:3102"), Some("billing:assign:2")),
            "acme",
            None,
            bad,
        ));
        assert!(r.status().is_client_error());
    }
}
