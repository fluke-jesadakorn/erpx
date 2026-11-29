//! Collaboration-owned monthly AI usage predicate used by the guided-intake
//! `assistant-quota` guard. The count text is the retained `social_ai_usage`
//! monthly projection; no other owner's allowance or usage is authored here.
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::BusinessError;
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgConnection;

pub type GuidedIntakeQuotaError = PgTransactionError<BusinessError>;

/// Exact retained predicate fragment: company/month-bound `count(*)`.
pub const ASSISTANT_QUOTA_MONTHLY_PREDICATE_SQL: &str =
    "(SELECT count(*) FROM social_ai_usage WHERE company_id=$1 AND month=$2)";

/// DB-backed count of one Company's Social AI usage for one UTC month.
pub const SOCIAL_MONTHLY_USAGE_COUNT_SQL: &str =
    "SELECT count(*)::bigint FROM social_ai_usage WHERE company_id=$1 AND month=$2";

/// One owner-authored assertion effect. `sql` is the boolean predicate and
/// `values` are its positional binds, in the order used by the retained guard.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct CollaborationMonthlyQuotaStatement {
    pub key: String,
    pub label: &'static str,
    pub sql: String,
    pub values: Vec<Value>,
}

impl CollaborationMonthlyQuotaStatement {
    /// Values for a `wf_native_command_assertions_3` write: command id, step,
    /// binds, then the owner-authored condition as the final value.
    pub fn into_assertion_values(self) -> Vec<Value> {
        let mut values = vec![json!(self.key), json!(self.label)];
        values.extend(self.values);
        values.push(json!(self.sql));
        values
    }
}

/// Render the Collaboration share of the `assistant-quota` guard. The caller
/// combines it with the other owners' predicates inside the same command unit.
pub fn collaboration_monthly_quota_guard(
    key: &str,
    company_id: &str,
    month: &str,
) -> CollaborationMonthlyQuotaStatement {
    CollaborationMonthlyQuotaStatement {
        key: key.to_owned(),
        label: "assistant-quota",
        sql: ASSISTANT_QUOTA_MONTHLY_PREDICATE_SQL.to_owned(),
        values: vec![json!(company_id), json!(month)],
    }
}

/// Evaluate the same monthly count directly on the caller's connection.
pub async fn collaboration_monthly_usage_count(
    connection: &mut PgConnection,
    company_id: &str,
    month: &str,
) -> Result<i64, GuidedIntakeQuotaError> {
    Ok(sqlx::query_scalar(SOCIAL_MONTHLY_USAGE_COUNT_SQL)
        .bind(company_id)
        .bind(month)
        .fetch_one(&mut *connection)
        .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_keeps_retained_predicate_and_bind_order() {
        let statement = collaboration_monthly_quota_guard("key:guard", "company", "2026-11");
        assert_eq!(statement.label, "assistant-quota");
        assert_eq!(statement.sql, ASSISTANT_QUOTA_MONTHLY_PREDICATE_SQL);
        assert_eq!(statement.values, vec![json!("company"), json!("2026-11")]);
        assert_eq!(
            statement.clone().into_assertion_values(),
            vec![
                json!("key:guard"),
                json!("assistant-quota"),
                json!("company"),
                json!("2026-11"),
                json!(ASSISTANT_QUOTA_MONTHLY_PREDICATE_SQL),
            ]
        );
    }

    #[test]
    fn count_sql_is_month_bound() {
        assert!(SOCIAL_MONTHLY_USAGE_COUNT_SQL.contains("company_id=$1 AND month=$2"));
    }
}
