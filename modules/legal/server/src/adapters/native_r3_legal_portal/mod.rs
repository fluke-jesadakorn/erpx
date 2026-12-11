//! Native migration slice for the bounded Legal portal surface.
//!
//! `GET /api/legal-portal/{holdingSlug}` executes this owner's share-list SQL
//! in Rust. `GET,POST .../{holdingSlug}/quick-access` uses the existing owner
//! preference SQL through composition-supplied ports.
//! `GET .../{holdingSlug}/{shareId}` (`router_with_detail`) reads the detail
//! aggregate owner SQL in Rust and audits the view through a
//! composition-supplied port (the collaboration access-event statement).
//! `router_with_actions` additionally mounts the download read, the
//! accept/comment/view/billing command and the upload binding continuation
//! when their complete port sets are supplied: owner SQL runs in
//! `postgres.rs`, while Files byte reads/staging, the download access
//! event and identifier minting stay composition-supplied ports.
//! Purchase-enforced predicates, the upload recovery witness and the
//! ordered session/guest-share continuations remain TypeScript blockers;
//! this module never duplicates them and never falls back to them.

mod application;
mod domain;
mod http;
mod postgres;

pub use application::{
    PortalActor, PortalAuthority, PortalBillingInput, PortalCommandInput, PortalCommandRequest,
    PortalCommandStore, PortalDetailAudit, PortalDetailRequest, PortalDetailSource,
    PortalDownloadAudit, PortalDownloadRequest, PortalDownloadResult, PortalDownloadSource,
    PortalFileBytes, PortalFileBytesWire, PortalFileReadFacts, PortalFuture, PortalIdentifiers,
    PortalPreferences, PortalReadRequest, PortalReceipt, PortalSaveInput, PortalSaveRequest,
    PortalSource, PortalStageInput, PortalUploadInput, PortalUploadRequest, PortalUploadStage,
    PortalUploadStore,
    PortalVerifyRequest, PortalVerified, PortalViewFacts, StagedPortalAttachment, portal_command,
    portal_detail, portal_download, portal_list, portal_quick_access_get, portal_quick_access_post,
    portal_upload,
};
pub use domain::{
    BODY_LIMIT, COMMAND_BODY_LIMIT, COMMAND_OPERATION, DETAIL_OPERATION, DOWNLOAD_OPERATION,
    LIST_OPERATION, MAX_SHARE_ID_UNITS, PortalDetailWire, PortalDocumentWire, PortalShareFactsWire,
    PortalShareFullWire, PortalShareWire, PURCHASE_PREDICATE_OPEN, QUICK_ACCESS_OPERATION,
    QUICK_ACCESS_SURFACE, QuickAccessBody, QuickAccessPreferenceWire, UPLOAD_BODY_LIMIT,
    UPLOAD_OPERATION, valid_body, valid_key, valid_predicate, valid_share_id, valid_slug,
    valid_upload_media, valid_uuid,
};
pub use http::{PortalActionPorts, PortalTarget, router, router_with_actions, router_with_detail};
pub use postgres::{
    ACCEPT_SQL, ACTIONABLE_ENVELOPE_SQL, ADVANCE_ITEM_SQL, ADVANCE_UPLOAD_SQL, AUDIT_SQL,
    BILLING_SQL, BIND_EVENT_SQL, BIND_LINK_SQL, BIND_SET_SQL, COMMENT_SQL, COMMENTS_SQL,
    COMMAND_RECEIPT_SQL, COUNSEL_ENTRY_SQL, COUNSEL_HISTORY_SQL, DOCUMENT_SQL,
    DOCUMENT_SUMMARY_SQL, ENABLED_SQL, ENVELOPES_SQL, EXTERNAL_UPLOAD_SQL, INTERACTION_EVENT_SQL,
    ITEM_SQL, LOCK_SQL, OUTBOX_SQL, PgPortalCommandStore, PgPortalDetailSource,
    PgPortalDownloadSource, PgPortalPreferences, PgPortalSource, PgPortalUploadStore,
    PortalPreferenceStore, RECEIPT_INSERT_SQL, RETENTION_FROZEN_SQL, SHARE_DETAIL_SQL,
    SHARE_FULL_SQL, SHARES_SQL, SIGNER_VIEW_SQL, UPLOAD_EVENT_SQL, UPLOAD_RECEIPT_SQL,
};
