//! SQL-free ports and use cases for the native customer-portal attachment
//! list/preview reads (the retired `application/portal-attachments.ts`).
//!
//! The verified customer actor, the Holding binding scope, the files-owned
//! rows and the stored preview bytes are composition facts behind these
//! ports; composition runs them on the Holding transaction and rechecks
//! request authority around the calls. This module never verifies a
//! session, reads files SQL or records anything except through the port.
use crate::domain::portal::CustomerSharedFile;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;

pub type PortalAttachmentsFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// The verified external customer actor (`Pick<..., "userId" | "email">`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalAttachmentActor {
    pub user_id: String,
    pub email: String,
}

/// The retired `CustomerPortalBindingScope` row shape.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalBindingScope {
    pub id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub version: i64,
}

/// The retired target kinds: `"set"`, `"link"` and `"upload"`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PortalAttachmentTargetKind {
    Set,
    Link,
    Upload,
}

impl PortalAttachmentTargetKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Set => "set",
            Self::Link => "link",
            Self::Upload => "upload",
        }
    }
}

/// One files-owned shared-file row, grouped by binding below.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalSharedFileRow {
    pub binding_id: String,
    pub link_id: String,
    pub label: String,
}

/// The retired private preview row: the object key and media type are
/// files-owned facts; the key itself never leaves this owner boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalPreviewRow {
    pub company_id: String,
    pub link_id: String,
    pub attachment_id: String,
    pub preview_object_key: String,
    pub preview_media_type: String,
}

/// The access audit event recorded only after the preview bytes exist.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalAttachmentAccessEvent {
    pub id: String,
    pub company_id: String,
    pub attachment_id: String,
    pub link_id: String,
    pub user_id: String,
    pub now: i64,
}

/// One sanitized shared preview, ready for the adapter to frame.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalSharedPreview {
    pub bytes: Vec<u8>,
    pub media_type: String,
}

/// The customer-authority binding read and the files-owned reads/writes.
/// Composition supplies the Holding-scoped implementations; every method
/// must be able to run on the one locked unit the caller opens.
pub trait PortalAttachmentRepository: Send + Sync {
    fn binding_scope<'a>(
        &'a self,
        actor: &'a PortalAttachmentActor,
        binding_id: &'a str,
        now: i64,
    ) -> PortalAttachmentsFuture<'a, Option<PortalBindingScope>>;

    fn attachment_target<'a>(
        &'a self,
        kind: PortalAttachmentTargetKind,
        id: &'a str,
    ) -> PortalAttachmentsFuture<'a, Option<String>>;

    fn shared_file_rows<'a>(
        &'a self,
        actor: &'a PortalAttachmentActor,
        binding_ids: &'a [String],
        now: i64,
    ) -> PortalAttachmentsFuture<'a, Vec<PortalSharedFileRow>>;

    fn preview_row<'a>(
        &'a self,
        actor: &'a PortalAttachmentActor,
        link_id: &'a str,
        now: i64,
    ) -> PortalAttachmentsFuture<'a, Option<PortalPreviewRow>>;

    fn record_access<'a>(
        &'a self,
        event: &'a PortalAttachmentAccessEvent,
    ) -> PortalAttachmentsFuture<'a, ()>;
}

/// The Holding file store read, by preview object key only.
pub trait PortalAttachmentFiles: Send + Sync {
    fn get<'a>(&'a self, key: &'a str) -> PortalAttachmentsFuture<'a, Option<Vec<u8>>>;
}

fn binding_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "CUSTOMER_PORTAL_ATTACHMENT_UNAVAILABLE",
        "This customer file area is unavailable.",
    )
}
fn file_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "CUSTOMER_PORTAL_ATTACHMENT_UNAVAILABLE",
        "This customer file is unavailable.",
    )
}
fn shared_file_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "CUSTOMER_SHARED_FILE_NOT_FOUND",
        "Shared file not found.",
    )
}
fn preview_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FILE_UNAVAILABLE",
        "The shared preview is temporarily unavailable.",
    )
}

/// The binding scope for one verified actor; anything but an exact row
/// is the retired 404, never an empty or guessed scope.
pub async fn portal_attachment_binding_scope<R: PortalAttachmentRepository + ?Sized>(
    repository: &R,
    actor: &PortalAttachmentActor,
    binding_id: &str,
    now: i64,
) -> Result<PortalBindingScope, BusinessError> {
    repository
        .binding_scope(actor, binding_id, now)
        .await?
        .ok_or_else(binding_unavailable)
}

/// The binding id owning one set, link or upload; absent is the retired
/// 404 file error, so callers cannot probe other bindings' files.
pub async fn portal_attachment_target<R: PortalAttachmentRepository + ?Sized>(
    repository: &R,
    kind: PortalAttachmentTargetKind,
    id: &str,
) -> Result<String, BusinessError> {
    repository
        .attachment_target(kind, id)
        .await?
        .ok_or_else(file_unavailable)
}

/// The approved shared files for these bindings, grouped by binding in
/// row order. An empty id set queries nothing, exactly like the retired
/// application.
pub async fn portal_attachment_shared_files<R: PortalAttachmentRepository + ?Sized>(
    repository: &R,
    actor: &PortalAttachmentActor,
    binding_ids: &[String],
    now: i64,
) -> Result<BTreeMap<String, Vec<CustomerSharedFile>>, BusinessError> {
    let mut grouped: BTreeMap<String, Vec<CustomerSharedFile>> = BTreeMap::new();
    if binding_ids.is_empty() {
        return Ok(grouped);
    }
    for row in repository.shared_file_rows(actor, binding_ids, now).await? {
        grouped
            .entry(row.binding_id)
            .or_default()
            .push(CustomerSharedFile {
                link_id: row.link_id,
                label: row.label,
                preview_available: true,
            });
    }
    Ok(grouped)
}

/// The sanitized shared preview for one link. Order is the contract: an
/// absent row never reads a file and never records access; absent bytes
/// never record access; the access event is recorded only once the bytes
/// exist, and its failure replaces the reply.
pub async fn portal_attachment_shared_preview<
    R: PortalAttachmentRepository + ?Sized,
    F: PortalAttachmentFiles + ?Sized,
>(
    repository: &R,
    files: &F,
    actor: &PortalAttachmentActor,
    link_id: &str,
    now: i64,
    next_identifier: &str,
) -> Result<PortalSharedPreview, BusinessError> {
    let row = repository
        .preview_row(actor, link_id, now)
        .await?
        .ok_or_else(shared_file_not_found)?;
    let bytes = files
        .get(&row.preview_object_key)
        .await?
        .ok_or_else(preview_unavailable)?;
    repository
        .record_access(&PortalAttachmentAccessEvent {
            id: format!("portal-attachment-access-{next_identifier}"),
            company_id: row.company_id.clone(),
            attachment_id: row.attachment_id.clone(),
            link_id: row.link_id.clone(),
            user_id: actor.user_id.clone(),
            now,
        })
        .await?;
    Ok(PortalSharedPreview {
        bytes,
        media_type: row.preview_media_type,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn actor() -> PortalAttachmentActor {
        PortalAttachmentActor {
            user_id: "customer".into(),
            email: "customer@example.test".into(),
        }
    }

    fn scope() -> PortalBindingScope {
        PortalBindingScope {
            id: "binding-1".into(),
            company_id: "company-1".into(),
            branch_id: None,
            department_id: Some("dept-1".into()),
            version: 2,
        }
    }

    #[derive(Default)]
    struct Repository {
        calls: Mutex<Vec<String>>,
        binding: Option<PortalBindingScope>,
        target: Option<String>,
        rows: Vec<PortalSharedFileRow>,
        preview: Option<PortalPreviewRow>,
        access_error: Option<BusinessError>,
        access_events: Mutex<Vec<PortalAttachmentAccessEvent>>,
    }

    impl Repository {
        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }
    }

    impl PortalAttachmentRepository for Repository {
        fn binding_scope<'a>(
            &'a self,
            _: &'a PortalAttachmentActor,
            id: &'a str,
            now: i64,
        ) -> PortalAttachmentsFuture<'a, Option<PortalBindingScope>> {
            Box::pin(async move {
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("binding:{id}:{now}"));
                Ok(self.binding.clone())
            })
        }
        fn attachment_target<'a>(
            &'a self,
            kind: PortalAttachmentTargetKind,
            id: &'a str,
        ) -> PortalAttachmentsFuture<'a, Option<String>> {
            Box::pin(async move {
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("target:{}:{id}", kind.as_str()));
                Ok(self.target.clone())
            })
        }
        fn shared_file_rows<'a>(
            &'a self,
            _: &'a PortalAttachmentActor,
            ids: &'a [String],
            now: i64,
        ) -> PortalAttachmentsFuture<'a, Vec<PortalSharedFileRow>> {
            Box::pin(async move {
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("shared:{}:{now}", ids.join(",")));
                Ok(self.rows.clone())
            })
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
                self.calls
                    .lock()
                    .unwrap()
                    .push(format!("access:{}", event.id));
                if let Some(error) = &self.access_error {
                    return Err(error.clone());
                }
                self.access_events.lock().unwrap().push(event.clone());
                Ok(())
            })
        }
    }

    #[derive(Default)]
    struct Files {
        calls: Mutex<Vec<String>>,
        object: Option<Vec<u8>>,
    }

    impl PortalAttachmentFiles for Files {
        fn get<'a>(&'a self, key: &'a str) -> PortalAttachmentsFuture<'a, Option<Vec<u8>>> {
            Box::pin(async move {
                self.calls.lock().unwrap().push(key.to_owned());
                Ok(self.object.clone())
            })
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

    #[tokio::test]
    async fn binding_scope_returns_the_row_or_the_retired_404() {
        let found = Repository {
            binding: Some(scope()),
            ..Default::default()
        };
        assert_eq!(
            portal_attachment_binding_scope(&found, &actor(), "binding-1", 100)
                .await
                .unwrap(),
            scope()
        );
        let missing = Repository::default();
        let error = portal_attachment_binding_scope(&missing, &actor(), "binding-1", 100)
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.code, "CUSTOMER_PORTAL_ATTACHMENT_UNAVAILABLE");
        assert_eq!(error.message, "This customer file area is unavailable.");
    }

    #[tokio::test]
    async fn attachment_target_maps_each_kind_and_404s_when_absent() {
        assert_eq!(PortalAttachmentTargetKind::Set.as_str(), "set");
        assert_eq!(PortalAttachmentTargetKind::Link.as_str(), "link");
        assert_eq!(PortalAttachmentTargetKind::Upload.as_str(), "upload");
        let found = Repository {
            target: Some("binding-1".into()),
            ..Default::default()
        };
        assert_eq!(
            portal_attachment_target(&found, PortalAttachmentTargetKind::Upload, "up-1")
                .await
                .unwrap(),
            "binding-1"
        );
        assert_eq!(found.calls(), vec!["target:upload:up-1"]);
        let missing = Repository::default();
        let error = portal_attachment_target(&missing, PortalAttachmentTargetKind::Link, "link-1")
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.code, "CUSTOMER_PORTAL_ATTACHMENT_UNAVAILABLE");
        assert_eq!(error.message, "This customer file is unavailable.");
    }

    #[tokio::test]
    async fn shared_files_with_no_ids_queries_nothing() {
        let repository = Repository::default();
        let grouped = portal_attachment_shared_files(&repository, &actor(), &[], 100)
            .await
            .unwrap();
        assert!(grouped.is_empty());
        assert!(repository.calls().is_empty());
    }

    #[tokio::test]
    async fn shared_files_groups_rows_by_binding_in_row_order() {
        let repository = Repository {
            rows: vec![
                PortalSharedFileRow {
                    binding_id: "b-1".into(),
                    link_id: "link-1".into(),
                    label: "First".into(),
                },
                PortalSharedFileRow {
                    binding_id: "b-2".into(),
                    link_id: "link-2".into(),
                    label: "Second".into(),
                },
                PortalSharedFileRow {
                    binding_id: "b-1".into(),
                    link_id: "link-3".into(),
                    label: "Third".into(),
                },
            ],
            ..Default::default()
        };
        let grouped = portal_attachment_shared_files(
            &repository,
            &actor(),
            &["b-1".to_owned(), "b-2".to_owned()],
            100,
        )
        .await
        .unwrap();
        assert_eq!(repository.calls(), vec!["shared:b-1,b-2:100"]);
        assert_eq!(
            grouped["b-1"],
            vec![
                CustomerSharedFile {
                    link_id: "link-1".into(),
                    label: "First".into(),
                    preview_available: true,
                },
                CustomerSharedFile {
                    link_id: "link-3".into(),
                    label: "Third".into(),
                    preview_available: true,
                },
            ]
        );
        assert_eq!(grouped["b-2"].len(), 1);
        assert!(grouped["b-2"][0].preview_available);
    }

    #[tokio::test]
    async fn inaccessible_preview_never_reads_a_file_or_records_access() {
        let repository = Repository::default();
        let files = Files {
            object: Some(b"bytes".to_vec()),
            ..Default::default()
        };
        let error =
            portal_attachment_shared_preview(&repository, &files, &actor(), "link-1", 100, "id-1")
                .await
                .unwrap_err();
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.code, "CUSTOMER_SHARED_FILE_NOT_FOUND");
        assert!(files.calls.lock().unwrap().is_empty());
        assert!(repository.access_events.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn missing_preview_bytes_fail_503_without_recording_access() {
        let repository = Repository {
            preview: Some(preview_row()),
            ..Default::default()
        };
        let files = Files::default();
        let error =
            portal_attachment_shared_preview(&repository, &files, &actor(), "link-1", 100, "id-1")
                .await
                .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "FILE_UNAVAILABLE");
        assert_eq!(*files.calls.lock().unwrap(), vec!["previews/link-1.webp"]);
        assert!(repository.access_events.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn preview_records_access_only_after_bytes_exist_then_returns_them() {
        let repository = Repository {
            preview: Some(preview_row()),
            ..Default::default()
        };
        let files = Files {
            object: Some(b"preview-bytes".to_vec()),
            ..Default::default()
        };
        let preview =
            portal_attachment_shared_preview(&repository, &files, &actor(), "link-1", 100, "id-9")
                .await
                .unwrap();
        assert_eq!(preview.bytes, b"preview-bytes");
        assert_eq!(preview.media_type, "image/webp");
        assert_eq!(
            *repository.access_events.lock().unwrap(),
            vec![PortalAttachmentAccessEvent {
                id: "portal-attachment-access-id-9".into(),
                company_id: "company-1".into(),
                attachment_id: "attachment-1".into(),
                link_id: "link-1".into(),
                user_id: "customer".into(),
                now: 100,
            }]
        );
    }

    #[tokio::test]
    async fn access_failure_replaces_the_preview_reply() {
        let repository = Repository {
            preview: Some(preview_row()),
            access_error: Some(BusinessError::new(
                FailureKind::Conflict,
                "CUSTOMER_PORTAL_ATTACHMENT_CHANGED",
                "The original customer document or file authority changed.",
            )),
            ..Default::default()
        };
        let files = Files {
            object: Some(b"preview-bytes".to_vec()),
            ..Default::default()
        };
        let error =
            portal_attachment_shared_preview(&repository, &files, &actor(), "link-1", 100, "id-1")
                .await
                .unwrap_err();
        assert_eq!(error.kind, FailureKind::Conflict);
        assert_eq!(error.code, "CUSTOMER_PORTAL_ATTACHMENT_CHANGED");
        assert!(repository.access_events.lock().unwrap().is_empty());
    }
}
