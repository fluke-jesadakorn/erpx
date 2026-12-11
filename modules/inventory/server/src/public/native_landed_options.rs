//! Stable public export for the native landed-cost options owner slice.
//! Composition mounts `router` behind the gateway entry; no TypeScript
//! fallback is exposed and this crate never edits composition.

pub use crate::adapters::native_landed_options::{
    BLOCKER_MESSAGE, FOR_ORDER_PATH, InventoryLandedOptionsHttpBackend, LandedCostOptionsData,
    LandedForOrderHttpFuture, LandedForOrderHttpRequest, LandedOptionsActor,
    LandedOptionsFinancePort, LandedOptionsHttpFuture, LandedOptionsHttpRequest,
    LandedOptionsTarget, OPTIONS_PATH, PgLandedOptionsFinancePort,
    UnavailableLandedOptionsFinancePort, access_changed_closed, access_changed_stale,
    finance_scope_required, package_required, permission_required, posted_receipt_required,
    read_landed_cost_options_pg, read_landed_costs_for_order_pg, router, unavailable, valid_id,
    valid_slug,
};
