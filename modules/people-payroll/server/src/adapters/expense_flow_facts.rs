//! Owner-local `ExpenseFlowFactsPort` reads for Workflow flow
//! resolution (`expense`): the inherent PG facts port composition
//! binds behind the workflow `PgExpenseFlowResolver`.
//!
//! Census of the workflow trait
//! (`modules/workflow/server/src/application/flow_resolution.rs`):
//!
//! ```text
//! expense_route(connection, actor, company, owner_user_id,
//!               excluded, payment, now) -> ExpenseRouteFact
//! expense_pool_candidates(connection, actor, record_id, ordinal,
//!                         now) -> Vec<String>
//! expense_spending_users(connection, actor, branch_id,
//!                        department_id, role, now) -> Vec<String>
//! ```
//!
//! where the workflow `ExpenseRouteFact` is `{ steps, blocked_reason }`
//! and each step is `{ user_id, authority, candidate_user_ids,
//! required_role, stage, snapshot_department_policy }`.
//!
//! People Payroll has no workflow dependency (see `Cargo.toml`), so
//! this crate cannot name `FlowResolutionActor` or the workflow fact
//! types. Following the Commerce precedent
//! (`PgCommerceOrderFlowFacts::order_facts` inherent, composition
//! maps 1:1 onto the workflow trait), this module carries:
//!
//! * [`ExpenseFlowFactsActor`] — field-for-field mirror of the
//!   workflow `FlowResolutionActor`. Composition projects its
//!   authorized context onto these fields 1:1 (same field names and
//!   types). Only `company_id` is consumed below: the retained TS
//!   ports behind the trait (`expenseRoute(company, owner, excluded,
//!   departmentOnly, kind)`, `expensePoolCandidates(instance, step,
//!   steps)`, `spendingUsers(scope, role)`) never read the actor —
//!   the company/scope comes from the explicit argument or from the
//!   document/instance row, exactly as here.
//! * [`ExpenseFlowRouteFact`] / [`ExpenseFlowRouteStepFact`] —
//!   field-for-field mirrors of the workflow facts above.
//!   Composition copies them 1:1 into
//!   `workflow::ExpenseRouteFact` / `ExpenseRouteStepFact`.
//!
//! TS derivation (workflow `application/flow-routing.ts`
//! `definitions("expense")`, whose Rust port is
//! `adapters/flow_resolution.rs`), executed verbatim via the landed
//! owner fns:
//!
//! * fresh route only when no approval steps are saved:
//!   `expenseRoute(company, owner, [prepared_by || created_by],
//!   false, request_kind == "payment" ? "payment" : "expense")` —
//!   here `payment: bool` maps to `SpendingKind::Payment` /
//!   `SpendingKind::Expense`, `department_only` stays `false`, and
//!   the landed [`expense_route`] runs with
//!   [`PgExpenseDepartmentPort`]. The people-local route fact's
//!   `scope` is dropped (the workflow fact carries none; TS
//!   `definitions` consumes only `steps`/`blockedReason`), and
//!   `snapshot_department_policy` derives as "the step snapshot
//!   object contains `departmentPolicyVersion`" — the TS
//!   `snapshot?.departmentPolicyVersion !== undefined` test, so a
//!   present `0`/`null` value counts, mirroring the workflow
//!   domain's own derivation for saved request steps.
//! * pool candidates only for a saved step carrying an approver
//!   pool, against a saved instance: the workflow adapter reads the
//!   latest expense instance + steps, then calls this port with
//!   `(record_id, ordinal)`. This inherent fn performs that same
//!   read (workflow `readDefinitionsInstance` /
//!   `readDefinitionsApprovalSteps` provenance, subset columns as in
//!   `expense_approval`) and delegates to the landed
//!   [`expense_pool_candidates`] with the PG department/identity
//!   ports. Absent instance, absent step, a step without a pool, or
//!   an absent claim inside the landed fn all read as the empty
//!   candidate list — exactly the TS `claim` null arm
//!   (`createExpensePoolCandidates` returns `[]`) and the workflow
//!   adapter's `has_instance`/`has_approver_pool` gates.
//! * strict spending pools: `spendingUsers(scope, role)` mapped to
//!   user ids (TS `.map(p => p.user_id!)`), with the scope company
//!   taken from `actor.company_id`. The workflow adapter only calls
//!   this for strict (`spendingPolicy`) snapshots; the document
//!   company it scopes by is the actor's company by construction
//!   (its document read is company-scoped to the actor).
//!
//! Absent-expense parity is split exactly as retained/the workflow
//! resolver has it: the *document* read (`finance_expenses` by
//! company+id) is the resolver's `FLOW_NOT_FOUND` arm and resolves
//! the batch item to `None` there; this facts port owns no record
//! read, so an absent expense surfaces here as an empty pool list
//! (no instance/claim), and an absent route owner surfaces as a
//! blocked route fact from the landed [`expense_route`] — never a
//! fabricated `None` success.
use crate::adapters::expense_ports::{PgExpenseDepartmentPort, PgExpenseIdentityPort};
use crate::adapters::expense_route::{
    ExpenseRouteFact as PeopleExpenseRouteFact, PoolInstanceFact, PoolStepFact, SpendingKind,
    expense_pool_candidates, expense_route,
};
use crate::adapters::spending_users::{SpendingScope, spending_users};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, TimestampMillis};
use serde_json::Value;
use sqlx::{PgConnection, Row};

type TxResult<T> = Result<T, PgTransactionError<BusinessError>>;

/// The actor facts the workflow `ExpenseFlowFactsPort` methods bind,
/// mirrored field-for-field from the workflow `FlowResolutionActor`
/// (see module docs). Composition projects its authorized context
/// onto every field 1:1; only `company_id` is consumed by these
/// reads, exactly as the retained TS ports ignore the actor.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpenseFlowFactsActor {
    pub user_id: String,
    pub company_id: String,
    pub assignment_id: String,
    pub role: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub has_inventory_read: bool,
    pub has_commerce_read: bool,
    pub has_leave_evidence_read: bool,
    pub has_authority_context: bool,
    pub session_id: Option<String>,
    pub authority_revision: Option<i64>,
    pub assignment_version: Option<i64>,
    pub role_revision: Option<i64>,
    pub identity_version: Option<i64>,
    pub emergency_until: Option<i64>,
    pub hr_appointment_version: Option<i64>,
}

/// One fresh-route step: field-for-field mirror of the workflow
/// `ExpenseRouteStepFact`. `snapshot_department_policy` is the
/// workflow derivation of the retained snapshot test (see module
/// docs), replacing the people-local step's full `snapshot` value.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExpenseFlowRouteStepFact {
    pub user_id: String,
    pub authority: String,
    pub candidate_user_ids: Vec<String>,
    pub required_role: Option<String>,
    pub stage: Option<String>,
    pub snapshot_department_policy: bool,
}

/// The fresh expense route: field-for-field mirror of the workflow
/// `ExpenseRouteFact` (`steps` + `blocked_reason`; the people-local
/// route scope is dropped, as the workflow fact carries none).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ExpenseFlowRouteFact {
    pub steps: Vec<ExpenseFlowRouteStepFact>,
    pub blocked_reason: Option<String>,
}

/// Retained `snapshot?.departmentPolicyVersion !== undefined`:
/// the snapshot is an object carrying the key (any value counts).
fn snapshot_has_department_policy(snapshot: Option<&Value>) -> bool {
    snapshot
        .and_then(Value::as_object)
        .is_some_and(|object| object.contains_key("departmentPolicyVersion"))
}

/// The retained `request_kind == "payment" ? "payment" : "expense"`
/// kind selection of the fresh-route read.
fn spending_kind(payment: bool) -> SpendingKind {
    if payment {
        SpendingKind::Payment
    } else {
        SpendingKind::Expense
    }
}

/// Map the landed people-local route fact onto the workflow-mirror
/// fact: scope dropped, snapshot reduced to the department-policy
/// verdict, blocked reason copied verbatim.
fn flow_route_from_people(route: PeopleExpenseRouteFact) -> ExpenseFlowRouteFact {
    ExpenseFlowRouteFact {
        steps: route
            .steps
            .into_iter()
            .map(|step| ExpenseFlowRouteStepFact {
                user_id: step.user_id,
                authority: step.authority,
                candidate_user_ids: step.candidate_user_ids,
                required_role: step.required_role,
                stage: step.stage,
                snapshot_department_policy: snapshot_has_department_policy(step.snapshot.as_ref()),
            })
            .collect(),
        blocked_reason: route.blocked_reason,
    }
}

/// Workflow `readDefinitionsInstance` (latest expense instance),
/// subset columns the pool revalidation binds. Binds: company,
/// record_id.
const SQL_LATEST_EXPENSE_INSTANCE: &str = "SELECT id,company_id,branch_id,department_id FROM approval_instances WHERE company_id=$1 AND record_type='expense' AND record_id=$2 ORDER BY insertion_order DESC LIMIT 1";

/// Workflow `readDefinitionsApprovalSteps` (steps by instance,
/// ordinal order), subset columns `PoolStepFact` consumes.
/// Binds: instance_id.
const SQL_EXPENSE_INSTANCE_STEPS: &str = "SELECT ordinal,approver_user_id,state,stage,required_role,approver_pool_json,route_snapshot_json FROM approval_steps WHERE instance_id=$1 ORDER BY ordinal";

#[derive(Clone, Debug)]
struct InstanceRow {
    id: String,
    company_id: String,
    branch_id: Option<String>,
    department_id: Option<String>,
}

#[derive(Clone, Debug)]
struct StepRow {
    ordinal: i64,
    approver_user_id: String,
    state: String,
    stage: Option<String>,
    required_role: Option<String>,
    approver_pool_json: Option<String>,
    route_snapshot_json: Option<String>,
}

impl StepRow {
    fn has_pool(&self) -> bool {
        self.approver_pool_json
            .as_deref()
            .is_some_and(|value| !value.is_empty())
    }

    fn snapshot(&self) -> Value {
        serde_json::from_str(self.route_snapshot_json.as_deref().unwrap_or("{}"))
            .unwrap_or(Value::Null)
    }

    fn pool_fact(&self) -> PoolStepFact {
        PoolStepFact {
            ordinal: self.ordinal,
            approver_user_id: self.approver_user_id.clone(),
            state: self.state.clone(),
            stage: self.stage.clone(),
            required_role: self.required_role.clone(),
            candidate_user_ids: self
                .approver_pool_json
                .as_deref()
                .and_then(|raw| serde_json::from_str::<Vec<String>>(raw).ok())
                .unwrap_or_default(),
            snapshot: Some(self.snapshot()),
        }
    }
}

/// Workflow `ExpenseFlowFactsPort` binding (adapter shape): the
/// landed people-local route/pool/spending reads above, projected
/// by composition onto the workflow facts 1:1 in the trait impl it
/// writes. Stateless; every read runs on the caller's connection.
pub struct PgExpenseFlowFacts;

impl PgExpenseFlowFacts {
    /// Fresh spending route for one owner with no saved steps
    /// (the workflow adapter's `approvalSteps.is_empty()` arm):
    /// `payment` selects the `payment` spending kind, otherwise
    /// `expense`; `excluded` is the retained
    /// `[prepared_by || created_by]` of the caller. The landed
    /// modern `expense_route` runs verbatim with the PG department
    /// port; a blocked route returns its blocked fact unchanged.
    pub async fn expense_route(
        &self,
        connection: &mut PgConnection,
        _actor: &ExpenseFlowFactsActor,
        company: &str,
        owner_user_id: &str,
        excluded: &[&str],
        payment: bool,
        now: TimestampMillis,
    ) -> TxResult<ExpenseFlowRouteFact> {
        let excluded: Vec<String> = excluded.iter().map(|id| (*id).to_owned()).collect();
        let mut department = PgExpenseDepartmentPort;
        let route = expense_route(
            connection,
            &mut department,
            company,
            owner_user_id,
            &excluded,
            false,
            spending_kind(payment),
            now,
        )
        .await?;
        Ok(flow_route_from_people(route))
    }

    /// Saved-pool revalidation for one step ordinal of one expense
    /// record (the workflow adapter's pool gate): reads the latest
    /// expense instance and its steps under the actor's company,
    /// then runs the landed `expense_pool_candidates` verbatim for
    /// the pooled step at `ordinal`. No instance, no such step, or
    /// a step without an approver pool reads as the empty list,
    /// exactly as retained.
    pub async fn expense_pool_candidates(
        &self,
        connection: &mut PgConnection,
        actor: &ExpenseFlowFactsActor,
        record_id: &str,
        ordinal: i64,
        now: TimestampMillis,
    ) -> TxResult<Vec<String>> {
        let instance_row = sqlx::query(SQL_LATEST_EXPENSE_INSTANCE)
            .bind(&actor.company_id)
            .bind(record_id)
            .fetch_optional(&mut *connection)
            .await?;
        let Some(instance_row) = instance_row else {
            return Ok(Vec::new());
        };
        let instance = InstanceRow {
            id: instance_row.try_get("id")?,
            company_id: instance_row
                .try_get::<Option<String>, _>("company_id")?
                .unwrap_or_else(|| actor.company_id.clone()),
            branch_id: instance_row.try_get("branch_id")?,
            department_id: instance_row.try_get("department_id")?,
        };
        let step_rows = sqlx::query(SQL_EXPENSE_INSTANCE_STEPS)
            .bind(&instance.id)
            .fetch_all(&mut *connection)
            .await?;
        let mut steps = Vec::with_capacity(step_rows.len());
        for row in step_rows {
            steps.push(StepRow {
                ordinal: row.try_get("ordinal")?,
                approver_user_id: row.try_get("approver_user_id")?,
                state: row.try_get("state")?,
                stage: row.try_get("stage")?,
                required_role: row.try_get("required_role")?,
                approver_pool_json: row.try_get("approver_pool_json")?,
                route_snapshot_json: row.try_get("route_snapshot_json")?,
            });
        }
        let Some(step) = steps.iter().find(|step| step.ordinal == ordinal) else {
            return Ok(Vec::new());
        };
        if !step.has_pool() {
            return Ok(Vec::new());
        }
        let instance_fact = PoolInstanceFact {
            record_id: record_id.to_owned(),
            company_id: instance.company_id,
            branch_id: instance.branch_id,
            department_id: instance.department_id,
        };
        let step_fact = step.pool_fact();
        let facts: Vec<PoolStepFact> = steps.iter().map(StepRow::pool_fact).collect();
        let mut department = PgExpenseDepartmentPort;
        let mut identities = PgExpenseIdentityPort;
        expense_pool_candidates(
            connection,
            &mut department,
            &mut identities,
            &instance_fact,
            &step_fact,
            &facts,
            now,
        )
        .await
    }

    /// Strict `spendingUsers(scope, role)` user ids for the actor's
    /// company at the given branch/department scope (the workflow
    /// adapter's strict-snapshot pools for finance approvers and
    /// treasurers).
    pub async fn expense_spending_users(
        &self,
        connection: &mut PgConnection,
        actor: &ExpenseFlowFactsActor,
        branch_id: Option<&str>,
        department_id: Option<&str>,
        role: &str,
        now: TimestampMillis,
    ) -> TxResult<Vec<String>> {
        let scope = SpendingScope {
            company_id: actor.company_id.clone(),
            branch_id: branch_id.map(str::to_owned),
            department_id: department_id.map(str::to_owned),
        };
        Ok(spending_users(connection, &scope, Some(role), now)
            .await?
            .into_iter()
            .map(|person| person.user_id)
            .collect())
    }
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use crate::adapters::expense_route::{ExpenseRouteFact, RouteStepFact};
    use crate::adapters::spending_users::SpendingScope;
    use erpx_platform_runtime_server::public::postgres::{
        DatabasePool, MigrationTrack, load_migrations, migrate_database,
    };
    use serde_json::json;
    use sqlx::Connection;

    const NOW: i64 = 1_768_478_400_000; // 2026-01-15T12:00:00Z

    fn now() -> TimestampMillis {
        TimestampMillis::new(NOW)
    }

    fn actor() -> ExpenseFlowFactsActor {
        ExpenseFlowFactsActor {
            user_id: "boss-user".into(),
            company_id: "company".into(),
            assignment_id: "a-boss".into(),
            role: "holding_owner".into(),
            branch_id: Some("branch".into()),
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
    fn snapshot_policy_verdict_counts_any_present_value() {
        // TS `departmentPolicyVersion !== undefined`: present 0/null
        // count; absent, null snapshot and non-objects do not.
        assert!(snapshot_has_department_policy(Some(
            &json!({"departmentPolicyVersion": 0})
        )));
        assert!(snapshot_has_department_policy(Some(
            &json!({"departmentPolicyVersion": null})
        )));
        assert!(!snapshot_has_department_policy(Some(&json!({}))));
        assert!(!snapshot_has_department_policy(Some(&Value::Null)));
        assert!(!snapshot_has_department_policy(Some(&json!("dept"))));
        assert!(!snapshot_has_department_policy(None));
    }

    #[test]
    fn payment_flag_selects_the_retained_spending_kind() {
        assert_eq!(spending_kind(false).as_str(), "expense");
        assert_eq!(spending_kind(true).as_str(), "payment");
    }

    #[test]
    fn people_route_maps_1_to_1_onto_the_workflow_mirror_fact() {
        let route = ExpenseRouteFact {
            scope: SpendingScope {
                company_id: "company".into(),
                branch_id: Some("branch".into()),
                department_id: Some("dept-a".into()),
            },
            steps: vec![
                RouteStepFact {
                    user_id: "boss-user".into(),
                    authority: "department".into(),
                    candidate_user_ids: vec!["boss-user".into()],
                    required_role: None,
                    stage: Some("department_approval".into()),
                    snapshot: Some(json!({"departmentPolicyVersion": 2})),
                },
                RouteStepFact {
                    user_id: "preparer-user".into(),
                    authority: "named".into(),
                    candidate_user_ids: vec!["preparer-user".into(), "preparer2-user".into()],
                    required_role: Some("finance_preparer".into()),
                    stage: Some("accounts_review".into()),
                    snapshot: Some(json!({"spendingPolicy": 1})),
                },
            ],
            blocked_reason: None,
        };
        let mapped = flow_route_from_people(route);
        assert_eq!(
            mapped,
            ExpenseFlowRouteFact {
                steps: vec![
                    ExpenseFlowRouteStepFact {
                        user_id: "boss-user".into(),
                        authority: "department".into(),
                        candidate_user_ids: vec!["boss-user".into()],
                        required_role: None,
                        stage: Some("department_approval".into()),
                        snapshot_department_policy: true,
                    },
                    ExpenseFlowRouteStepFact {
                        user_id: "preparer-user".into(),
                        authority: "named".into(),
                        candidate_user_ids: vec!["preparer-user".into(), "preparer2-user".into()],
                        required_role: Some("finance_preparer".into()),
                        stage: Some("accounts_review".into()),
                        snapshot_department_policy: false,
                    },
                ],
                blocked_reason: None,
            }
        );

        // Blocked routes keep their reason and empty step list.
        let blocked = flow_route_from_people(ExpenseRouteFact {
            scope: SpendingScope {
                company_id: "company".into(),
                branch_id: None,
                department_id: None,
            },
            steps: Vec::new(),
            blocked_reason: Some("Assign a reporting manager.".into()),
        });
        assert!(blocked.steps.is_empty());
        assert_eq!(
            blocked.blocked_reason.as_deref(),
            Some("Assign a reporting manager.")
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
             ('branch','branch','main','Main branch','company','branch'),\
             ('dept-a','department','dept-a','Department A','company','branch');\
             INSERT INTO staff_levels(id,company_id,code,name,rank,active,version,created_at,updated_at,level_number) VALUES \
             ('l1','company','L1','CEO',60,1,1,0,0,1),\
             ('l2','company','L2','Executive',50,1,1,0,0,2),\
             ('l3','company','L3','Manager',40,1,1,0,0,3),\
             ('l4','company','L4','Senior',30,1,1,0,0,4),\
             ('l6','company','L6','Staff',10,1,1,0,0,6),\
             ('lx','company','LX','Retired',1,0,1,0,0,5);\
             INSERT INTO organization_positions(id,company_id,branch_id,department_id,title,level_id,reports_to_position_id,is_ceo,active,version,created_by,created_at,updated_at,requirements,roster_required) VALUES \
             ('pos-ceo','company','branch','dept-a','Chief Executive','l1',NULL,1,1,1,'system',0,0,'',0),\
             ('pos-staff','company','branch','dept-a','Specialist','l3',NULL,0,1,1,'system',0,0,'',0);\
             INSERT INTO spending_approval_templates(company_id,version,exceptions_json,reason,updated_by,updated_at) VALUES \
             ('company',2,'[]','Template reason','system',0);\
             INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('p-boss','boss-user','company','Boss User','TH','active',1,'system',0,0),\
             ('p-claim','claimant-user','company','Claimant User','TH','active',1,'system',0,0),\
             ('p-pre','preparer-user','company','Preparer A','TH','active',1,'system',0,0),\
             ('p-pre2','preparer2-user','company','Preparer B','TH','active',1,'system',0,0),\
             ('p-rev','reviewer-user','company','Reviewer User','TH','active',1,'system',0,0),\
             ('p-pay','payer-user','company','Payer User','TH','active',1,'system',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,branch_id,department_id,worker_type,employment_type,status,start_date,end_date,manager_person_id,job_title,currency,version,created_by,created_at,updated_at,level_id,position_id) VALUES \
             ('e-boss','p-boss','company','branch','dept-a','employee','salaried','active','2020-01-01',NULL,NULL,'Executive','THB',1,'system',0,0,'l1','pos-ceo'),\
             ('e-claim','p-claim','company','branch','dept-a','employee','salaried','active','2020-01-01',NULL,'p-boss','Claimant','THB',1,'system',0,0,'l4','pos-staff'),\
             ('e-pre','p-pre','company','branch','dept-a','employee','salaried','active','2020-01-01',NULL,'p-boss','Preparer','THB',1,'system',0,0,'l3','pos-staff'),\
             ('e-pre2','p-pre2','company','branch','dept-a','employee','salaried','active','2020-01-01',NULL,'p-boss','Preparer Two','THB',1,'system',0,0,'l3','pos-staff'),\
             ('e-rev','p-rev','company','branch','dept-a','employee','salaried','active','2020-01-01',NULL,'p-boss','Reviewer','THB',1,'system',0,0,'l2','pos-staff'),\
             ('e-pay','p-pay','company','branch','dept-a','employee','salaried','active','2020-01-01',NULL,'p-boss','Payer','THB',1,'system',0,0,'l6','pos-staff');\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-boss','boss-user','holding_owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-claim','claimant-user','employee','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-pre','preparer-user','finance_preparer','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-pre2','preparer2-user','finance_preparer','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-rev','reviewer-user','finance_approver','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-pay','payer-user','treasury','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL);\
             INSERT INTO authority_seats(company_id,kind,scope_id,person_id,effective_at) VALUES \
             ('company','head','dept-a','p-boss',0),\
             ('company','ceo','company','p-boss',0) ON CONFLICT (company_id,kind,scope_id) DO UPDATE SET person_id=EXCLUDED.person_id,effective_at=EXCLUDED.effective_at;\
             INSERT INTO finance_charts(id,company_id,name,base_currency,status,version,created_by,created_at,updated_at) VALUES \
             ('chart','company','Chart','THB','active',1,'system',0,0);\
             INSERT INTO finance_accounts(id,chart_id,company_id,code,name,category,currency,is_control,status,version,created_at,updated_at) VALUES \
             ('acct','chart','company','5100','Expense','expense','THB',0,'active',1,0,0);\
             INSERT INTO finance_expenses(id,company_id,employee_id,engagement_id,branch_id,department_id,claimant_user_id,claimant_name,expense_date,merchant,currency,amount_minor,tax_minor,category_account_id,receipt_reference,business_purpose,prepared_by,status,workflow_version,workflow_stage,version,created_by,created_at,updated_at,accounting_json,request_kind) VALUES \
             ('exp-draft','company','p-claim','e-claim','branch','dept-a','claimant-user','Claimant User','2026-01-10','Shop','THB',1000,0,'acct','R1','Purpose','preparer-user','draft',2,'draft',1,'claimant-user',0,0,'{\"preparedBy\":\"preparer-user\"}','expense'),\
             ('exp-pending','company','p-claim','e-claim','branch','dept-a','claimant-user','Claimant User','2026-01-10','Shop','THB',1000,0,'acct','R2','Purpose','preparer-user','in_review',2,'accounts_review',1,'claimant-user',0,0,'{\"preparedBy\":\"preparer-user\"}','expense');\
             INSERT INTO approval_instances(id,company_id,branch_id,department_id,record_type,record_id,phase,cycle,requester_user_id,assignee_user_id,state,current_step,blocked_reason,version,created_at,updated_at) VALUES \
             ('inst-pending','company','branch','dept-a','expense','exp-pending','request',1,'claimant-user','preparer-user','pending',1,NULL,1,1,1);\
             INSERT INTO approval_steps(id,instance_id,ordinal,approver_user_id,authority,state,approver_pool_json,required_role,stage,route_snapshot_json) VALUES \
             ('step-0','inst-pending',0,'boss-user','department','approved',NULL,NULL,'department_approval','{\"departmentPolicyVersion\":2}'),\
             ('step-1','inst-pending',1,'preparer-user','named','pending','[\"preparer-user\",\"preparer2-user\"]','finance_preparer','accounts_review','{}')",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn expense_flow_facts_draft_route_pending_pool_and_absent_parity() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let facts = PgExpenseFlowFacts;
            let actor = actor();

            // Draft (no saved steps): the fresh route is the modern
            // spending route — department policy step first, then the
            // independent Accounting stages.
            let draft = facts
                .expense_route(
                    &mut transaction,
                    &actor,
                    "company",
                    "claimant-user",
                    &["preparer-user"],
                    false,
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(draft.blocked_reason, None);
            assert_eq!(
                draft
                    .steps
                    .iter()
                    .map(|s| s.stage.as_deref())
                    .collect::<Vec<_>>(),
                [
                    Some("department_approval"),
                    Some("accounts_review"),
                    Some("accounts_approval"),
                ]
            );
            assert_eq!(draft.steps[0].user_id, "boss-user");
            assert!(draft.steps[0].snapshot_department_policy);
            assert_eq!(
                draft.steps[1].required_role.as_deref(),
                Some("finance_preparer")
            );
            assert!(
                draft.steps[1]
                    .candidate_user_ids
                    .contains(&"preparer2-user".to_owned())
            );
            assert_eq!(draft.steps[2].user_id, "reviewer-user");

            // Payment kind selects the payment spending route; the
            // claimant's profile is complete either way.
            let payment = facts
                .expense_route(
                    &mut transaction,
                    &actor,
                    "company",
                    "claimant-user",
                    &["preparer-user"],
                    true,
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(payment, draft);

            // Pending (saved instance + pooled step): fresh route is
            // not consulted by the workflow resolver; the pooled
            // step revalidates to the surviving preparer only (the
            // recorded preparer and the approved department approver
            // are both forbidden).
            let pool = facts
                .expense_pool_candidates(&mut transaction, &actor, "exp-pending", 1, now())
                .await
                .unwrap();
            assert_eq!(pool, vec!["preparer2-user".to_owned()]);
            // The non-pooled approved step and unknown ordinals read
            // empty, exactly as the workflow pool gate has it.
            assert!(facts
                .expense_pool_candidates(&mut transaction, &actor, "exp-pending", 0, now())
                .await
                .unwrap()
                .is_empty());
            assert!(facts
                .expense_pool_candidates(&mut transaction, &actor, "exp-pending", 99, now())
                .await
                .unwrap()
                .is_empty());

            // Absent expense: no instance (and no route claim) reads
            // as the empty pool list — the TS `claim == null` arm.
            // The workflow resolver turns the absent *document*
            // into FLOW_NOT_FOUND (batch None) before this port.
            assert!(facts
                .expense_pool_candidates(&mut transaction, &actor, "exp-absent", 1, now())
                .await
                .unwrap()
                .is_empty());
            assert!(facts
                .expense_pool_candidates(&mut transaction, &actor, "exp-draft", 1, now())
                .await
                .unwrap()
                .is_empty());

            // Absent route owner: blocked fact, never a success.
            let absent = facts
                .expense_route(
                    &mut transaction,
                    &actor,
                    "company",
                    "ghost-user",
                    &[],
                    false,
                    now(),
                )
                .await
                .unwrap();
            assert!(absent.steps.is_empty());
            assert_eq!(
                absent.blocked_reason.as_deref(),
                Some(
                    "An active employee or contractor engagement and account are required in this company."
                )
            );

            // Strict spending pools by role at the document scope.
            assert_eq!(
                facts
                    .expense_spending_users(
                        &mut transaction,
                        &actor,
                        Some("branch"),
                        Some("dept-a"),
                        "finance_approver",
                        now(),
                    )
                    .await
                    .unwrap(),
                vec!["reviewer-user".to_owned()]
            );
            assert_eq!(
                facts
                    .expense_spending_users(
                        &mut transaction,
                        &actor,
                        Some("branch"),
                        Some("dept-a"),
                        "treasury",
                        now(),
                    )
                    .await
                    .unwrap(),
                vec!["payer-user".to_owned()]
            );

            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
