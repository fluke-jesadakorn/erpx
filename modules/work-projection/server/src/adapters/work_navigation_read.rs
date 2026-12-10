//! Native Work Projection navigation read.
//!
//! Composes the existing native snapshot and capability reads on the caller's
//! retained serializable Holding transaction. The Home unread count and the
//! routing-attention flow fact are owner facts supplied by the caller; this
//! module opens no transaction, reads no HTTP request and grants no authority.
use crate::adapters::work_capability_probes::{
    InventoryPreparation, WorkCapabilityScope, read_work_capabilities,
};
use crate::adapters::work_snapshot_read::{NativeWorkSnapshot, read_native_work_snapshot};
use crate::domain::work_card_availability::WorkSnapshotFact;
use crate::domain::work_navigation::{WorkNavigationFact, WorkNavigationFacts, work_navigation};
use crate::domain::work_navigation_wire::navigation_snapshot_json;
use erpx_identity_access_server::public::effective_authority::AuthorizedWorkContext;
use erpx_platform_runtime_server::public::http_support::serde_json::Value;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, TimestampMillis};
use sqlx::PgConnection;

type Error = PgTransactionError<BusinessError>;

/// Owner facts still unwired when composition has bound the Expense
/// creation probe (see `work_capability_probes::ExpenseCreationProbe`):
/// only cross-owner flow routing remains an explicit source gap (F2).
pub const UNAVAILABLE_WORK_OWNER_FACTS_WITH_EXPENSE_PROBE: &'static [&'static str] =
    &["workflowRoutingWork"];

/// The same gap list while no Expense creation probe is bound. Publishing
/// a fabricated expense admission would turn an unavailable owner into a
/// successful-looking Work count, so the expense fact stays an explicit
/// source gap until the probe is bound on the caller's connection.
pub const UNAVAILABLE_WORK_OWNER_FACTS_WITHOUT_EXPENSE_PROBE: &'static [&'static str] =
    &["expenseCreationWork", "workflowRoutingWork"];

/// Selects the exact retained gap list for the bound-probe state. A bound
/// probe that returns `false` drops the `expense` creation kind inside the
/// capability facts; it does not re-add the expense source gap.
pub fn unavailable_work_owner_facts(expense_probe_bound: bool) -> &'static [&'static str] {
    if expense_probe_bound {
        UNAVAILABLE_WORK_OWNER_FACTS_WITH_EXPENSE_PROBE
    } else {
        UNAVAILABLE_WORK_OWNER_FACTS_WITHOUT_EXPENSE_PROBE
    }
}

/// Keep unwired owner facts in the explicit gap list. An absent owner is never
/// converted into an empty successful read.
fn extend_unavailable_sources(
    mut sources: Vec<&'static str>,
    owner_facts: &'static [&'static str],
) -> Vec<&'static str> {
    sources.extend_from_slice(owner_facts);
    sources
}

/// Already-authorized facts for one selected Work context.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeWorkNavigationRequest {
    pub beta: bool,
    pub inventory: InventoryPreparation,
    pub expense_available: bool,
    /// Owner facts that are not wired to a real port yet. Never synthesized.
    pub unavailable_owner_facts: &'static [&'static str],
    /// `unreadHomeCount` from the Collaboration Home cursor owner read.
    pub home_unread: i64,
    pub include_attention: bool,
    /// `work.items.some(item => workMatchesView(item, "routing"))` from the
    /// owner flow enrichment; the availability snapshot carries no flow.
    pub routing_attention: bool,
}

/// The exact `navigationSnapshot` shape without page authority.
pub async fn read_native_work_navigation(
    connection: &mut PgConnection,
    current: &AuthorizedWorkContext,
    request: NativeWorkNavigationRequest,
    now: TimestampMillis,
) -> Result<WorkNavigationFact, Error> {
    let snapshot = read_native_work_snapshot(connection, current, now).await?;
    let NativeWorkSnapshot {
        items,
        unavailable_sources,
    } = snapshot;
    let workspace = current.selection().workspace();
    let scope = WorkCapabilityScope {
        company_id: workspace.company_id.as_str(),
        user_id: current.user_id().as_str(),
        branch_id: workspace.branch_id.as_ref().map(|id| id.as_str()),
        department_id: workspace.department_id.as_ref().map(|id| id.as_str()),
        beta: request.beta,
    };
    let capabilities = read_work_capabilities(
        connection,
        &scope,
        now.get(),
        request.inventory,
        request.expense_available,
    )
    .await?;
    let unavailable_sources =
        extend_unavailable_sources(unavailable_sources, request.unavailable_owner_facts);
    let facts = WorkSnapshotFact { items };
    Ok(work_navigation(WorkNavigationFacts {
        snapshot: &facts,
        unavailable_sources: &unavailable_sources,
        capabilities: &capabilities,
        home_unread: request.home_unread,
        include_attention: request.include_attention,
        routing_attention: request.routing_attention,
    }))
}

/// Executes the owner SQL reader and renders the selected navigation cards.
pub async fn read_work_navigation_snapshot(
    connection: &mut PgConnection,
    current: &AuthorizedWorkContext,
    request: NativeWorkNavigationRequest,
    now: TimestampMillis,
) -> Result<Value, Error> {
    let fact = read_native_work_navigation(connection, current, request, now).await?;
    Ok(navigation_snapshot_json(&fact, now.get()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unwired_owner_facts_remain_explicit_source_gaps() {
        assert_eq!(
            extend_unavailable_sources(
                vec!["supportWork"],
                UNAVAILABLE_WORK_OWNER_FACTS_WITHOUT_EXPENSE_PROBE
            ),
            vec!["supportWork", "expenseCreationWork", "workflowRoutingWork"]
        );
        assert_eq!(
            extend_unavailable_sources(vec!["supportWork"], &[]),
            vec!["supportWork"]
        );
    }

    #[test]
    fn bound_expense_probe_closes_only_the_expense_gap() {
        assert_eq!(unavailable_work_owner_facts(true), &["workflowRoutingWork"]);
        assert_eq!(
            unavailable_work_owner_facts(false),
            &["expenseCreationWork", "workflowRoutingWork"]
        );
        assert!(
            !unavailable_work_owner_facts(true).contains(&"expenseCreationWork"),
            "a bound probe must never leave the expense source gap open"
        );
    }
}
