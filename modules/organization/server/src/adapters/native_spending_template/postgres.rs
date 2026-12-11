//! sqlx execution for the native spending-template save.
//!
//! Statements are the byte-identical Organization owner kinds
//! (`spending_template_read` guard condition, `spending_template_publish`,
//! `spending_active_position`) and the acceptance-read authority predicate,
//! with `?` changed to sqlx `$n`. All run on one owner unit: authority,
//! selector positions, version guard, then the publish upsert.

use crate::adapters::native_spending_template::application::{SaveOutcome, SpendingStore, StoreFuture};
use crate::adapters::native_spending_template::domain::{SpendingInput, SpendingQuery};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::time::{SystemTime, UNIX_EPOCH};

pub const ACTIVE_POSITION_SQL: &str =
    "SELECT 1 FROM organization_positions WHERE id=$1 AND company_id=$2 AND active=1";
pub const GUARD_SQL: &str =
    "SELECT COALESCE((SELECT version FROM spending_approval_templates WHERE company_id=$1),1)=$2";
pub const PUBLISH_SQL: &str = "INSERT INTO spending_approval_templates(company_id,version,exceptions_json,reason,updated_by,updated_at) VALUES($1,$2,CAST($3 AS text)::jsonb,$4,$5,$6) ON CONFLICT(company_id) DO UPDATE SET version=excluded.version,exceptions_json=excluded.exceptions_json,reason=excluded.reason,updated_by=excluded.updated_by,updated_at=excluded.updated_at";
pub const AUTHORITY_SQL: &str = concat!(
    "SELECT 1 FROM assignments WHERE id=$1 AND company_id=$2 AND iam_role_allows(role,company_id,$3)",
    " AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)",
    " AND scope_kind='holding' AND revoked_at IS NULL",
    " AND iam_assignment_active(id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)",
    " AND iam_principal_active(user_id,company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)",
    " AND valid_from<=$4 AND valid_until>$5",
);

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ORGANIZATION_SPENDING_TEMPLATE_UNAVAILABLE",
        "The native spending-template save is unavailable.",
    )
}

fn now_millis() -> i64 {
    i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis())
        .unwrap_or(i64::MAX)
}

pub struct PgSpendingTemplate {
    pool: DatabasePool,
}

impl PgSpendingTemplate {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl SpendingStore for PgSpendingTemplate {
    fn save<'a>(
        &'a self,
        query: &'a SpendingQuery,
        input: &'a SpendingInput,
        exceptions_json: &'a str,
        _now: i64,
    ) -> StoreFuture<'a, SaveOutcome> {
        let unit = PgUnitOfWork::new(self.pool.clone());
        let company = query.company.clone();
        let assignment = query.assignment.clone();
        let user = query.user.clone();
        let expected = input.expected_version;
        let reason = input.reason.clone();
        let json = exceptions_json.to_owned();
        let positions: Vec<String> = input
            .exceptions
            .iter()
            .filter_map(|e| e.position_id.clone())
            .collect();
        Box::pin(async move {
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let company = company.clone();
                let assignment = assignment.clone();
                let user = user.clone();
                let reason = reason.clone();
                let json = json.clone();
                let positions = positions.clone();
                Box::pin(async move {
                    let now = now_millis();
                    let authority = sqlx::query_scalar::<_, i32>(AUTHORITY_SQL)
                        .bind(assignment.as_str())
                        .bind(company.as_str())
                        .bind("organization.manage")
                        .bind(now)
                        .bind(now)
                        .fetch_optional(&mut *connection)
                        .await
                        .map_err(|_| unavailable())?
                        .is_some();
                    if !authority {
                        return Ok(SaveOutcome { authority: false, inactive_position: None, guard_ok: false });
                    }
                    for position in &positions {
                        let active = sqlx::query_scalar::<_, i32>(ACTIVE_POSITION_SQL)
                            .bind(position.as_str())
                            .bind(company.as_str())
                            .fetch_optional(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?;
                        if active.is_none() {
                            return Ok(SaveOutcome {
                                authority: true,
                                inactive_position: Some(position.clone()),
                                guard_ok: false,
                            });
                        }
                    }
                    let guard_ok = sqlx::query_scalar::<_, bool>(GUARD_SQL)
                        .bind(company.as_str())
                        .bind(expected)
                        .fetch_one(&mut *connection)
                        .await
                        .map_err(|_| unavailable())?;
                    if !guard_ok {
                        return Ok(SaveOutcome { authority: true, inactive_position: None, guard_ok: false });
                    }
                    sqlx::query(PUBLISH_SQL)
                        .bind(company.as_str())
                        .bind(expected + 1)
                        .bind(json.as_str())
                        .bind(reason.as_str())
                        .bind(user.as_str())
                        .bind(now)
                        .execute(&mut *connection)
                        .await
                        .map_err(|_| unavailable())?;
                    Ok(SaveOutcome { authority: true, inactive_position: None, guard_ok: true })
                })
            })
            .await
            .map_err(|error| match error {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => unavailable(),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_owner_statement_is_scoped_and_bound() {
        for statement in [ACTIVE_POSITION_SQL, GUARD_SQL, PUBLISH_SQL] {
            assert!(!statement.contains('?'), "binds must be sqlx placeholders");
            assert!(statement.contains("company_id"), "statement must be Company-keyed");
        }
        assert!(ACTIVE_POSITION_SQL.to_ascii_uppercase().starts_with("SELECT 1 FROM ORGANIZATION_POSITIONS"));
        assert!(PUBLISH_SQL.to_ascii_uppercase().starts_with("INSERT INTO SPENDING_APPROVAL_TEMPLATES"));
        assert!(GUARD_SQL.contains("COALESCE"));
        assert!(AUTHORITY_SQL.contains("scope_kind='holding'"));
        assert!(AUTHORITY_SQL.contains("iam_role_allows(role,company_id,$3)"));
    }

    #[test]
    fn stated_placeholder_counts_match_the_bind_order() {
        assert_eq!(ACTIVE_POSITION_SQL.matches('$').count(), 2);
        assert_eq!(GUARD_SQL.matches('$').count(), 2);
        assert_eq!(PUBLISH_SQL.matches('$').count(), 6);
        assert_eq!(AUTHORITY_SQL.matches('$').count(), 5);
    }
}
