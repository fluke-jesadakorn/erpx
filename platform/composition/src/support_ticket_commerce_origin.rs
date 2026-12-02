//! Staff Records visibility for the Commerce order behind a Support Ticket.

use erpx_identity_access_server::public::effective_authority::AuthorizedWorkContext;
use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError};
use erpx_platform_shared_server::public::{BusinessError, RecordId};
use sqlx::{Connection, PgConnection};

/// Run on the Ticket's prepared Holding transaction. Permission denial and a
/// missing or out-of-scope order are both invisible to the enclosing Ticket.
pub(crate) async fn commerce_ticket_origin_visible(
    connection: &mut PgConnection,
    current: &AuthorizedWorkContext,
    id: &str,
) -> Result<bool, PgTransactionError<BusinessError>> {
    if !current.has_permission("commerce.read") {
        return Ok(false);
    }
    if !connection.is_in_transaction() {
        return Err(PersistenceError::new("RECORD_SOURCE_TRANSACTION_REQUIRED").into());
    }
    let selection = current.selection();
    let workspace = selection.workspace();
    let assignment = selection.assignment();
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(
            SELECT 1 FROM commerce_orders s
            WHERE s.id=$1 AND s.company_id=$2
              AND ($3::text IS NULL OR s.branch_id=$3)
              AND ($4::text IS NULL OR s.department_id=$4)
              AND EXISTS(
                SELECT 1 FROM assignments g
                WHERE g.id=$5 AND g.user_id=$6 AND g.role=$7 AND g.company_id=s.company_id
                  AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
                  AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
                  AND iam_role_allows(g.role,g.company_id,'commerce.read')
                  AND (g.scope_kind='holding'
                    OR g.scope_kind='branch' AND g.scope_node_id=s.branch_id
                    OR g.scope_kind='department' AND g.scope_node_id=s.department_id)
              )
        )",
    )
    .bind(id)
    .bind(workspace.company_id.as_str())
    .bind(workspace.branch_id.as_ref().map(RecordId::as_str))
    .bind(workspace.department_id.as_ref().map(RecordId::as_str))
    .bind(assignment.id.as_str())
    .bind(current.user_id().as_str())
    .bind(&assignment.role)
    .fetch_one(connection)
    .await?)
}
