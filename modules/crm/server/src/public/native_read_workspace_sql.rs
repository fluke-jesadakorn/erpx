//! Native CRM attachment policy workspace reads: the fixed account and
//! opportunity attachment policy probe kinds retired from
//! `attachments-policy-facts.ts`, with their planned statements. Only these
//! items are exposed from the private adapter registry; the caller executes
//! the statement on its own open unit.
pub use crate::adapters::native_read_sql::{NativeReadStatement, read_statement};
pub use crate::adapters::native_read_workspace_sql::{
    CRM_RD_ATTACHMENT_ACCOUNT_POLICY, CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY,
    READ_ATTACHMENT_ACCOUNT_POLICY, READ_ATTACHMENT_OPPORTUNITY_POLICY,
};