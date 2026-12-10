//! Owner-local source-request reads for Workflow flow resolution.
//!
//! Composition binds `read_definitions_request` (and the company-wide
//! `read_workflow_requests` snapshot read) against the invoice
//! definitions branch for `invoice` records whose source is a
//! commerce fulfillment.
pub use crate::adapters::flow_routing_request::{
    DefinitionsRequestFact, WorkflowRequestFact, read_definitions_request, read_workflow_requests,
};
