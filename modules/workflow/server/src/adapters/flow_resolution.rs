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
    CommerceFlowPurchaseGuard, CommerceOrderFlowFactsPort, CompanyAuthorityReader,
    FlowItemResolver, FlowReads, InventoryFlowPurchaseGuard, JournalFlowGuard,
    WorkforceFlowPurchaseGuard, resolve_flow_batch_with,
};
use crate::domain::flow_resolution::{
    FlowResolutionActor, FlowResolutionRef, LeaveRouteStep, PurchasedAccess, ResolvedFlowFact, RoutingFlowFact, StaffPersonFact, commerce_decoration_manage_blocked,
    decoration_manage_blocked, reporting_chain,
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
    SQL_ELIGIBLE_ROLE_USERS, SQL_STAFF_ACTIVE_PERSON, SQL_STAFF_PEOPLE, SQL_STAFF_REQUEST_ROUTE,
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
        "This resolver does not cover that flow kind.",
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

fn first_truthy_field<'a>(row: &'a BTreeMap<String, String>, names: &[&str]) -> &'a str {
    for name in names {
        let value = field(row, name);
        if !value.is_empty() {
            return value;
        }
    }
    ""
}

#[derive(Clone)]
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
        Box::pin(async move {
            match kind {
                FlowKind::StaffTask | FlowKind::Request | FlowKind::Payroll | FlowKind::Record => {
                    resolve_document(
                        connection, actor, kind, id, now, None, None, None, None, None,
                    )
                    .await
                }
                _ => Err(flow_kind_unavailable().into()),
            }
        })
    }
}

/// The guarded Inventory sibling resolver for `stock_count` and
/// `transfer`: runs the bound purchase guard first (the retained
/// pre-guard), then the shared document read, then the
/// count/transfer decoration. Other kinds refuse loudly; composition
/// binds it beside [`PgUnguardedFlowResolver`] (see
/// [`PgCombinedFlowResolver`]).
#[derive(Debug)]
pub struct PgInventoryFlowResolver<G> {
    guard: G,
}

impl<G: InventoryFlowPurchaseGuard> PgInventoryFlowResolver<G> {
    pub fn new(guard: G) -> Self {
        Self { guard }
    }

    pub fn guard(&self) -> &G {
        &self.guard
    }
}

impl<G: InventoryFlowPurchaseGuard> FlowItemResolver for PgInventoryFlowResolver<G> {
    fn resolve_flow_item<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        kind: FlowKind,
        id: &'a str,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        Box::pin(async move {
            match kind {
                FlowKind::StockCount | FlowKind::Transfer => {
                    resolve_document(
                        connection,
                        actor,
                        kind,
                        id,
                        now,
                        Some(&self.guard),
                        None,
                        None,
                        None,
                        None,
                    )
                    .await
                }
                _ => Err(flow_kind_unavailable().into()),
            }
        })
    }
}

/// The guarded People Payroll workforce sibling resolver for
/// `leave`: runs the bound workforce purchase guard first (the
/// retained pre-guard), then the shared document read with the
/// organization people route when no approval steps are saved, then
/// the workforce decoration. Other kinds refuse loudly.
#[derive(Debug)]
pub struct PgLeaveFlowResolver<W> {
    guard: W,
}

impl<W: WorkforceFlowPurchaseGuard> PgLeaveFlowResolver<W> {
    pub fn new(guard: W) -> Self {
        Self { guard }
    }

    pub fn guard(&self) -> &W {
        &self.guard
    }
}

impl<W: WorkforceFlowPurchaseGuard> FlowItemResolver for PgLeaveFlowResolver<W> {
    fn resolve_flow_item<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        kind: FlowKind,
        id: &'a str,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        Box::pin(async move {
            match kind {
                FlowKind::Leave => {
                    resolve_document(
                        connection,
                        actor,
                        kind,
                        id,
                        now,
                        None,
                        Some(&self.guard),
                        None,
                        None,
                        None,
                    )
                    .await
                }
                _ => Err(flow_kind_unavailable().into()),
            }
        })
    }
}

/// The guarded Finance sibling resolver for `journal`: runs the
/// bound legacy-field fence first, then the shared document read
/// (with the linked order's stock-GL primary preferred into the
/// draft step). Other kinds refuse loudly.
#[derive(Debug)]
pub struct PgJournalFlowResolver<J> {
    guard: J,
}

impl<J: JournalFlowGuard> PgJournalFlowResolver<J> {
    pub fn new(guard: J) -> Self {
        Self { guard }
    }

    pub fn guard(&self) -> &J {
        &self.guard
    }
}

impl<J: JournalFlowGuard> FlowItemResolver for PgJournalFlowResolver<J> {
    fn resolve_flow_item<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        kind: FlowKind,
        id: &'a str,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        Box::pin(async move {
            match kind {
                FlowKind::Journal => {
                    resolve_document(
                        connection,
                        actor,
                        kind,
                        id,
                        now,
                        None,
                        None,
                        Some(&self.guard),
                        None,
                        None,
                    )
                    .await
                }
                _ => Err(flow_kind_unavailable().into()),
            }
        })
    }
}

/// The guarded Commerce sibling resolver for `order`: runs the
/// bound purchase guard first (the retained pre-guard), reads the
/// order facts through the bound facts port, then the shared
/// document read and the commerce decoration. Other kinds refuse
/// loudly.
#[derive(Debug)]
pub struct PgOrderFlowResolver<G, F> {
    guard: G,
    facts: F,
}

impl<G: CommerceFlowPurchaseGuard, F: CommerceOrderFlowFactsPort> PgOrderFlowResolver<G, F> {
    pub fn new(guard: G, facts: F) -> Self {
        Self { guard, facts }
    }

    pub fn guard(&self) -> &G {
        &self.guard
    }

    pub fn facts(&self) -> &F {
        &self.facts
    }
}

impl<G: CommerceFlowPurchaseGuard, F: CommerceOrderFlowFactsPort> FlowItemResolver
    for PgOrderFlowResolver<G, F>
{
    fn resolve_flow_item<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        kind: FlowKind,
        id: &'a str,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        Box::pin(async move {
            match kind {
                FlowKind::Order => {
                    resolve_document(
                        connection,
                        actor,
                        kind,
                        id,
                        now,
                        None,
                        None,
                        None,
                        Some(&self.guard),
                        Some(&self.facts),
                    )
                    .await
                }
                _ => Err(flow_kind_unavailable().into()),
            }
        })
    }
}

/// Composition-facing resolver covering the nine implemented kinds:
/// the four unguarded kinds, guarded `stock_count`/`transfer` behind
/// the bound Inventory purchase guard, guarded `leave` behind the
/// bound workforce purchase guard, guarded `journal` behind the
/// bound Finance legacy-field fence, and guarded `order` behind the
/// bound Commerce purchase guard + facts port. `expense` still
/// refuses loudly.
#[derive(Debug)]
pub struct PgCombinedFlowResolver<I, W, J, G, F> {
    inventory: PgInventoryFlowResolver<I>,
    leave: PgLeaveFlowResolver<W>,
    journal: PgJournalFlowResolver<J>,
    order: PgOrderFlowResolver<G, F>,
}

impl<
    I: InventoryFlowPurchaseGuard,
    W: WorkforceFlowPurchaseGuard,
    J: JournalFlowGuard,
    G: CommerceFlowPurchaseGuard,
    F: CommerceOrderFlowFactsPort,
> PgCombinedFlowResolver<I, W, J, G, F>
{
    pub fn new(
        inventory: PgInventoryFlowResolver<I>,
        leave: PgLeaveFlowResolver<W>,
        journal: PgJournalFlowResolver<J>,
        order: PgOrderFlowResolver<G, F>,
    ) -> Self {
        Self {
            inventory,
            leave,
            journal,
            order,
        }
    }

    pub fn inventory(&self) -> &PgInventoryFlowResolver<I> {
        &self.inventory
    }

    pub fn leave(&self) -> &PgLeaveFlowResolver<W> {
        &self.leave
    }

    pub fn journal(&self) -> &PgJournalFlowResolver<J> {
        &self.journal
    }

    pub fn order(&self) -> &PgOrderFlowResolver<G, F> {
        &self.order
    }
}

impl<
    I: InventoryFlowPurchaseGuard,
    W: WorkforceFlowPurchaseGuard,
    J: JournalFlowGuard,
    G: CommerceFlowPurchaseGuard,
    F: CommerceOrderFlowFactsPort,
> FlowItemResolver for PgCombinedFlowResolver<I, W, J, G, F>
{
    fn resolve_flow_item<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a FlowResolutionActor,
        kind: FlowKind,
        id: &'a str,
        now: TimestampMillis,
    ) -> PgWorkFuture<'a, ResolvedFlowFact, BusinessError> {
        Box::pin(async move {
            match kind {
                FlowKind::StockCount | FlowKind::Transfer => {
                    self.inventory
                        .resolve_flow_item(connection, actor, kind, id, now)
                        .await
                }
                FlowKind::Leave => {
                    self.leave
                        .resolve_flow_item(connection, actor, kind, id, now)
                        .await
                }
                FlowKind::Journal => {
                    self.journal
                        .resolve_flow_item(connection, actor, kind, id, now)
                        .await
                }
                FlowKind::Order => {
                    self.order
                        .resolve_flow_item(connection, actor, kind, id, now)
                        .await
                }
                FlowKind::StaffTask | FlowKind::Request | FlowKind::Payroll | FlowKind::Record => {
                    PgUnguardedFlowResolver
                        .resolve_flow_item(connection, actor, kind, id, now)
                        .await
                }
                _ => Err(flow_kind_unavailable().into()),
            }
        })
    }
}

async fn resolve_document(
    connection: &mut PgConnection,
    actor: &FlowResolutionActor,
    kind: FlowKind,
    id: &str,
    now: TimestampMillis,
    inventory_guard: Option<&dyn InventoryFlowPurchaseGuard>,
    workforce_guard: Option<&dyn WorkforceFlowPurchaseGuard>,
    journal_guard: Option<&dyn JournalFlowGuard>,
    order_guard: Option<&dyn CommerceFlowPurchaseGuard>,
    order_facts: Option<&dyn CommerceOrderFlowFactsPort>,
) -> TxResult<ResolvedFlowFact> {
    // Retained pre-guard order: purchase access (and its scoped
    // source read) runs before the flow record is read.
    let access: Option<PurchasedAccess> = match kind {
        FlowKind::StockCount => {
            let guard = inventory_guard.ok_or_else(|| flow_kind_unavailable())?;
            guard.count_access(connection, actor, id, now).await?
        }
        FlowKind::Transfer => {
            let guard = inventory_guard.ok_or_else(|| flow_kind_unavailable())?;
            guard.transfer_access(connection, actor, id, now).await?
        }
        FlowKind::Leave => {
            let guard = workforce_guard.ok_or_else(|| flow_kind_unavailable())?;
            guard.leave_access(connection, actor, id, now).await?
        }
        FlowKind::Journal => {
            let guard = journal_guard.ok_or_else(|| flow_kind_unavailable())?;
            guard.journal_guard(connection, actor, id, now).await?;
            None
        }
        FlowKind::Order => {
            let guard = order_guard.ok_or_else(|| flow_kind_unavailable())?;
            guard.order_access(connection, actor, id, now).await?
        }
        _ => None,
    };
    let table = match kind {
        FlowKind::StaffTask => "staff_tasks",
        FlowKind::Request => "employee_requests",
        FlowKind::Payroll => "hr_payroll_runs",
        FlowKind::Record => "workspace_records",
        FlowKind::Leave => "leave_requests",
        FlowKind::Journal => "finance_journals",
        FlowKind::Order => "commerce_orders",
        FlowKind::StockCount => "inventory_counts",
        FlowKind::Transfer => "inventory_transfers",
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
    let known: HashSet<String> = people.into_iter().chain(members).collect();

    let mut inputs = DefinitionInputs::default();
    match kind {
        FlowKind::StaffTask | FlowKind::Leave => {
            let approval_kind = if kind == FlowKind::StaffTask {
                "task"
            } else {
                "leave"
            };
            let instance = sqlx::query(
                "SELECT * FROM approval_instances WHERE company_id=$1 AND record_type=$2 \
                 AND record_id=$3 ORDER BY insertion_order DESC LIMIT 1",
            )
            .bind(&scope.company)
            .bind(approval_kind)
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
                    let (has_department_policy, personal_approver) = if snapshot.is_empty() {
                        (false, false)
                    } else {
                        let parsed: serde_json::Value =
                            serde_json::from_str(&snapshot).map_err(|_| flow_document_invalid())?;
                        let object = parsed.as_object();
                        let department_policy = object
                            .is_some_and(|object| object.contains_key("departmentPolicyVersion"));
                        let appointed = object
                            .and_then(|object| object.get("appointedPersonId"))
                            .is_some_and(|value| match value {
                                serde_json::Value::String(text) => !text.is_empty(),
                                serde_json::Value::Bool(flag) => *flag,
                                serde_json::Value::Number(number) => {
                                    number.as_f64().is_some_and(|number| number != 0.0)
                                }
                                serde_json::Value::Array(_) | serde_json::Value::Object(_) => true,
                                serde_json::Value::Null => false,
                            });
                        (department_policy, department_policy || appointed)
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
                        authority: step
                            .try_get::<Option<String>, _>("authority")
                            .ok()
                            .flatten(),
                        has_department_policy,
                        personal_approver,
                    });
                }
            }
            if kind == FlowKind::StaffTask {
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
            if kind == FlowKind::Leave && inputs.approval_steps.is_empty() {
                let owner = first_truthy_field(
                    &row,
                    &[
                        "requester_user_id",
                        "claimant_user_id",
                        "creator_user_id",
                        "created_by",
                    ],
                );
                inputs.leave_route_steps =
                    people_request_route(connection, &scope.company, owner, now.get()).await?;
            }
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
        FlowKind::Order => {
            let port = order_facts.ok_or_else(|| flow_kind_unavailable())?;
            let Some(facts) = port.order_facts(connection, actor, id, now).await? else {
                return Err(flow_not_found().into());
            };
            inputs.order_has_service_lines = facts.has_service_lines;
            inputs.order_pending = facts.fulfillment_pending;
            inputs.order_ready = facts.fulfillment_ready;
            inputs.order_stock_gl = facts.fulfillment_stock_gl;
        }
        FlowKind::Journal => {
            let source_type = field(&row, "source_type");
            if source_type == "goods_receipt" || source_type == "delivery" {
                let source_id = field(&row, "source_id");
                let order_id: Option<String> = if source_id.is_empty() {
                    None
                } else {
                    sqlx::query_scalar::<_, String>(
                        "SELECT order_id FROM commerce_fulfillments WHERE id=$1",
                    )
                    .bind(source_id)
                    .fetch_optional(&mut *connection)
                    .await?
                };
                if let Some(order_id) = order_id {
                    inputs.journal_source_primary = order_stock_gl_primary(
                        connection,
                        &scope.company,
                        &order_id,
                        now.get(),
                        &known,
                    )
                    .await?;
                }
            }
        }
        _ => {}
    }

    // Retained target-scope override for the Inventory kinds: stock
    // counts pool company-wide, transfers pool at the target branch.
    let (roles_needed, role_scope): (&[&str], Scope) = match kind {
        FlowKind::Payroll => (
            &[
                "payroll_preparer",
                "hr_admin",
                "payroll_approver",
                "people_manager",
                "finance_approver",
                "holding_owner",
                "treasury",
            ],
            scope.clone(),
        ),
        FlowKind::Record => (&["people_manager", "holding_owner"], scope.clone()),
        FlowKind::Journal => (&["finance_approver", "holding_owner"], scope.clone()),
        FlowKind::Order => (
            &[
                "purchasing_manager",
                "sales_manager",
                "sales_operator",
                "warehouse_manager",
                "operations_manager",
                "finance_approver",
                "finance_preparer",
                "holding_owner",
            ],
            scope.clone(),
        ),
        FlowKind::StockCount => (
            &["finance_approver", "holding_owner"],
            Scope {
                company: scope.company.clone(),
                branch: None,
                department: None,
            },
        ),
        FlowKind::Transfer => {
            let target = field(&row, "target_branch_id");
            (
                &[
                    "warehouse_manager",
                    "operations_manager",
                    "finance_approver",
                    "holding_owner",
                ],
                Scope {
                    company: scope.company.clone(),
                    branch: if target.is_empty() {
                        None
                    } else {
                        Some(target.to_owned())
                    },
                    department: None,
                },
            )
        }
        _ => (&[], scope.clone()),
    };
    for role in roles_needed {
        let users = role_users(connection, &role_scope, role, now.get()).await?;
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
        current_blocker = step_blocker(
            step.blocker.as_deref(),
            has_primary,
            selected.as_deref(),
            candidates.len(),
        );
        break;
    }

    let view_state = ["workflow_stage", "state", "status"]
        .iter()
        .map(|name| field(&row, name))
        .find(|value| !value.is_empty())
        .unwrap_or("");
    Ok(ResolvedFlowFact {
        has_current,
        blocker: flow_blocker(
            resolved.terminal,
            field(&row, "blocked_reason"),
            current_blocker.as_deref(),
            has_current,
        ),
        manage_blocked: if kind == FlowKind::Order {
            commerce_decoration_manage_blocked(access.as_ref(), field(&row, "kind"), view_state)
        } else {
            decoration_manage_blocked(access.as_ref(), view_state)
        },
    })
}

/// Bounded linked-order resolution for a journal's stock-GL primary:
/// TS `definitions("journal")` recurses into the full order
/// `resolveFlow` and reads the `stock_gl` step's primary. That
/// primary depends only on the order's `stock_gl` step selection
/// (independent finance/holder pool at the order scope, saved route
/// primary, configured default, single-candidate fallback), which is
/// derived here directly — depth one by construction, so journal →
/// order can never cycle back. A missing order propagates
/// `FLOW_NOT_FOUND` exactly like the retained recursive read.
async fn order_stock_gl_primary(
    connection: &mut PgConnection,
    company: &str,
    order_id: &str,
    now_ms: i64,
    known: &HashSet<String>,
) -> TxResult<Option<String>> {
    let Some(order) = sqlx::query("SELECT * FROM commerce_orders WHERE company_id=$1 AND id=$2")
        .bind(company)
        .bind(order_id)
        .fetch_optional(&mut *connection)
        .await?
    else {
        return Err(flow_not_found().into());
    };
    let order_fields = row_fields(&order);
    let order_scope = scope_for(&order_fields);
    let owner = first_truthy_field(
        &order_fields,
        &[
            "requester_user_id",
            "claimant_user_id",
            "creator_user_id",
            "created_by",
        ],
    )
    .to_owned();
    let excluded: HashSet<&str> = [
        owner.as_str(),
        field(&order_fields, "created_by"),
        field(&order_fields, "prepared_by"),
    ]
    .into_iter()
    .collect();
    let mut ids: Vec<String> = Vec::new();
    for role in ["finance_approver", "holding_owner"] {
        for user in role_users(connection, &order_scope, role, now_ms).await? {
            if !ids.contains(&user) && !excluded.contains(user.as_str()) {
                ids.push(user);
            }
        }
    }
    let route = sqlx::query(
        "SELECT steps_json,defaults_revision FROM flow_routes \
         WHERE company_id=$1 AND kind='order' AND record_id=$2",
    )
    .bind(company)
    .bind(order_id)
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
            .bind(company)
            .fetch_one(&mut *connection)
            .await?;
            (String::new(), revision)
        }
    };
    let saved = saved_primaries(&saved_json)?.remove("stock_gl").flatten();
    let configured: Option<String> = sqlx::query_scalar::<_, String>(
        "SELECT primary_user_id FROM flow_defaults WHERE company_id=$1 AND kind='order' \
         AND step_key='stock_gl' AND (branch_id IS NULL OR branch_id=$2) \
         AND (department_id IS NULL OR department_id=$3) AND revision<=$4 \
         ORDER BY CASE WHEN department_id IS NOT NULL THEN 3 WHEN branch_id IS NOT NULL THEN 2 ELSE 1 END DESC,revision DESC LIMIT 1",
    )
    .bind(company)
    .bind(&order_scope.branch)
    .bind(&order_scope.department)
    .bind(defaults_revision)
    .fetch_optional(&mut *connection)
    .await?;
    let mut lookup: Vec<String> = ids.clone();
    for extra in saved.iter().chain(configured.iter()) {
        if !lookup.contains(extra) {
            lookup.push(extra.clone());
        }
    }
    let identities = principals(connection, company, &lookup).await?;
    let mut candidates: Vec<String> = Vec::new();
    for candidate in &ids {
        let principal = identities.get(candidate).unwrap_or(candidate);
        if known.contains(principal) && !candidates.iter().any(|seen| seen == principal) {
            candidates.push(principal.clone());
        }
    }
    let selected = saved
        .or(configured)
        .or_else(|| {
            if candidates.len() == 1 {
                Some(candidates[0].clone())
            } else {
                None
            }
        })
        .filter(|selected| !selected.is_empty());
    let Some(selected) = selected else {
        return Ok(None);
    };
    let principal = identities
        .get(&selected)
        .map(String::as_str)
        .unwrap_or(selected.as_str());
    Ok(candidates
        .into_iter()
        .find(|candidate| candidate == principal))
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

fn route_conflict(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::Conflict, code, message)
}

fn staff_fact(row: &sqlx::postgres::PgRow) -> StaffPersonFact {
    let top_level = row
        .try_get::<Option<bool>, _>("self_service_top_level")
        .ok()
        .flatten()
        .unwrap_or_else(|| {
            matches!(
                text_of(row, "self_service_top_level").as_str(),
                "true" | "1"
            )
        });
    let optional = |name: &str| {
        let value = text_of(row, name);
        if value.is_empty() { None } else { Some(value) }
    };
    StaffPersonFact {
        person_id: text_of(row, "person_id"),
        user_id: text_of(row, "user_id"),
        manager_person_id: optional("manager_person_id"),
        branch_id: optional("branch_id"),
        department_id: optional("department_id"),
        self_service_top_level: top_level,
    }
}

async fn eligible_role_users(
    connection: &mut PgConnection,
    company: &str,
    branch: Option<&str>,
    department: Option<&str>,
    role: &str,
    now: i64,
) -> TxResult<Vec<String>> {
    Ok(sqlx::query_scalar::<_, String>(SQL_ELIGIBLE_ROLE_USERS)
        .bind(company)
        .bind(role)
        .bind(now)
        .bind(now)
        .bind(role)
        .bind(branch)
        .bind(department)
        .fetch_all(&mut *connection)
        .await?)
}

/// Exact port of the leave branch of `peopleRequestRoute`
/// (operations staff-policy): the requester's manager from the
/// reporting chain (or the company owner for confirmed top-level
/// staff), then an independent HR approver. Route failures are the
/// retained 409s and propagate out of flow resolution unchanged.
async fn people_request_route(
    connection: &mut PgConnection,
    company: &str,
    owner_user_id: &str,
    now: i64,
) -> TxResult<Vec<LeaveRouteStep>> {
    let staff_rows = sqlx::query(SQL_STAFF_ACTIVE_PERSON)
        .bind(company)
        .bind(now)
        .bind(now)
        .bind(owner_user_id)
        .fetch_all(&mut *connection)
        .await?;
    if staff_rows.len() > 1 {
        return Err(route_conflict(
            "STAFF_LINK_REQUIRED",
            "Multiple active engagements need correction before this action.",
        )
        .into());
    }
    let Some(staff_row) = staff_rows.first() else {
        return Err(route_conflict(
            "STAFF_LINK_REQUIRED",
            "An active employee or contractor engagement and account are required in this company.",
        )
        .into());
    };
    let staff = staff_fact(staff_row);
    let people_rows = sqlx::query(SQL_STAFF_PEOPLE)
        .bind(company)
        .bind(now)
        .bind(now)
        .bind(Option::<String>::None)
        .bind(Option::<String>::None)
        .bind(Option::<String>::None)
        .bind(Option::<String>::None)
        .bind(Option::<String>::None)
        .fetch_all(&mut *connection)
        .await?;
    let people: Vec<StaffPersonFact> = people_rows.iter().map(staff_fact).collect();
    let chain = reporting_chain(&people, &staff.person_id)?;
    let mut forbidden: std::collections::HashSet<String> =
        [owner_user_id.to_owned(), staff.user_id.clone()]
            .into_iter()
            .collect();
    let (manager, authority) = match chain.first() {
        Some(manager) => (manager.clone(), "named"),
        None => {
            if !staff.self_service_top_level {
                return Err(route_conflict(
                    "MANAGER_REQUIRED",
                    "Ask HR to set your reporting manager, or explicitly confirm a top-level engagement in People settings.",
                )
                .into());
            }
            let owners = eligible_role_users(
                connection,
                company,
                staff.branch_id.as_deref(),
                staff.department_id.as_deref(),
                "holding_owner",
                now,
            )
            .await?;
            let owner = owners.iter().find(|id| {
                !forbidden.contains(*id)
                    && people
                        .iter()
                        .filter(|person| &person.user_id == *id)
                        .count()
                        == 1
            });
            let Some(owner) = owner else {
                return Err(route_conflict(
                    "OWNER_REQUIRED",
                    "Configure an independent company owner for this top-level staff member.",
                )
                .into());
            };
            let manager = people
                .iter()
                .find(|person| &person.user_id == owner)
                .expect("eligible owner came from the people roster")
                .clone();
            (manager, "holding_owner")
        }
    };
    if forbidden.contains(&manager.user_id) {
        return Err(route_conflict(
            "SELF_APPROVAL",
            "An independent reporting manager is required.",
        )
        .into());
    }
    if authority == "named" {
        let allowed: Option<i32> = sqlx::query_scalar(SQL_STAFF_REQUEST_ROUTE)
            .bind(&manager.user_id)
            .bind(company)
            .bind(now)
            .bind(now)
            .bind(now)
            .bind(staff.branch_id.as_deref())
            .bind(staff.department_id.as_deref())
            .fetch_optional(&mut *connection)
            .await?;
        if allowed.is_none() {
            return Err(route_conflict(
                "MANAGER_AUTHORITY_REQUIRED",
                "Ask HR to give the reporting manager approval authority for your Company scope.",
            )
            .into());
        }
    }
    forbidden.insert(manager.user_id.clone());
    let hr_users = eligible_role_users(
        connection,
        company,
        staff.branch_id.as_deref(),
        staff.department_id.as_deref(),
        "hr_admin",
        now,
    )
    .await?;
    let hr_user = hr_users.iter().find(|id| {
        !forbidden.contains(*id)
            && people
                .iter()
                .filter(|person| &person.user_id == *id)
                .count()
                == 1
    });
    let Some(hr_user) = hr_user else {
        return Err(route_conflict(
            "HR_APPROVER_REQUIRED",
            "Configure an eligible HR reviewer independent of the requester and reporting manager.",
        )
        .into());
    };
    Ok(vec![
        LeaveRouteStep {
            authority: authority.to_owned(),
            user_id: manager.user_id,
        },
        LeaveRouteStep {
            authority: "hr_admin".to_owned(),
            user_id: hr_user.clone(),
        },
    ])
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture;
    use super::*;
    use crate::domain::flow_resolution::OrderFlowFacts;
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
            role: "owner".into(),
            branch_id: None,
            department_id: None,
            has_inventory_read: true,
            has_commerce_read: true,
            has_leave_evidence_read: false,
            has_authority_context: false,
            session_id: None,
            authority_revision: None,
            assignment_version: None,
            role_revision: None,
            identity_version: None,
            emergency_until: None,
            hr_appointment_version: None,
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
                        manage_blocked: false,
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
             ('*','mgr-role','Manager',true,1,'active'),\
             ('*','fin-role','Finance',true,1,'active');\
             INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES \
             ('*','owner',1,'[\"organization.manage\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','prep-role',1,'[\"workflow.payroll_preparer\",\"workflow.hr_admin\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','mgr-role',1,'[\"workflow.payroll_approver\",\"workflow.people_manager\",\"workflow.treasury\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0),\
             ('*','fin-role',1,'[\"workflow.finance_approver\"]','[]','[\"holding\",\"branch\",\"department\"]','system',0);\
             INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('p-owner','owner-user','company','Owner User','TH','active',1,'system',0,0),\
             ('p-prep','prep-user','company','Prep User','TH','active',1,'system',0,0),\
             ('p-assignee','assignee-user','company','Assignee User','TH','active',1,'system',0,0),\
             ('p-creator','creator-user','company','Creator User','TH','active',1,'system',0,0),\
             ('p-mgr','mgr-user','company','Manager User','TH','active',1,'system',0,0),\
             ('p-fin','fin-user','company','Finance User','TH','active',1,'system',0,0),\
             ('p-fin2','fin2-user','company','Finance Two','TH','active',1,'system',0,0),\
             ('p-fin3','fin3-user','company','Finance Three','TH','active',1,'system',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,worker_type,employment_type,status,start_date,end_date,job_title,currency,version,created_by,created_at,updated_at) VALUES \
             ('e-owner','p-owner','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-prep','p-prep','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-assignee','p-assignee','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-creator','p-creator','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-mgr','p-mgr','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-fin','p-fin','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-fin2','p-fin2','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0),\
             ('e-fin3','p-fin3','company','employee','salaried','active','2000-01-01','2999-12-31','Staff','THB',1,'system',0,0);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-owner','owner-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-prep','prep-user','prep-role','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-assignee','assignee-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-creator','creator-user','owner','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-mgr','mgr-user','mgr-role','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-fin','fin-user','fin-role','[]','company','branch-2',0,9000000000000,NULL,1,'branch','branch-2',NULL,'manual',NULL),\
             ('a-fin2','fin2-user','fin-role','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL),\
             ('a-fin3','fin3-user','fin-role','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL);\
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
             INSERT INTO organization_nodes(id,kind,slug,display_name,company_id,branch_id) VALUES \
             ('company','company','main-company','Company','company',NULL),\
             ('branch-1','branch','main','Main branch','company','branch-1'),\
             ('branch-2','branch','target','Target branch','company','branch-2');\
             UPDATE hr_engagements SET manager_person_id='p-mgr' WHERE id='e-owner';\
             INSERT INTO employees(id,company_id,branch_id,display_name,created_at) VALUES \
             ('emp-1','company','branch-1','Employee One',1);\
             INSERT INTO leave_requests(id,number,employee_id,person_id,engagement_id,company_id,branch_id,start_date,days,state,created_by,created_at,updated_at) VALUES \
             ('leave-pending','L1','emp-1','p-owner','e-owner','company','branch-1','2026-02-01',2,'pending_approval','owner-user',1,1),\
             ('leave-approved','L2','emp-1','p-owner','e-owner','company','branch-1','2026-02-01',2,'approved','owner-user',1,1),\
             ('leave-rejected','L3','emp-1','p-owner','e-owner','company','branch-1','2026-02-01',2,'rejected','owner-user',1,1),\
             ('leave-denied','L4','emp-1','p-owner','e-owner','company','branch-1','2026-02-01',2,'pending_approval','owner-user',1,1),\
             ('leave-decorated','L5','emp-1','p-owner','e-owner','company','branch-1','2026-02-01',2,'pending_approval','owner-user',1,1),\
             ('leave-instance','L6','emp-1','p-fin','e-fin','company','branch-1','2026-02-01',2,'pending_approval','fin-user',1,1),\
             ('leave-no-manager','L7','emp-1','p-fin','e-fin','company','branch-1','2026-02-01',2,'pending_approval','fin-user',1,1);\
             INSERT INTO approval_instances(id,company_id,record_type,record_id,phase,cycle,requester_user_id,state,current_step,created_at,updated_at) VALUES \
             ('inst-leave-1','company','leave','leave-instance','request',1,'fin-user','pending',1,1,1);\
             INSERT INTO approval_steps(id,instance_id,ordinal,approver_user_id,authority,state,stage) VALUES \
             ('step-l1','inst-leave-1',0,'mgr-user','named','approved','department_approval'),\
             ('step-l2','inst-leave-1',1,'fin-user','hr_admin','pending','hr_approval');\
             INSERT INTO commerce_warehouses(id,company_id,branch_id,code,name) VALUES \
             ('wh-1','company','branch-1','WH1','Source warehouse'),\
             ('wh-2','company','branch-2','WH2','Target warehouse');\
             INSERT INTO inventory_counts(id,company_id,branch_id,warehouse_id,number,count_date,reason,status,created_by,prepared_by,created_at,updated_at) VALUES \
             ('count-draft','company','branch-1','wh-1','C1','2026-01-01','Audit','draft','creator-user','creator-user',1,1),\
             ('count-draft2','company','branch-1','wh-1','C2','2026-01-01','Audit','draft','creator-user','creator-user',1,1),\
             ('count-submitted','company','branch-1','wh-1','C3','2026-01-01','Audit','submitted','creator-user','creator-user',1,1),\
             ('count-posted','company','branch-1','wh-1','C4','2026-01-01','Audit','posted','creator-user','creator-user',1,1),\
             ('count-denied','company','branch-1','wh-1','C5','2026-01-01','Audit','draft','creator-user','creator-user',1,1);\
             INSERT INTO inventory_transfers(id,company_id,source_warehouse_id,target_warehouse_id,source_branch_id,target_branch_id,source_warehouse_version,target_warehouse_version,number,transfer_date,reason,status,total_value_minor,created_by,prepared_by,created_at,updated_at) VALUES \
             ('transfer-draft','company','wh-1','wh-2','branch-1','branch-2',1,1,'T1','2026-01-02','Restock','draft',0,'creator-user','creator-user',1,1),\
             ('transfer-submitted','company','wh-1','wh-2','branch-1','branch-2',1,1,'T2','2026-01-02','Restock','submitted',0,'creator-user','creator-user',1,1);\
             INSERT INTO finance_charts(id,company_id,name,base_currency,created_by,created_at,updated_at) VALUES \
             ('chart-1','company','Main chart','THB','system',0,0);\
             INSERT INTO finance_periods(id,company_id,name,start_date,end_date,created_at) VALUES \
             ('period-1','company','2026-01','2026-01-01','2026-01-31',1);\
             INSERT INTO finance_parties(id,company_id,kind,code,name,currency,created_at,updated_at) VALUES \
             ('party-1','company','supplier','SUP1','Supplier One','THB',1,1);\
             INSERT INTO finance_journals(id,company_id,chart_id,period_id,journal_number,entry_date,currency,source_type,status,created_by,created_at,updated_at) VALUES \
             ('journal-manual','company','chart-1','period-1','J1','2026-01-15','THB','manual','draft','creator-user',1,1),\
             ('journal-review','company','chart-1','period-1','J2','2026-01-15','THB','manual','in_review','creator-user',1,1),\
             ('journal-posted','company','chart-1','period-1','J3','2026-01-15','THB','manual','posted','creator-user',1,1),\
             ('journal-delivery','company','chart-1','period-1','J4','2026-01-15','THB','delivery','draft','creator-user',1,1),\
             ('journal-field','company','chart-1','period-1','J5','2026-01-15','THB','field_service_parts','draft','creator-user',1,1);\
             UPDATE finance_journals SET source_id='ful-1' WHERE id='journal-delivery';\
             INSERT INTO commerce_orders(id,company_id,branch_id,kind,number,party_id,warehouse_id,currency,order_date,due_date,state,subtotal_minor,tax_minor,created_by,created_at,updated_at) VALUES \
             ('order-1','company','branch-1','purchase','PO1','party-1','wh-1','THB','2026-01-01','2026-01-10','fulfilled',0,0,'creator-user',1,1);\
             INSERT INTO commerce_fulfillments(id,order_id,number,fulfillment_date,created_by,created_at) VALUES \
             ('ful-1','order-1','F1','2026-01-05','creator-user',1);\
             INSERT INTO commerce_orders(id,company_id,branch_id,kind,number,party_id,warehouse_id,currency,order_date,due_date,state,subtotal_minor,tax_minor,created_by,created_at,updated_at) VALUES \
             ('order-fsg','company','branch-1','purchase','PO2','party-1','wh-1','THB','2026-01-01','2026-01-10','fulfilled',0,0,'creator-user',1,1),\
             ('order-inv','company','branch-1','purchase','PO3','party-1','wh-1','THB','2026-01-01','2026-01-10','fulfilled',0,0,'creator-user',1,1),\
             ('order-plain','company','branch-1','purchase','PO4','party-1','wh-1','THB','2026-01-01','2026-01-10','fulfilled',0,0,'creator-user',1,1),\
             ('order-partial','company','branch-1','sales','SO1','party-1','wh-1','THB','2026-01-01','2026-01-10','partially_fulfilled',0,0,'creator-user',1,1),\
             ('order-converted','company','branch-1','sales','SO2','party-1','wh-1','THB','2026-01-01','2026-01-10','converted',0,0,'creator-user',1,1),\
             ('order-draft','company','branch-1','purchase','PO5','party-1','wh-1','THB','2026-01-01','2026-01-10','draft',0,0,'creator-user',1,1),\
             ('order-quote','company','branch-1','quote','Q1','party-1','wh-1','THB','2026-01-01','2026-01-10','confirmed',0,0,'creator-user',1,1),\
             ('order-denied','company','branch-1','purchase','PO6','party-1','wh-1','THB','2026-01-01','2026-01-10','draft',0,0,'creator-user',1,1),\
             ('order-nofacts','company','branch-1','purchase','PO7','party-1','wh-1','THB','2026-01-01','2026-01-10','draft',0,0,'creator-user',1,1);\
             INSERT INTO flow_routes(company_id,kind,record_id,version,defaults_revision,steps_json,created_at) VALUES \
             ('company','order','order-1',1,0,'{\"stock_gl\":{\"primaryUserId\":\"fin3-user\",\"teamName\":\"Company\",\"defaultRevision\":0}}',1);\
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
                    manage_blocked: false,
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
                    manage_blocked: false,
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
                    manage_blocked: false,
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
                company_id: "other-co".into(),
                ..actor("a-owner")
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
                    manage_blocked: false,
                }
            );
            let empty_actor = FlowResolutionActor {
                company_id: "empty-co".into(),
                ..actor("a-owner")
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
                    manage_blocked: false,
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
                    manage_blocked: false,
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

    fn granted() -> Option<PurchasedAccess> {
        Some(crate::domain::flow_resolution::PurchasedAccess {
            new_work: true,
            settle_existing: true,
            history: true,
        })
    }

    /// Scripted Inventory purchase guard keyed by `(is_count, id)`;
    /// unscripted items are granted. Records every call.
    #[derive(Clone)]
    enum GuardScript {
        Access(Option<PurchasedAccess>),
        Business(FailureKind, &'static str, &'static str),
    }

    impl GuardScript {
        fn resolve(&self) -> Result<Option<PurchasedAccess>, PgTransactionError<BusinessError>> {
            match self {
                GuardScript::Access(access) => Ok(*access),
                GuardScript::Business(kind, code, message) => {
                    Err(BusinessError::new(kind.clone(), code, message).into())
                }
            }
        }
    }

    #[derive(Default)]
    struct FakeInventoryGuard {
        scripted: std::collections::HashMap<(bool, String), GuardScript>,
        calls: Mutex<Vec<(bool, String)>>,
    }

    impl FakeInventoryGuard {
        fn script(mut self, is_count: bool, id: &str, result: GuardScript) -> Self {
            self.scripted.insert((is_count, id.to_owned()), result);
            self
        }

        fn answer(
            &self,
            is_count: bool,
            id: &str,
        ) -> Result<Option<PurchasedAccess>, PgTransactionError<BusinessError>> {
            self.scripted
                .get(&(is_count, id.to_owned()))
                .cloned()
                .unwrap_or_else(|| GuardScript::Access(granted()))
                .resolve()
        }
    }

    impl InventoryFlowPurchaseGuard for FakeInventoryGuard {
        fn count_access<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, Option<PurchasedAccess>, BusinessError> {
            self.calls.lock().unwrap().push((true, id.to_owned()));
            let result = self.answer(true, id);
            Box::pin(async move { result })
        }

        fn transfer_access<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, Option<PurchasedAccess>, BusinessError> {
            self.calls.lock().unwrap().push((false, id.to_owned()));
            let result = self.answer(false, id);
            Box::pin(async move { result })
        }
    }

    /// Scripted workforce guard keyed by leave id; unscripted items
    /// are granted.
    #[derive(Default)]
    struct FakeWorkforceGuard {
        scripted: std::collections::HashMap<String, GuardScript>,
        calls: Mutex<Vec<String>>,
    }

    impl FakeWorkforceGuard {
        fn script(mut self, id: &str, result: GuardScript) -> Self {
            self.scripted.insert(id.to_owned(), result);
            self
        }
    }

    impl WorkforceFlowPurchaseGuard for FakeWorkforceGuard {
        fn leave_access<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, Option<PurchasedAccess>, BusinessError> {
            self.calls.lock().unwrap().push(id.to_owned());
            let result = self
                .scripted
                .get(id)
                .cloned()
                .unwrap_or_else(|| GuardScript::Access(granted()))
                .resolve();
            Box::pin(async move { result })
        }
    }

    #[tokio::test]
    async fn pg_inventory_flow_resolver_derivation() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup_flow(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let settle_denied = crate::domain::flow_resolution::PurchasedAccess {
                new_work: true,
                settle_existing: false,
                history: true,
            };
            let guard = FakeInventoryGuard::default()
                .script(
                    true,
                    "count-draft2",
                    GuardScript::Access(Some(settle_denied)),
                )
                .script(
                    true,
                    "count-submitted",
                    GuardScript::Access(Some(settle_denied)),
                )
                .script(
                    true,
                    "count-denied",
                    GuardScript::Business(
                        FailureKind::Forbidden,
                        "PACKAGE_REQUIRED",
                        "Stock counts require the Supply purchase or retained history.",
                    ),
                )
                .script(
                    false,
                    "transfer-x",
                    GuardScript::Business(
                        FailureKind::NotFound,
                        "TRANSFER_NOT_FOUND",
                        "This warehouse movement is unavailable in the current workspace.",
                    ),
                );
            let inventory = PgInventoryFlowResolver::new(guard);
            let combined = PgCombinedFlowResolver::new(
                PgInventoryFlowResolver::new(
                    FakeInventoryGuard::default()
                        .script(
                            true,
                            "count-draft2",
                            GuardScript::Access(Some(settle_denied)),
                        )
                        .script(
                            true,
                            "count-submitted",
                            GuardScript::Access(Some(settle_denied)),
                        )
                        .script(
                            true,
                            "count-denied",
                            GuardScript::Business(
                                FailureKind::Forbidden,
                                "PACKAGE_REQUIRED",
                                "Stock counts require the Supply purchase or retained history.",
                            ),
                        ),
                ),
                PgLeaveFlowResolver::new(FakeWorkforceGuard::default()),
                PgJournalFlowResolver::new(FakeJournalGuard::default()),
                PgOrderFlowResolver::new(
                    FakeCommerceGuard::default(),
                    FakeCommerceFacts::default(),
                ),
            );

            // Draft count: granted guard, owner primary, no block.
            let fact = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::StockCount,
                    "count-draft",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                    manage_blocked: false,
                }
            );
            // Draft decoration uses newWork: settle denial does not block.
            let fact = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::StockCount,
                    "count-draft2",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.manage_blocked, false);
            assert_eq!(fact.blocker, None);
            // Submitted: company-wide target scope pools multiple
            // finance candidates with no selection, and settle denial
            // blocks management through the decoration.
            let fact = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::StockCount,
                    "count-submitted",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY)
            );
            assert_eq!(fact.manage_blocked, true);
            // Posted is terminal.
            let fact = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::StockCount,
                    "count-posted",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, false);
            assert_eq!(fact.blocker, None);
            // Guard denial propagates as Forbidden at resolver level.
            let error = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::StockCount,
                    "count-denied",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Forbidden);
                    assert_eq!(error.code, "PACKAGE_REQUIRED");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Transfer submitted pools through the target-branch
            // scope (multiple finance candidates, no selection).
            let fact = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Transfer,
                    "transfer-submitted",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: Some(
                        crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY.to_owned()
                    ),
                    manage_blocked: false,
                }
            );
            let fact = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Transfer,
                    "transfer-draft",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.blocker, None);
            // Guard NotFound propagates at resolver level.
            let error = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Transfer,
                    "transfer-x",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::NotFound);
                    assert_eq!(error.code, "TRANSFER_NOT_FOUND");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Each sibling refuses the other's kinds loudly.
            for (resolver_rejects, kind) in
                [(true, FlowKind::StockCount), (true, FlowKind::Transfer)]
            {
                assert!(resolver_rejects);
                let error = PgUnguardedFlowResolver
                    .resolve_flow_item(
                        &mut transaction,
                        &actor("a-owner"),
                        kind,
                        "count-draft",
                        now(),
                    )
                    .await
                    .unwrap_err();
                match error {
                    PgTransactionError::Business(error) => {
                        assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER")
                    }
                    PgTransactionError::Persistence(_) => {
                        panic!("business error must stay business")
                    }
                }
            }
            let error = inventory
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::StaffTask,
                    "task-ready",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER")
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            // Batch alignment through the combined resolver: guard
            // denial and the decoration-blocked fact stay aligned.
            let probe = PgFlowRouting::new(combined);
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "stock_count".into(),
                    id: "count-draft".into(),
                },
                FlowResolutionRef {
                    flow_kind: "stock_count".into(),
                    id: "count-denied".into(),
                },
                FlowResolutionRef {
                    flow_kind: "transfer".into(),
                    id: "transfer-submitted".into(),
                },
                FlowResolutionRef {
                    flow_kind: "stock_count".into(),
                    id: "count-submitted".into(),
                },
                FlowResolutionRef {
                    flow_kind: "staff_task".into(),
                    id: "task-ready".into(),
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
                        blocker: Some(
                            crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY.into(),
                        ),
                    }),
                    Some(RoutingFlowFact {
                        can_manage: false,
                        has_current: true,
                        blocker: Some(
                            crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY.into(),
                        ),
                    }),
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

    /// Scripted journal guard keyed by journal id; unscripted
    /// journals pass.
    #[derive(Default)]
    struct FakeJournalGuard {
        scripted: std::collections::HashMap<String, (FailureKind, &'static str, &'static str)>,
        calls: Mutex<Vec<String>>,
    }

    impl FakeJournalGuard {
        fn script(
            mut self,
            id: &str,
            kind: FailureKind,
            code: &'static str,
            message: &'static str,
        ) -> Self {
            self.scripted.insert(id.to_owned(), (kind, code, message));
            self
        }
    }

    impl JournalFlowGuard for FakeJournalGuard {
        fn journal_guard<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, (), BusinessError> {
            self.calls.lock().unwrap().push(id.to_owned());
            let scripted = self.scripted.get(id).cloned();
            Box::pin(async move {
                match scripted {
                    Some((kind, code, message)) => {
                        Err(BusinessError::new(kind, code, message).into())
                    }
                    None => Ok(()),
                }
            })
        }
    }

    /// Scripted Commerce purchase guard keyed by order id;
    /// unscripted orders are granted.
    #[derive(Default)]
    struct FakeCommerceGuard {
        scripted: std::collections::HashMap<String, GuardScript>,
        calls: Mutex<Vec<String>>,
    }

    impl FakeCommerceGuard {
        fn script(mut self, id: &str, result: GuardScript) -> Self {
            self.scripted.insert(id.to_owned(), result);
            self
        }
    }

    impl CommerceFlowPurchaseGuard for FakeCommerceGuard {
        fn order_access<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, Option<PurchasedAccess>, BusinessError> {
            self.calls.lock().unwrap().push(id.to_owned());
            let result = self
                .scripted
                .get(id)
                .cloned()
                .unwrap_or_else(|| GuardScript::Access(granted()))
                .resolve();
            Box::pin(async move { result })
        }
    }

    /// Scripted Commerce facts port keyed by order id; unscripted
    /// orders report no witnesses. `None` scripts mirror the
    /// commerce absent-record arm.
    #[derive(Default)]
    struct FakeCommerceFacts {
        scripted: std::collections::HashMap<String, Option<OrderFlowFacts>>,
    }

    impl FakeCommerceFacts {
        fn script(mut self, id: &str, facts: Option<OrderFlowFacts>) -> Self {
            self.scripted.insert(id.to_owned(), facts);
            self
        }
    }

    impl CommerceOrderFlowFactsPort for FakeCommerceFacts {
        fn order_facts<'a>(
            &'a self,
            _connection: &'a mut PgConnection,
            _actor: &'a FlowResolutionActor,
            id: &'a str,
            _now: TimestampMillis,
        ) -> PgWorkFuture<'a, Option<OrderFlowFacts>, BusinessError> {
            let facts = self.scripted.get(id).cloned().unwrap_or_else(|| {
                Some(OrderFlowFacts {
                    has_service_lines: true,
                    fulfillment_pending: false,
                    fulfillment_ready: false,
                    fulfillment_stock_gl: false,
                })
            });
            Box::pin(async move { Ok(facts) })
        }
    }

    #[tokio::test]
    async fn pg_leave_flow_resolver_derivation() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup_flow(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let settle_denied = crate::domain::flow_resolution::PurchasedAccess {
                new_work: true,
                settle_existing: false,
                history: true,
            };
            let guard = FakeWorkforceGuard::default()
                .script(
                    "leave-denied",
                    GuardScript::Business(
                        FailureKind::Forbidden,
                        "PACKAGE_REQUIRED",
                        "This package does not permit the requested work.",
                    ),
                )
                .script("leave-decorated", GuardScript::Access(Some(settle_denied)));
            let leave = PgLeaveFlowResolver::new(guard);
            let combined = PgCombinedFlowResolver::new(
                PgInventoryFlowResolver::new(FakeInventoryGuard::default()),
                PgLeaveFlowResolver::new(
                    FakeWorkforceGuard::default()
                        .script(
                            "leave-denied",
                            GuardScript::Business(
                                FailureKind::Forbidden,
                                "PACKAGE_REQUIRED",
                                "This package does not permit the requested work.",
                            ),
                        )
                        .script("leave-decorated", GuardScript::Access(Some(settle_denied))),
                ),
                PgJournalFlowResolver::new(FakeJournalGuard::default()),
                PgOrderFlowResolver::new(
                    FakeCommerceGuard::default(),
                    FakeCommerceFacts::default(),
                ),
            );

            // Route-derived steps: owner -> mgr (named) -> prep (hr).
            let fact = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-pending",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                    manage_blocked: false,
                }
            );
            // Approved is terminal; rejected remaps to the draft step.
            let fact = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-approved",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, false);
            assert_eq!(fact.blocker, None);
            let fact = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-rejected",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(fact.blocker, None);
            // Saved instance steps win: the fin-user requester has no
            // manager, so deriving a route would fail MANAGER_REQUIRED.
            let fact = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-instance",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                    manage_blocked: false,
                }
            );
            // No manager and not top-level: route failure propagates.
            let error = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-no-manager",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Conflict);
                    assert_eq!(error.code, "MANAGER_REQUIRED");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Guard denial propagates as Forbidden at resolver level.
            let error = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-denied",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Forbidden);
                    assert_eq!(error.code, "PACKAGE_REQUIRED");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Decoration: settle denial blocks management only.
            let fact = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-decorated",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(fact.blocker, None);
            assert_eq!(fact.manage_blocked, true);
            // Unknown leave record is the document 404.
            let error = leave
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-missing",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.code, "FLOW_NOT_FOUND")
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Sibling resolvers refuse leave loudly.
            let error = PgUnguardedFlowResolver
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Leave,
                    "leave-pending",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER")
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            // Batch alignment through the combined resolver.
            let probe = PgFlowRouting::new(combined);
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "leave".into(),
                    id: "leave-pending".into(),
                },
                FlowResolutionRef {
                    flow_kind: "leave".into(),
                    id: "leave-denied".into(),
                },
                FlowResolutionRef {
                    flow_kind: "leave".into(),
                    id: "leave-decorated".into(),
                },
                FlowResolutionRef {
                    flow_kind: "staff_task".into(),
                    id: "task-ready".into(),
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
                        can_manage: false,
                        has_current: true,
                        blocker: None,
                    }),
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: None,
                    }),
                    None,
                ]
            );
            // Unsupported guarded kinds still fail the batch loudly.
            let items = vec![FlowResolutionRef {
                flow_kind: "expense".into(),
                id: "exp-1".into(),
            }];
            let error = probe
                .resolve_batch(&mut transaction, &actor("a-owner"), &items, now())
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Unavailable);
                    assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            transaction.rollback().await.unwrap();
        })
        .await;
    }

    #[tokio::test]
    async fn pg_journal_flow_resolver_derivation() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup_flow(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let guard = FakeJournalGuard::default().script(
                "journal-field",
                FailureKind::Unavailable,
                "NATIVE_FIELD_JOURNAL_FLOW_REQUIRED",
                "Use the native Field journal workflow.",
            );
            let journal = PgJournalFlowResolver::new(guard);
            let combined = PgCombinedFlowResolver::new(
                PgInventoryFlowResolver::new(FakeInventoryGuard::default()),
                PgLeaveFlowResolver::new(FakeWorkforceGuard::default()),
                PgJournalFlowResolver::new(FakeJournalGuard::default().script(
                    "journal-field",
                    FailureKind::Unavailable,
                    "NATIVE_FIELD_JOURNAL_FLOW_REQUIRED",
                    "Use the native Field journal workflow.",
                )),
                PgOrderFlowResolver::new(
                    FakeCommerceGuard::default(),
                    FakeCommerceFacts::default(),
                ),
            );

            // Manual journal: two finance candidates, no saved
            // primary -> select-primary blocker.
            let fact = journal
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-manual",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY)
            );
            assert_eq!(fact.manage_blocked, false);
            // Delivery journal: the linked order's saved stock-GL
            // primary (fin3-user) is preferred into the draft step.
            let fact = journal
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-delivery",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(
                fact,
                crate::domain::flow_resolution::ResolvedFlowFact {
                    has_current: true,
                    blocker: None,
                    manage_blocked: false,
                }
            );
            // in_review remaps to the draft step; posted is terminal.
            let fact = journal
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-review",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY)
            );
            let fact = journal
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-posted",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, false);
            assert_eq!(fact.blocker, None);
            // Legacy fence refusal is Unavailable (whole-read failure).
            let error = journal
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-field",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Unavailable);
                    assert_eq!(error.code, "NATIVE_FIELD_JOURNAL_FLOW_REQUIRED");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Missing journal is the document 404 after the fence passes.
            let error = journal
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-missing",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.code, "FLOW_NOT_FOUND")
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            // Sibling resolvers refuse journal loudly.
            let error = PgUnguardedFlowResolver
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Journal,
                    "journal-manual",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER")
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            // Batch alignment through the combined resolver.
            let probe = PgFlowRouting::new(combined);
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "journal".into(),
                    id: "journal-delivery".into(),
                },
                FlowResolutionRef {
                    flow_kind: "journal".into(),
                    id: "journal-manual".into(),
                },
                FlowResolutionRef {
                    flow_kind: "leave".into(),
                    id: "leave-pending".into(),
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
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: Some(
                            crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY.into()
                        ),
                    }),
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

    #[tokio::test]
    async fn pg_order_flow_resolver_derivation() {
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        fixture::with_database(2, |pool| async move {
            setup_flow(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();
            let facts = |facts: OrderFlowFacts| Some(facts);
            let make_guard = || {
                FakeCommerceGuard::default()
                    .script(
                        "order-denied",
                        GuardScript::Business(
                            FailureKind::Forbidden,
                            "PACKAGE_REQUIRED",
                            "This package does not permit the requested work.",
                        ),
                    )
                    .script(
                        "order-draft",
                        GuardScript::Access(Some(PurchasedAccess {
                            new_work: false,
                            settle_existing: true,
                            history: true,
                        })),
                    )
                    .script(
                        "order-quote",
                        GuardScript::Access(Some(PurchasedAccess {
                            new_work: true,
                            settle_existing: false,
                            history: true,
                        })),
                    )
            };
            let make_facts = || {
                FakeCommerceFacts::default()
                    .script(
                        "order-fsg",
                        facts(OrderFlowFacts {
                            has_service_lines: true,
                            fulfillment_pending: true,
                            fulfillment_ready: false,
                            fulfillment_stock_gl: true,
                        }),
                    )
                    .script(
                        "order-inv",
                        facts(OrderFlowFacts {
                            has_service_lines: true,
                            fulfillment_pending: true,
                            fulfillment_ready: false,
                            fulfillment_stock_gl: false,
                        }),
                    )
                    .script(
                        "order-plain",
                        facts(OrderFlowFacts {
                            has_service_lines: false,
                            fulfillment_pending: false,
                            fulfillment_ready: false,
                            fulfillment_stock_gl: false,
                        }),
                    )
                    .script("order-nofacts", None)
            };
            let order = PgOrderFlowResolver::new(make_guard(), make_facts());
            let combined = PgCombinedFlowResolver::new(
                PgInventoryFlowResolver::new(FakeInventoryGuard::default()),
                PgLeaveFlowResolver::new(FakeWorkforceGuard::default()),
                PgJournalFlowResolver::new(FakeJournalGuard::default()),
                PgOrderFlowResolver::new(make_guard(), make_facts()),
            );

            // Fulfilled + stock-GL witness remaps to stock_gl.
            let fact = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-fsg",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY)
            );
            // Fulfilled + pending (not ready): invoicing step with the
            // retained supplier-matching definition blocker.
            let fact = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-inv",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some("Supplier invoice matching requires independent review or supplier correction before AP preparation.")
            );
            // Fulfilled with no witnesses and converted are terminal.
            for id in ["order-plain", "order-converted"] {
                let fact = order
                    .resolve_flow_item(
                        &mut transaction,
                        &actor("a-owner"),
                        FlowKind::Order,
                        id,
                        now(),
                    )
                    .await
                    .unwrap();
                assert_eq!(fact.has_current, false, "{id}");
                assert_eq!(fact.blocker, None, "{id}");
            }
            // Partially fulfilled remaps to confirmed (empty pool).
            let fact = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-partial",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.has_current, true);
            assert_eq!(
                fact.blocker.as_deref(),
                Some(crate::domain::flow_resolution::BLOCKER_NO_ELIGIBLE)
            );
            // Decoration: draft needs newWork (denied here); a
            // confirmed quote uses newWork (granted here).
            let fact = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-draft",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.manage_blocked, true);
            assert_eq!(fact.blocker, None);
            let fact = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-quote",
                    now(),
                )
                .await
                .unwrap();
            assert_eq!(fact.manage_blocked, false);
            // Guard denial propagates Forbidden at resolver level;
            // absent facts resolve as FLOW_NOT_FOUND.
            let error = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-denied",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.kind, FailureKind::Forbidden);
                    assert_eq!(error.code, "PACKAGE_REQUIRED");
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }
            let error = order
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-nofacts",
                    now(),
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
            // Sibling resolvers refuse order loudly.
            let error = PgUnguardedFlowResolver
                .resolve_flow_item(
                    &mut transaction,
                    &actor("a-owner"),
                    FlowKind::Order,
                    "order-fsg",
                    now(),
                )
                .await
                .unwrap_err();
            match error {
                PgTransactionError::Business(error) => {
                    assert_eq!(error.code, "FLOW_KIND_NOT_IN_THIS_RESOLVER")
                }
                PgTransactionError::Persistence(_) => panic!("business error must stay business"),
            }

            // Batch alignment through the combined resolver.
            let probe = PgFlowRouting::new(combined);
            let items = vec![
                FlowResolutionRef {
                    flow_kind: "order".into(),
                    id: "order-fsg".into(),
                },
                FlowResolutionRef {
                    flow_kind: "order".into(),
                    id: "order-denied".into(),
                },
                FlowResolutionRef {
                    flow_kind: "order".into(),
                    id: "order-draft".into(),
                },
                FlowResolutionRef {
                    flow_kind: "journal".into(),
                    id: "journal-manual".into(),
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
                        blocker: Some(
                            crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY.into()
                        ),
                    }),
                    None,
                    Some(RoutingFlowFact {
                        can_manage: false,
                        has_current: true,
                        blocker: None,
                    }),
                    Some(RoutingFlowFact {
                        can_manage: true,
                        has_current: true,
                        blocker: Some(
                            crate::domain::flow_resolution::BLOCKER_SELECT_PRIMARY.into()
                        ),
                    }),
                    None,
                ]
            );
            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
