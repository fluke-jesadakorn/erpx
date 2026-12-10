//! Native workflow-owner flow-resolution port for routing attention.
//!
//! Composition binds a `WorkflowRoutingProbe` by supplying a
//! [`FlowItemResolver`] (per-kind purchase guard + flow read, still
//! owned by the domain crates) to [`PgFlowRouting`]; the workflow
//! adapter owns the live `companyAuthority` read and the exact batch
//! failure contract.
pub use crate::adapters::flow_resolution::{
    COMPANY_MANAGE_PERMISSION, PgCompanyAuthority, PgFlowRouting,
};
pub use crate::application::flow_resolution::{CompanyAuthorityReader, FlowItemResolver};
pub use crate::domain::flow_resolution::{
    FlowResolutionActor, FlowResolutionRef, PurchaseGuard, ResolvedFlowFact, RoutingFlowFact,
    assemble, purchase_guard,
};
