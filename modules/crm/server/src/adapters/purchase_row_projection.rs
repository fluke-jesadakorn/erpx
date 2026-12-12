//! Rust successor of the `read-tail-r25-sql.ts` purchase-row projection
//! family: one parameterized renderer for the fixed
//! `id,company_id,<branch>,<department>,` projection prefix shared by the
//! six purchase source row reads in `purchases.ts` (account, contact, lead,
//! activity, opportunity, guest-link). Rendered text stays byte-identical
//! to the retired TypeScript literals.
//!
//! The executable owner for the purchase source reads remains the mounted
//! native read registry (`crm_rd_purchase_source_*` kinds in
//! `native_read_workspace_sql`): each registered statement embeds this
//! exact projection prefix. This module adds the owner-local Rust handler
//! for the account purchase-source read on top of that registry statement;
//! it never opens a transaction and carries no ledger.

use crate::adapters::native_read_sql::read_statement;
use crate::adapters::native_read_workspace_sql::CRM_RD_PURCHASE_SOURCE_ACCOUNT;
use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError};
use erpx_platform_shared_server::public::BusinessError;
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};
use std::fmt::Write as _;

type Error = PgTransactionError<BusinessError>;

/// Owner select-body plan (successor of `crmSelectBodySql` in
/// `read-tail-r46-sql.ts`).
pub fn select_body_sql(body: &str) -> String {
    format!("SELECT {body}")
}

/// Successor of `crmPurchaseRowProjection(alias, branch, department)`:
/// the fixed id/company/branch/department projection prefix. Callers pass
/// only the row alias and the branch/department expressions.
pub fn crm_purchase_row_projection(alias: &str, branch: &str, department: &str) -> String {
    select_body_sql(&format!("{alias}.id,{alias}.company_id,{branch},{department},"))
}

/// Convert a registered plan's `?` markers to Postgres `$n` binds, in
/// placeholder order (same conversion as `crm_work::positional`).
fn positional(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut chunks = sql.split('?');
    if let Some(first) = chunks.next() {
        out.push_str(first);
        for (index, chunk) in chunks.enumerate() {
            let _ = write!(out, "${}", index + 1);
            out.push_str(chunk);
        }
    }
    out
}

fn valid_id(value: &str) -> bool {
    !value.is_empty() && value.encode_utf16().count() <= 200 && !value.chars().any(char::is_control)
}

/// One purchase-source witness row (`id,company_id,branch_id,
/// department_id,witness`), as selected by the registry statement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PurchaseSourceRow {
    pub id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub witness: String,
}

/// Read the account purchase source on the caller's already-open unit.
/// Bind order matches the TypeScript `source()` account/contact/
/// guest-link shape `[branch, userId, branch, department, department]`
/// after `[id, companyId]`, against the mounted
/// `crm_rd_purchase_source_account` registry statement (bind_count 7).
pub async fn read_purchase_source_account(
    connection: &mut PgConnection,
    account_id: &str,
    company_id: &str,
    branch_id: Option<&str>,
    actor_id: &str,
    department_id: Option<&str>,
) -> Result<Option<PurchaseSourceRow>, Error> {
    if !connection.is_in_transaction() {
        return Err(PersistenceError::new("CRM_PURCHASE_SOURCE_TRANSACTION_REQUIRED").into());
    }
    if !valid_id(account_id) || !valid_id(company_id) || !valid_id(actor_id) {
        return Err(PersistenceError::new("CRM_PURCHASE_SOURCE_REQUEST_INVALID").into());
    }
    let statement = read_statement(CRM_RD_PURCHASE_SOURCE_ACCOUNT)
        .expect("purchase source account kind is registered in the owner registry");
    let row = sqlx::query(AssertSqlSafe(positional(statement.sql)))
        .bind(account_id)
        .bind(company_id)
        .bind(branch_id)
        .bind(actor_id)
        .bind(branch_id)
        .bind(department_id)
        .bind(department_id)
        .fetch_optional(&mut *connection)
        .await?;
    row.map(|row| {
        Ok::<PurchaseSourceRow, Error>(PurchaseSourceRow {
            id: row.try_get("id")?,
            company_id: row.try_get("company_id")?,
            branch_id: row.try_get("branch_id")?,
            department_id: row.try_get("department_id")?,
            witness: row.try_get("witness")?,
        })
    })
    .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::native_read_lead_sql::CRM_RD_PURCHASE_OPPORTUNITY_WITNESS;
    use crate::adapters::native_read_workspace_sql::{
        CRM_RD_PURCHASE_SOURCE_ACTIVITY, CRM_RD_PURCHASE_SOURCE_CONTACT,
        CRM_RD_PURCHASE_SOURCE_GUEST_LINK, CRM_RD_PURCHASE_SOURCE_LEAD,
    };

    /// The six retired `purchases.ts` call sites, byte for byte.
    const RETIRED: [(&str, &str, &str, &str); 6] = [
        (
            "account",
            "NULL::text branch_id",
            "NULL::text department_id",
            "SELECT account.id,account.company_id,NULL::text branch_id,NULL::text department_id,",
        ),
        (
            "contact",
            "NULL::text branch_id",
            "NULL::text department_id",
            "SELECT contact.id,contact.company_id,NULL::text branch_id,NULL::text department_id,",
        ),
        (
            "lead",
            "lead.branch_id",
            "lead.department_id",
            "SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,",
        ),
        (
            "activity",
            "lead.branch_id",
            "lead.department_id",
            "SELECT activity.id,activity.company_id,lead.branch_id,lead.department_id,",
        ),
        (
            "lead",
            "lead.branch_id",
            "lead.department_id",
            "SELECT lead.id,lead.company_id,lead.branch_id,lead.department_id,",
        ),
        (
            "link",
            "guest.branch_id",
            "NULL::text department_id",
            "SELECT link.id,link.company_id,guest.branch_id,NULL::text department_id,",
        ),
    ];

    #[test]
    fn renders_are_byte_identical_and_read_only() {
        for (alias, branch, department, expected) in RETIRED {
            let rendered = crm_purchase_row_projection(alias, branch, department);
            assert_eq!(rendered, expected, "{alias}");
            let upper = rendered.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT "));
            for forbidden in ["INSERT", "UPDATE ", "DELETE", "FOR UPDATE", "LOCK TABLE"] {
                assert!(!upper.contains(forbidden), "{forbidden}");
            }
        }
    }

    #[test]
    fn renders_fold_into_the_select_body_plan() {
        for (alias, branch, department, _) in RETIRED {
            assert_eq!(
                crm_purchase_row_projection(alias, branch, department),
                select_body_sql(&format!("{alias}.id,{alias}.company_id,{branch},{department},"))
            );
        }
    }

    #[test]
    fn renders_prefix_the_mounted_registry_statements() {
        // Each rendered prefix is embedded verbatim in the mounted
        // registry successor statement for that purchase source.
        let kinds = [
            CRM_RD_PURCHASE_SOURCE_ACCOUNT,
            CRM_RD_PURCHASE_SOURCE_CONTACT,
            CRM_RD_PURCHASE_SOURCE_LEAD,
            CRM_RD_PURCHASE_SOURCE_ACTIVITY,
            CRM_RD_PURCHASE_OPPORTUNITY_WITNESS,
            CRM_RD_PURCHASE_SOURCE_GUEST_LINK,
        ];
        for ((alias, branch, department, _), kind) in RETIRED.iter().zip(kinds) {
            let rendered = crm_purchase_row_projection(alias, branch, department);
            let sql = read_statement(kind)
                .unwrap_or_else(|| panic!("{kind} registered"))
                .sql;
            assert!(sql.contains(&rendered), "{kind} embeds r25 prefix");
        }
    }

    #[test]
    fn account_handler_statement_is_the_registered_seven_bind_read() {
        let statement = read_statement(CRM_RD_PURCHASE_SOURCE_ACCOUNT).expect("registered");
        assert_eq!(statement.bind_count, 7);
        assert_eq!(statement.sql.matches('?').count(), 7);
        let sql = positional(statement.sql);
        for index in 1..=7 {
            assert_eq!(sql.matches(&format!("${index}")).count(), 1, "${index}");
        }
        assert!(!sql.contains('?'));
        let upper = sql.to_ascii_uppercase();
        assert!(upper.starts_with("SELECT "));
        for forbidden in ["INSERT", "UPDATE ", "DELETE ", "FOR UPDATE", "LOCK TABLE"] {
            assert!(!upper.contains(forbidden), "{forbidden}");
        }
        assert!(valid_id("account-1"));
        assert!(!valid_id(""));
        assert!(!valid_id("line\nbreak"));
    }
}
