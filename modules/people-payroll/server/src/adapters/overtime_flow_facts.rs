//! Owner-local overtime flow facts for Workflow/Work reads:
//! the inherent PG facts port following the expense/leave
//! `*_flow_facts` pattern, for the kind composition binds
//! owner-side.
//!
//! Census — overtime has **no** workflow flow-resolution shape:
//!
//! * it is not one of the eleven `FlowKind`s, has no
//!   `definitions("overtime")` branch and no
//!   `OvertimeFlowFactsPort` / resolver in
//!   `modules/workflow/server/src/application/flow_resolution.rs`;
//! * `enrichFlowWork` short-circuits it: `"overtime"` is in the
//!   38-kind exemption list (owners keep their own
//!   review/handoff state), exactly as the Rust
//!   `domain::flow_work::EXEMPT_KINDS` carries it.
//!
//! The facts overtime actually consumes are the retained TS
//! overtime application (`application/overtime.ts`):
//!
//! * `overtimeSetup` → `peopleRequestRoute(company, user)` —
//!   the **Organization** route (`peopleRoute` in
//!   `department-authority.ts`: `departmentRoute` steps, then the
//!   appointed/legacy HR tail). Preview labels steps
//!   `hr_admin → Independent HR approval`, else `Reporting
//!   manager`; the submit path filters the route to
//!   `stage == "department_approval"` steps for advance
//!   authorization (`phase 'start'`) and opens the full route
//!   otherwise (phase `'request'`). Route steps therefore carry
//!   `stage` (`department_approval` / `hr_approval`) — unlike the
//!   leave `LeaveRouteStep{authority, user_id}` mirror.
//! * `approvalView('overtime', …)` saved-step facts: pool
//!   revalidation (`expensePoolCandidates`) is **expense-only**
//!   in the retained view (`record_type === "expense"` gates both
//!   `stepBlock` and `poolCandidates`); for overtime the eligible
//!   seed is `[current.approver_user_id]` expanded through
//!   person identities. The landed narrow
//!   [`PgOvertimeApproval`](super::overtime_work::PgOvertimeApproval)
//!   proves the same named-step/pool-membership facts owner-side.
//!
//! People Payroll has no workflow dependency (see `Cargo.toml`).
//! Following the expense/leave precedent, this module carries:
//!
//! * `OvertimeFlowFactsActor` — the *same* local actor mirror as
//!   the expense/leave ports (`ExpenseFlowFactsActor`,
//!   field-for-field workflow `FlowResolutionActor`).
//! * [`OvertimeFlowRouteFact`] / [`OvertimeFlowRouteStepFact`] —
//!   field-for-field mirrors of the retained TS `ApprovalRoute`
//!   subset overtime consumes (`steps` + `blockedReason`; the
//!   route `scope` is used internally for the HR-tail binds and
//!   dropped from the fact, exactly as the workflow expense fact
//!   drops scope). Composition maps them 1:1 when binding.
//!
//! Reads executed verbatim from landed owner fns/plans:
//!
//! * department steps: [`PgExpenseDepartmentPort::department_route`]
//!   (landed Organization `departmentRoute` port; a blocked route
//!   returns unchanged, a missing/ambiguous requester propagates
//!   `STAFF_LINK_REQUIRED` exactly as the retained throw).
//! * HR tail (`peopleRoute`): appointed `hr` seat via the
//!   registry plan `dept_auth_read_seat` (`SQL_HR_SEAT`, shared
//!   verbatim from `expense_approval`; no effective-at gate, as
//!   retained) resolved through landed `staff_people`, else the
//!   legacy eligible `hr_admin` users on the route scope via
//!   `pc_eligible_role_users` (`SQL_ELIGIBLE_ROLE_USERS`, shared
//!   verbatim ibid.). No independent reviewer reads the retained
//!   blocked route (`Appoint an independent HR reviewer…`,
//!   steps emptied).
//! * saved-step identity expansion: landed
//!   [`PgExpenseIdentityPort::identity_ids`] (`personIdentityIds`).
//!
//! Documented divergence (lead decision, flagged like leave):
//! TS overtime uses the **Organization** `peopleRoute` above —
//! *not* the Operations `requestRoute` leave branch the Rust
//! workflow leave resolver ported (no `stage`, named/holding-owner
//! first step). This port follows the TS overtime consumer
//! verbatim (stage-carrying department steps + HR tail, blocked
//! shape instead of thrown 409 route failures); do not swap in
//! the leave algorithm, which would lose the
//! `department_approval` authorization filter input.
//!
//! Composition contract (lead): there is no workflow trait to
//! bind yet. Bind [`PgOvertimeFlowFacts`] wherever the overtime
//! route/pool facts are consumed (overtime setup/preview/submit
//! route, `approvalView('overtime')` eligible-seed expansion),
//! mapping the mirror facts 1:1; if a workflow `OvertimeFlowPort`
//! is added later, shape it on these inherent signatures exactly
//! as expense/leave. `overtime_pool_candidates` expands identities
//! only — it is not expense-style revalidation and must not be
//! wired as one.
use crate::adapters::expense_approval::{SQL_ELIGIBLE_ROLE_USERS, SQL_HR_SEAT};
use crate::adapters::expense_flow_facts::ExpenseFlowFactsActor;
use crate::adapters::expense_ports::{PgExpenseDepartmentPort, PgExpenseIdentityPort};
use crate::adapters::expense_route::{ExpenseDepartmentPort, ExpenseIdentityPort, RouteStepFact};
use crate::adapters::staff_facts::staff_people;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, TimestampMillis};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use std::collections::HashSet;

type TxResult<T> = Result<T, PgTransactionError<BusinessError>>;

/// The actor facts all people-payroll flow-facts ports bind:
/// field-for-field mirror of the workflow `FlowResolutionActor`
/// (defined once with the expense port; see its docs).
pub type OvertimeFlowFactsActor = ExpenseFlowFactsActor;

/// One route step: field-for-field mirror of the retained TS
/// `RouteStep` subset the landed people route fact carries
/// (identical fields to the people-local `RouteStepFact`).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OvertimeFlowRouteStepFact {
    pub user_id: String,
    pub authority: String,
    pub candidate_user_ids: Vec<String>,
    pub required_role: Option<String>,
    pub stage: Option<String>,
    pub snapshot: Option<Value>,
}

/// The fresh overtime route: `steps` + `blocked_reason` (the TS
/// `ApprovalRoute` subset overtime consumes; `scope` dropped —
/// see module docs).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct OvertimeFlowRouteFact {
    pub steps: Vec<OvertimeFlowRouteStepFact>,
    pub blocked_reason: Option<String>,
}

/// Map one landed department-route step onto the mirror fact
/// (field copy, verbatim).
fn flow_step_from_people(step: RouteStepFact) -> OvertimeFlowRouteStepFact {
    OvertimeFlowRouteStepFact {
        user_id: step.user_id,
        authority: step.authority,
        candidate_user_ids: step.candidate_user_ids,
        required_role: step.required_role,
        stage: step.stage,
        snapshot: step.snapshot,
    }
}

/// Retained blocked reason when no independent HR reviewer exists
/// (Organization `peopleRoute` tail).
const MSG_HR_REVIEWER_REQUIRED: &str = "Appoint an independent HR reviewer for this request.";

/// Eligible scoped workflow-role users (`pc_eligible_role_users`
/// via the shared verbatim statement; binds company, role, now,
/// now, role, branch, department) — the retained legacy
/// `eligibleRoleUsers(scope, 'hr_admin')` read.
async fn eligible_role_users(
    connection: &mut PgConnection,
    company_id: &str,
    branch_id: Option<&str>,
    department_id: Option<&str>,
    role: &str,
    now: i64,
) -> TxResult<Vec<String>> {
    let rows = sqlx::query(SQL_ELIGIBLE_ROLE_USERS)
        .bind(company_id)
        .bind(role)
        .bind(now)
        .bind(now)
        .bind(role)
        .bind(branch_id)
        .bind(department_id)
        .fetch_all(&mut *connection)
        .await?;
    let mut ids = Vec::with_capacity(rows.len());
    for row in rows {
        ids.push(row.try_get::<String, _>("user_id")?);
    }
    Ok(ids)
}

/// Latest `overtime` approval instance (workflow
/// `readDefinitionsInstance` provenance, subset column).
/// Binds: company, record_id.
const SQL_LATEST_OVERTIME_INSTANCE: &str = "SELECT id FROM approval_instances WHERE company_id=$1 AND record_type='overtime' AND record_id=$2 ORDER BY insertion_order DESC LIMIT 1";

/// Saved steps of one instance, ordinal order (workflow
/// `readDefinitionsApprovalSteps` provenance, subset columns).
/// Binds: instance_id.
const SQL_OVERTIME_INSTANCE_STEPS: &str =
    "SELECT ordinal,approver_user_id FROM approval_steps WHERE instance_id=$1 ORDER BY ordinal";

/// Saved approver at `ordinal` (pending pool seed): the retained
/// non-expense eligible seed is the singleton saved approver
/// before identity expansion. Pure selection over
/// `(ordinal, approver)` rows.
fn saved_approver(steps: &[(i64, String)], ordinal: i64) -> Option<String> {
    steps
        .iter()
        .find(|(step_ordinal, _)| *step_ordinal == ordinal)
        .map(|(_, approver)| approver.clone())
}

/// Workflow-bound overtime facts (adapter shape): the inherent
/// reads above. Stateless; every read runs on the caller's
/// connection.
pub struct PgOvertimeFlowFacts;

impl PgOvertimeFlowFacts {
    /// Fresh people route for one owner (draft/setup arm of the
    /// retained overtime application): landed department route,
    /// then the Organization HR tail — appointed `hr` seat first,
    /// else legacy eligible `hr_admin` on the route scope. A
    /// blocked department route or a missing independent reviewer
    /// returns the retained blocked fact with empty steps; a
    /// missing/ambiguous requester propagates the department
    /// port's `STAFF_LINK_REQUIRED` business error unchanged.
    pub async fn overtime_route_steps(
        &self,
        connection: &mut PgConnection,
        _actor: &OvertimeFlowFactsActor,
        company: &str,
        owner_user_id: &str,
        excluded: &[&str],
        now: TimestampMillis,
    ) -> TxResult<OvertimeFlowRouteFact> {
        let excluded: Vec<String> = excluded.iter().map(|id| (*id).to_owned()).collect();
        let mut department = PgExpenseDepartmentPort;
        let route = department
            .department_route(connection, company, owner_user_id, &excluded)
            .await?;
        if let Some(reason) = route.blocked_reason.clone() {
            return Ok(OvertimeFlowRouteFact {
                steps: Vec::new(),
                blocked_reason: Some(reason),
            });
        }
        let mut forbidden: HashSet<String> = route
            .steps
            .iter()
            .map(|step| step.user_id.clone())
            .collect();
        forbidden.insert(owner_user_id.to_owned());
        forbidden.extend(excluded.iter().cloned());
        let seat = sqlx::query(SQL_HR_SEAT)
            .bind(company)
            .bind("hr")
            .bind(company)
            .fetch_optional(&mut *connection)
            .await?;
        let appointed_person: Option<String> = match seat {
            Some(row) => row.try_get::<Option<String>, _>("person_id")?,
            None => None,
        };
        let people = staff_people(connection, company).await?;
        let appointed = appointed_person
            .as_deref()
            .and_then(|person_id| people.iter().find(|person| person.person_id == person_id));
        let legacy = eligible_role_users(
            connection,
            company,
            route.scope.branch_id.as_deref(),
            route.scope.department_id.as_deref(),
            "hr_admin",
            now.get(),
        )
        .await?;
        let (reviewer, appointed_person_id) = match appointed {
            Some(hr) if hr.user_id.is_empty() || forbidden.contains(&hr.user_id) => {
                match legacy
                    .into_iter()
                    .find(|candidate| !forbidden.contains(candidate))
                {
                    Some(reviewer) => (reviewer, None),
                    None => {
                        return Ok(OvertimeFlowRouteFact {
                            steps: Vec::new(),
                            blocked_reason: Some(MSG_HR_REVIEWER_REQUIRED.to_owned()),
                        });
                    }
                }
            }
            Some(hr) => (hr.user_id.clone(), Some(hr.person_id.clone())),
            None => match legacy
                .into_iter()
                .find(|candidate| !forbidden.contains(candidate))
            {
                Some(reviewer) => (reviewer, None),
                None => {
                    return Ok(OvertimeFlowRouteFact {
                        steps: Vec::new(),
                        blocked_reason: Some(MSG_HR_REVIEWER_REQUIRED.to_owned()),
                    });
                }
            },
        };
        let mut steps: Vec<OvertimeFlowRouteStepFact> =
            route.steps.into_iter().map(flow_step_from_people).collect();
        steps.push(OvertimeFlowRouteStepFact {
            user_id: reviewer.clone(),
            authority: "hr_admin".to_owned(),
            candidate_user_ids: vec![reviewer],
            required_role: None,
            stage: Some("hr_approval".to_owned()),
            snapshot: Some(json!({
                "appointmentKind": "hr",
                "appointedPersonId": appointed_person_id,
            })),
        });
        Ok(OvertimeFlowRouteFact {
            steps,
            blocked_reason: None,
        })
    }

    /// Pending saved-step pool for one ordinal of one overtime
    /// record: the saved approver of the latest `overtime`
    /// instance under the actor's company, expanded through
    /// person identities — the retained non-expense
    /// `eligibleApproverIds` seed (see module docs). No instance
    /// or ordinal reads as the empty list (absent-overtime
    /// parity); there is no expense-style revalidation.
    pub async fn overtime_pool_candidates(
        &self,
        connection: &mut PgConnection,
        actor: &OvertimeFlowFactsActor,
        record_id: &str,
        ordinal: i64,
        _now: TimestampMillis,
    ) -> TxResult<Vec<String>> {
        let instance_id: Option<String> = sqlx::query_scalar(SQL_LATEST_OVERTIME_INSTANCE)
            .bind(&actor.company_id)
            .bind(record_id)
            .fetch_optional(&mut *connection)
            .await?;
        let Some(instance_id) = instance_id else {
            return Ok(Vec::new());
        };
        let rows = sqlx::query(SQL_OVERTIME_INSTANCE_STEPS)
            .bind(&instance_id)
            .fetch_all(&mut *connection)
            .await?;
        let mut steps = Vec::with_capacity(rows.len());
        for row in rows {
            steps.push((
                row.try_get::<i64, _>("ordinal")?,
                row.try_get::<String, _>("approver_user_id")?,
            ));
        }
        let Some(approver) = saved_approver(&steps, ordinal) else {
            return Ok(Vec::new());
        };
        let mut identities = PgExpenseIdentityPort;
        identities
            .identity_ids(connection, &actor.company_id, &[approver])
            .await
    }
}

/// Overtime row facts the retained submit path gates on
/// (`OvertimeRow` subset: mode/state/creator/engagement).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OvertimeSubmitRowFacts {
    pub mode: String,
    pub state: String,
    pub created_by: String,
    pub engagement_id: String,
}

/// The retained submit authorization verdict: whether this submit
/// opens the advance-authorization approval (`phase 'start'`,
/// filtered to `department_approval` steps, next state
/// `pending_authorization`) or the full route (`phase 'request'`,
/// next state `pending_verification`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OvertimeSubmitVerdict {
    pub authorization: bool,
    pub phase: &'static str,
    pub next_state: &'static str,
    pub steps: Vec<OvertimeFlowRouteStepFact>,
}

/// Outcome of [`overtime_submit_decision`]: the ready verdict, a
/// static-gate denial (exact retained code/message), or the preview
/// blocker list. The blocked arm carries the strings because the
/// retained throw joins them (`409 OVERTIME_BLOCKED`,
/// `blockers.join(" ")`) and `BusinessError` messages are
/// `'static` — composition throws the joined message at its error
/// construction site, in retained order after the static gates.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OvertimeSubmitDecision {
    Ready(OvertimeSubmitVerdict),
    Denied(BusinessError),
    Blocked(Vec<String>),
}

/// Retained overtime submit authorization (`application/overtime.ts`
/// `applyCommand`, submit arm), in exact TS order over already-read
/// facts:
///
/// 1. permitted: submit is available only to the request creator
///    (`created_by === actor.userId`) in `draft`/`rejected`
///    (`getOvertime` permittedActions), else `403 OVERTIME_ACTION`;
/// 2. mode: the submitted details' mode must equal the row mode,
///    else `409 OVERTIME_MODE`;
/// 3. engagement: the actor's current staff engagement must still
///    be the row's, else `409 ENGAGEMENT_CHANGED`;
/// 4. blockers: the preview blockers (which already include the
///    route's `blockedReason` from setup, in setup order) deny a
///    non-save submit (`Blocked`, thrown joined as
///    `409 OVERTIME_BLOCKED` at composition);
/// 5. authorization: `mode === "advance" && !actual` where
///    `actual` is the retained derivation (`state` in
///    `authorized`/`returned` — unreachable post-gate on submit,
///    kept verbatim); the route steps filter to
///    `stage == "department_approval"` only under authorization.
///
/// Version, attachment and preview-time reads stay with the
/// composition-owned submit binding; this decision owns steps
/// 1–5 exactly.
pub fn overtime_submit_decision(
    actor_user_id: &str,
    input_mode: &str,
    row: &OvertimeSubmitRowFacts,
    staff_engagement_id: &str,
    route: &OvertimeFlowRouteFact,
    blockers: &[String],
) -> OvertimeSubmitDecision {
    use erpx_platform_shared_server::public::FailureKind;
    if row.created_by != actor_user_id || !["draft", "rejected"].contains(&row.state.as_str()) {
        return OvertimeSubmitDecision::Denied(BusinessError::new(
            FailureKind::Forbidden,
            "OVERTIME_ACTION",
            "This action is not available to you at the current stage.",
        ));
    }
    if input_mode != row.mode {
        return OvertimeSubmitDecision::Denied(BusinessError::new(
            FailureKind::Conflict,
            "OVERTIME_MODE",
            "Start a new request to change between advance and retrospective.",
        ));
    }
    if staff_engagement_id != row.engagement_id {
        return OvertimeSubmitDecision::Denied(BusinessError::new(
            FailureKind::Conflict,
            "ENGAGEMENT_CHANGED",
            "This request belongs to a previous engagement. Start a new request.",
        ));
    }
    if !blockers.is_empty() {
        return OvertimeSubmitDecision::Blocked(blockers.to_vec());
    }
    let actual = ["authorized", "returned"].contains(&row.state.as_str());
    let authorization = row.mode == "advance" && !actual;
    let steps = if authorization {
        route
            .steps
            .iter()
            .filter(|step| step.stage.as_deref() == Some("department_approval"))
            .cloned()
            .collect()
    } else {
        route.steps.clone()
    };
    OvertimeSubmitDecision::Ready(OvertimeSubmitVerdict {
        authorization,
        phase: if authorization { "start" } else { "request" },
        next_state: if authorization {
            "pending_authorization"
        } else {
            "pending_verification"
        },
        steps,
    })
}

impl PgOvertimeFlowFacts {
    /// Inherent submit-authorization decision over already-read
    /// route facts (see [`overtime_submit_decision`]); performs no
    /// reads of its own.
    pub fn submit_decision(
        &self,
        actor: &OvertimeFlowFactsActor,
        input_mode: &str,
        row: &OvertimeSubmitRowFacts,
        staff_engagement_id: &str,
        route: &OvertimeFlowRouteFact,
        blockers: &[String],
    ) -> OvertimeSubmitDecision {
        overtime_submit_decision(
            &actor.user_id,
            input_mode,
            row,
            staff_engagement_id,
            route,
            blockers,
        )
    }
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use erpx_platform_runtime_server::public::postgres::{
        DatabasePool, MigrationTrack, load_migrations, migrate_database,
    };
    use erpx_platform_shared_server::public::FailureKind;
    use sqlx::Connection;

    const NOW: i64 = 1_768_478_400_000; // 2026-01-15T12:00:00Z

    fn now() -> TimestampMillis {
        TimestampMillis::new(NOW)
    }

    fn actor(company: &str) -> OvertimeFlowFactsActor {
        OvertimeFlowFactsActor {
            user_id: "requester-user".into(),
            company_id: company.into(),
            assignment_id: "a-req".into(),
            role: "plain-role".into(),
            branch_id: Some("branch-1".into()),
            department_id: Some("dept-a".into()),
            has_inventory_read: false,
            has_commerce_read: false,
            has_leave_evidence_read: false,
            has_authority_context: true,
            session_id: Some("session-1".into()),
            authority_revision: Some(1),
            assignment_version: Some(1),
            role_revision: None,
            identity_version: None,
            emergency_until: None,
            hr_appointment_version: None,
        }
    }

    #[test]
    fn department_step_maps_field_for_field_onto_the_mirror() {
        let step = RouteStepFact {
            user_id: "head-user".into(),
            authority: "department".into(),
            candidate_user_ids: vec!["head-user".into()],
            required_role: None,
            stage: Some("department_approval".into()),
            snapshot: Some(json!({"departmentPolicyVersion": 0})),
        };
        let mapped = flow_step_from_people(step);
        assert_eq!(
            mapped,
            OvertimeFlowRouteStepFact {
                user_id: "head-user".into(),
                authority: "department".into(),
                candidate_user_ids: vec!["head-user".into()],
                required_role: None,
                stage: Some("department_approval".into()),
                snapshot: Some(json!({"departmentPolicyVersion": 0})),
            }
        );
    }

    #[test]
    fn saved_approver_selects_the_ordinal_or_none() {
        let steps = vec![(0, "head-user".to_owned()), (1, "hr-user".to_owned())];
        assert_eq!(saved_approver(&steps, 0).as_deref(), Some("head-user"));
        assert_eq!(saved_approver(&steps, 1).as_deref(), Some("hr-user"));
        assert_eq!(saved_approver(&steps, 99), None);
        assert_eq!(saved_approver(&[], 0), None);
    }

    fn submit_row(mode: &str, state: &str) -> OvertimeSubmitRowFacts {
        OvertimeSubmitRowFacts {
            mode: mode.into(),
            state: state.into(),
            created_by: "requester-user".into(),
            engagement_id: "e-req".into(),
        }
    }

    fn submit_route() -> OvertimeFlowRouteFact {
        OvertimeFlowRouteFact {
            steps: vec![
                OvertimeFlowRouteStepFact {
                    user_id: "head-user".into(),
                    authority: "department".into(),
                    candidate_user_ids: vec!["head-user".into()],
                    required_role: None,
                    stage: Some("department_approval".into()),
                    snapshot: None,
                },
                OvertimeFlowRouteStepFact {
                    user_id: "hr-user".into(),
                    authority: "hr_admin".into(),
                    candidate_user_ids: vec!["hr-user".into()],
                    required_role: None,
                    stage: Some("hr_approval".into()),
                    snapshot: None,
                },
            ],
            blocked_reason: None,
        }
    }

    fn ready(decision: OvertimeSubmitDecision) -> OvertimeSubmitVerdict {
        match decision {
            OvertimeSubmitDecision::Ready(verdict) => verdict,
            other => panic!("expected Ready, got {other:?}"),
        }
    }

    fn denied(decision: OvertimeSubmitDecision) -> BusinessError {
        match decision {
            OvertimeSubmitDecision::Denied(error) => error,
            other => panic!("expected Denied, got {other:?}"),
        }
    }

    #[test]
    fn submit_authorization_filters_department_stage_for_advance() {
        let verdict = ready(overtime_submit_decision(
            "requester-user",
            "advance",
            &submit_row("advance", "draft"),
            "e-req",
            &submit_route(),
            &[],
        ));
        assert!(verdict.authorization);
        assert_eq!(verdict.phase, "start");
        assert_eq!(verdict.next_state, "pending_authorization");
        assert_eq!(verdict.steps.len(), 1);
        assert_eq!(verdict.steps[0].user_id, "head-user");
        assert_eq!(verdict.steps[0].stage.as_deref(), Some("department_approval"));

        // Rejected rows submit through the same authorization arm.
        let verdict = ready(overtime_submit_decision(
            "requester-user",
            "advance",
            &submit_row("advance", "rejected"),
            "e-req",
            &submit_route(),
            &[],
        ));
        assert!(verdict.authorization);
    }

    #[test]
    fn submit_authorization_keeps_full_route_for_retrospective() {
        let verdict = ready(overtime_submit_decision(
            "requester-user",
            "retrospective",
            &submit_row("retrospective", "draft"),
            "e-req",
            &submit_route(),
            &[],
        ));
        assert!(!verdict.authorization);
        assert_eq!(verdict.phase, "request");
        assert_eq!(verdict.next_state, "pending_verification");
        assert_eq!(verdict.steps.len(), 2);
    }

    #[test]
    fn submit_authorization_gates_in_retained_order() {
        use erpx_platform_shared_server::public::FailureKind;
        let route = submit_route();

        // Wrong actor (not the creator): 403 before every other gate.
        let error = denied(overtime_submit_decision(
            "other-user",
            "retrospective",
            &submit_row("advance", "pending_hr"),
            "e-other",
            &route,
            &["blocked".into()],
        ));
        assert_eq!(error.kind, FailureKind::Forbidden);
        assert_eq!(error.code, "OVERTIME_ACTION");
        assert_eq!(
            error.message,
            "This action is not available to you at the current stage."
        );

        // Owner in a non-submittable state: same 403.
        let error = denied(overtime_submit_decision(
            "requester-user",
            "advance",
            &submit_row("advance", "pending_authorization"),
            "e-req",
            &route,
            &[],
        ));
        assert_eq!(error.code, "OVERTIME_ACTION");

        // Mode mismatch precedes engagement and blockers.
        let error = denied(overtime_submit_decision(
            "requester-user",
            "retrospective",
            &submit_row("advance", "draft"),
            "e-other",
            &route,
            &["blocked".into()],
        ));
        assert_eq!(error.kind, FailureKind::Conflict);
        assert_eq!(error.code, "OVERTIME_MODE");
        assert_eq!(
            error.message,
            "Start a new request to change between advance and retrospective."
        );

        // Engagement mismatch precedes blockers.
        let error = denied(overtime_submit_decision(
            "requester-user",
            "advance",
            &submit_row("advance", "draft"),
            "e-other",
            &route,
            &["blocked".into()],
        ));
        assert_eq!(error.code, "ENGAGEMENT_CHANGED");
        assert_eq!(
            error.message,
            "This request belongs to a previous engagement. Start a new request."
        );

        // Blockers ride as the ordered list (composition throws them
        // joined as 409 OVERTIME_BLOCKED, the blocked-route reason
        // first as setup pushes it).
        let decision = overtime_submit_decision(
            "requester-user",
            "advance",
            &submit_row("advance", "draft"),
            "e-req",
            &route,
            &[
                "Appoint an independent HR reviewer for this request.".into(),
                "Another overtime request overlaps this interval.".into(),
            ],
        );
        assert_eq!(
            decision,
            OvertimeSubmitDecision::Blocked(vec![
                "Appoint an independent HR reviewer for this request.".to_owned(),
                "Another overtime request overlaps this interval.".to_owned(),
            ])
        );
    }

    // -- DB-gated -----------------------------------------------------------

    async fn setup(pool: &DatabasePool) {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(&root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO organization_nodes(id,kind,slug,display_name,company_id,branch_id) VALUES \
             ('company','company','main-company','Company','company',NULL),\
             ('branch-1','branch','main','Main branch','company','branch-1'),\
             ('dept-a','department','dept-a','Department A','company','branch-1');\
             INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES \
             ('*','plain-role','Plain',true,1,'active'),\
             ('*','hr-role','HR',true,1,'active');\
             INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES \
             ('*','plain-role',1,'[]','[]','[\"holding\",\"branch\",\"department\"]','fixture',0),\
             ('*','hr-role',1,'[\"workflow.hr_admin\"]','[]','[\"holding\",\"branch\",\"department\"]','fixture',0);\
             INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('p-head','head-user','company','Head User','TH','active',1,'fixture',0,0),\
             ('p-hr','hr-user','company','HR User','TH','active',1,'fixture',0,0),\
             ('p-req','requester-user','company','Requester User','TH','active',1,'fixture',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,branch_id,department_id,worker_type,employment_type,status,start_date,end_date,manager_person_id,level_id,job_title,currency,version,created_by,created_at,updated_at) VALUES \
             ('e-head','p-head','company','branch-1','dept-a','employee','salaried','active','2000-01-01','2999-12-31',NULL,NULL,'Staff','THB',1,'fixture',0,0),\
             ('e-hr','p-hr','company','branch-1','dept-a','employee','salaried','active','2000-01-01','2999-12-31','p-head',NULL,'Staff','THB',1,'fixture',0,0),\
             ('e-req','p-req','company','branch-1','dept-a','employee','salaried','active','2000-01-01','2999-12-31','p-head',NULL,'Staff','THB',1,'fixture',0,0);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-head','head-user','plain-role','[]','company','branch-1',0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-hr','hr-user','hr-role','[]','company','branch-1',0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-req','requester-user','plain-role','[]','company','branch-1',0,9000000000000,NULL,1,'branch','branch-1',NULL,'manual',NULL);\
             INSERT INTO authority_seats(company_id,kind,scope_id,person_id,effective_at) VALUES \
             ('company','head','dept-a','p-head',0),\
             ('company','hr','company','p-hr',0),\
             ('company','ceo','company','p-head',0) ON CONFLICT (company_id,kind,scope_id) DO UPDATE SET person_id=EXCLUDED.person_id,effective_at=EXCLUDED.effective_at;\
             INSERT INTO iam_members(company_id,user_id,principal_id,person_id,status,login_policy,version) VALUES \
             ('company','alias-user','local:alias-user','p-head','active','local',1),\
             ('company','head-user','local:head-user','p-head','active','local',1),\
             ('company','hr-user','local:hr-user','p-hr','active','local',1),\
             ('company','requester-user','local:requester-user','p-req','active','local',1);\
             INSERT INTO overtime_requests(id,company_id,engagement_id,person_id,branch_id,department_id,created_by,mode,state,timezone,start_local,end_local,starts_at,ends_at,break_minutes,minutes,reason,version,created_at,updated_at) VALUES \
             ('ot-draft','company','e-req','p-req','branch-1','dept-a','requester-user','advance','draft','UTC','2026-02-01T09:00','2026-02-01T11:00',1000,2000,0,120,'Reason',1,1,1),\
             ('ot-pending','company','e-req','p-req','branch-1','dept-a','requester-user','advance','pending_authorization','UTC','2026-02-01T09:00','2026-02-01T11:00',1000,2000,0,120,'Reason',1,1,1);\
             INSERT INTO approval_instances(id,company_id,record_type,record_id,phase,cycle,requester_user_id,state,current_step,created_at,updated_at) VALUES \
             ('inst-ot-1','company','overtime','ot-pending','start',1,'requester-user','pending',0,1,1);\
             INSERT INTO approval_steps(id,instance_id,ordinal,approver_user_id,authority,state,stage) VALUES \
             ('step-ot1','inst-ot-1',0,'head-user','department','pending','department_approval'),\
             ('step-ot2','inst-ot-1',1,'hr-user','hr_admin','pending','hr_approval')",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn overtime_flow_facts_draft_route_pending_pool_and_absent_parity() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let facts = PgOvertimeFlowFacts;
            let foreign_actor = actor("other-co");
            let actor = actor("company");

            // Draft route (appointed HR seat): department step from
            // the landed department port, then the appointed HR tail.
            let draft = facts
                .overtime_route_steps(
                    &mut transaction,
                    &actor,
                    "company",
                    "requester-user",
                    &[],
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(draft.blocked_reason, None);
            assert_eq!(draft.steps.len(), 2);
            assert_eq!(draft.steps[0].user_id, "head-user");
            assert_eq!(draft.steps[0].stage.as_deref(), Some("department_approval"));
            let hr = &draft.steps[1];
            assert_eq!(hr.user_id, "hr-user");
            assert_eq!(hr.authority, "hr_admin");
            assert_eq!(hr.stage.as_deref(), Some("hr_approval"));
            assert_eq!(
                hr.snapshot.clone().unwrap(),
                json!({"appointmentKind": "hr", "appointedPersonId": "p-hr"})
            );

            // No appointed seat: legacy eligible hr_admin tail, with
            // a null appointed person in the snapshot.
            sqlx::raw_sql("DELETE FROM authority_seats WHERE company_id='company' AND kind='hr'")
                .execute(&mut *transaction)
                .await
                .unwrap();
            let legacy = facts
                .overtime_route_steps(
                    &mut transaction,
                    &actor,
                    "company",
                    "requester-user",
                    &[],
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(legacy.blocked_reason, None);
            assert_eq!(legacy.steps.len(), 2);
            assert_eq!(legacy.steps[1].user_id, "hr-user");
            assert_eq!(
                legacy.steps[1].snapshot.clone().unwrap(),
                json!({"appointmentKind": "hr", "appointedPersonId": null})
            );

            // Pending pool: saved approver identity-expanded (the
            // head person carries an alias member row).
            let pool0 = facts
                .overtime_pool_candidates(&mut transaction, &actor, "ot-pending", 0, now())
                .await
                .unwrap();
            assert_eq!(pool0.first().map(String::as_str), Some("head-user"));
            assert!(pool0.contains(&"alias-user".to_owned()));
            assert_eq!(pool0.len(), 2);
            assert_eq!(
                facts
                    .overtime_pool_candidates(&mut transaction, &actor, "ot-pending", 1, now())
                    .await
                    .unwrap(),
                vec!["hr-user".to_owned()]
            );
            assert!(
                facts
                    .overtime_pool_candidates(&mut transaction, &actor, "ot-pending", 99, now())
                    .await
                    .unwrap()
                    .is_empty()
            );

            // Absent overtime parity: no instance reads empty (the
            // overtime read itself 404s at the owner boundary);
            // a foreign-company actor reads no instance either.
            assert!(
                facts
                    .overtime_pool_candidates(&mut transaction, &actor, "ot-absent", 0, now())
                    .await
                    .unwrap()
                    .is_empty()
            );
            assert!(
                facts
                    .overtime_pool_candidates(&mut transaction, &actor, "ot-draft", 0, now())
                    .await
                    .unwrap()
                    .is_empty()
            );
            assert!(
                facts
                    .overtime_pool_candidates(
                        &mut transaction,
                        &foreign_actor,
                        "ot-pending",
                        0,
                        now()
                    )
                    .await
                    .unwrap()
                    .is_empty()
            );

            // Absent route owner: the department port's retained
            // STAFF_LINK_REQUIRED propagates (never a blocked fact).
            let error = facts
                .overtime_route_steps(
                    &mut transaction,
                    &actor,
                    "company",
                    "ghost-user",
                    &[],
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Conflict);
                    assert_eq!(error.code, "STAFF_LINK_REQUIRED");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            transaction.rollback().await.unwrap();
        })
        .await;
    }

    #[tokio::test]
    async fn submit_authorization_over_fetched_route() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let facts = PgOvertimeFlowFacts;
            let actor = actor("company");
            let route = facts
                .overtime_route_steps(
                    &mut transaction,
                    &actor,
                    "company",
                    "requester-user",
                    &[],
                    now(),
                )
                .await
                .unwrap();

            // Advance draft owned by the actor: department-filtered
            // authorization over the verbatim fetched route.
            let verdict = ready(facts.submit_decision(
                &actor,
                "advance",
                &submit_row("advance", "draft"),
                "e-req",
                &route,
                &[],
            ));
            assert!(verdict.authorization);
            assert_eq!(verdict.phase, "start");
            assert_eq!(verdict.steps.len(), 1);
            assert_eq!(verdict.steps[0].user_id, "head-user");

            // Blocked route fact (empty steps): its reason rides the
            // preview blockers and denies the submit.
            sqlx::raw_sql("DELETE FROM authority_seats WHERE company_id='company' AND kind='hr' AND person_id='p-hr'; DELETE FROM assignments WHERE user_id='hr-user'")
                .execute(&mut *transaction)
                .await
                .unwrap();
            let blocked_route = facts
                .overtime_route_steps(
                    &mut transaction,
                    &actor,
                    "company",
                    "requester-user",
                    &[],
                    now(),
                )
                .await
                .unwrap();
            let blockers = blocked_route
                .blocked_reason
                .clone()
                .into_iter()
                .collect::<Vec<_>>();
            let decision = facts.submit_decision(
                &actor,
                "advance",
                &submit_row("advance", "draft"),
                "e-req",
                &blocked_route,
                &blockers,
            );
            assert_eq!(
                decision,
                OvertimeSubmitDecision::Blocked(vec![
                    "Appoint an independent HR reviewer for this request.".to_owned(),
                ])
            );

            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
