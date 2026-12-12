//! Fail-loud default binding for the employee-request access ports.
//!
//! Composition binds real Organization/Support/People Payroll/
//! Workflow sub-ports on the caller's Holding connection; until it
//! does, every sub-decision fails as Unavailable so the work source
//! degrades by label instead of mis-deciding visibility.
use crate::application::request_access::EmployeeRequestAccessPorts;
use crate::domain::request_access::{
    EmployeeRequestAccessActor, RequestAccessHandlerFact, RequestAccessRouteFact,
    RequestAccessScope, StaffStepOverrideActor, StaffStepOverrideContext,
};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;

type Error = PgTransactionError<BusinessError>;

fn unbound() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "EMPLOYEE_REQUEST_ACCESS_PORTS_UNBOUND",
        "The employee-request access ports are not bound for this source.",
    )
    .into()
}

/// Unbound composition default: any sub-decision fails loud.
pub struct NoEmployeeRequestAccessPorts;

impl EmployeeRequestAccessPorts for NoEmployeeRequestAccessPorts {
    type Error = Error;

    async fn department_step_eligible(
        &mut self,
        _company_id: &str,
        _user_id: &str,
        _snapshot: &Value,
    ) -> Result<bool, Error> {
        Err(unbound())
    }

    async fn can_override_staff_step(
        &mut self,
        _context: &StaffStepOverrideContext,
        _actor: &StaffStepOverrideActor,
    ) -> Result<bool, Error> {
        Err(unbound())
    }

    async fn service_member(
        &mut self,
        _scope: &RequestAccessScope,
        _user_id: &str,
    ) -> Result<bool, Error> {
        Err(unbound())
    }

    async fn service_owner(
        &mut self,
        _actor: &EmployeeRequestAccessActor,
    ) -> Result<bool, Error> {
        Err(unbound())
    }

    async fn team_handlers(
        &mut self,
        _scope: &RequestAccessScope,
        _team_id: Option<&str>,
    ) -> Result<Vec<RequestAccessHandlerFact>, Error> {
        Err(unbound())
    }

    async fn spending_step_candidates(
        &mut self,
        _scope: &RequestAccessScope,
        _requester: &str,
        _preparers: &[String],
        _step: &Value,
        _saved_pool: &[String],
        _decision_user_ids: &[String],
    ) -> Result<Vec<String>, Error> {
        Err(unbound())
    }

    async fn resource_request_route(
        &mut self,
        _company_id: &str,
        _requester: &str,
        _preparer: &str,
    ) -> Result<RequestAccessRouteFact, Error> {
        Err(unbound())
    }
}
