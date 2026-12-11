//! Stable public export for the native reorder-policy list owner slice.
//! Composition mounts `router` behind the gateway entry; no TypeScript
//! fallback is exposed and this crate never edits composition.

pub use crate::adapters::native_reorder_reads::{
    forbidden, read_reorder_policies_pg, router, scope_required, unavailable, valid_id, valid_slug,
    InventoryReorderReadHttpBackend, ReorderReadActor, ReorderReadHttpFuture,
    ReorderReadHttpRequest, ReorderReadTarget, LIST_PATH,
};
