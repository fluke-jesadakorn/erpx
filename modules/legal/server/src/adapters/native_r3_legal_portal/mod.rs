//! Native migration slice for the bounded Legal portal surface.
//!
//! `GET /api/legal-portal/{holdingSlug}` executes this owner's share-list SQL
//! in Rust. `GET,POST .../{holdingSlug}/quick-access` uses the existing owner
//! preference SQL through composition-supplied ports.
//! `GET .../{holdingSlug}/{shareId}` (`router_with_detail`) reads the detail
//! aggregate owner SQL in Rust and audits the view through a
//! composition-supplied port (the collaboration access-event statement).
//! The ordered session, guest-share, purchase-enforced, file, download,
//! upload and command continuations remain in the TypeScript owner and are
//! reported as blockers; this module never duplicates them and never falls
//! back to them.

mod application;
mod domain;
mod http;
mod postgres;

pub use application::{
    PortalActor, PortalAuthority, PortalDetailAudit, PortalDetailRequest, PortalDetailSource,
    PortalFuture, PortalPreferences, PortalReadRequest, PortalSaveInput, PortalSaveRequest,
    PortalSource, PortalVerifyRequest, PortalVerified, PortalViewFacts, portal_detail,
    portal_list, portal_quick_access_get, portal_quick_access_post,
};
pub use domain::{
    BODY_LIMIT, DETAIL_OPERATION, LIST_OPERATION, MAX_SHARE_ID_UNITS, PURCHASE_PREDICATE_OPEN,
    QUICK_ACCESS_OPERATION, QUICK_ACCESS_SURFACE, PortalDetailWire, PortalShareFactsWire,
    PortalShareWire, QuickAccessBody, QuickAccessPreferenceWire, valid_body, valid_key,
    valid_predicate, valid_share_id, valid_slug,
};
pub use http::{PortalTarget, router, router_with_detail};
pub use postgres::{
    BILLING_SQL, COMMENTS_SQL, DOCUMENT_SUMMARY_SQL, ENVELOPES_SQL, PgPortalDetailSource,
    PgPortalPreferences, PgPortalSource, PortalPreferenceStore, RETENTION_FROZEN_SQL,
    SHARE_DETAIL_SQL, SHARES_SQL,
};
