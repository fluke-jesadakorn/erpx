//! Owner-local marked initial-physical-stock-count authority/source proof
//! for Workflow flow reads.
//!
//! Composition binds [`MarkedCountAuthorityPort`] (identity
//! queued-command-authority revalidation + production-module checks)
//! alongside the existing `InventoryPurchaseAccessPort` to lift the
//! `FLOW_COUNT_MARKED_PORT_UNAVAILABLE` refusal in
//! [`super::flow_purchase_guard`]; see
//! `adapters/marked_count_authority.rs` for the retained TS contract.
pub use crate::adapters::marked_count_authority::{
    require_marked_count_flow_read, MarkedCountAuthorityPort, MarkedCountKind,
};
