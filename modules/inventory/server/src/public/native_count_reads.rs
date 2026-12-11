//! Stable public export for the native stock-count GET owner slice.
//! Composition mounts `router` behind the gateway entry; no TypeScript
//! fallback is exposed and this crate never edits composition.

pub use crate::adapters::native_count_reads::{
    CURRENCY_KIND, COUNT_CAPABILITIES, CountDetail, CountDetailHttpFuture,
    CountDetailHttpRequest, CountHistoryReadPort, CountListHttpFuture, CountListHttpRequest,
    CountOptionsData, CountOptionsHttpFuture, CountOptionsReadPort, CountReadTarget,
    DETAIL_PATH, HISTORY_KIND, InventoryCountReadHttpBackend, LIST_PATH, PRODUCTS_KIND,
    PgCountHistoryReadPort, PgCountOptionsReadPort, SQL_FUNCTIONAL_CURRENCY, SQL_HISTORY,
    SQL_PRODUCTS_ACTIVE, SQL_STOCK_OPTIONS, SQL_WAREHOUSES_ACTIVE, STOCK_KIND,
    UnavailableCountHistoryReadPort, UnavailableCountOptionsReadPort, WAREHOUSES_KIND,
    currency_statement, history_statement, list_kind, not_found, package_required,
    probe_kind, products_statement, read_count_detail_pg, read_count_list_pg,
    read_count_options_pg, router, scope_required, stock_statement, unavailable, valid_id,
    valid_slug, warehouses_statement,
};
