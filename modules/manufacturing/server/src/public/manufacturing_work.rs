//! Stable owner surface for the Manufacturing work-queue read.
//!
//! Work Projection binds this port on its serializable Holding
//! transaction: construct [`PgManufacturingWork`] over the caller's
//! connection, call [`manufacturing_work`] with the selected-context
//! [`BomActor`], and map the returned [`ManufacturingWorkRow`]s with
//! the retained presentation facts the row derives. Authorization
//! and owner refusals arrive as an empty row list (see the
//! application module); the `manufacturing` module/`!beta` gates
//! and the per-record `manufacturing.execution` purchase facts
//! remain binding concerns — supply the purchase to
//! [`ManufacturingWorkRow::purchase_can_act`], apply
//! [`purchase_visible`] to the workspace purchase before reading
//! and to each record purchase before mapping, and derive the
//! presentation record's mandatory responsible-queue label from
//! [`ManufacturingWorkRow::relationship`] itself (the retained
//! mapping sets none).

pub use crate::adapters::manufacturing_work::PgManufacturingWork;
pub use crate::application::manufacturing_work::{
    ManufacturingWorkFuture, ManufacturingWorkRead, filter_purchase_visible, manufacturing_work,
};
pub use crate::domain::manufacturing_work::{
    ManufacturingOrderPurchase, ManufacturingWorkPresentation, ManufacturingWorkRow, WORK_QUEUE,
    WORK_RELATIONSHIP, WORK_TYPE, purchase_visible, source_invalid,
};
