//! Public owner port for the bounded native Legal portal slice.
//!
//! Composition mounts the router and supplies the verified external actor, the
//! share reader and the existing quick-access preference owner. For the
//! detail read (`router_with_detail`) composition also supplies the detail
//! reader and the `portal.view` audit write (`PgPortalDetailAudit`, the
//! legal-owned writer over the same per-Holding pools). No session is
//! resolved or widened in the owner crate.

pub use crate::adapters::native_r3_legal_portal::{
    BILLING_SQL, BODY_LIMIT, COMMENTS_SQL, DETAIL_OPERATION, DETAIL_VIEW_SQL, DOCUMENT_SUMMARY_SQL,
    DOWNLOAD_SQL, ENVELOPES_SQL, FILE_ALLOWED_SQL, FILE_DENIED_ATTACHMENT_SQL, FILE_DENIED_SQL,
    FILE_READABLE_SQL, LIST_OPERATION, MAX_SHARE_ID_UNITS, PURCHASE_PORT_BLOCKERS,
    PURCHASE_PREDICATE_OPEN, PgPortalDetailAudit, PgPortalDetailSource, PgPortalDownloadAudit,
    PgPortalFileBytes, PgPortalPreferences, PgPortalPurchasePorts, PgPortalSource, PortalActor,
    PortalAuthority, PortalByteStore, PortalCapabilityCandidate, PortalCapabilityCatalogPort,
    PortalDetailAudit, PortalDetailRequest, PortalDetailSource, PortalDetailWire,
    PortalDownloadDeniedFacts, PortalFuture, PortalIdentifiers, PortalPackageDependency,
    PortalPreferenceStore, PortalPreferences, PortalReadRequest, PortalSaveInput,
    PortalSaveRequest, PortalScheduledShapePort, PortalShareFactsWire, PortalShareWire,
    PortalSource, PortalTarget, PortalVerified, PortalVerifyRequest, PortalViewFacts,
    QUICK_ACCESS_OPERATION, QUICK_ACCESS_SURFACE, QuickAccessBody, QuickAccessPreferenceWire,
    RETENTION_FROZEN_SQL, SHARE_DETAIL_SQL, SHARES_SQL, UnavailablePortalCapabilityCatalog,
    UnavailablePortalScheduledShapes, portal_detail, portal_list, portal_quick_access_get,
    portal_quick_access_post, router, router_with_detail, valid_body, valid_key, valid_predicate,
    valid_share_id, valid_slug,
};
