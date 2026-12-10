//! PostgreSQL flow-resolution batch adapter.
//!
//! Owns the workflow-owned half of the retained `resolveFlow` batch:
//! the `companyAuthority(actor)` read (default `organization.manage`,
//! holding scope, bound to the actor's selected assignment — the exact
//! predicate of the Identity `pc_staff_company_authority` read plan)
//! and the aligned batch driver in
//! `application::flow_resolution`. The per-item flow read (purchase
//! guard, flow record, definitions, decoration) belongs to the owning
//! crates and is bound through [`FlowItemResolver`] by composition;
//! this adapter never fabricates a flow fact itself.
use crate::application::flow_resolution::{
    CompanyAuthorityReader, FlowItemResolver, FlowReads, resolve_flow_batch_with,
};
use crate::domain::flow_resolution::{
    FlowResolutionActor, FlowResolutionRef, ResolvedFlowFact, RoutingFlowFact,
};
use crate::domain::routing_attention::FlowKind;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, TimestampMillis};
use sqlx::PgConnection;

/// The retained `companyAuthority` default permission.
pub const COMPANY_MANAGE_PERMISSION: &str = "organization.manage";

/// Reads live company authority on the caller's connection: an active,
/// unrevoked, holding-scope assignment (the actor's selected
/// assignment) whose role grants `organization.manage` for the
/// selected company at `now`. This is the retained
/// `SQL_STAFF_COMPANY_AUTHORITY` predicate with the permission and the
/// two `now` binds in their original positions.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PgCompanyAuthority;

impl CompanyAuthorityReader for PgCompanyAuthority {
    fn company_authority<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, bool, BusinessError> {
        Box::pin(async move {
            let now = now.get();
            sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM assignments WHERE id=$1 AND company_id=$2 \
                 AND iam_role_allows(role,company_id,$3) \
                 AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
                 AND scope_kind='holding' AND revoked_at IS NULL \
                 AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
                 AND iam_principal_active(user_id,company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
                 AND valid_from<=$4 AND valid_until>$5)",
            )
            .bind(&actor.assignment_id)
            .bind(&actor.company_id)
            .bind(COMPANY_MANAGE_PERMISSION)
            .bind(now)
            .bind(now)
            .fetch_one(&mut *connection)
            .await
            .map_err(PgTransactionError::from)
        })
    }
}

/// The composition seam for the Work Projection routing probe: holds
/// the bound per-item resolver and resolves a whole ref batch on the
/// caller's Holding connection, attaching the one live
/// `companyAuthority` fact per the exact batch contract in
/// `application::flow_resolution`.
#[derive(Debug)]
pub struct PgFlowRouting<R> {
    resolver: R,
}

impl<R: FlowItemResolver> PgFlowRouting<R> {
    pub fn new(resolver: R) -> Self {
        Self { resolver }
    }

    pub fn resolver(&self) -> &R {
        &self.resolver
    }

    pub async fn resolve_batch(
        &self,
        connection: &mut PgConnection,
        actor: &FlowResolutionActor,
        items: &[FlowResolutionRef],
        now: TimestampMillis,
    ) -> Result<Vec<Option<RoutingFlowFact>>, PgTransactionError<BusinessError>> {
        let mut reads = PgReads {
            resolver: &self.resolver,
            authority: &PgCompanyAuthority,
            actor,
            now,
        };
        resolve_flow_batch_with(connection, &mut reads, items).await
    }
}

/// Binds the two batch reads to one caller connection for a single
/// `resolve_batch` call. Dropping it ends every borrow it created.
struct PgReads<'r> {
    resolver: &'r dyn FlowItemResolver,
    authority: &'r dyn CompanyAuthorityReader,
    actor: &'r FlowResolutionActor,
    now: TimestampMillis,
}

impl FlowReads<PgConnection> for PgReads<'_> {
    fn resolve_item<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        kind: FlowKind,
        id: &'a str,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        self.resolver
            .resolve_flow_item(connection, self.actor, kind, id, self.now)
    }

    fn read_authority<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
    ) -> PgWorkFuture<'a, bool, BusinessError> {
        self.authority
            .company_authority(connection, self.actor, self.now)
    }
}

use crate::adapters::flow_resolution_sql::{
    SQL_WORKFLOW_FLOW_ROUTING_PEOPLE, SQL_WORKFLOW_ROLE_USERS,
};
use crate::domain::flow_resolution::{
    ApprovalStepFact, DefinitionInputs, definitions, flow_blocker, step_blocker,
};
use erpx_platform_shared_server::public::FailureKind;
use sqlx::{AssertSqlSafe, Column, Row};
use std::collections::{BTreeMap, HashMap, HashSet};

fn flow_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "FLOW_NOT_FOUND",
        "Workflow document not found in this company.",
    )
}

fn flow_document_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FLOW_DOCUMENT_INVALID",
        "The workflow document facts are invalid.",
    )
}

/// The unguarded resolver's refusal for kinds it does not implement
/// (the seven purchase-guarded kinds). Deliberately non-skip: binding
/// this resolver for a guarded kind must fail loudly, never silently
/// drop items.
fn flow_kind_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FLOW_KIND_NOT_IN_THIS_RESOLVER",
        "This resolver covers only the unguarded flow kinds.",
    )
}

/// Non-service requests route through the People Payroll spending
/// route ports, which have no native workflow-crate binding yet (see
/// the resolver documentation). Non-skip for the same reason.
fn flow_request_route_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FLOW_REQUEST_ROUTE_PORT_UNAVAILABLE",
        "The request spending-route ports are not bound in this resolver.",
    )
}

type TxResult<T> = Result<T, PgTransactionError<BusinessError>>;

/// Retained `Row` access: `str()` of a missing/null/non-text value is
/// the empty string; JSON scalars stringify like JS `String(value)`.
fn text_of(row: &sqlx::postgres::PgRow, name: &str) -> String {
    if let Ok(Some(value)) = row.try_get::<Option<String>, _>(name) {
        return value;
    }
    if let Ok(Some(value)) = row.try_get::<Option<serde_json::Value>, _>(name) {
        return match value {
            serde_json::Value::String(text) => text,
            other => other.to_string(),
        };
    }
    if let Ok(Some(value)) = row.try_get::<Option<i64>, _>(name) {
        return value.to_string();
    }
    if let Ok(Some(value)) = row.try_get::<Option<bool>, _>(name) {
        return value.to_string();
    }
    String::new()
}

fn row_fields(row: &sqlx::postgres::PgRow) -> BTreeMap<String, String> {
    row.columns()
        .iter()
        .map(|column| {
            let name = column.name().to_owned();
            (name.clone(), text_of(row, &name))
        })
        .collect()
}

fn field<'a>(row: &'a BTreeMap<String, String>, name: &str) -> &'a str {
    row.get(name).map(String::as_str).unwrap_or("")
}

struct Scope {
    company: String,
    branch: Option<String>,
    department: Option<String>,
}

fn scope_for(row: &BTreeMap<String, String>) -> Scope {
    let branch = field(row, "branch_id");
    let department = field(row, "department_id");
    Scope {
        company: field(row, "company_id").to_owned(),
        branch: if branch.is_empty() {
            None
        } else {
            Some(branch.to_owned())
        },
        department: if department.is_empty() {
            None
        } else {
            Some(department.to_owned())
        },
    }
}

/// First real `FlowItemResolver`: the four unguarded kinds
/// (`staff_task`, `request`, `payroll`, `record`) with the exact TS
/// `readFlow` current/blocker derivation — per-kind flow record
/// (`SELECT *` company-scoped, the owner native plans), the retained
/// `definitions()` branch, then step materialization over saved route
/// primaries, flow defaults, the active people/members roster and
/// current-person principals. No purchase guards run for these kinds,
/// and payroll's purchased-history decoration is a purchase refusal
/// (its only fact effect), so it is not replicated here.
///
/// Deliberate bounds, all failing loud rather than guessing:
/// - guarded kinds (`invoice`, `journal`, `expense`, `leave`, `order`,
///   `stock_count`, `transfer`) refuse with
///   `FLOW_KIND_NOT_IN_THIS_RESOLVER`;
/// - non-`service` `request` rows refuse with
///   `FLOW_REQUEST_ROUTE_PORT_UNAVAILABLE` (their steps come from the
///   People Payroll `expenseRoute`/`spendingStepCandidates` ports,
///   not yet native in this crate);
/// - the `recorded`/`upcoming` step statuses and `next` are not
///   projected: they never affect `current` or `blocker`, so the
///   history read is skipped.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PgUnguardedFlowResolver;

impl FlowItemResolver for PgUnguardedFlowResolver {
    fn resolve_flow_item<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        kind: FlowKind,
        id: &'a str,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        Box::pin(async move { resolve_unguarded(connection, actor, kind, id, now).await })
    }
}

async fn resolve_unguarded(
    connection: &mut PgConnection,
    actor: &FlowResolutionActor,
    kind: FlowKind,
    id: &str,
    now: TimestampMillis,
) -> TxResult<ResolvedFlowFact> {
    let table = match kind {
        FlowKind::StaffTask => "staff_tasks",
        FlowKind::Request => "employee_requests",
        FlowKind::Payroll => "hr_payroll_runs",
        FlowKind::Record => "workspace_records",
        _ => return Err(flow_kind_unavailable().into()),
    };
    let document_sql = format!("SELECT * FROM {table} WHERE company_id=$1 AND id=$2");
    let Some(document) = sqlx::query(AssertSqlSafe(document_sql.as_str()))
        .bind(&actor.company_id)
        .bind(id)
        .fetch_optional(&mut *connection)
        .await?
    else {
        return Err(flow_not_found().into());
    };
    let row = row_fields(&document);
    let scope = scope_for(&row);
    if kind == FlowKind::Request && field(&row, "kind") != "service" {
        return Err(flow_request_route_unavailable().into());
    }

    let mut inputs = DefinitionInputs::default();
    match kind {
        FlowKind::StaffTask => {
            let instance = sqlx::query(
                "SELECT * FROM approval_instances WHERE company_id=$1 AND record_type='task' \
                 AND record_id=$2 ORDER BY insertion_order DESC LIMIT 1",
            )
            .bind(&scope.company)
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
            if let Some(instance) = instance {
                inputs.instance_phase = instance
                    .try_get::<Option<String>, _>("phase")
                    .unwrap_or_default();
                inputs.instance_current_step = instance
                    .try_get::<Option<i64>, _>("current_step")
                    .ok()
                    .flatten();
                let instance_id = text_of(&instance, "id");
                let steps = sqlx::query(
                    "SELECT * FROM approval_steps WHERE instance_id=$1 ORDER BY ordinal",
                )
                .bind(&instance_id)
                .fetch_all(&mut *connection)
                .await?;
                for step in &steps {
                    let snapshot = text_of(step, "route_snapshot_json");
                    let has_department_policy = if snapshot.is_empty() {
                        false
                    } else {
                        let parsed: serde_json::Value =
                            serde_json::from_str(&snapshot).map_err(|_| flow_document_invalid())?;
                        parsed
                            .as_object()
                            .is_some_and(|object| object.contains_key("departmentPolicyVersion"))
                    };
                    inputs.approval_steps.push(ApprovalStepFact {
                        stage: step.try_get::<Option<String>, _>("stage").ok().flatten(),
                        ordinal: step
                            .try_get::<Option<i64>, _>("ordinal")
                            .ok()
                            .flatten()
                            .unwrap_or(0),
                        approver_user_id: text_of(step, "approver_user_id"),
                        state: text_of(step, "state"),
                        has_department_policy,
                    });
                }
            }
            inputs.delegation_user_id = sqlx::query_scalar::<_, String>(
                "SELECT delegate_user_id FROM staff_task_delegations WHERE company_id=$1 \
                 AND task_id=$2 AND status='active' \
                 AND starts_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint \
                 AND expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint \
                 ORDER BY created_at DESC,id DESC LIMIT 1",
            )
            .bind(&scope.company)
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
        }
        FlowKind::Payroll => {
            let batch = sqlx::query(
                "SELECT id,status,created_by FROM hr_payment_batches WHERE company_id=$1 \
                 AND source_type='payroll' AND source_id=$2 AND status<>'cancelled' \
                 ORDER BY created_at DESC,id DESC LIMIT 1",
            )
            .bind(&scope.company)
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
            if let Some(batch) = batch {
                inputs.payment_batch_status =
                    batch.try_get::<Option<String>, _>("status").ok().flatten();
                inputs.payment_batch_created_by = batch
                    .try_get::<Option<String>, _>("created_by")
                    .ok()
                    .flatten();
            }
            let submitted_by = field(&row, "submitted_by");
            if !submitted_by.is_empty() {
                inputs.submitted_identity_ids = identity_ids(
                    connection,
                    &scope.company,
                    std::slice::from_ref(&submitted_by.to_owned()),
                )
                .await?;
            }
        }
        FlowKind::Request => {
            let (handlers, leads) = request_handlers(connection, &scope, &row).await?;
            inputs.handler_ids = handlers;
            inputs.lead_ids = leads;
        }
        _ => {}
    }

    let roles_needed: &[&str] = match kind {
        FlowKind::Payroll => &[
            "payroll_preparer",
            "hr_admin",
            "payroll_approver",
            "people_manager",
            "finance_approver",
            "holding_owner",
            "treasury",
        ],
        FlowKind::Record => &["people_manager", "holding_owner"],
        _ => &[],
    };
    for role in roles_needed {
        let users = role_users(connection, &scope, role, now.get()).await?;
        inputs.role_pools.insert((*role).to_owned(), users);
    }

    let resolved = definitions(kind, &row, &inputs)?;

    // Saved route primaries and defaults revision, mirroring readFlow's
    // non-shared path (one transaction client, no policy snapshot).
    let route = sqlx::query(
        "SELECT steps_json,defaults_revision FROM flow_routes \
         WHERE company_id=$1 AND kind=$2 AND record_id=$3",
    )
    .bind(&scope.company)
    .bind(kind.as_str())
    .bind(id)
    .fetch_optional(&mut *connection)
    .await?;
    let (saved_json, defaults_revision) = match &route {
        Some(route) => (
            text_of(route, "steps_json"),
            route
                .try_get::<Option<i64>, _>("defaults_revision")
                .ok()
                .flatten()
                .unwrap_or(0),
        ),
        None => {
            let revision: i64 = sqlx::query_scalar(
                "SELECT COALESCE(MAX(revision),0) FROM flow_defaults WHERE company_id=$1",
            )
            .bind(&scope.company)
            .fetch_one(&mut *connection)
            .await?;
            (String::new(), revision)
        }
    };
    let saved_primaries = saved_primaries(&saved_json)?;
    let defaults = sqlx::query(
        "SELECT revision,step_key,primary_user_id FROM flow_defaults WHERE company_id=$1 \
         AND kind=$2 AND (branch_id IS NULL OR branch_id=$3) \
         AND (department_id IS NULL OR department_id=$4) AND revision<=$5 \
         ORDER BY CASE WHEN department_id IS NOT NULL THEN 3 WHEN branch_id IS NOT NULL THEN 2 ELSE 1 END DESC,revision DESC",
    )
    .bind(&scope.company)
    .bind(kind.as_str())
    .bind(&scope.branch)
    .bind(&scope.department)
    .bind(defaults_revision)
    .fetch_all(&mut *connection)
    .await?;
    let configured: Vec<(String, String)> = defaults
        .iter()
        .map(|row| (text_of(row, "step_key"), text_of(row, "primary_user_id")))
        .collect();

    let now_ms = now.get();
    let people: HashSet<String> = sqlx::query_scalar::<_, String>(SQL_WORKFLOW_FLOW_ROUTING_PEOPLE)
        .bind(&scope.company)
        .bind(now_ms)
        .bind(now_ms)
        .fetch_all(&mut *connection)
        .await?
        .into_iter()
        .collect();
    let members: HashSet<String> = sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT a.user_id FROM assignments a \
         LEFT JOIN (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) p \
         ON p.company_id=a.company_id AND p.user_id=a.user_id AND p.merged_into_id IS NULL \
         WHERE a.company_id=$1 AND a.revoked_at IS NULL \
         AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
         AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) \
         AND a.valid_from<=$2 AND a.valid_until>$3",
    )
    .bind(&scope.company)
    .bind(now_ms)
    .bind(now_ms)
    .fetch_all(&mut *connection)
    .await?
    .into_iter()
    .collect();
    let known: HashSet<&str> = people.iter().chain(&members).map(String::as_str).collect();

    let mut identity_lookup: Vec<String> = Vec::new();
    for step in &resolved.steps {
        for candidate in step.ids.iter().chain(step.preferred.iter()) {
            if !identity_lookup.contains(candidate) {
                identity_lookup.push(candidate.clone());
            }
        }
    }
    for primary in saved_primaries
        .values()
        .flatten()
        .chain(configured.iter().map(|(_, id)| id))
    {
        if !identity_lookup.contains(primary) {
            identity_lookup.push(primary.clone());
        }
    }
    let identities = principals(connection, &scope.company, &identity_lookup).await?;

    let mut has_current = false;
    let mut current_blocker: Option<String> = None;
    for step in &resolved.steps {
        if resolved.terminal || step.key != resolved.current {
            continue;
        }
        let mut candidates: Vec<String> = Vec::new();
        for candidate in &step.ids {
            let principal = identities.get(candidate).unwrap_or(candidate);
            if known.contains(principal.as_str())
                && !candidates.iter().any(|seen| seen == principal)
            {
                candidates.push(principal.clone());
            }
        }
        let authoritative = if kind == FlowKind::StaffTask
            || step.role == "personal_approver"
            || (kind == FlowKind::Request && step.key == "in_progress")
        {
            step.preferred.clone()
        } else {
            None
        };
        let selected = authoritative
            .or_else(|| saved_primaries.get(&step.key).cloned().flatten())
            .or_else(|| step.preferred.clone())
            .or_else(|| {
                configured
                    .iter()
                    .find(|(step_key, _)| step_key == &step.key)
                    .map(|(_, primary)| primary.clone())
            })
            .or_else(|| {
                if candidates.len() == 1 {
                    Some(candidates[0].clone())
                } else {
                    None
                }
            });
        let selected_principal = match selected.as_deref() {
            Some(selected) if !selected.is_empty() => Some(
                identities
                    .get(selected)
                    .map(String::as_str)
                    .unwrap_or(selected),
            ),
            _ => None,
        };
        let has_primary = selected_principal
            .is_some_and(|principal| candidates.iter().any(|candidate| candidate == principal));
        has_current = true;
        current_blocker = step_blocker(None, has_primary, selected.as_deref(), candidates.len());
        break;
    }

    Ok(ResolvedFlowFact {
        has_current,
        blocker: flow_blocker(
            resolved.terminal,
            field(&row, "blocked_reason"),
            current_blocker.as_deref(),
            has_current,
        ),
    })
}

fn saved_primaries(steps_json: &str) -> TxResult<HashMap<String, Option<String>>> {
    let mut primaries = HashMap::new();
    if steps_json.is_empty() {
        return Ok(primaries);
    }
    let parsed: serde_json::Value =
        serde_json::from_str(steps_json).map_err(|_| flow_document_invalid())?;
    let object = parsed.as_object().ok_or_else(flow_document_invalid)?;
    for (key, step) in object {
        let primary = match step.get("primaryUserId") {
            None | Some(serde_json::Value::Null) => None,
            Some(serde_json::Value::String(value)) => Some(value.clone()),
            Some(_) => return Err(flow_document_invalid().into()),
        };
        primaries.insert(key.clone(), primary);
    }
    Ok(primaries)
}

/// `expenseRoleUsers(scope, role)` via the native role-users plan.
async fn role_users(
    connection: &mut PgConnection,
    scope: &Scope,
    role: &str,
    now: i64,
) -> TxResult<Vec<String>> {
    Ok(sqlx::query_scalar::<_, String>(SQL_WORKFLOW_ROLE_USERS)
        .bind(&scope.company)
        .bind(now)
        .bind(now)
        .bind(&scope.company)
        .bind(role)
        .bind(role)
        .bind(now)
        .bind(now)
        .bind(&scope.branch)
        .bind(&scope.department)
        .bind(&scope.branch)
        .bind(&scope.branch)
        .bind(&scope.department)
        .bind(&scope.department)
        .fetch_all(&mut *connection)
        .await?)
}

/// `personIdentityIds`: every linked identity of the given users.
async fn identity_ids(
    connection: &mut PgConnection,
    company: &str,
    ids: &[String],
) -> TxResult<Vec<String>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_scalar::<_, String>(
        "SELECT DISTINCT linked.user_id FROM iam_members original \
         JOIN iam_members linked ON linked.company_id=original.company_id \
         AND linked.person_id=original.person_id \
         WHERE original.company_id=$1 AND original.user_id=ANY($2)",
    )
    .bind(company)
    .bind(ids)
    .fetch_all(connection)
    .await?)
}

/// `currentPersonPrincipals`: superseded original -> active successor.
async fn principals(
    connection: &mut PgConnection,
    company: &str,
    ids: &[String],
) -> TxResult<HashMap<String, String>> {
    let mut map = HashMap::new();
    if ids.is_empty() {
        return Ok(map);
    }
    let rows = sqlx::query(
        "SELECT original.user_id original_id,linked.user_id current_id FROM iam_members original \
         JOIN iam_members linked ON linked.company_id=original.company_id \
         AND linked.person_id=original.person_id AND linked.status='active' \
         WHERE original.company_id=$1 AND original.status='superseded' AND original.user_id=ANY($2)",
    )
    .bind(company)
    .bind(ids)
    .fetch_all(connection)
    .await?;
    for row in rows {
        map.insert(text_of(&row, "original_id"), text_of(&row, "current_id"));
    }
    Ok(map)
}

/// Service-request team resolution (`resolveServiceTeam` + `teamHandlers`):
/// the first coverage team (department, then branch, then holding order)
/// with a lead wins when the row names no team; handlers are the named
/// members mapped to current principals and gated by active scoped
/// service membership.
async fn request_handlers(
    connection: &mut PgConnection,
    scope: &Scope,
    row: &BTreeMap<String, String>,
) -> TxResult<(Vec<String>, Vec<String>)> {
    let mut team_id = field(row, "team_id").to_owned();
    if team_id.is_empty() {
        let teams: Vec<String> = sqlx::query_scalar::<_, String>(
            "SELECT t.id FROM service_team_coverage c \
             JOIN service_teams t ON t.id=c.team_id AND t.company_id=c.company_id \
             WHERE c.company_id=$1 AND c.category=$2 AND t.active=1 \
             AND ((c.scope_kind='holding' AND c.scope_node_id=$3) \
               OR (c.scope_kind='branch' AND c.scope_node_id=$4) \
               OR (c.scope_kind='department' AND c.scope_node_id=$5)) \
             ORDER BY CASE c.scope_kind WHEN 'department' THEN 3 WHEN 'branch' THEN 2 ELSE 1 END DESC,t.id",
        )
        .bind(&scope.company)
        .bind(field(row, "category"))
        .bind(&scope.company)
        .bind(&scope.branch)
        .bind(&scope.department)
        .fetch_all(&mut *connection)
        .await?;
        if let Some(first) = teams.first() {
            let handlers = team_handlers(connection, scope, first).await?;
            if handlers
                .iter()
                .any(|(_, responsibility)| responsibility == "lead")
            {
                team_id = first.clone();
            }
        }
    }
    if team_id.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let handlers = team_handlers(connection, scope, &team_id).await?;
    let handler_ids = handlers.iter().map(|(user, _)| user.clone()).collect();
    let lead_ids = handlers
        .into_iter()
        .filter(|(_, responsibility)| responsibility == "lead")
        .map(|(user, _)| user)
        .collect();
    Ok((handler_ids, lead_ids))
}

async fn team_handlers(
    connection: &mut PgConnection,
    scope: &Scope,
    team_id: &str,
) -> TxResult<Vec<(String, String)>> {
    let members = sqlx::query(
        "SELECT m.user_id,m.responsibility FROM service_team_members m \
         JOIN service_teams t ON t.id=m.team_id AND t.company_id=m.company_id \
         WHERE t.id=$1 AND t.company_id=$2 AND t.active=1 ORDER BY m.user_id",
    )
    .bind(team_id)
    .bind(&scope.company)
    .fetch_all(&mut *connection)
    .await?;
    let raw: Vec<(String, String)> = members
        .iter()
        .map(|row| (text_of(row, "user_id"), text_of(row, "responsibility")))
        .collect();
    let member_ids: Vec<String> = raw.iter().map(|(user, _)| user.clone()).collect();
    let identities = principals(connection, &scope.company, &member_ids).await?;
    let mut unique: Vec<(String, String)> = Vec::new();
    for (user, responsibility) in raw {
        let principal = identities.get(&user).cloned().unwrap_or(user);
        if let Some(existing) = unique.iter_mut().find(|(seen, _)| seen == &principal) {
            existing.1 = responsibility;
        } else {
            unique.push((principal, responsibility));
        }
    }
    let mut eligible = Vec::new();
    for (user, responsibility) in unique {
        let member: Option<i32> = sqlx::query_scalar(
            "SELECT 1 WHERE EXISTS(SELECT 1 FROM assignments a WHERE a.company_id=$1 AND a.user_id=$2 \
             AND a.revoked_at IS NULL \
             AND a.valid_from<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint \
             AND a.valid_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint \
             AND (a.scope_kind='holding' OR (a.scope_kind='branch' AND a.scope_node_id=$3) \
               OR (a.scope_kind='department' AND a.scope_node_id=$4)))",
        )
        .bind(&scope.company)
        .bind(&user)
        .bind(&scope.branch)
        .bind(&scope.department)
        .fetch_optional(&mut *connection)
        .await?;
        if member.is_some() {
            eligible.push((user, responsibility));
        }
    }
    Ok(eligible)
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use crate::domain::routing_attention::FlowKind;
    use erpx_platform_runtime_server::public::postgres::{
        DatabasePool, MigrationTrack, load_migrations, migrate_database,
    };
    use erpx_platform_shared_server::public::FailureKind;
    use sqlx::Connection;
    use std::sync::Mutex;

    const NOW: i64 = 1_700_000_000_000;

    fn now() -> TimestampMillis {
        TimestampMillis::new(NOW)
    }

    fn actor(assignment_id: &str) -> FlowResolutionActor {
        FlowResolutionActor {
            user_id: "owner-user".into(),
            company_id: "company".into(),
            assignment_id: assignment_id.into(),
        }
    }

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
            "INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES \
             ('*','owner','Owner',true,1,'active'),\
             ('*','viewer','Viewer',true,1,'active');\
             INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES \
             ('*','owner',1,'[\"organization.manage\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','viewer',1,'[\"organization.read\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-holding','owner-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-branch','owner-user','owner','[]','company','branch-1',0,9000000000000,NULL,1,'branch','branch-1',NULL,'manual',NULL),\
             ('a-viewer','viewer-user','viewer','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-expired','owner-user','owner','[]','company',NULL,0,1,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-revoked','owner-user','owner','[]','company',NULL,0,9000000000000,1,1,'holding',NULL,NULL,'manual',NULL);",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    /// Scripted per-item resolver: `exp-1` resolves blocked, `leave-1`
    /// is refused, anything else is not found.
    struct FakeResolver {
        seen: Mutex<Vec<(String, String)>>,
    }

    impl FlowItemResolver for FakeResolver {
        fn resolve_flow_item<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            kind: FlowKind,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, crate::domain::flow_resolution::ResolvedFlowFact, BusinessError>
        {
            self.seen
                .lock()
                .unwrap()
                .push((kind.as_str().to_owned(), id.to_owned()));
            let result = match (kind, id) {
                (FlowKind::Expense, "exp-1") => {
                    Ok(crate::domain::flow_resolution::ResolvedFlowFact {
                        has_current: true,
                        blocker: Some("No eligible staff member.".into()),
                    })
                }
                (FlowKind::Leave, "leave-1") => {
                    Err(
                        BusinessError::new(FailureKind::Forbidden, "PURCHASE_REQUIRED", "Refused.")
                            .into(),
                    )
                }
                _ => Err(
                    BusinessError::new(FailureKind::NotFound, "FLOW_NOT_FOUND", "Missing.").into(),
                ),
            };
            Box::pin(async move { result })
        }
    }

    #[tokio::test]
    async fn pg_company_authority_and_batch_alignment() {
        // DB-gated like the other native suites: absent locally, the
        // fixture's administrator URL filters this test out.
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let authority = PgCompanyAuthority;

            // Default organization.manage: active holding-scope owner
            // assignment only. Branch scope, a non-managing role, an
            // expired window, a revoked assignment and a foreign
            // assignment id all resolve false, never an error.
            for (assignment_id, expected) in [
                ("a-holding", true),
                ("a-branch", false),
                ("a-viewer", false),
                ("a-expired", false),
                ("a-revoked", false),
                ("a-missing", false),
            ] {
                let held = authority
                    .company_authority(&mut transaction, &actor(assignment_id), now())
                    .await
                    .unwrap();
                assert_eq!(held, expected, "{assignment_id}");
            }

            let probe = PgFlowRouting::new(FakeResolver {
                seen: Mutex::new(Vec::new()),
            });
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "expense".into(),
                    id: "exp-1".into(),
                },
                FlowResolutionRef {
                    flow_kind: "leave".into(),
                    id: "leave-1".into(),
                },
                FlowResolutionRef {
                    flow_kind: "landed_cost".into(),
                    id: "landed-1".into(),
                },
                FlowResolutionRef {
                    flow_kind: "order".into(),
                    id: "order-1".into(),
                },
            ];
            let facts = probe
                .resolve_batch(&mut transaction, &actor("a-holding"), &items, now())
                .await
                .unwrap();
            assert_eq!(
                facts,
                vec![
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: Some("No eligible staff member.".into()),
                    }),
                    None,
                    None,
                    None,
                ]
            );
            assert_eq!(
                probe.resolver().seen.lock().unwrap().clone(),
                vec![
                    ("expense".to_owned(), "exp-1".to_owned()),
                    ("leave".to_owned(), "leave-1".to_owned()),
                    ("order".to_owned(), "order-1".to_owned()),
                ],
                "unknown kinds never reach the resolver"
            );

            // A non-manager actor still resolves flows, with
            // can_manage=false attached (never a manager refusal).
            let facts = probe
                .resolve_batch(&mut transaction, &actor("a-branch"), &items[..1], now())
                .await
                .unwrap();
            assert_eq!(
                facts,
                vec![Some(RoutingFlowFact {
                    can_manage: false,
                    has_current: true,
                    blocker: Some("No eligible staff member.".into()),
                })]
            );
            transaction.rollback().await.unwrap();
        })
        .await;
    }

    async fn setup_flow(pool: &DatabasePool) {
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(&root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES \
             ('*','owner','Owner',true,1,'active'),\
             ('*','prep-role','Preparer',true,1,'active'),\
             ('*','mgr-role','Manager',true,1,'active');\
             INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES \
             ('*','owner',1,'[\"organization.manage\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','prep-role',1,'[\"workflow.payroll_preparer\",\"workflow.hr_admin\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','mgr-role',1,'[\"workflow.payroll_approver\",\"workflow.people_manager\",\"workflow.finance_approver\",\"workflow.holding_owner\",\"workflow.treasury\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0);\
             INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('p-owner','owner-user','company','Owner User','TH','active',1,'system',0,0),\
             ('p-prep','prep-user','company','Prep User','TH','active',1,'system',0,0),\
             ('p-assignee','assignee-user','company','Assignee User','TH','active',1,'system',0,0),\
             ('p-creator','creator-user','company','Creator User','TH','active',1,'system',0,0),\
             ('p-mgr','mgr-user','company','Manager User','TH','active',1,'system',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,worker_type,employment_type,status,start_date,end_date,job_title,currency,version,created_by,created_at,updated_at) VALUES \
             ('e-owner','p-owner','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-prep','p-prep','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-assignee','p-assignee','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-creator','p-creator','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-mgr','p-mgr','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-owner','owner-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-prep','prep-user','prep-role','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-assignee','assignee-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-creator','creator-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-mgr','mgr-user','mgr-role','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL);\
             INSERT INTO staff_tasks(id,company_id,title,creator_user_id,assignee_user_id,due_at,state,blocked_reason,start_approvers_json,created_at,updated_at) VALUES \
             ('task-ready','company','Ready task','creator-user','assignee-user',1,'ready',NULL,'[]',1,1),\
             ('task-ghost','company','Ghost task','creator-user','ghost-user',1,'ready',NULL,'[]',1,1),\
             ('task-completed','company','Done task','creator-user','assignee-user',1,'completed',NULL,'[]',1,1),\
             ('task-blocked','company','Held task','creator-user','assignee-user',1,'ready','Vendor hold.','[]',1,1),\
             ('task-start','company','Start task','creator-user','assignee-user',1,'start_approval',NULL,'[\"mgr-user\"]',1,1);\
             INSERT INTO hr_pay_groups(id,company_id,name,country_code,currency,frequency,created_by,created_at,updated_at) VALUES \
             ('pg-1','company','Monthly','TH','THB','monthly','system',0,0),\
             ('pg-empty','empty-co','Monthly','TH','THB','monthly','system',0,0);\
             INSERT INTO hr_payroll_runs(id,company_id,pay_group_id,period_start,period_end,pay_date,currency,status,mode,version,created_by,created_at,updated_at) VALUES \
             ('run-preview','company','pg-1','2026-01-01','2026-01-31','2026-02-05','THB','preview','preview',1,'creator-user',1,1),\
             ('run-empty','empty-co','pg-empty','2026-01-01','2026-01-31','2026-02-05','THB','draft','preview',1,'creator-user',1,1);\
             INSERT INTO workspace_records(module_id,id,section_id,title,fields_json,company_id,status,version,created_by,updated_by,created_at,updated_at) VALUES \
             ('mod-1','rec-in-review','sec-1','Record','{}','company','in_review',1,'creator-user','creator-user',1,1),\
             ('mod-1','rec-completed','sec-1','Record','{}','company','completed',1,'creator-user','creator-user',1,1),\
             ('mod-1','rec-empty','sec-1','Record','{}','empty-co','in_review',1,'creator-user','creator-user',1,1);\
             INSERT INTO service_teams(id,company_id,name,active,version,created_by,created_at,updated_at) VALUES \
             ('team-1','company','Facilities',1,1,'system',0,0);\
             INSERT INTO service_team_members(company_id,team_id,user_id,responsibility) VALUES \
             ('company','team-1','mgr-user','lead'),\
             ('company','team-1','prep-user','member');\
             INSERT INTO employee_requests(id,company_id,kind,category,title,requester_user_id,created_by,state,team_id,assignee_user_id,created_at,updated_at) VALUES \
             ('req-queued','company','service','facilities','Fix sink','owner-user','creator-user','queued',NULL,NULL,1,1),\
             ('req-progress','company','service','facilities','Fix sink','owner-user','creator-user','in_progress','team-1','mgr-user',1,1),\
             ('req-blocked','company','service','facilities','Fix sink','owner-user','creator-user','blocked',NULL,NULL,1,1),\
             ('req-equipment','company','equipment','it','Laptop','owner-user','creator-user','draft',NULL,NULL,1,1);",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn pg_unguarded_flow_resolver_derivation() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup_flow(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let resolver = PgUnguardedFlowResolver;
            async fn resolve_one(
                resolver: &PgUnguardedFlowResolver,
                connection: &mut PgConnection,
                kind: FlowKind,
                id: &str,
            ) -> TxResult<crate::domain::flow_resolution::ResolvedFlowFact> {
                resolver
                    .resolve_flow_item(connection, &actor("a-owner"), kind, id, now())
                    .await
            }

            // staff_task: ready with a known assignee clears the blocker.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::StaffTask,
                "task-ready",
            )
            .await
            .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                }
            );
            // Unknown assignee: authoritative preferred is ineligible.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::StaffTask,
                "task-ghost",
            )
            .await
            .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_INELIGIBLE_PRIMARY)
            );
            // Terminal: no current, no blocker.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::StaffTask,
                "task-completed",
            )
            .await
            .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: false,
                    blocker: None,
                }
            );
            // blocked_reason overrides the step derivation verbatim.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::StaffTask,
                "task-blocked",
            )
            .await
            .unwrap();
            assert_eq!(fact.blocker.as_deref(), Some("Vendor hold."));
            // start_approval with a seeded approver resolves its step.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::StaffTask,
                "task-start",
            )
            .await
            .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                }
            );
            // Unknown record and wrong company are per-item NotFound.
            let error = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::StaffTask,
                "task-missing",
            )
            .await
            .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::NotFound);
                    assert_eq!(error.code, "FLOW_NOT_FOUND");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            let other = FlowResolutionActor {
                user_id: "owner-user".into(),
                company_id: "other-co".into(),
                assignment_id: "a-owner".into(),
            };
            let error = resolver
                .resolve_flow_item(
                    &mut transaction,
                    &other,
                    FlowKind::StaffTask,
                    "task-ready",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => assert_eq!(error.code, "FLOW_NOT_FOUND"),
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Guarded kinds refuse loudly instead of fabricating facts.
            let error = resolve_one(&resolver, &mut transaction, FlowKind::Expense, "exp-1")
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Unavailable);
                    assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            // payroll: seeded preparer is the sole candidate; an empty
            // company has no eligible staff at all.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::Payroll,
                "run-preview",
            )
            .await
            .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                }
            );
            let empty_actor = FlowResolutionActor {
                user_id: "owner-user".into(),
                company_id: "empty-co".into(),
                assignment_id: "a-owner".into(),
            };
            let fact = resolver
                .resolve_flow_item(
                    &mut transaction,
                    &empty_actor,
                    FlowKind::Payroll,
                    "run-empty",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_NO_ELIGIBLE)
            );

            // record: manager pool resolves; completed is terminal;
            // empty company has no eligible approver.
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::Record,
                "rec-in-review",
            )
            .await
            .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                }
            );
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::Record,
                "rec-completed",
            )
            .await
            .unwrap();
            assert_eq!(fact.has_current, false);
            assert_eq!(fact.blocker, None);
            let fact = resolver
                .resolve_flow_item(
                    &mut transaction,
                    &empty_actor,
                    FlowKind::Record,
                    "rec-empty",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_NO_ELIGIBLE)
            );

            // request (service): queued without a team has no eligible
            // staff; a teamed in-progress request resolves to its
            // assignee; blocked has no matching step (repair).
            let fact = resolve_one(&resolver, &mut transaction, FlowKind::Request, "req-queued")
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_NO_ELIGIBLE)
            );
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::Request,
                "req-progress",
            )
            .await
            .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                }
            );
            let fact = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::Request,
                "req-blocked",
            )
            .await
            .unwrap();
            assert_eq!(fact.has_current, false);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_REPAIR)
            );
            // Non-service requests need the spending-route ports.
            let error = resolve_one(
                &resolver,
                &mut transaction,
                FlowKind::Request,
                "req-equipment",
            )
            .await
            .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Unavailable);
                    assert_eq!(error.code, "FLOW_REQUEST_ROUTE_PORT_UNAVAILABLE");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            // Batch alignment over the real resolver + authority read.
            let probe = PgFlowRouting::new(PgUnguardedFlowResolver);
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "staff_task".into(),
                    id: "task-ready".into(),
                },
                FlowResolutionRef {
                    flow_kind: "staff_task".into(),
                    id: "task-missing".into(),
                },
                FlowResolutionRef {
                    flow_kind: "payroll".into(),
                    id: "run-preview".into(),
                },
                FlowResolutionRef {
                    flow_kind: "landed_cost".into(),
                    id: "landed-1".into(),
                },
            ];
            let facts = probe
                .resolve_batch(&mut transaction, &actor("a-owner"), &items, now())
                .await
                .unwrap();
            assert_eq!(
                facts,
                vec![
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: None,
                    }),
                    None,
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: None,
                    }),
                    None,
                ]
            );
            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
