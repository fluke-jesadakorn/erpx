//! Stable public export for the native stock-transit GET owner slice.
//! Composition mounts `router` behind the gateway entry; no TypeScript
//! fallback is exposed and this crate never edits composition.

pub use crate::adapters::native_transit_reads::{
    detail_envelope, list_envelope, not_found, router, router_for_holdings, router_with_reader,
    unavailable, valid_id, valid_slug, InventoryTransitRead, PgInventoryTransitRead, TransitDetail,
    TransitDetailRequest, TransitListRequest, TransitReadFuture, TransitTarget, DETAIL_PATH,
    DETAIL_VALUE_COUNT, EVENTS_SQL, LINES_SQL, LIST_PATH, LIST_SQL, LIST_VALUE_COUNT, LOTS_SQL,
    SCOPED_SQL,
};
