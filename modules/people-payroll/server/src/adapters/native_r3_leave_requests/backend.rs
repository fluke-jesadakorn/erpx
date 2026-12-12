//! Composition-ready Pg [`LeaveRequestsBackend`] for the six
//! `leave-requests` templates behind `leave_r3`.
//!
//! Lead registration (exact):
//!
//! ```ignore
//! crate::leave_r3::register_leave_backend(slug.as_str(), move || {
//!     erpx_people_payroll_server::public::native_r3_leave_requests::pg_leave_requests_backend(
//!         pools.clone(), resolver.clone(),
//!     )
//! });
//! ```
//!
//! `pools` maps Company id -> Holding pool (the same map the summary
//! reader uses); `resolver` turns the header-derived [`LeaveActor`] into
//! the sealed `WorkforceCommandActor` (holding, role, permissions,
//! work-context hash, expiry) — the owner never mints that authority.
//! Staff (`staff_people` predicate) and route blocked-reason
//! (`PgExpenseDepartmentPort::department_route`, the landed precedent in
//! `leave_approval.rs`) are real owner Pg ports below. Workflow approval
//! writes and Files evidence binding stay composition-injected ports of
//! `application/leave.rs`; the convenience constructor binds the
//! owner-local approval *view* adapter and the fail-closed evidence
//! default, so submit/approve paths that need a Workflow instance fail
//! closed until the lead injects its workflow ports via
//! [`PgLeaveRequestsBackend::new`]. Purchase gating
//! (`withWorkforcePurchasedCommand`) likewise stays composition-owned.

use super::application::{LeaveActor, LeaveFuture, LeaveRequestsBackend};
use super::domain::{LeaveCommandKind, invalid, valid_id};
use super::preview;
use crate::adapters::expense_ports::PgExpenseDepartmentPort;
use crate::adapters::expense_route::ExpenseDepartmentPort;
use crate::adapters::leave::PgLeaveCommand;
use crate::adapters::leave_approval::PgLeaveApprovalFull;
use crate::adapters::leave_work::{
    LeaveApprovalPort as LeaveWorkApprovalPort, LeaveWorkActor, LeaveWorkSourceRow,
};
use crate::adapters::native_r3_leave_summary::{
    LeaveSummaryQuery, PgLeaveSummaryRead, leave_summary,
};
use crate::application::leave::{
    LeaveApprovalPort as ApplicationApprovalPort, LeaveApprovalView, LeaveEvidencePort,
    LeaveRoute, LeaveRoutePort, LeaveStaffFacts, LeaveStaffPort, NoLeaveEvidencePort,
    create_leave, decide_leave, decide_leave_cancellation, get_leave, save_or_submit_leave,
    transition_leave,
};
use crate::domain::leave::{LeaveWriteResult, leave_route_port_unavailable, leave_staff_port_unavailable};
use crate::domain::workforce::WorkforceCommandActor;
use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderName};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind, TimestampMillis};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const WORKSPACE_BRANCH: HeaderName = HeaderName::from_static("x-erpx-workspace-branch");
const WORKSPACE_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-workspace-department");

/// Sealed-authority resolver supplied by composition.
pub type LeaveActorResolver =
    Arc<dyn Fn(&LeaveActor, i64) -> Result<WorkforceCommandActor, BusinessError> + Send + Sync>;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PEOPLE_PAYROLL_LEAVE_BACKEND_UNAVAILABLE",
        "The native leave backend is unavailable.",
    )
}

fn missing_context() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "LEAVE_CONTEXT_REQUIRED",
        "Choose the current authorized Company workspace.",
    )
}

fn now_ms() -> Result<i64, BusinessError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .map_err(|_| unavailable())
}

fn map_tx(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(missing_context());
    }
    first
        .map(|v| v.to_str().map_err(|_| missing_context()))
        .transpose()
}

fn required_header(headers: &HeaderMap, name: HeaderName) -> Result<String, BusinessError> {
    unique_header(headers, name)?
        .filter(|v| valid_id(v))
        .map(str::to_owned)
        .ok_or_else(missing_context)
}

/// Owner Pg staff port: retained `activeStaff` (exactly one current
/// engagement for the user in the Company, else `STAFF_LINK_REQUIRED`).
#[derive(Clone, Copy, Debug, Default)]
pub struct PgLeaveStaffPort;

impl PgLeaveStaffPort {
    pub fn new() -> Self {
        Self
    }
}

impl LeaveStaffPort for PgLeaveStaffPort {
    fn active_staff<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        company_id: &'a str,
        user_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, Option<LeaveStaffFacts>, BusinessError> {
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(leave_staff_port_unavailable());
            };
            let people = crate::adapters::staff_facts::staff_people(connection, company_id)
                .await
                .map_err(|_| leave_staff_port_unavailable())?;
            let rows: Vec<_> = people.iter().filter(|p| p.user_id == user_id).collect();
            match rows.as_slice() {
                [] => Ok(None),
                [one] => {
                    let row = sqlx::query(
                        "SELECT start_date::text start_date,end_date::text end_date,worker_type FROM hr_engagements WHERE id=$1 AND company_id=$2",
                    )
                    .bind(&one.engagement_id)
                    .bind(company_id)
                    .fetch_optional(&mut *connection)
                    .await
                    .map_err(|_| leave_staff_port_unavailable())?
                    .ok_or_else(leave_staff_port_unavailable)?;
                    Ok(Some(LeaveStaffFacts {
                        person_id: one.person_id.clone(),
                        engagement_id: one.engagement_id.clone(),
                        engagement_version: one.engagement_version,
                        branch_id: one.branch_id.clone(),
                        department_id: one.department_id.clone(),
                        legal_name: one.legal_name.clone(),
                        worker_type: row.try_get("worker_type").map_err(|_| leave_staff_port_unavailable())?,
                        start_date: row.try_get("start_date").map_err(|_| leave_staff_port_unavailable())?,
                        end_date: row.try_get("end_date").map_err(|_| leave_staff_port_unavailable())?,
                    }))
                }
                _ => Err(BusinessError::new(
                    FailureKind::Conflict,
                    "STAFF_LINK_REQUIRED",
                    "Multiple active engagements need correction before this action.",
                )),
            }
        })
    }
}

/// Owner Pg route port: blocked reason from the landed department-route
/// port (same precedent as `leave_approval.rs` draft/rejected decorate).
#[derive(Clone, Copy, Debug, Default)]
pub struct PgLeaveRoutePort;

impl PgLeaveRoutePort {
    pub fn new() -> Self {
        Self
    }
}

impl LeaveRoutePort for PgLeaveRoutePort {
    fn route<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        company_id: &'a str,
        user_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, LeaveRoute, BusinessError> {
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(leave_route_port_unavailable());
            };
            let mut department = PgExpenseDepartmentPort;
            let route = department
                .department_route(connection, company_id, user_id, &[])
                .await
                .map_err(|e| match e {
                    PgTransactionError::Business(b) => b,
                    PgTransactionError::Persistence(_) => leave_route_port_unavailable(),
                })?;
            Ok(LeaveRoute {
                blocked_reason: route.blocked_reason,
            })
        })
    }
}

/// Owner-local approval *view* adapter over `PgLeaveApprovalFull` facts.
/// Writes (`open`/`prepare_decision`/`apply_decision`/`close`) stay
/// Workflow-owned and fail closed here; composition injects the real
/// workflow port via `PgLeaveRequestsBackend::new` for command paths.
/// Narrowing: `can_view` is inferred from non-empty facts, and the
/// `leave_row` visibility predicate remains the application layer's.
#[derive(Clone, Copy, Debug, Default)]
pub struct PgLeaveApprovalViewAdapter;

impl PgLeaveApprovalViewAdapter {
    pub fn new() -> Self {
        Self
    }
}

fn work_actor(actor: &WorkforceCommandActor) -> LeaveWorkActor {
    LeaveWorkActor {
        user_id: actor.user_id.clone(),
        company_id: actor.company_id.as_str().to_owned(),
        branch_id: actor.branch_id.as_ref().map(|v| v.as_str().to_owned()),
        department_id: actor.department_id.as_ref().map(|v| v.as_str().to_owned()),
        assignment_id: actor.assignment_id.clone(),
        role: actor.role.clone(),
        permissions: actor.permissions.clone(),
    }
}

impl ApplicationApprovalPort for PgLeaveApprovalViewAdapter {
    fn open<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _requester: &'a str,
        _route: &'a LeaveRoute,
        _version: i64,
    ) -> crate::application::leave::LeaveCommandFuture<'a, crate::application::leave::LeaveApprovalInstance, BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    fn prepare_decision<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _approve: bool,
        _note: &'a str,
        _expected_version: i64,
        _override_decision: bool,
    ) -> crate::application::leave::LeaveCommandFuture<'a, crate::application::leave::LeaveDecisionFact, BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_decision<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _approve: bool,
        _note: &'a str,
        _expected_version: i64,
        _override_decision: bool,
    ) -> crate::application::leave::LeaveCommandFuture<'a, (), BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    fn close<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _reason: &'a str,
        _expected_version: i64,
    ) -> crate::application::leave::LeaveCommandFuture<'a, (), BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    fn view<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        _record_type: &'a str,
        record_id: &'a str,
        actor: &'a WorkforceCommandActor,
    ) -> crate::application::leave::LeaveCommandFuture<'a, Option<LeaveApprovalView>, BusinessError> {
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(crate::domain::leave::leave_approval_port_unavailable());
            };
            let row = sqlx::query(
                "SELECT id,number,state,start_date::text start_date,days,handover_note,created_by,updated_at,cancellation_state FROM leave_requests WHERE id=$1 AND company_id=$2",
            )
            .bind(record_id)
            .bind(actor.company_id.as_str())
            .fetch_optional(&mut *connection)
            .await
            .map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?;
            let Some(row) = row else { return Ok(None) };
            let source = LeaveWorkSourceRow {
                id: row.try_get("id").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                number: row.try_get("number").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                state: row.try_get("state").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                start_date: row.try_get("start_date").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                days: row.try_get::<i32, _>("days").map(i64::from).or_else(|_| row.try_get::<i64, _>("days")).map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                handover_note: row.try_get("handover_note").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                created_by: row.try_get("created_by").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                updated_at: row.try_get("updated_at").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                cancellation_state: row.try_get("cancellation_state").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
            };
            let facts = PgLeaveApprovalFull
                .leave_view(Some(connection), &work_actor(actor), &source)
                .await
                .map_err(|e| match e {
                    PgTransactionError::Business(b) => b,
                    PgTransactionError::Persistence(_) => crate::domain::leave::leave_approval_port_unavailable(),
                })?;
            let has = |name: &str| facts.permitted_actions.iter().any(|a| a == name);
            Ok(Some(LeaveApprovalView {
                can_view: !facts.permitted_actions.is_empty() || facts.current_approver_name.is_some(),
                can_decide: has("approve") || has("reject") || has("approve_cancellation") || has("reject_cancellation"),
                can_override: has("override_approve") || has("override_reject"),
                blocked_reason: facts.blocked_reason.clone(),
            }))
        })
    }

    fn recorded_decision<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _company_id: &'a str,
        _request_id: &'a str,
        _user_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, bool, BusinessError> {
        Box::pin(async { Ok(false) })
    }
}

/// Pg backend for the `leave_r3` templates. Generic over the four
/// application ports so composition can inject its Workflow/Files
/// implementations; staff/route default to the real Pg ports above.
pub struct PgLeaveRequestsBackend<S, R, A, E>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    pools: BTreeMap<String, DatabasePool>,
    resolve_actor: LeaveActorResolver,
    staff: Arc<dyn Fn() -> S + Send + Sync>,
    route: Arc<dyn Fn() -> R + Send + Sync>,
    approval: Arc<dyn Fn() -> A + Send + Sync>,
    evidence: Arc<dyn Fn() -> E + Send + Sync>,
}

impl<S, R, A, E> PgLeaveRequestsBackend<S, R, A, E>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    pub fn new(
        pools: BTreeMap<String, DatabasePool>,
        resolve_actor: LeaveActorResolver,
        staff: impl Fn() -> S + Send + Sync + 'static,
        route: impl Fn() -> R + Send + Sync + 'static,
        approval: impl Fn() -> A + Send + Sync + 'static,
        evidence: impl Fn() -> E + Send + Sync + 'static,
    ) -> Self {
        Self {
            pools,
            resolve_actor,
            staff: Arc::new(staff),
            route: Arc::new(route),
            approval: Arc::new(approval),
            evidence: Arc::new(evidence),
        }
    }

    fn pool_for(&self, company: &str) -> Result<DatabasePool, BusinessError> {
        self.pools.get(company).cloned().ok_or_else(missing_context)
    }

}

/// Exact constructor for `crate::leave_r3::register_leave_backend`:
/// real staff/route Pg ports + owner approval view; Workflow evidence
/// binding and approval writes fail closed until injected via `new`.
pub fn pg_leave_requests_backend(
    pools: BTreeMap<String, DatabasePool>,
    resolve_actor: LeaveActorResolver,
) -> Arc<dyn LeaveRequestsBackend> {
    Arc::new(PgLeaveRequestsBackend::new(
        pools,
        resolve_actor,
        PgLeaveStaffPort::new,
        PgLeaveRoutePort::new,
        PgLeaveApprovalViewAdapter::new,
        || NoLeaveEvidencePort,
    ))
}

fn write_result_json(result: LeaveWriteResult) -> Value {
    let mut value = json!({"id": result.id, "state": result.state, "version": result.version});
    if let Some(cancellation) = result.cancellation_state {
        value["cancellationState"] = json!(cancellation);
    }
    value
}

fn detail_json(view: &crate::application::leave::LeaveRequestView) -> Result<Value, BusinessError> {
    let mut value = serde_json::to_value(&view.request).map_err(|_| unavailable())?;
    let obj = value.as_object_mut().ok_or_else(unavailable)?;
    obj.insert(
        "approval".to_owned(),
        json!({
            "canView": view.approval.can_view,
            "canDecide": view.approval.can_decide,
            "canOverride": view.approval.can_override,
            "blockedReason": view.approval.blocked_reason,
        }),
    );
    obj.insert("permittedActions".to_owned(), json!(view.permitted_actions));
    Ok(value)
}


impl<S, R, A, E> LeaveRequestsBackend for PgLeaveRequestsBackend<S, R, A, E>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    fn actor<'a>(
        &'a self,
        _host: &'a str,
        _holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> LeaveFuture<'a, LeaveActor> {
        Box::pin(async move {
            let company = required_header(headers, CONTEXT_COMPANY)?;
            let user = required_header(headers, CONTEXT_USER)?;
            let assignment = required_header(headers, CONTEXT_ASSIGNMENT)?;
            let branch = unique_header(headers, WORKSPACE_BRANCH)?.map(str::to_owned);
            let department = unique_header(headers, WORKSPACE_DEPARTMENT)?.map(str::to_owned);
            if !self.pools.contains_key(&company) {
                return Err(missing_context());
            }
            Ok(LeaveActor {
                company,
                user,
                engagement: assignment,
                branch,
                department,
                evidence_reader: false,
            })
        })
    }

    fn detail<'a>(&'a self, actor: &'a LeaveActor, id: &'a str) -> LeaveFuture<'a, Option<Value>> {
        let pool = self.pool_for(&actor.company);
        let resolver = self.resolve_actor.clone();
        let approval = self.approval.clone();
        let actor = actor.clone();
        let id = id.to_owned();
        Box::pin(async move {
            let pool = pool?;
            let now = now_ms()?;
            let workforce = resolver(&actor, now)?;
            let timestamp = TimestampMillis::new(now);
            let unit = PgUnitOfWork::new(pool);
            let result = unit
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let approval = approval.clone();
                    let workforce = workforce.clone();
                    let id = id.clone();
                    Box::pin(async move {
                        let mut guard = approval();
                        let mut repository = PgLeaveCommand::new(connection, &workforce);
                        let view = get_leave(&workforce, &id, &mut repository, &mut guard, timestamp)
                            .await
                            .map_err(map_tx)?;
                        detail_json(&view).map_err(PgTransactionError::Business)
                    })
                })
                .await
                .map_err(map_tx)?;
            Ok(Some(result))
        })
    }

    /// Unpaged `listOwnLeave` = summary history (same reader composition used).
    fn history<'a>(&'a self, actor: &'a LeaveActor) -> LeaveFuture<'a, Vec<Value>> {
        let pool = self.pool_for(&actor.company);
        let actor = actor.clone();
        Box::pin(async move {
            let pool = pool?;
            let query = LeaveSummaryQuery::try_new(&actor.company, &actor.user, now_ms()?)?;
            let reader = PgLeaveSummaryRead::new(pool);
            let summary = leave_summary(&reader, &query).await?;
            serde_json::to_value(summary.history)
                .map_err(|_| unavailable())?
                .as_array()
                .cloned()
                .ok_or_else(unavailable)
        })
    }

    fn command<'a>(
        &'a self,
        actor: &'a LeaveActor,
        kind: LeaveCommandKind,
        id: Option<&'a str>,
        body: &'a Value,
        key: Option<&'a str>,
    ) -> LeaveFuture<'a, Value> {
        let pool = self.pool_for(&actor.company);
        let resolver = self.resolve_actor.clone();
        let staff = self.staff.clone();
        let route = self.route.clone();
        let approval = self.approval.clone();
        let evidence = self.evidence.clone();
        let actor = actor.clone();
        let body = body.clone();
        let id = id.map(str::to_owned);
        let key = key.map(str::to_owned);
        Box::pin(async move {
            let pool = pool?;
            let now = now_ms()?;
            let workforce = resolver(&actor, now)?;
            let timestamp = TimestampMillis::new(now);
            let unit = PgUnitOfWork::new(pool);
            if kind == LeaveCommandKind::Preview {
                return unit
                    .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                        let workforce = workforce.clone();
                        let body = body.clone();
                        Box::pin(async move {
                            preview::preview_leave(&mut *connection, &workforce, &body)
                                .await
                                .map_err(|e| PgTransactionError::Business(e))
                        })
                    })
                    .await
                    .map_err(map_tx);
            }
            let code = kind.key_code().unwrap_or("COMMAND_KEY_REQUIRED");
            let raw_key = key.as_deref().ok_or_else(|| invalid(code, "Idempotency-Key is required."))?;
            let command_key = CommandKey::new(raw_key)
                .map_err(|_| invalid("VALIDATION_FAILED", "Invalid idempotency key."))?;
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let staff = staff.clone();
                let route = route.clone();
                let approval = approval.clone();
                let evidence = evidence.clone();
                let workforce = workforce.clone();
                let body = body.clone();
                let id = id.clone();
                let command_key = command_key.clone();
                Box::pin(async move {
                    let mut staff_g = staff();
                    let mut route_g = route();
                    let mut approval_g = approval();
                    let mut evidence_g = evidence();
                    let mut repository = PgLeaveCommand::new(connection, &workforce);
                    let result = match kind {
                        LeaveCommandKind::Create => create_leave(
                            &workforce, &body, &command_key, &mut repository, &mut staff_g, &mut route_g,
                            &mut approval_g, &mut evidence_g, timestamp,
                        )
                        .await,
                        LeaveCommandKind::Edit => save_or_submit_leave(
                            &workforce,
                            id.as_deref().ok_or_else(|| PgTransactionError::Business(invalid("VALIDATION_FAILED", "Leave id is required.")))?,
                            &body, &command_key, &mut repository, &mut staff_g, &mut route_g,
                            &mut approval_g, &mut evidence_g, timestamp,
                        )
                        .await,
                        LeaveCommandKind::Transition => transition_leave(
                            &workforce,
                            id.as_deref().ok_or_else(|| PgTransactionError::Business(invalid("VALIDATION_FAILED", "Leave id is required.")))?,
                            &body, &command_key, &mut repository, &mut route_g, &mut approval_g,
                            &mut evidence_g, timestamp,
                        )
                        .await,
                        LeaveCommandKind::CancellationReview => {
                            let approve = body.get("decision").and_then(Value::as_str) == Some("approve");
                            decide_leave_cancellation(
                                &workforce,
                                id.as_deref().ok_or_else(|| PgTransactionError::Business(invalid("VALIDATION_FAILED", "Leave id is required.")))?,
                                &body, &command_key, approve, &mut repository, &mut approval_g, timestamp,
                            )
                            .await
                        }
                        LeaveCommandKind::Approve => decide_leave(
                            &workforce,
                            id.as_deref().ok_or_else(|| PgTransactionError::Business(invalid("VALIDATION_FAILED", "Leave id is required.")))?,
                            &body, &command_key, true, &mut repository, &mut approval_g, &mut evidence_g,
                            timestamp,
                        )
                        .await,
                        LeaveCommandKind::Preview => unreachable!("preview handled above"),
                    };
                    result.map(write_result_json)
                })
            })
            .await
            .map_err(map_tx)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::{HeaderValue, header};

    fn resolver(_actor: &LeaveActor, _now: i64) -> Result<WorkforceCommandActor, BusinessError> {
        Err(missing_context())
    }

    #[test]
    fn unknown_company_fails_closed_before_pool_use() {
        let backend = PgLeaveRequestsBackend::new(
            BTreeMap::new(),
            Arc::new(resolver),
            PgLeaveStaffPort::new,
            PgLeaveRoutePort::new,
            PgLeaveApprovalViewAdapter::new,
            || NoLeaveEvidencePort,
        );
        let actor = LeaveActor {
            company: "nope".into(),
            user: "u-1".into(),
            engagement: "e-1".into(),
            branch: None,
            department: None,
            evidence_reader: false,
        };
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(backend.history(&actor)).unwrap_err();
        assert_eq!(err.code, "LEAVE_CONTEXT_REQUIRED");
        let err = rt
            .block_on(backend.command(&actor, LeaveCommandKind::Create, None, &json!({}), Some("k1")))
            .unwrap_err();
        assert_eq!(err.code, "LEAVE_CONTEXT_REQUIRED");
    }

    #[test]
    fn actor_headers_require_registered_company() {
        let backend = PgLeaveRequestsBackend::new(
            BTreeMap::new(),
            Arc::new(resolver),
            PgLeaveStaffPort::new,
            PgLeaveRoutePort::new,
            PgLeaveApprovalViewAdapter::new,
            || NoLeaveEvidencePort,
        );
        let mut headers = HeaderMap::new();
        headers.insert(CONTEXT_COMPANY, HeaderValue::from_static("acme-co"));
        headers.insert(CONTEXT_USER, HeaderValue::from_static("u-1"));
        headers.insert(CONTEXT_ASSIGNMENT, HeaderValue::from_static("e-1"));
        assert_eq!(headers.get(header::HOST).is_none(), true);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(backend.actor("acme.test", "acme", &headers)).unwrap_err();
        assert_eq!(err.code, "LEAVE_CONTEXT_REQUIRED");
    }

    #[test]
    fn write_result_uses_camel_cancellation_state() {
        let value = write_result_json(LeaveWriteResult {
            id: "l-1".into(),
            state: "cancelled".into(),
            cancellation_state: Some("approved".into()),
            version: 2,
        });
        assert_eq!(value["cancellationState"], "approved");
        assert!(value.get("cancellation_state").is_none());
    }
}
