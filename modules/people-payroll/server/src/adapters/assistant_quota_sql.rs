//! People Payroll-owned SQL ports consumed by native callers. The company/month
//! count is byte-identical to `agentExpenseMonthlyCount`; binds and the caller's
//! command unit stay outside this owner.
//!
//! The authority snapshot below is the exact port of
//! `expenseAuthoritySnapshot` in `adapters/expense-routing.ts`: the same JSON
//! image of organization nodes, people, engagements, levels, positions, the
//! spending template and active assignments, captured on the caller connection
//! before a command and compared inside the caller's committing batch.

use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::BusinessError;
use sqlx::PgConnection;

/// Retained expense-AI monthly count, company then month.
pub const EXPENSE_MONTHLY_USAGE_COUNT_SQL: &str =
    "SELECT count(*) FROM expense_ai_usage WHERE company_id=$1 AND month=$2";

#[cfg(test)]
const ORG_NODES: &str =
    "SELECT \"id\",\"kind\",\"slug\",\"display_name\",\"parent_id\",\"company_id\",\"branch_id\",\"status\",\"hierarchy_revision\" FROM organization_nodes";
#[cfg(test)]
const ORG_POSITIONS: &str =
    "SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"title\",\"level_id\",\"reports_to_position_id\",\"is_ceo\",\"active\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"requirements\",\"roster_required\" FROM organization_positions";
#[cfg(test)]
const STAFF_LEVELS_INNER: &str =
    "SELECT \"id\",\"company_id\",\"code\",\"name\",\"rank\",\"active\",\"version\",\"created_at\",\"updated_at\",\"level_number\" FROM staff_levels";
#[cfg(test)]
const STAFF_LEVELS: &str =
    "SELECT \"id\",\"company_id\",\"code\",\"name\",\"rank\",\"active\",\"version\",\"created_at\",\"updated_at\",\"level_number\" FROM (SELECT \"id\",\"company_id\",\"code\",\"name\",\"rank\",\"active\",\"version\",\"created_at\",\"updated_at\",\"level_number\" FROM staff_levels) staff_levels";
#[cfg(test)]
const SPENDING_TEMPLATE: &str =
    "SELECT \"company_id\",\"version\",\"exceptions_json\",\"reason\",\"updated_by\",\"updated_at\" FROM spending_approval_templates";
#[cfg(test)]
const ASSIGNMENTS: &str =
    "SELECT \"id\",\"user_id\",\"role\",\"modules_json\",\"company_id\",\"branch_id\",\"valid_from\",\"valid_until\",\"revoked_at\",\"version\",\"scope_kind\",\"scope_node_id\",\"parent_id\",\"source\",\"source_id\" FROM assignments";

/// Exact retained `authoritySnapshotSql`, with its `?` binds in original order.
/// The caller owns connection, transaction and assertion staging.
pub const EXPENSE_AUTHORITY_SNAPSHOT_SQL: &str = concat!(
    "SELECT jsonb_build_object(\n",
    "  'organization',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'status',status,'parent',parent_id,'branch',branch_id)) FROM (SELECT * FROM (SELECT \"id\",\"kind\",\"slug\",\"display_name\",\"parent_id\",\"company_id\",\"branch_id\",\"status\",\"hierarchy_revision\" FROM organization_nodes) organization_nodes WHERE company_id=? ORDER BY id)),\n",
    "  'people',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'user',user_id,'status',status,'merged',merged_into_id)) FROM (SELECT * FROM hr_people WHERE company_id=? ORDER BY id)),\n",
    "  'engagements',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'person',person_id,'version',version,'status',status,'branch',branch_id,'department',department_id,'level',level_id,'manager',manager_person_id,'start',start_date,'end',end_date,'position',position_id)) FROM (SELECT * FROM hr_engagements WHERE company_id=? ORDER BY id)),\n",
    "  'levels',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'rank',rank,'number',level_number,'active',active)) FROM (SELECT * FROM (SELECT \"id\",\"company_id\",\"code\",\"name\",\"rank\",\"active\",\"version\",\"created_at\",\"updated_at\",\"level_number\" FROM (SELECT \"id\",\"company_id\",\"code\",\"name\",\"rank\",\"active\",\"version\",\"created_at\",\"updated_at\",\"level_number\" FROM staff_levels) staff_levels) staff_levels WHERE company_id=? ORDER BY id)),\n",
    "  'positions',(SELECT erpx_json_array_agg(to_jsonb(p)) FROM (SELECT * FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"title\",\"level_id\",\"reports_to_position_id\",\"is_ceo\",\"active\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"requirements\",\"roster_required\" FROM organization_positions) organization_positions WHERE company_id=? ORDER BY id) p),\n",
    "  'template',(SELECT to_jsonb(t) FROM (SELECT \"company_id\",\"version\",\"exceptions_json\",\"reason\",\"updated_by\",\"updated_at\" FROM spending_approval_templates) t WHERE company_id=?),\n",
    "  'assignments',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'user',user_id,'role',role,'scope',scope_kind,'node',scope_node_id)) FROM (SELECT * FROM (SELECT \"id\",\"user_id\",\"role\",\"modules_json\",\"company_id\",\"branch_id\",\"valid_from\",\"valid_until\",\"revoked_at\",\"version\",\"scope_kind\",\"scope_node_id\",\"parent_id\",\"source\",\"source_id\" FROM assignments) assignments WHERE company_id=? AND revoked_at IS NULL AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(user_id,company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND valid_from<=(floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND valid_until>(floor(extract(epoch FROM clock_timestamp())*1000)::bigint) ORDER BY id))\n",
    ") snapshot"
);

/// The retained guard condition: `(${authoritySnapshotSql})=?` with the last
/// bind carrying the captured image. The explicit `jsonb` cast lets a bound
/// text value compare with the `jsonb` snapshot on PostgreSQL.
pub fn expense_authority_condition() -> String {
    format!("({EXPENSE_AUTHORITY_SNAPSHOT_SQL})=?::jsonb")
}

/// A captured purchase-approval-authority image and the guard binds. The owner
/// reads only on the supplied connection; the caller stages the assertion in
/// its own committing batch under the label `purchase-approval-authority`.
#[derive(Clone, Debug)]
pub struct ExpenseAuthoritySnapshot {
    pub snapshot: String,
    pub condition: String,
    pub args: Vec<String>,
}

/// Capture the same authority image the retained TypeScript writer captures
/// before deciding an employee request. Seven company binds, in the retained
/// order, are exposed for the caller's assertion.
pub async fn expense_authority_snapshot(
    connection: &mut PgConnection,
    company_id: &str,
) -> Result<ExpenseAuthoritySnapshot, PgTransactionError<BusinessError>> {
    let args = vec![company_id.to_owned(); 7];
    let mut index = 0;
    let sql: String = EXPENSE_AUTHORITY_SNAPSHOT_SQL
        .chars()
        .map(|character| {
            if character == '?' {
                index += 1;
                format!("${index}")
            } else {
                character.to_string()
            }
        })
        .collect();
    let image: serde_json::Value = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(company_id)
        .bind(company_id)
        .bind(company_id)
        .bind(company_id)
        .bind(company_id)
        .bind(company_id)
        .bind(company_id)
        .fetch_one(connection)
        .await?;
    Ok(ExpenseAuthoritySnapshot {
        snapshot: image.to_string(),
        condition: expense_authority_condition(),
        args,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RETAINED: &str = include_str!("agent-ai-usage-projection.ts");

    #[test]
    fn expense_count_matches_the_retained_owner_fragment() {
        assert_eq!(
            EXPENSE_MONTHLY_USAGE_COUNT_SQL,
            "SELECT count(*) FROM expense_ai_usage WHERE company_id=$1 AND month=$2"
        );
        assert!(RETAINED.contains("ppRd32TwoColProjection(\"count(*)\",\"expense_ai_usage\",\"company_id\",\"month\")"));
        assert!(include_str!("pp-read-tail-r32-sources.ts")
            .contains("SELECT ${cols} FROM ${table} WHERE ${c1}=? AND ${c2}=?"));
    }

    #[test]
    fn authority_snapshot_matches_the_retained_owner_fragments() {
        let source = include_str!("expense-routing.ts");
        assert!(source.contains("'organization',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'status',status,'parent',parent_id,'branch',branch_id))"));
        assert!(source.contains("'assignments',(SELECT erpx_json_array_agg(jsonb_build_object('id',id,'user',user_id,'role',role,'scope',scope_kind,'node',scope_node_id))"));
        let caller = include_str!("../../../../records/server/src/application/employee-requests.ts");
        assert!(caller.contains("spendingSnapshot.guard(key, \"purchase-approval-authority\")"));
        assert_eq!(EXPENSE_AUTHORITY_SNAPSHOT_SQL.matches('?').count(), 7);
        assert_eq!(expense_authority_condition().matches('?').count(), 8);
        assert!(EXPENSE_AUTHORITY_SNAPSHOT_SQL.contains(ORG_NODES));
        assert!(EXPENSE_AUTHORITY_SNAPSHOT_SQL.contains(STAFF_LEVELS_INNER));
        assert!(EXPENSE_AUTHORITY_SNAPSHOT_SQL.contains(ORG_POSITIONS));
        assert!(EXPENSE_AUTHORITY_SNAPSHOT_SQL.contains(SPENDING_TEMPLATE));
        assert!(EXPENSE_AUTHORITY_SNAPSHOT_SQL.contains(ASSIGNMENTS));
    }
}
