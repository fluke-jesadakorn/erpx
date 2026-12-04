//! Native Organization owner-write registry, executor and single axum router.
pub use crate::adapters::organization_owner_write::{
    admit_caller_receipt, execute_owner_write, owner_statement, supported, CallerReceiptEnvelope,
    OwnerWriteActor, OwnerWriteResult, KINDS, COMMAND_RECEIPT,
};
pub use crate::adapters::organization_owner_write_http::{
    organization_owner_write_company_router, organization_owner_write_company_router_with_default, organization_owner_write_router,
    OrganizationOwnerWriteBackend, OrganizationOwnerWriteTarget, OwnerWriteCommand,
    OwnerWriteFuture, OwnerWriteRequest,
};
