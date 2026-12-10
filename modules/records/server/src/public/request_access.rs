//! Public native employee-request `requestAccess` port.
//!
//! Composition/WP binding contract for `employeeRequestWork`: on the
//! caller's serializable Holding transaction, enumerate candidate
//! ids from the retained employee-request list read, read each
//! candidate's facts with [`read_employee_request_work_facts`] /
//! [`read_employee_request_work_facts_for_ids`] (missing/foreign
//! rows are already dropped there), then run [`request_access`] per
//! candidate with sub-ports bound to the Organization
//! department-step eligibility read, the Workflow staff-step
//! override facts, the Support service membership/ownership and
//! team-handler reads, and the People Payroll spending/resource
//! routes. `Granted` fills [`EmployeeRequestWorkAccess`] (the
//! binding post-fills `team_name` from the retained detail-team
//! read before mapping); `OutsideWorkspace`/`NotAvailable` are the
//! retained `REQUEST_NOT_FOUND` refusals — drop the candidate.
//! Every other failure propagates (the WP snapshot degrades the
//! `employeeRequestWork` source by label). Then map each granted
//! row with `employee_request_work_item`.
pub use crate::adapters::request_access::NoEmployeeRequestAccessPorts;
pub use crate::application::request_access::{
    EmployeeRequestAccessPorts, RequestAccessOutcome, request_access,
};
pub use crate::domain::request_access::{
    EmployeeRequestAccessActor, RequestAccessHandlerFact, RequestAccessRouteFact,
    RequestAccessRouteStepFact, RequestAccessScope, StaffStepOverrideActor,
    StaffStepOverrideContext, has_workflow_permission, in_service_workspace, request_own,
};
