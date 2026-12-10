//! Native workflow-owner flow-resolution port for routing attention.
//!
//! Composition binds a `WorkflowRoutingProbe` by supplying a
//! [`FlowItemResolver`] (per-kind purchase guard + flow read, still
//! owned by the domain crates) to [`PgFlowRouting`]; the workflow
//! adapter owns the live `companyAuthority` read and the exact batch
//! failure contract.
pub use crate::adapters::flow_resolution::{
    COMPANY_MANAGE_PERMISSION, PgCombinedFlowResolver, PgCompanyAuthority, PgFlowRouting,
    PgInventoryFlowResolver, PgInvoiceFlowResolver, PgJournalFlowResolver, PgLeaveFlowResolver,
    PgOrderFlowResolver, PgUnguardedFlowResolver,
};
pub use crate::application::flow_resolution::{
    CommerceFlowPurchaseGuard, CommerceOrderFlowFactsPort, CompanyAuthorityReader,
    FlowItemResolver, InventoryFlowPurchaseGuard, InvoiceFlowFactsPort, InvoiceFlowGuard,
    JournalFlowGuard, WorkforceFlowPurchaseGuard,
};
pub use crate::domain::flow_resolution::{
    ApprovalStepFact, DefinitionInputs, Definitions, FlowResolutionActor, FlowResolutionRef,
    InvoiceRequestFact, LeaveRouteStep, PurchaseGuard, PurchasedAccess, ResolvedFlowFact,
    RoutingFlowFact, StaffPersonFact, StepDef, assemble, decoration_manage_blocked, definitions,
    flow_blocker, parse_invoice_approval, purchase_guard, reporting_chain, step_blocker, truthy,
};
pub use crate::domain::flow_resolution::{
    BLOCKER_INELIGIBLE_PRIMARY, BLOCKER_NO_ELIGIBLE, BLOCKER_REPAIR, BLOCKER_SELECT_PRIMARY,
};
