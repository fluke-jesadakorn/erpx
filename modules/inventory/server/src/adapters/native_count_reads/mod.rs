//! Native owner slice for the stock-count GET reads (list, detail,
//! options).
//!
//! `application` owns the retained gate order and SQL binds;
//! `http` owns only transport (registered targets + `{data}` envelope).
//! Composition owns the mount, the account proof, actor projection,
//! enforcement mode, queued-authority outcome and every port binding
//! (purchase access, marked-count authority, Workflow history,
//! Commerce/Finance options). The retained TypeScript route and
//! adapter stay live until composition mounts this router behind a
//! gateway entry; `initial-physical/*` stays TypeScript.

pub mod application;
pub mod domain;
pub mod http;
pub mod postgres;

pub use application::{
    CountDetail, CountHistoryReadPort, CountOptionsData, CountOptionsReadPort,
    UnavailableCountHistoryReadPort, UnavailableCountOptionsReadPort, read_count_detail_pg,
    read_count_list_pg, read_count_options_pg,
};
pub use domain::{
    COUNT_CAPABILITIES, DETAIL_PATH, LIST_PATH, list_kind, not_found, package_required, probe_kind,
    scope_required, unavailable, valid_id, valid_slug,
};
pub use http::{
    CountDetailHttpFuture, CountDetailHttpRequest, CountListHttpFuture, CountListHttpRequest,
    CountOptionsHttpFuture, CountReadTarget, InventoryCountReadHttpBackend, router,
};
pub use postgres::{
    CURRENCY_KIND, HISTORY_KIND, PRODUCTS_KIND, PgCountHistoryReadPort, PgCountOptionsReadPort,
    SQL_FUNCTIONAL_CURRENCY, SQL_HISTORY, SQL_PRODUCTS_ACTIVE, SQL_STOCK_OPTIONS,
    SQL_WAREHOUSES_ACTIVE, STOCK_KIND, WAREHOUSES_KIND, currency_statement, history_statement,
    products_statement, stock_statement, warehouses_statement,
};
