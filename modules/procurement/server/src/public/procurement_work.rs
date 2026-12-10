//! Stable owner surface for the Procurement work-queue reads.
//!
//! Work Projection binds these ports on its serializable Holding
//! transaction: construct [`PgProcurementWork`] over the caller's
//! connection, call [`rfq_work`] and/or [`supplier_promise_work`]
//! with the selected-context [`ProcurementWorkActor`], and map the
//! returned rows with the retained presentation facts each row
//! derives. Authorization and owner refusals arrive as an empty
//! row list (see the application module); the `procurement`
//! production module gate, the `!beta` job skips and the
//! `supply.purchasing` purchase facts remain binding concerns —
//! apply [`purchase_visible`] before reading and supply the
//! purchase to each row's `purchase_can_act`/`purchase_queue`
//! helpers. `RD_RFQ_WORK_ROWS` and `RD_PROMISE_WORK_ROWS` are the
//! registered owner plans the adapter executes verbatim (the same
//! plan-reuse style as `RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR`);
//! [`read_statement`] resolves them by kind.

pub use crate::adapters::native_read_sql::{
    NativeReadStatement, RD_PROMISE_WORK_ROWS, RD_RFQ_WORK_ROWS, read_statement,
};
pub use crate::adapters::procurement_work::PgProcurementWork;
pub use crate::application::procurement_work::{
    ProcurementWorkFuture, RfqWorkRead, SupplierPromiseWorkRead, rfq_work, supplier_promise_work,
};
pub use crate::domain::procurement_work::{
    PROMISE_WORK_TYPE, ProcurementPurchasingAccess, ProcurementWorkActor, RFQ_WORK_TYPE,
    RfqWorkPresentation, RfqWorkRow, SupplierPromiseWorkPresentation, SupplierPromiseWorkRow,
    purchase_visible, source_invalid,
};
