//! Native customer-portal attachments HTTP ingress and owner-local router.
//!
//! Composition verifies the customer session, resolves the Holding
//! binding scope and source locks, and supplies the files-owned
//! reads/writes behind the backend port; files SQL stays with files.
pub use crate::adapters::portal_attachments::{
    InMemoryPortalAttachmentFiles, ObjectReaderPortalAttachmentFiles, PgPortalAttachmentRepository,
    PortalAttachmentObjectReader, UnavailablePortalAttachmentFiles,
};
pub use crate::adapters::portal_attachments_backend::{
    CUSTOMER_PORTAL_ATTACHMENT_BACKEND_UNAVAILABLE_CODE, FailClosedPortalAttachmentSessionPort,
    PgCustomerPortalAttachmentsBackend, PortalAttachmentSessionPort,
};
pub use crate::adapters::portal_attachments_http::{
    CustomerPortalAttachmentsBackend, CustomerPortalAttachmentsFuture,
    CustomerPortalAttachmentsTarget, PortalAttachmentContent,
    customer_portal_attachments_http_router,
};
pub use crate::application::portal_attachments::{
    PortalAttachmentAccessEvent, PortalAttachmentActor, PortalAttachmentFiles,
    PortalAttachmentRepository, PortalAttachmentTargetKind, PortalAttachmentsFuture,
    PortalBindingScope, PortalPreviewRow, PortalSharedFileRow, PortalSharedPreview,
    portal_attachment_binding_scope, portal_attachment_shared_files,
    portal_attachment_shared_preview, portal_attachment_target,
};
pub use crate::domain::portal_attachments::{
    PortalCreateSetBody, PortalReserveFileBody, PortalWithdrawBody, encode_uri_component,
    valid_create_set, valid_reserve_file, valid_withdraw_reason,
};
