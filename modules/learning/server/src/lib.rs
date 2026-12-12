//! Native Learning owner.
//!
//! The qualified slice is the reviewed course catalogue, eligible-worker
//! assignment, the assigned learner's start/completion evidence, reviewer
//! waiver/cancellation, the completion certificate/eligibility handoff,
//! reviewer certificate revocation, Company/branch/department-scoped
//! workspace/detail reads (including the exact `.../learning` GET `?id=` and
//! POST `entity` dispatch), bounded current/historical eligibility handoff
//! facts, the native Benefits consumption receipt writer/read model, and
//! Files/Records evidence binding for completion/waiver certificates.
//!
//! Package purchase enforcement, worker startup, work projection, executive
//! evidence and every other Learning workflow remain in the retained
//! TypeScript owner until their native slices are implemented.
mod adapters;
mod application;
mod domain;
pub mod public;
