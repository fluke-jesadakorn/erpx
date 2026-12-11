//! Stable public export for the native stock-count GET owner slice.
//! Composition mounts `router` behind the gateway entry; no TypeScript
//! fallback is exposed and this crate never edits composition.

pub use crate::adapters::native_count_reads::{
    COUNT_CAPABILITIES, CountDetail, CountDetailHttpFuture, CountDetailHttpRequest,
    CountHistoryReadPort, CountListHttpFuture, CountListHttpRequest, CountOptionsData,
    CountOptionsHttpFuture, CountOptionsReadPort, CountReadTarget, DETAIL_PATH,
    InventoryCountReadHttpBackend, LIST_PATH, UnavailableCountHistoryReadPort,
    UnavailableCountOptionsReadPort, list_kind, not_found, package_required, probe_kind,
    read_count_detail_pg, read_count_list_pg, read_count_options_pg, router, scope_required,
    unavailable, valid_id, valid_slug,
};
