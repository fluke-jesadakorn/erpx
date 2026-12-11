//! Owner-local router backend for `customer_portal_attachments_http_router`.
//!
//! Binding map for the lead (composition mounts one target per Holding):
//! - `session`: the platform customer-portal session verification behind
//!   [`PortalAttachmentSessionPort`] (cookie/headers + exact Host/Holding
//!   slug in, verified [`PortalAttachmentActor`] out). The default
//!   [`FailClosedPortalAttachmentSessionPort`] resolves nobody, so an
//!   unbound target answers `CUSTOMER_PORTAL_SESSION_INVALID` (401) on
//!   every route and never touches the repository or the file store.
//! - `repository`: `PgPortalAttachmentRepository::from_database_pool` over
//!   that Holding's database pool. Wrap it with the portal purchase
//!   entitlement (`history`) before exposing rows, as the retired TS did.
//! - `files`: `ObjectReaderPortalAttachmentFiles` over the Holding
//!   FileStore read, or [`UnavailablePortalAttachmentFiles`] until bound.
//!
//! `shared_preview` and the preview-only `evidence_content` run the
//! application shared-preview use case (preview row, then bytes, then the
//! access event). The set/link/upload command routes have no application
//! port in this owner yet: after session verification they fail closed
//! with `CUSTOMER_PORTAL_ATTACHMENT_BACKEND_UNAVAILABLE` (503) instead of
//! faking a Files write. Binding Files command ports for those routes is
//! the remaining lead mount step; the preview reads are fully wired.
use crate::adapters::portal_attachments_http::{
    CustomerPortalAttachmentsBackend, CustomerPortalAttachmentsFuture, PortalAttachmentContent,
};
use crate::application::portal_attachments::{
    PortalAttachmentActor, PortalAttachmentFiles, PortalAttachmentRepository,
    portal_attachment_shared_preview,
};
use crate::domain::portal::session_invalid;
use crate::domain::portal_attachments::{PortalCreateSetBody, PortalReserveFileBody};
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Stable error code for routes whose Files command port is not yet bound.
pub const CUSTOMER_PORTAL_ATTACHMENT_BACKEND_UNAVAILABLE_CODE: &str =
    "CUSTOMER_PORTAL_ATTACHMENT_BACKEND_UNAVAILABLE";

fn backend_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        CUSTOMER_PORTAL_ATTACHMENT_BACKEND_UNAVAILABLE_CODE,
        "The customer file backend is unavailable.",
    )
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}

/// Session port: composition verifies the external customer session from
/// the request headers for the exact registered Host/Holding target and
/// returns the verified actor. It must never accept caller-supplied
/// identity fields.
pub trait PortalAttachmentSessionPort: Send + Sync {
    fn actor<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> CustomerPortalAttachmentsFuture<'a, PortalAttachmentActor>;
}

/// Fail-closed session port used until composition binds session
/// verification: resolves nobody (`CUSTOMER_PORTAL_SESSION_INVALID`).
#[derive(Clone, Copy, Debug, Default)]
pub struct FailClosedPortalAttachmentSessionPort;

impl PortalAttachmentSessionPort for FailClosedPortalAttachmentSessionPort {
    fn actor<'a>(
        &'a self,
        _host: &'a str,
        _holding_slug: &'a str,
        _headers: &'a HeaderMap,
    ) -> CustomerPortalAttachmentsFuture<'a, PortalAttachmentActor> {
        Box::pin(async move { Err(session_invalid()) })
    }
}

/// Owner-local [`CustomerPortalAttachmentsBackend`] bound to the
/// repository, file store and session port composition supplies.
/// Construction opens no connection and verifies no session.
pub struct PgCustomerPortalAttachmentsBackend {
    repository: Option<Arc<dyn PortalAttachmentRepository>>,
    files: Option<Arc<dyn PortalAttachmentFiles>>,
    session: Arc<dyn PortalAttachmentSessionPort>,
    clock: Arc<dyn Fn() -> i64 + Send + Sync>,
    sequence: AtomicU64,
}

impl PgCustomerPortalAttachmentsBackend {
    pub fn new<R, F>(
        repository: Arc<R>,
        files: Arc<F>,
        session: Arc<dyn PortalAttachmentSessionPort>,
    ) -> Self
    where
        R: PortalAttachmentRepository + 'static,
        F: PortalAttachmentFiles + 'static,
    {
        Self {
            repository: Some(repository),
            files: Some(files),
            session,
            clock: Arc::new(now_millis),
            sequence: AtomicU64::new(0),
        }
    }

    /// Fail-closed backend: the default session resolves nobody, so every
    /// route answers 401 before any repository or file-store touch.
    pub fn fail_closed() -> Self {
        Self {
            repository: None,
            files: None,
            session: Arc::new(FailClosedPortalAttachmentSessionPort),
            clock: Arc::new(now_millis),
            sequence: AtomicU64::new(0),
        }
    }

    fn next_identifier(&self, now: i64) -> String {
        format!("{now}-{}", self.sequence.fetch_add(1, Ordering::Relaxed))
    }

    async fn verified_actor(
        &self,
        host: &str,
        holding_slug: &str,
        headers: &HeaderMap,
    ) -> Result<PortalAttachmentActor, BusinessError> {
        let actor = self.session.actor(host, holding_slug, headers).await?;
        if actor.user_id.is_empty()
            || actor.user_id.len() > 200
            || actor.user_id.chars().any(char::is_control)
            || actor.email.is_empty()
            || actor.email.len() > 320
            || actor.email.chars().any(char::is_control)
        {
            return Err(session_invalid());
        }
        Ok(actor)
    }

    async fn preview(
        &self,
        host: &str,
        holding_slug: &str,
        headers: &HeaderMap,
        link_id: &str,
    ) -> Result<PortalAttachmentContent, BusinessError> {
        let actor = self.verified_actor(host, holding_slug, headers).await?;
        let (Some(repository), Some(files)) = (&self.repository, &self.files) else {
            return Err(backend_unavailable());
        };
        let now = (self.clock)();
        if now <= 0 {
            return Err(backend_unavailable());
        }
        let identifier = self.next_identifier(now);
        let preview = portal_attachment_shared_preview(
            repository.as_ref(),
            files.as_ref(),
            &actor,
            link_id,
            now,
            &identifier,
        )
        .await?;
        Ok(PortalAttachmentContent {
            bytes: preview.bytes,
            media_type: preview.media_type,
        })
    }

    /// Command routes verify the session first, then fail closed until
    /// composition binds the Files set/link/upload command ports.
    async fn commands_unavailable(
        &self,
        host: &str,
        holding_slug: &str,
        headers: &HeaderMap,
    ) -> Result<PortalAttachmentActor, BusinessError> {
        self.verified_actor(host, holding_slug, headers).await?;
        Err(backend_unavailable())
    }
}

impl CustomerPortalAttachmentsBackend for PgCustomerPortalAttachmentsBackend {
    fn shared_preview<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        link_id: &'a str,
    ) -> CustomerPortalAttachmentsFuture<'a, PortalAttachmentContent> {
        Box::pin(async move { self.preview(host, holding_slug, headers, link_id).await })
    }

    fn evidence_content<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        link_id: &'a str,
    ) -> CustomerPortalAttachmentsFuture<'a, PortalAttachmentContent> {
        // The router enforces the preview-only variant; the content itself
        // is the same sanitized preview read as the shared route.
        Box::pin(async move { self.preview(host, holding_slug, headers, link_id).await })
    }

    fn sets_metadata<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        _target_id: &'a str,
        _expected_target_version: Option<i64>,
    ) -> CustomerPortalAttachmentsFuture<'a, serde_json::Value> {
        Box::pin(async move {
            self.commands_unavailable(host, holding_slug, headers)
                .await
                .map(|_| serde_json::Value::Null)
        })
    }

    fn link_status<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        _link_id: &'a str,
    ) -> CustomerPortalAttachmentsFuture<'a, serde_json::Value> {
        Box::pin(async move {
            self.commands_unavailable(host, holding_slug, headers)
                .await
                .map(|_| serde_json::Value::Null)
        })
    }

    fn create_set<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        _body: &'a PortalCreateSetBody,
        _key: &'a str,
    ) -> CustomerPortalAttachmentsFuture<'a, serde_json::Value> {
        Box::pin(async move {
            self.commands_unavailable(host, holding_slug, headers)
                .await
                .map(|_| serde_json::Value::Null)
        })
    }

    fn reserve_file<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        _set_id: &'a str,
        _body: &'a PortalReserveFileBody,
        _key: &'a str,
    ) -> CustomerPortalAttachmentsFuture<'a, serde_json::Value> {
        Box::pin(async move {
            self.commands_unavailable(host, holding_slug, headers)
                .await
                .map(|_| serde_json::Value::Null)
        })
    }

    fn withdraw<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        _link_id: &'a str,
        _reason: &'a str,
        _key: &'a str,
    ) -> CustomerPortalAttachmentsFuture<'a, serde_json::Value> {
        Box::pin(async move {
            self.commands_unavailable(host, holding_slug, headers)
                .await
                .map(|_| serde_json::Value::Null)
        })
    }

    fn upload<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
        _upload_id: &'a str,
        _content_type: Option<&'a str>,
        _bytes: &'a [u8],
    ) -> CustomerPortalAttachmentsFuture<'a, serde_json::Value> {
        Box::pin(async move {
            self.commands_unavailable(host, holding_slug, headers)
                .await
                .map(|_| serde_json::Value::Null)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::portal_attachments::{
        PortalAttachmentAccessEvent, PortalAttachmentTargetKind, PortalAttachmentsFuture,
        PortalBindingScope, PortalPreviewRow, PortalSharedFileRow,
    };
    use crate::domain::portal_attachments::PortalWithdrawBody;
    use std::sync::Mutex;

    const HOST: &str = "acme.example.test";
    const SLUG: &str = "acme";

    fn actor() -> PortalAttachmentActor {
        PortalAttachmentActor {
            user_id: "customer".into(),
            email: "customer@example.test".into(),
        }
    }

    fn preview_row() -> PortalPreviewRow {
        PortalPreviewRow {
            company_id: "company-1".into(),
            link_id: "link-1".into(),
            attachment_id: "attachment-1".into(),
            preview_object_key: "previews/link-1.webp".into(),
            preview_media_type: "image/webp".into(),
        }
    }

    #[derive(Default)]
    struct FakeRepository {
        calls: Mutex<Vec<String>>,
        preview: Option<PortalPreviewRow>,
        access_error: Option<BusinessError>,
        access_events: Mutex<Vec<PortalAttachmentAccessEvent>>,
    }

    impl FakeRepository {
        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl PortalAttachmentRepository for FakeRepository {
        fn binding_scope<'a>(
            &'a self,
            _: &'a PortalAttachmentActor,
            _: &'a str,
            _: i64,
        ) -> PortalAttachmentsFuture<'a, Option<PortalBindingScope>> {
            Box::pin(async move { Ok(None) })
        }
        fn attachment_target<'a>(
            &'a self,
            _kind: PortalAttachmentTargetKind,
            _id: &'a str,
        ) -> PortalAttachmentsFuture<'a, Option<String>> {
            Box::pin(async move { Ok(None) })
        }
        fn shared_file_rows<'a>(
            &'a self,
            _: &'a PortalAttachmentActor,
            _: &'a [String],
            _: i64,
        ) -> PortalAttachmentsFuture<'a, Vec<PortalSharedFileRow>> {
            Box::pin(async move { Ok(Vec::new()) })
        }
        fn preview_row<'a>(
            &'a self,
            _: &'a PortalAttachmentActor,
            link_id: &'a str,
            now: i64,
        ) -> PortalAttachmentsFuture<'a, Option<PortalPreviewRow>> {
            Box::pin(async move {
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("preview:{link_id}:{now}"));
                Ok(self.preview.clone())
            })
        }
        fn record_access<'a>(
            &'a self,
            event: &'a PortalAttachmentAccessEvent,
        ) -> PortalAttachmentsFuture<'a, ()> {
            Box::pin(async move {
                if let Some(error) = &self.access_error {
                    return Err(error.clone());
                }
                self.access_events.lock().unwrap().push(event.clone());
                Ok(())
            })
        }
    }

    #[derive(Default)]
    struct FakeFiles {
        calls: Mutex<Vec<String>>,
        object: Option<Vec<u8>>,
        error: Option<BusinessError>,
    }

    impl PortalAttachmentFiles for FakeFiles {
        fn get<'a>(&'a self, key: &'a str) -> PortalAttachmentsFuture<'a, Option<Vec<u8>>> {
            Box::pin(async move {
                self.calls.lock().unwrap().push(key.to_owned());
                if let Some(error) = &self.error {
                    return Err(error.clone());
                }
                Ok(self.object.clone())
            })
        }
    }

    struct FakeSession {
        result: Result<PortalAttachmentActor, BusinessError>,
    }

    impl PortalAttachmentSessionPort for FakeSession {
        fn actor<'a>(
            &'a self,
            host: &'a str,
            holding_slug: &'a str,
            _headers: &'a HeaderMap,
        ) -> CustomerPortalAttachmentsFuture<'a, PortalAttachmentActor> {
            Box::pin(async move {
                assert_eq!(host, HOST);
                assert_eq!(holding_slug, SLUG);
                match &self.result {
                    Ok(actor) => Ok(actor.clone()),
                    Err(error) => Err(error.clone()),
                }
            })
        }
    }

    fn backend(
        repository: Arc<FakeRepository>,
        files: Arc<FakeFiles>,
        session: Arc<dyn PortalAttachmentSessionPort>,
    ) -> PgCustomerPortalAttachmentsBackend {
        let mut backend = PgCustomerPortalAttachmentsBackend::new(repository, files, session);
        backend.clock = Arc::new(|| 100);
        backend
    }

    fn bound_backend(
        repository: Arc<FakeRepository>,
        files: Arc<FakeFiles>,
    ) -> PgCustomerPortalAttachmentsBackend {
        backend(
            repository,
            files,
            Arc::new(FakeSession {
                result: Ok(actor()),
            }),
        )
    }

    #[tokio::test]
    async fn fail_closed_session_rejects_preview_and_commands() {
        let backend = PgCustomerPortalAttachmentsBackend::fail_closed();
        let headers = HeaderMap::new();
        let preview = backend
            .shared_preview(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap_err();
        assert_eq!(preview.kind, FailureKind::Unauthenticated);
        assert_eq!(preview.code, "CUSTOMER_PORTAL_SESSION_INVALID");
        let sets = backend
            .sets_metadata(HOST, SLUG, &headers, "b-1", Some(2))
            .await
            .unwrap_err();
        assert_eq!(sets.code, "CUSTOMER_PORTAL_SESSION_INVALID");
        let standalone = FailClosedPortalAttachmentSessionPort;
        let error = standalone.actor(HOST, SLUG, &headers).await.unwrap_err();
        assert_eq!(error.kind, FailureKind::Unauthenticated);
    }

    #[tokio::test]
    async fn shared_preview_returns_bytes_and_records_access_once() {
        let repository = Arc::new(FakeRepository {
            preview: Some(preview_row()),
            ..Default::default()
        });
        let files = Arc::new(FakeFiles {
            object: Some(b"preview-bytes".to_vec()),
            ..Default::default()
        });
        let backend = bound_backend(repository.clone(), files.clone());
        let headers = HeaderMap::new();
        let content = backend
            .shared_preview(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap();
        assert_eq!(content.bytes, b"preview-bytes");
        assert_eq!(content.media_type, "image/webp");
        assert_eq!(repository.calls(), vec!["preview:link-1:100"]);
        assert_eq!(
            files.calls.lock().unwrap().clone(),
            vec!["previews/link-1.webp"]
        );
        let events = repository.access_events.lock().unwrap().clone();
        assert_eq!(events.len(), 1);
        assert!(events[0].id.starts_with("portal-attachment-access-100-"));
        assert_eq!(events[0].company_id, "company-1");
        assert_eq!(events[0].attachment_id, "attachment-1");
        assert_eq!(events[0].link_id, "link-1");
        assert_eq!(events[0].user_id, "customer");
        assert_eq!(events[0].now, 100);
    }

    #[tokio::test]
    async fn evidence_content_uses_the_same_sanitized_preview() {
        let repository = Arc::new(FakeRepository {
            preview: Some(preview_row()),
            ..Default::default()
        });
        let files = Arc::new(FakeFiles {
            object: Some(b"evidence-bytes".to_vec()),
            ..Default::default()
        });
        let backend = bound_backend(repository.clone(), files);
        let headers = HeaderMap::new();
        let content = backend
            .evidence_content(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap();
        assert_eq!(content.bytes, b"evidence-bytes");
        assert_eq!(repository.access_events.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn missing_preview_never_reads_files_or_records_access() {
        let repository = Arc::new(FakeRepository::default());
        let files = Arc::new(FakeFiles {
            object: Some(b"preview-bytes".to_vec()),
            ..Default::default()
        });
        let backend = bound_backend(repository.clone(), files.clone());
        let headers = HeaderMap::new();
        let error = backend
            .shared_preview(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.code, "CUSTOMER_SHARED_FILE_NOT_FOUND");
        assert!(files.calls.lock().unwrap().is_empty());
        assert!(repository.access_events.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn missing_bytes_and_access_failure_never_return_content() {
        let headers = HeaderMap::new();
        let repository = Arc::new(FakeRepository {
            preview: Some(preview_row()),
            ..Default::default()
        });
        let files = Arc::new(FakeFiles::default());
        let backend = bound_backend(repository.clone(), files);
        let error = backend
            .shared_preview(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "FILE_UNAVAILABLE");
        assert!(repository.access_events.lock().unwrap().is_empty());

        let failing = Arc::new(FakeRepository {
            preview: Some(preview_row()),
            access_error: Some(BusinessError::new(
                FailureKind::Unavailable,
                "CUSTOMER_PORTAL_ATTACHMENT_REPOSITORY_UNAVAILABLE",
                "The customer file area is temporarily unavailable.",
            )),
            ..Default::default()
        });
        let files = Arc::new(FakeFiles {
            object: Some(b"preview-bytes".to_vec()),
            ..Default::default()
        });
        let backend = bound_backend(failing, files);
        let error = backend
            .shared_preview(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap_err();
        assert_eq!(
            error.code,
            "CUSTOMER_PORTAL_ATTACHMENT_REPOSITORY_UNAVAILABLE"
        );
    }

    #[tokio::test]
    async fn empty_session_actor_and_session_errors_fail_before_the_repository() {
        let headers = HeaderMap::new();
        let repository = Arc::new(FakeRepository {
            preview: Some(preview_row()),
            ..Default::default()
        });
        let files = Arc::new(FakeFiles {
            object: Some(b"preview-bytes".to_vec()),
            ..Default::default()
        });
        let empty = backend(
            repository.clone(),
            files.clone(),
            Arc::new(FakeSession {
                result: Ok(PortalAttachmentActor {
                    user_id: String::new(),
                    email: "customer@example.test".into(),
                }),
            }),
        );
        let error = empty
            .shared_preview(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap_err();
        assert_eq!(error.code, "CUSTOMER_PORTAL_SESSION_INVALID");
        assert!(repository.calls().is_empty());

        let rejected = backend(
            repository.clone(),
            files,
            Arc::new(FakeSession {
                result: Err(BusinessError::new(
                    FailureKind::Forbidden,
                    "CUSTOMER_EMAIL_UNVERIFIED",
                    "Verify your account email before opening customer documents.",
                )),
            }),
        );
        let error = rejected
            .evidence_content(HOST, SLUG, &headers, "link-1")
            .await
            .unwrap_err();
        assert_eq!(error.code, "CUSTOMER_EMAIL_UNVERIFIED");
        assert!(repository.calls().is_empty());
    }

    #[tokio::test]
    async fn command_routes_require_a_session_then_fail_closed_unavailable() {
        let repository = Arc::new(FakeRepository::default());
        let files = Arc::new(FakeFiles::default());
        let backend = bound_backend(repository, files);
        let headers = HeaderMap::new();
        let create_body = PortalCreateSetBody {
            target_type: "customer_access_binding".into(),
            target_id: "b-1".into(),
            component_kind: "action".into(),
            component_ref: None,
            purpose_key: "customer_support_evidence".into(),
            expected_target_version: 2,
        };
        let reserve_body = PortalReserveFileBody {
            filename: "a.txt".into(),
            media_type: "text/plain".into(),
            bytes: 4,
            caption: None,
        };
        let results = [
            backend
                .sets_metadata(HOST, SLUG, &headers, "b-1", Some(2))
                .await,
            backend.link_status(HOST, SLUG, &headers, "link-1").await,
            backend
                .create_set(HOST, SLUG, &headers, &create_body, "cmd-0001")
                .await,
            backend
                .reserve_file(HOST, SLUG, &headers, "set-1", &reserve_body, "cmd-0001")
                .await,
            backend
                .withdraw(HOST, SLUG, &headers, "link-1", "duplicate", "cmd-0001")
                .await,
            backend
                .upload(HOST, SLUG, &headers, "up-1", Some("text/plain"), b"data")
                .await,
        ];
        for result in results {
            let error = result.unwrap_err();
            assert_eq!(error.kind, FailureKind::Unavailable);
            assert_eq!(
                error.code,
                CUSTOMER_PORTAL_ATTACHMENT_BACKEND_UNAVAILABLE_CODE
            );
        }
        // The withdraw body type stays part of the router contract surface.
        let _ = PortalWithdrawBody {
            reason: "duplicate".into(),
        };
    }
}
