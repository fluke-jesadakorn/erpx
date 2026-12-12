//! Stable public export for the native service-spares owner slice.
//! Composition mounts `router` behind the gateway entry; no TypeScript
//! fallback is exposed and this crate never edits composition.

pub use crate::adapters::native_service_spares::{
    invalid_request, read_service_spares_pg, router, unavailable, valid_id, valid_slug,
    InventoryServiceSparesHttpBackend, PgServiceSparesStockPort, ServiceSparesActor,
    ServiceSparesData, ServiceSparesHttpFuture, ServiceSparesHttpRequest, ServiceSparesStockPort,
    ServiceSparesTarget, UnavailableServiceSparesStockPort, LIST_PATH, SQL_STOCK_AVAILABLE_ROWS,
    STOCK_KIND,
};
