//! Owner-local backend for `billing_evidence_transfer_router`.
//!
//! The HTTP ingress owns transport facts only; this adapter owns the
//! composition binding: session resolution, the serializable Control unit
//! over the existing `PgBillingEvidenceTransfer` repository, the object
//! byte store, scanner readiness gates and content detection.
//!
//! Binding map for the lead:
//! - `session`: platform session verification -> [`BillingEvidenceSessionPort`]
//!   (cookie/header facts in, `BillingActor` + target Holding out).
//! - `pool`: `DatabasePool` for the Control database; each command runs in
//!   one serializable `PgUnitOfWork::run_once` unit (upload has an external
//!   byte-store effect, so the callback must never replay).
//! - `byte_store`: durable platform file store implementing
//!   `EvidenceByteStore`; [`InMemoryEvidenceByteStore`] is for tests only.
//! - `scanner` / `intake`: malware-scanner readiness plus read-only/freeze
//!   switches and content detection behind `EvidenceIntakePorts`.
//!
//! Every default is fail-closed: [`BillingEvidenceTransferBackend::fail_closed`]
//! resolves no session, opens no unit of work and accepts no bytes, so an
//! unbound target answers 503 instead of silently succeeding.
use crate::adapters::evidence_transfer_http::{
    BillingEvidenceDownloadHttpRequest, BillingEvidenceDownloadHttpResponse,
    BillingEvidenceTransferHttpBackend, BillingEvidenceTransferHttpFuture,
    BillingEvidenceUploadHttpRequest, BillingEvidenceUploadHttpResponse,
};
use crate::adapters::evidence_transfer_postgres::PgBillingEvidenceTransfer;
use crate::application::BillingFuture;
use crate::application::evidence_transfer::{
    EvidenceByteStore, EvidenceIntakePorts, FailClosedEvidenceIntake, UnavailableEvidenceByteStore,
    download_evidence, upload_evidence,
};
use crate::domain::actor::BillingActor;
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind, HoldingId, TimestampMillis};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

fn backend_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "BILLING_EVIDENCE_BACKEND_UNAVAILABLE",
        "The native Billing evidence backend is unavailable.",
    )
}

fn session_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "BILLING_EVIDENCE_SESSION_UNAVAILABLE",
        "The native Billing evidence session is unavailable.",
    )
}

fn persistence(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => backend_unavailable(),
    }
}

fn now_millis() -> TimestampMillis {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0);
    TimestampMillis::new(millis)
}

/// Session port: composition verifies the platform session from the request
/// headers and returns the current Billing actor for the exact target
/// Holding. The fail-closed default resolves nobody (503).
pub trait BillingEvidenceSessionPort: Send + Sync {
    fn actor<'a>(
        &'a self,
        headers: &'a HeaderMap,
        target: &'a HoldingId,
    ) -> BillingEvidenceTransferHttpFuture<'a, BillingActor>;
}

/// Fail-closed session port used until composition binds session verification.
pub struct FailClosedBillingEvidenceSessionPort;

impl BillingEvidenceSessionPort for FailClosedBillingEvidenceSessionPort {
    fn actor<'a>(
        &'a self,
        _headers: &'a HeaderMap,
        _target: &'a HoldingId,
    ) -> BillingEvidenceTransferHttpFuture<'a, BillingActor> {
        Box::pin(async { Err(session_unavailable()) })
    }
}

/// Scanner port: composition reports whether the malware scanner is healthy
/// with current signatures. The fail-closed default is never ready, which
/// the application maps to `ATTACHMENT_SCANNER_UNAVAILABLE` (503).
pub trait BillingEvidenceScannerPort: Send + Sync {
    fn ready<'a>(&'a self) -> BillingFuture<'a, bool, BusinessError>;
}

/// Fail-closed scanner port used until composition binds the scanner service.
pub struct FailClosedBillingEvidenceScannerPort;

impl BillingEvidenceScannerPort for FailClosedBillingEvidenceScannerPort {
    fn ready<'a>(&'a self) -> BillingFuture<'a, bool, BusinessError> {
        Box::pin(async { Ok(false) })
    }
}

/// `EvidenceIntakePorts` assembled from the bound scanner port, the
/// read-only/freeze switches, and one content-detection function.
pub struct BillingEvidenceIntake {
    scanner: Arc<dyn BillingEvidenceScannerPort>,
    read_only: bool,
    uploads_frozen: bool,
    detect: Arc<dyn Fn(&[u8], &str) -> Option<String> + Send + Sync>,
}

impl BillingEvidenceIntake {
    pub fn new(
        scanner: Arc<dyn BillingEvidenceScannerPort>,
        read_only: bool,
        uploads_frozen: bool,
        detect: Arc<dyn Fn(&[u8], &str) -> Option<String> + Send + Sync>,
    ) -> Self {
        Self {
            scanner,
            read_only,
            uploads_frozen,
            detect,
        }
    }

    /// Fail-closed intake: scanner never ready, detection never matches.
    pub fn fail_closed() -> Self {
        Self::new(
            Arc::new(FailClosedBillingEvidenceScannerPort),
            true,
            false,
            Arc::new(|_, _| None),
        )
    }
}

impl EvidenceIntakePorts for BillingEvidenceIntake {
    fn read_only(&self) -> bool {
        self.read_only
    }
    fn uploads_frozen(&self) -> bool {
        self.uploads_frozen
    }
    fn scanner_ready<'a>(&'a self) -> BillingFuture<'a, bool, BusinessError> {
        self.scanner.ready()
    }
    fn detect(&self, bytes: &[u8], mime: &str) -> Option<String> {
        (self.detect)(bytes, mime)
    }
}

struct StoredObject {
    bytes: Vec<u8>,
    sha256: String,
}

/// In-memory byte store for tests and local wiring checks. `put_if_absent`
/// is create-only: a second put to an existing key returns `false` and the
/// application then compares `head_sha`, mirroring the retained
/// `etagDoesNotMatch: "*"` semantics. Bytes are copied in and out.
#[derive(Default)]
pub struct InMemoryEvidenceByteStore {
    objects: Mutex<HashMap<String, StoredObject>>,
}

impl InMemoryEvidenceByteStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Stored object count, for test assertions only.
    pub fn len(&self) -> usize {
        self.objects.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl EvidenceByteStore for InMemoryEvidenceByteStore {
    fn get<'a>(&'a self, key: &'a str) -> BillingFuture<'a, Option<Vec<u8>>, BusinessError> {
        let result = Ok(self
            .objects
            .lock()
            .unwrap()
            .get(key)
            .map(|object| object.bytes.clone()));
        Box::pin(async move { result })
    }

    fn head_sha<'a>(&'a self, key: &'a str) -> BillingFuture<'a, Option<String>, BusinessError> {
        let result = Ok(self
            .objects
            .lock()
            .unwrap()
            .get(key)
            .map(|object| object.sha256.clone()));
        Box::pin(async move { result })
    }

    fn put_if_absent<'a>(
        &'a self,
        key: &'a str,
        bytes: &'a [u8],
        _mime: &'a str,
        sha: &'a str,
    ) -> BillingFuture<'a, bool, BusinessError> {
        let mut objects = self.objects.lock().unwrap();
        if objects.contains_key(key) {
            return Box::pin(async move { Ok(false) });
        }
        objects.insert(
            key.to_owned(),
            StoredObject {
                bytes: bytes.to_vec(),
                sha256: sha.to_owned(),
            },
        );
        Box::pin(async move { Ok(true) })
    }
}

static ACCESS_EVENT_SEQUENCE: AtomicU64 = AtomicU64::new(0);

fn access_event_id(evidence_id: &str, now: TimestampMillis) -> String {
    let sequence = ACCESS_EVENT_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("billing-evidence-access-{evidence_id}-{}-{sequence}", now.get())
}

/// Owner-local backend bound to one registered Holding target. The HTTP
/// target supplies host/slug/origin; this struct supplies the Holding id
/// the slug was registered for plus every non-transport port.
pub struct BillingEvidenceTransferBackend {
    holding_id: HoldingId,
    session: Arc<dyn BillingEvidenceSessionPort>,
    unit_of_work: Option<PgUnitOfWork>,
    byte_store: Arc<dyn EvidenceByteStore>,
    intake: Arc<dyn EvidenceIntakePorts>,
    clock: Arc<dyn Fn() -> TimestampMillis + Send + Sync>,
}

impl BillingEvidenceTransferBackend {
    pub fn new(
        holding_id: HoldingId,
        pool: DatabasePool,
        session: Arc<dyn BillingEvidenceSessionPort>,
        byte_store: Arc<dyn EvidenceByteStore>,
        intake: Arc<dyn EvidenceIntakePorts>,
    ) -> Self {
        Self {
            holding_id,
            session,
            unit_of_work: Some(PgUnitOfWork::new(pool)),
            byte_store,
            intake,
            clock: Arc::new(now_millis),
        }
    }

    /// Fail-closed backend: no session, no unit of work, no byte store, no
    /// scanner. Every command answers 503 until composition binds the ports.
    pub fn fail_closed(holding_id: HoldingId) -> Self {
        Self {
            holding_id,
            session: Arc::new(FailClosedBillingEvidenceSessionPort),
            unit_of_work: None,
            byte_store: Arc::new(UnavailableEvidenceByteStore),
            intake: Arc::new(FailClosedEvidenceIntake),
            clock: Arc::new(now_millis),
        }
    }

    pub fn with_clock(
        mut self,
        clock: Arc<dyn Fn() -> TimestampMillis + Send + Sync>,
    ) -> Self {
        self.clock = clock;
        self
    }

    fn unit_of_work(&self) -> Result<&PgUnitOfWork, BusinessError> {
        self.unit_of_work.as_ref().ok_or_else(backend_unavailable)
    }
}

impl BillingEvidenceTransferHttpBackend for BillingEvidenceTransferBackend {
    fn upload<'a>(
        &'a self,
        request: BillingEvidenceUploadHttpRequest<'a>,
    ) -> BillingEvidenceTransferHttpFuture<'a, BillingEvidenceUploadHttpResponse> {
        Box::pin(async move {
            let actor = self
                .session
                .actor(request.headers, &self.holding_id)
                .await?;
            let unit = self.unit_of_work()?.clone();
            let holding = self.holding_id.clone();
            let store = self.byte_store.clone();
            let intake = self.intake.clone();
            let command = request.command;
            let now = (self.clock)();
            let actor_for_unit = actor.clone();
            let outcome = unit
                .run_once::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let store = store.clone();
                    let intake = intake.clone();
                    let holding = holding.clone();
                    let actor = actor_for_unit.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        let mut repository = PgBillingEvidenceTransfer::new(connection);
                        upload_evidence(
                            &mut repository,
                            store.as_ref(),
                            intake.as_ref(),
                            &actor,
                            &holding,
                            &command,
                            now,
                        )
                        .await
                    })
                })
                .await
                .map_err(persistence)?;
            let context = serde_json::to_value(actor.context(&self.holding_id))
                .map_err(|_| backend_unavailable())?;
            Ok(BillingEvidenceUploadHttpResponse {
                id: outcome.id().to_owned(),
                state: outcome.state().to_owned(),
                http_status: outcome.http_status(),
                context,
            })
        })
    }

    fn download<'a>(
        &'a self,
        request: BillingEvidenceDownloadHttpRequest<'a>,
    ) -> BillingEvidenceTransferHttpFuture<'a, BillingEvidenceDownloadHttpResponse> {
        Box::pin(async move {
            let actor = self
                .session
                .actor(request.headers, &self.holding_id)
                .await?;
            let unit = self.unit_of_work()?.clone();
            let holding = self.holding_id.clone();
            let store = self.byte_store.clone();
            let command = request.command;
            let now = (self.clock)();
            let event_id = access_event_id(&command.evidence_id, now);
            let downloaded = unit
                .run_once::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let store = store.clone();
                    let holding = holding.clone();
                    let actor = actor.clone();
                    let command = command.clone();
                    let event_id = event_id.clone();
                    Box::pin(async move {
                        let mut repository = PgBillingEvidenceTransfer::new(connection);
                        download_evidence(
                            &mut repository,
                            store.as_ref(),
                            &actor,
                            &holding,
                            &command,
                            &event_id,
                            now,
                        )
                        .await
                    })
                })
                .await
                .map_err(persistence)?;
            Ok(BillingEvidenceDownloadHttpResponse {
                bytes: downloaded.bytes,
                mime: downloaded.mime,
                filename: downloaded.filename,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::evidence_transfer_http::BillingEvidenceTransferHttpState;
    use crate::domain::evidence_transfer::{DownloadEvidence, UploadEvidence};
    use erpx_platform_runtime_server::public::http_support::StatusCode;
    use erpx_platform_shared_server::public::{AssignmentId, CommandKey, UserId};

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    fn holding() -> HoldingId {
        HoldingId::new("h001").unwrap()
    }

    fn headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("host", "holding.erpxbrowser.test:3102".parse().unwrap());
        headers
    }

    fn upload_request<'a>(headers: &'a HeaderMap) -> BillingEvidenceUploadHttpRequest<'a> {
        BillingEvidenceUploadHttpRequest {
            host: "holding.erpxbrowser.test:3102",
            holding_slug: "acme",
            command: UploadEvidence {
                key: CommandKey::new("billing:evidence:1").unwrap(),
                mime: "application/pdf".into(),
                filename: "a.pdf".into(),
                bytes: vec![1, 2, 3],
            },
            headers,
        }
    }

    fn download_request<'a>(headers: &'a HeaderMap) -> BillingEvidenceDownloadHttpRequest<'a> {
        BillingEvidenceDownloadHttpRequest {
            host: "holding.erpxbrowser.test:3102",
            holding_slug: "acme",
            command: DownloadEvidence {
                evidence_id: "ev-1".into(),
            },
            headers,
        }
    }

    struct FixedSession;

    impl BillingEvidenceSessionPort for FixedSession {
        fn actor<'a>(
            &'a self,
            _headers: &'a HeaderMap,
            _target: &'a HoldingId,
        ) -> BillingEvidenceTransferHttpFuture<'a, BillingActor> {
            Box::pin(async move {
                Ok(BillingActor {
                    user_id: UserId::new("u-admin").unwrap(),
                    assignment_id: AssignmentId::new("a-1").unwrap(),
                    holding_id: Some(holding()),
                    platform: true,
                    role: "platform_admin".into(),
                    expires_at: None,
                })
            })
        }
    }

    #[test]
    fn fail_closed_backend_denies_upload_and_download_with_503() {
        let backend = BillingEvidenceTransferBackend::fail_closed(holding());
        let headers = headers();
        let upload = block_on(backend.upload(upload_request(&headers))).unwrap_err();
        assert_eq!(upload.code, "BILLING_EVIDENCE_SESSION_UNAVAILABLE");
        assert_eq!(upload.kind, FailureKind::Unavailable);
        let download = block_on(backend.download(download_request(&headers))).unwrap_err();
        assert_eq!(download.code, "BILLING_EVIDENCE_SESSION_UNAVAILABLE");
        assert_eq!(download.kind, FailureKind::Unavailable);
    }

    #[test]
    fn resolved_session_without_unit_of_work_still_fails_closed() {
        let mut backend = BillingEvidenceTransferBackend::fail_closed(holding());
        backend.session = Arc::new(FixedSession);
        let headers = headers();
        let upload = block_on(backend.upload(upload_request(&headers))).unwrap_err();
        assert_eq!(upload.code, "BILLING_EVIDENCE_BACKEND_UNAVAILABLE");
        assert_eq!(upload.kind, FailureKind::Unavailable);
        let download = block_on(backend.download(download_request(&headers))).unwrap_err();
        assert_eq!(download.code, "BILLING_EVIDENCE_BACKEND_UNAVAILABLE");
    }

    #[test]
    fn fail_closed_backend_answers_503_through_http_state() {
        use crate::adapters::evidence_transfer_http::BillingEvidenceTransferHttpTarget;
        let state = BillingEvidenceTransferHttpState::new(vec![BillingEvidenceTransferHttpTarget {
            host: "holding.erpxbrowser.test:3102".into(),
            holding_slug: "acme".into(),
            origin: "http://127.0.0.1:3102".into(),
            backend: Arc::new(BillingEvidenceTransferBackend::fail_closed(holding())),
        }])
        .unwrap();
        let mut h = headers();
        h.insert("origin", "http://127.0.0.1:3102".parse().unwrap());
        h.insert("idempotency-key", "billing:evidence:1".parse().unwrap());
        h.insert("content-type", "application/pdf".parse().unwrap());
        let upload = block_on(state.upload(&h, "acme", None, &[1, 2, 3]));
        assert_eq!(upload.status(), StatusCode::SERVICE_UNAVAILABLE);
        let download = block_on(state.download(&h, "acme", "ev-1", None));
        assert_eq!(download.status(), StatusCode::SERVICE_UNAVAILABLE);
    }

    #[test]
    fn in_memory_byte_store_is_create_only_and_round_trips() {
        let store = InMemoryEvidenceByteStore::new();
        assert!(store.is_empty());
        assert!(block_on(store.put_if_absent("k", &[9, 8], "application/pdf", "sha9")).unwrap());
        assert!(!block_on(store.put_if_absent("k", &[1], "application/pdf", "sha1")).unwrap());
        assert_eq!(block_on(store.get("k")).unwrap(), Some(vec![9, 8]));
        assert_eq!(block_on(store.head_sha("k")).unwrap().as_deref(), Some("sha9"));
        assert_eq!(block_on(store.get("missing")).unwrap(), None);
        assert_eq!(block_on(store.head_sha("missing")).unwrap(), None);
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn fail_closed_scanner_and_intake_never_ready() {
        let scanner = FailClosedBillingEvidenceScannerPort;
        assert!(!block_on(scanner.ready()).unwrap());
        let intake = BillingEvidenceIntake::fail_closed();
        assert!(intake.read_only());
        assert!(!intake.uploads_frozen());
        assert!(!block_on(intake.scanner_ready()).unwrap());
        assert_eq!(intake.detect(&[1, 2, 3], "application/pdf"), None);
    }

    #[test]
    fn intake_delegates_to_bound_scanner_and_detect() {
        struct ReadyScanner;
        impl BillingEvidenceScannerPort for ReadyScanner {
            fn ready<'a>(&'a self) -> BillingFuture<'a, bool, BusinessError> {
                Box::pin(async move { Ok(true) })
            }
        }
        let intake = BillingEvidenceIntake::new(
            Arc::new(ReadyScanner),
            false,
            true,
            Arc::new(|bytes: &[u8], mime: &str| {
                (bytes == [1, 2, 3]).then(|| mime.to_owned())
            }),
        );
        assert!(!intake.read_only());
        assert!(intake.uploads_frozen());
        assert!(block_on(intake.scanner_ready()).unwrap());
        assert_eq!(
            intake.detect(&[1, 2, 3], "application/pdf"),
            Some("application/pdf".into())
        );
        assert_eq!(intake.detect(&[9], "application/pdf"), None);
    }

    #[test]
    fn fail_closed_session_port_is_unavailable_kind() {
        let port = FailClosedBillingEvidenceSessionPort;
        let target = holding();
        let err = block_on(port.actor(&headers(), &target)).unwrap_err();
        assert_eq!(err.kind, FailureKind::Unavailable);
        assert_eq!(err.code, "BILLING_EVIDENCE_SESSION_UNAVAILABLE");
    }
}
