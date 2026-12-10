//! Stable owner surface for the Talent work-queue read.
//!
//! Work Projection binds this port on its serializable Holding
//! transaction: construct [`PgTalentWork`] over the caller's
//! connection, call [`talent_work`] with the selected-context
//! [`TalentActor`], and map the returned [`TalentWorkRow`]s with the
//! retained presentation facts the row derives. Authorization and
//! owner refusals arrive as an empty row list (see the application
//! module); the `talent` module/`!beta` gates and the
//! `recruit.applications` purchase facts remain binding concerns —
//! supply the purchase to
//! [`TalentWorkRow::purchase_can_act`]/[`TalentWorkRow::purchase_queue`]
//! and skip the source entirely when
//! [`purchase_visible`] is false.

pub use crate::adapters::talent_work::PgTalentWork;
pub use crate::application::talent_work::{TalentWorkFuture, TalentWorkRead, talent_work};
pub use crate::domain::talent_work::{
    OWNER_INELIGIBLE_BLOCKER, TalentApplicationsPurchase, TalentWorkPresentation, TalentWorkRow,
    purchase_visible, source_invalid,
};
