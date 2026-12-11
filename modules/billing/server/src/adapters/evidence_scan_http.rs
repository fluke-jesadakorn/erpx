//! Owner-local HTTP ingress for the native Billing evidence scan-drain.
//!
//! Transport facts only: registered Host/Holding target, exact origin,
//! bounded exact JSON body (`limit`, `offlineMigration`). The session,
//! Platform authority and Control persistence are composition backend
//! responsibilities (nearest patterns: `evidence_transfer_http.rs` /
//! `retry_job_http.rs`). The retained TS drain is a trusted worker call
//! with no user auth; this route exposes the same drain only to a
//! verified Platform-administrator session, mirroring evidence upload.
use crate::domain::command::request_invalid;
use crate::domain::evidence_scan::DrainEvidenceScans;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, post,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;

pub type BillingEvidenceScanHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct BillingEvidenceScanHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub command: DrainEvidenceScans,
    pub headers: &'a HeaderMap,
}

#[derive(Clone, Debug)]
pub struct BillingEvidenceScanHttpResponse {
    pub processed: u32,
    pub context: Value,
}

/// Composition owns the session, authority and Control persistence.
pub trait BillingEvidenceScanHttpBackend: Send + Sync {
    fn drain<'a>(
        &'a self,
        request: BillingEvidenceScanHttpRequest<'a>,
    ) -> BillingEvidenceScanHttpFuture<'a, BillingEvidenceScanHttpResponse>;
}

pub struct BillingEvidenceScanHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn BillingEvidenceScanHttpBackend>,
}

pub struct BillingEvidenceScanHttpState {
    targets: BTreeMap<(String, String), BillingEvidenceScanHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a BillingEvidenceScanHttpTarget,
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
struct DrainBody {
    limit: Option<u32>,
    offline_migration: Option<bool>,
}

impl BillingEvidenceScanHttpState {
    pub fn new(targets: Vec<BillingEvidenceScanHttpTarget>) -> Result<Self, BusinessError> {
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
                    "BILLING_EVIDENCE_SCAN_HTTP_CONFIGURATION_INVALID",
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

    pub async fn drain(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self.drain_inner(headers, holding_slug, query, body).await {
            Ok(response) => response,
            Err(error) => error_response(error),
        }
    }

    async fn drain_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<Response, BusinessError> {
        if query.is_some() {
            return Err(request_invalid());
        }
        let target = self.target(headers, holding_slug)?;
        if body.len() > BODY_LIMIT {
            return Err(request_invalid());
        }
        let command = if body.is_empty() {
            DrainEvidenceScans::default()
        } else {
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
            let parsed: DrainBody =
                serde_json::from_slice(body).map_err(|_| request_invalid())?;
            DrainEvidenceScans {
                limit: parsed.limit.unwrap_or(crate::domain::evidence_scan::DEFAULT_DRAIN_LIMIT),
                offline_migration: parsed.offline_migration.unwrap_or(false),
            }
        };
        let command = command.validate()?;
        let response = target
            .target
            .backend
            .drain(BillingEvidenceScanHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                command,
                headers,
            })
            .await?;
        Ok(json_response(
            StatusCode::OK,
            json!({
                "data": {"processed": response.processed},
                "context": response.context,
            }),
        ))
    }
}

async fn drain_handler(
    State(state): State<Arc<BillingEvidenceScanHttpState>>,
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
        .drain(&headers, &holding_slug, query.as_deref(), &body)
        .await
}

pub fn billing_evidence_scan_router(
    targets: Vec<BillingEvidenceScanHttpTarget>,
) -> Result<Router, BusinessError> {
    let state = Arc::new(BillingEvidenceScanHttpState::new(targets)?);
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/billing/evidence/scans/drain",
            post(drain_handler),
        )
        .with_state(state))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::evidence_scan::DEFAULT_DRAIN_LIMIT;
    use std::sync::Mutex;

    struct Fake {
        seen: Mutex<Vec<String>>,
        processed: u32,
        error: Mutex<Option<BusinessError>>,
    }

    impl Default for Fake {
        fn default() -> Self {
            Self {
                seen: Mutex::new(Vec::new()),
                processed: 3,
                error: Mutex::new(None),
            }
        }
    }

    impl BillingEvidenceScanHttpBackend for Fake {
        fn drain<'a>(
            &'a self,
            request: BillingEvidenceScanHttpRequest<'a>,
        ) -> BillingEvidenceScanHttpFuture<'a, BillingEvidenceScanHttpResponse> {
            Box::pin(async move {
                self.seen.lock().unwrap().push(format!(
                    "drain:{}:{}:{}",
                    request.holding_slug,
                    request.command.limit,
                    request.command.offline_migration
                ));
                if let Some(error) = self.error.lock().unwrap().clone() {
                    return Err(error);
                }
                Ok(BillingEvidenceScanHttpResponse {
                    processed: self.processed,
                    context: json!({"companyId": "acme-co"}),
                })
            })
        }
    }

    fn state_with(fake: Arc<Fake>) -> BillingEvidenceScanHttpState {
        BillingEvidenceScanHttpState::new(vec![BillingEvidenceScanHttpTarget {
            host: "holding.erpxbrowser.test:3102".into(),
            holding_slug: "acme".into(),
            origin: "http://127.0.0.1:3102".into(),
            backend: fake,
        }])
        .unwrap()
    }

    fn headers(origin: Option<&str>, content_type: Option<&str>) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("host", "holding.erpxbrowser.test:3102".parse().unwrap());
        if let Some(origin) = origin {
            headers.insert("origin", origin.parse().unwrap());
        }
        if let Some(content_type) = content_type {
            headers.insert("content-type", content_type.parse().unwrap());
        }
        headers
    }

    fn json_headers() -> HeaderMap {
        headers(Some("http://127.0.0.1:3102"), Some("application/json"))
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    #[test]
    fn drain_forwards_limit_and_returns_processed() {
        let fake = Arc::new(Fake::default());
        let state = state_with(fake.clone());
        let response = block_on(state.drain(
            &json_headers(),
            "acme",
            None,
            br#"{"limit":10,"offlineMigration":true}"#,
        ));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["drain:acme:10:true"]
        );
    }

    #[test]
    fn empty_body_uses_retained_defaults_and_zero_is_empty_drain() {
        let fake = Arc::new(Fake { processed: 0, ..Fake::default() });
        let state = state_with(fake.clone());
        let response = block_on(state.drain(&json_headers(), "acme", None, b""));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            [format!("drain:acme:{DEFAULT_DRAIN_LIMIT}:false")]
        );
    }

    #[test]
    fn backend_forbidden_maps_to_403_and_bad_origin_is_denied() {
        let fake = Arc::new(Fake {
            error: Mutex::new(Some(BusinessError::new(
                FailureKind::Forbidden,
                "FORBIDDEN",
                "Platform billing write permission required.",
            ))),
            ..Fake::default()
        });
        let state = state_with(fake.clone());
        let denied = block_on(state.drain(&json_headers(), "acme", None, b"{}"));
        assert_eq!(denied.status(), StatusCode::FORBIDDEN);
        let bad_origin = block_on(state.drain(
            &headers(Some("https://evil.example"), Some("application/json")),
            "acme",
            None,
            b"{}",
        ));
        assert_eq!(bad_origin.status(), StatusCode::FORBIDDEN);
        // Origin denial happens before the backend (auth) is reached.
        assert_eq!(fake.seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn malformed_inputs_are_422_before_backend() {
        let fake = Arc::new(Fake::default());
        let state = state_with(fake.clone());
        let bodies: [&[u8]; 6] = [
            br#"{"limit":0}"#,
            br#"{"limit":101}"#,
            br#"{"limit":1.5}"#,
            br#"{"limit":"10"}"#,
            br#"{"unknown":1}"#,
            br#"not-json"#,
        ];
        for body in bodies {
            let response = block_on(state.drain(&json_headers(), "acme", None, body));
            assert_eq!(
                response.status(),
                StatusCode::UNPROCESSABLE_ENTITY,
                "body: {}",
                String::from_utf8_lossy(body)
            );
        }
        let queried = block_on(state.drain(&json_headers(), "acme", Some("limit=10"), b"{}"));
        assert_eq!(queried.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let wrong_type = block_on(state.drain(
            &headers(Some("http://127.0.0.1:3102"), Some("text/plain")),
            "acme",
            None,
            b"{}",
        ));
        assert_eq!(wrong_type.status(), StatusCode::UNPROCESSABLE_ENTITY);
        assert!(fake.seen.lock().unwrap().is_empty());
    }

    #[test]
    fn unknown_target_is_404() {
        let state = state_with(Arc::new(Fake::default()));
        let response = block_on(state.drain(&json_headers(), "other", None, b"{}"));
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
