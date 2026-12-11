//! Owner-local HTTP ingress for native Billing evidence upload/download.
//!
//! Transport facts only: registered Host/Holding target, exact origin,
//! Idempotency-Key (upload), bounded raw body, `x-filename`, content type.
//! Session/authority/serializable Control unit and the byte store are
//! composition backend responsibilities (nearest pattern:
//! `admin_command_http.rs` / `access_event_http.rs`).
use crate::domain::command::request_invalid;
use crate::domain::evidence_transfer::{
    ALLOWED_MIMES, DownloadEvidence, MAX_EVIDENCE_BYTES, UploadEvidence, file_too_large,
    invalid_file,
};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::Body, body::to_bytes, header, get, post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use serde_json::{Value, json};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

pub type BillingEvidenceTransferHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct BillingEvidenceUploadHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub command: UploadEvidence,
    pub headers: &'a HeaderMap,
}

#[derive(Clone, Debug)]
pub struct BillingEvidenceUploadHttpResponse {
    pub id: String,
    pub state: String,
    pub http_status: u16,
    pub context: Value,
}

pub struct BillingEvidenceDownloadHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub command: DownloadEvidence,
    pub headers: &'a HeaderMap,
}

#[derive(Clone, Debug)]
pub struct BillingEvidenceDownloadHttpResponse {
    pub bytes: Vec<u8>,
    pub mime: String,
    pub filename: String,
}

pub trait BillingEvidenceTransferHttpBackend: Send + Sync {
    fn upload<'a>(
        &'a self,
        request: BillingEvidenceUploadHttpRequest<'a>,
    ) -> BillingEvidenceTransferHttpFuture<'a, BillingEvidenceUploadHttpResponse>;
    fn download<'a>(
        &'a self,
        request: BillingEvidenceDownloadHttpRequest<'a>,
    ) -> BillingEvidenceTransferHttpFuture<'a, BillingEvidenceDownloadHttpResponse>;
}

pub struct BillingEvidenceTransferHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn BillingEvidenceTransferHttpBackend>,
}

pub struct BillingEvidenceTransferHttpState {
    targets: BTreeMap<(String, String), BillingEvidenceTransferHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a BillingEvidenceTransferHttpTarget,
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

fn key_required() -> BusinessError {
    BusinessError::invalid("KEY_REQUIRED", "Upload command key required.")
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
    let status = match error.code {
        "EVIDENCE_NOT_AVAILABLE" => StatusCode::LOCKED,
        "FILE_TOO_LARGE" => StatusCode::PAYLOAD_TOO_LARGE,
        _ => match error.kind {
            FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY,
            FailureKind::Unauthenticated => StatusCode::UNAUTHORIZED,
            FailureKind::Forbidden => StatusCode::FORBIDDEN,
            FailureKind::NotFound => StatusCode::NOT_FOUND,
            FailureKind::Conflict => StatusCode::CONFLICT,
            FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
        },
    };
    json_response(
        status,
        json!({"error": {"code": error.code, "message": error.message}}),
    )
}

/// Percent-decode the retained `x-filename` header (`decodeURIComponent`).
fn percent_decode(value: &str) -> Result<String, BusinessError> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(request_invalid());
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).map_err(|_| request_invalid())?;
            let byte = u8::from_str_radix(hex, 16).map_err(|_| request_invalid())?;
            out.push(byte);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| request_invalid())
}

fn content_disposition(filename: &str) -> String {
    let mut encoded = String::with_capacity(filename.len());
    for byte in filename.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("attachment; filename*=UTF-8''{encoded}")
}

impl BillingEvidenceTransferHttpState {
    pub fn new(targets: Vec<BillingEvidenceTransferHttpTarget>) -> Result<Self, BusinessError> {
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
                    "BILLING_EVIDENCE_HTTP_CONFIGURATION_INVALID",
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

    pub async fn upload(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self.upload_inner(headers, holding_slug, query, body).await {
            Ok(response) => response,
            Err(error) => error_response(error),
        }
    }

    async fn upload_inner(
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
        let key = unique_header(headers, "idempotency-key")?
            .filter(|value| !value.is_empty())
            .ok_or_else(key_required)?;
        if !(8..=180).contains(&key.len())
            || !key.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'.' | b'-')
            })
        {
            return Err(key_required());
        }
        let mime = unique_header(headers, "content-type")?
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        let filename_raw = unique_header(headers, "x-filename")?.unwrap_or("evidence");
        let filename = percent_decode(filename_raw)?;
        if !ALLOWED_MIMES.contains(&mime.as_str()) || filename.chars().count() > 200 {
            return Err(invalid_file("Use a PDF, PNG or JPEG up to 10 MiB."));
        }
        if body.len() > MAX_EVIDENCE_BYTES {
            return Err(file_too_large());
        }
        let command = UploadEvidence {
            key: CommandKey::new(key)?,
            mime,
            filename,
            bytes: body.to_vec(),
        };
        command.validate()?;
        let response = target
            .target
            .backend
            .upload(BillingEvidenceUploadHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                command,
                headers,
            })
            .await?;
        let status = StatusCode::from_u16(response.http_status)
            .map_err(|_| request_invalid())?;
        Ok(json_response(
            status,
            json!({
                "data": {"id": response.id, "state": response.state},
                "context": response.context,
            }),
        ))
    }

    pub async fn download(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        evidence_id: &str,
        query: Option<&str>,
    ) -> Response {
        match self.download_inner(headers, holding_slug, evidence_id, query).await {
            Ok(response) => response,
            Err(error) => error_response(error),
        }
    }

    async fn download_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        evidence_id: &str,
        query: Option<&str>,
    ) -> Result<Response, BusinessError> {
        if query.is_some() {
            return Err(request_invalid());
        }
        let target = self.target(headers, holding_slug)?;
        let command = DownloadEvidence {
            evidence_id: evidence_id.to_owned(),
        };
        command.validate()?;
        let response = target
            .target
            .backend
            .download(BillingEvidenceDownloadHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                command,
                headers,
            })
            .await?;
        let mut http = Response::new(Body::from(response.bytes));
        *http.status_mut() = StatusCode::OK;
        if let Ok(value) = HeaderValue::from_str(&response.mime) {
            http.headers_mut().insert(header::CONTENT_TYPE, value);
        }
        if let Ok(value) = HeaderValue::from_str(&content_disposition(&response.filename)) {
            http.headers_mut()
                .insert(header::CONTENT_DISPOSITION, value);
        }
        Ok(secured(http))
    }
}

async fn upload_handler(
    State(state): State<Arc<BillingEvidenceTransferHttpState>>,
    Path(holding_slug): Path<String>,
    request: Request,
) -> Response {
    let query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    let body = match to_bytes(request.into_body(), MAX_EVIDENCE_BYTES + 1).await {
        Ok(body) => body,
        Err(_) => return error_response(file_too_large()),
    };
    state.upload(&headers, &holding_slug, query.as_deref(), &body).await
}

async fn download_handler(
    State(state): State<Arc<BillingEvidenceTransferHttpState>>,
    Path((holding_slug, evidence_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    state
        .download(&headers, &holding_slug, &evidence_id, query.as_deref())
        .await
}

pub fn billing_evidence_transfer_router(
    targets: Vec<BillingEvidenceTransferHttpTarget>,
) -> Result<Router, BusinessError> {
    let state = Arc::new(BillingEvidenceTransferHttpState::new(targets)?);
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/billing/evidence",
            post(upload_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/billing/evidence/{evidence_id}",
            get(download_handler),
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

    impl BillingEvidenceTransferHttpBackend for Fake {
        fn upload<'a>(
            &'a self,
            request: BillingEvidenceUploadHttpRequest<'a>,
        ) -> BillingEvidenceTransferHttpFuture<'a, BillingEvidenceUploadHttpResponse> {
            Box::pin(async move {
                self.seen.lock().unwrap().push(format!(
                    "upload:{}:{}:{}",
                    request.holding_slug,
                    request.command.mime,
                    request.command.filename
                ));
                Ok(BillingEvidenceUploadHttpResponse {
                    id: "ev-1".into(),
                    state: "quarantined".into(),
                    http_status: 202,
                    context: json!({"companyId": "acme-co"}),
                })
            })
        }
        fn download<'a>(
            &'a self,
            request: BillingEvidenceDownloadHttpRequest<'a>,
        ) -> BillingEvidenceTransferHttpFuture<'a, BillingEvidenceDownloadHttpResponse> {
            Box::pin(async move {
                self.seen.lock().unwrap().push(format!(
                    "download:{}:{}",
                    request.holding_slug, request.command.evidence_id
                ));
                Ok(BillingEvidenceDownloadHttpResponse {
                    bytes: vec![1, 2, 3],
                    mime: "application/pdf".into(),
                    filename: "my invoice.pdf".into(),
                })
            })
        }
    }

    fn state() -> (BillingEvidenceTransferHttpState, Arc<Fake>) {
        let fake = Arc::new(Fake { seen: Mutex::new(Vec::new()) });
        let state = BillingEvidenceTransferHttpState::new(vec![BillingEvidenceTransferHttpTarget {
            host: "holding.erpxbrowser.test:3102".into(),
            holding_slug: "acme".into(),
            origin: "http://127.0.0.1:3102".into(),
            backend: fake.clone(),
        }])
        .unwrap();
        (state, fake)
    }

    fn headers(origin: Option<&str>, key: Option<&str>, mime: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("host", "holding.erpxbrowser.test:3102".parse().unwrap());
        if let Some(origin) = origin {
            headers.insert("origin", origin.parse().unwrap());
        }
        if let Some(key) = key {
            headers.insert("idempotency-key", key.parse().unwrap());
        }
        headers.insert("content-type", mime.parse().unwrap());
        headers
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    #[test]
    fn upload_forwards_decoded_filename_and_returns_202() {
        let (state, fake) = state();
        let mut h = headers(Some("http://127.0.0.1:3102"), Some("billing:evidence:1"), "application/pdf");
        h.insert("x-filename", "my%20invoice.pdf".parse().unwrap());
        let response = block_on(state.upload(&h, "acme", None, &[1, 2, 3]));
        assert_eq!(response.status(), StatusCode::ACCEPTED);
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["upload:acme:application/pdf:my invoice.pdf"]
        );
    }

    #[test]
    fn upload_rejects_bad_key_mime_and_origin() {
        let (state, fake) = state();
        let no_key = headers(Some("http://127.0.0.1:3102"), None, "application/pdf");
        assert_eq!(
            block_on(state.upload(&no_key, "acme", None, &[1])).status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let bad_mime = headers(Some("http://127.0.0.1:3102"), Some("billing:evidence:1"), "image/gif");
        assert_eq!(
            block_on(state.upload(&bad_mime, "acme", None, &[1])).status(),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        let bad_origin = headers(Some("https://evil.example"), Some("billing:evidence:1"), "application/pdf");
        assert_eq!(
            block_on(state.upload(&bad_origin, "acme", None, &[1])).status(),
            StatusCode::FORBIDDEN
        );
        assert!(fake.seen.lock().unwrap().is_empty());
    }

    #[test]
    fn download_sets_attachment_headers() {
        let (state, fake) = state();
        let h = headers(Some("http://127.0.0.1:3102"), None, "application/pdf");
        let response = block_on(state.download(&h, "acme", "ev-1", None));
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get("content-disposition").unwrap(),
            "attachment; filename*=UTF-8''my%20invoice.pdf"
        );
        assert_eq!(
            response.headers().get("cache-control").unwrap(),
            "private, no-store"
        );
        assert_eq!(
            fake.seen.lock().unwrap().as_slice(),
            ["download:acme:ev-1"]
        );
    }

    #[test]
    fn unknown_target_is_404_and_oversize_is_413() {
        let (state, _fake) = state();
        let h = headers(Some("http://127.0.0.1:3102"), Some("billing:evidence:1"), "application/pdf");
        assert_eq!(
            block_on(state.upload(&h, "other", None, &[1])).status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            block_on(state.download(&h, "other", "ev-1", None)).status(),
            StatusCode::NOT_FOUND
        );
        let big = vec![0u8; MAX_EVIDENCE_BYTES + 1];
        assert_eq!(
            block_on(state.upload(&h, "acme", None, &big)).status(),
            StatusCode::PAYLOAD_TOO_LARGE
        );
    }
}
