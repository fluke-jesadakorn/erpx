//! Stable owner surface for the Benefits election work-queue read.
//!
//! Work Projection binds this port on its serializable Holding
//! transaction: construct `PgBenefitsWorkspaceRead` over the caller's
//! connection, supply the current People worker/name port and the
//! `people.benefits` entitlement port from composition, call
//! [`benefit_work`] with the selected-context [`BenefitsActor`], and
//! feed the returned [`BenefitWorkRows`] to the retained mapper
//! (field-for-field: `rows` are the active
//! [`BenefitWorkElectionRow`]s with their per-election
//! `acknowledged_by`, `settle_existing` is the workspace purchase fact
//! the retained redaction consumes). Authorization and owner 403/404
//! refusals arrive as empty rows (see the application module); the
//! `benefits` module job gate and any `!beta` handling remain Work
//! Projection binding concerns inspected before this read is invoked.
//! The caller reads the actor's Person from its own authorized context
//! and passes it to the row mapping helpers
//! ([`BenefitWorkElectionRow::can_act`]/[`BenefitWorkElectionRow::queue`]/
//! [`BenefitWorkElectionRow::relationships`]); bindings that supply
//! purchase controls directly can instead use the `purchase_*` helpers
//! and skip the source when [`purchase_visible`] is false.
pub use crate::adapters::workspace::PgBenefitsWorkspaceRead;
pub use crate::application::benefit_work::{benefit_work, BenefitsWorkRepository};
pub use crate::domain::benefit_work::{
    is_work_status, purchase_visible, settle_existing_of, validate_work_rows,
    BenefitWorkElectionRow, BenefitWorkPresentation, BenefitWorkRows,
};
