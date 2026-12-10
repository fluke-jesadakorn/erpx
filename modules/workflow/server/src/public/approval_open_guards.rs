//! Public approval-open guard staging ports.
//!
//! Composition stages guards before/around the landed open ports
//! in the same unit: [`stage_open_approval_guards`] (conditions
//! bound from owner registries), [`plan_open_approval_notifications`]
//! (first-step recipients), then
//! [`execute_approval_open_statements`] in unit order.
pub use crate::adapters::approval_open_guards::{
    ApprovalGuardConditions, ApprovalOpenGuardFacts, ApprovalOpenGuardPort, RouteGuardCheck,
    execute_approval_open_statements, plan_open_approval_guards, plan_open_approval_notifications,
    stage_open_approval_guards,
};

/// Contract version of this owner-local port.
pub const CONTRACT_VERSION: &str = "workflow.approval-open-guards.v1";
