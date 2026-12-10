//! Stable owner surface for the POS work-queue read.
//!
//! Work Projection binds this port on its serializable Holding
//! transaction: construct [`PgPosWork`] over the caller's
//! connection, call [`pos_work`] with the selected-context
//! [`PosReadActor`], and map the returned [`PosWorkRow`]s with the
//! retained presentation facts each row derives. Authorization and
//! owner refusals arrive as an empty row list (see the application
//! module); the `pos` production module gate, the `!beta` job skip
//! and the `pos.sales` purchase facts remain binding concerns —
//! supply the purchase to [`PosWorkRow::purchase_can_act`]/
//! [`PosWorkRow::purchase_queue`] and skip the source entirely when
//! [`purchase_visible`] is false. The retained adapter also appended
//! room-charge reversal rows after these rows (same drain overlay);
//! that queue keeps its own native port (`native_room_charges`) and
//! is appended by the binding, not by this port. Rows return in
//! retained order: cash movements, refunds, closed shifts, then
//! Company-wide exception jobs.

pub use crate::adapters::pos_work::PgPosWork;
pub use crate::application::pos_work::{PosWorkFuture, PosWorkRead, pos_work};
pub use crate::domain::pos_work::{
    PERMISSION_POS_APPROVE, PosSalesPurchase, PosWorkPresentation, PosWorkRow, purchase_visible,
    source_invalid_work,
};
