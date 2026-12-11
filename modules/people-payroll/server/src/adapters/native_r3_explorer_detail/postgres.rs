//! sqlx execution of selection resolution behind
//! `GET .../people/explorer-detail`.
//!
//! Person selections resolve through `hr_people` plus the latest engagement
//! lateral (the same narrowing as `rd_base_attachment_source_person`);
//! organization selections resolve their company through
//! `organization_nodes`. Both are Company-scoped owner SQL; the detail
//! aggregate itself remains a composition port.

use super::application::{ExplorerFuture, ExplorerSelectionRead, SelectionFacts};
use super::domain::{ExplorerActor, SelectionKind, unavailable, valid_id};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::BusinessError;
use sqlx::Row;

/// Person selection (binds: person id). Latest engagement wins, preferring
/// active/onboarding/suspended rows.
pub const SQL_EXPLORER_PERSON: &str = "SELECT p.company_id,p.id person_id,e.id engagement_id FROM hr_people p LEFT JOIN LATERAL(SELECT x.id FROM hr_engagements x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status IN ('active','onboarding','suspended') THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE WHERE p.id=$1 AND p.merged_into_id IS NULL";
/// Organization-node selection (binds: node id).
pub const SQL_EXPLORER_NODE: &str = "SELECT n.company_id FROM organization_nodes n WHERE n.id=$1 AND n.status='active'";

fn map_err(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

pub struct PgExplorerSelectionRead {
    pool: DatabasePool,
}

impl PgExplorerSelectionRead {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl ExplorerSelectionRead for PgExplorerSelectionRead {
    fn resolve<'a>(
        &'a self,
        actor: &'a ExplorerActor,
        kind: SelectionKind,
        id: &'a str,
    ) -> ExplorerFuture<'a, Option<SelectionFacts>> {
        let unit = PgUnitOfWork::new(self.pool.clone());
        let bad = !valid_id(&actor.company_id) || (!valid_id(id) && kind != SelectionKind::Unassigned);
        let (company, id) = (actor.company_id.clone(), id.to_owned());
        Box::pin(async move {
            if bad {
                return Ok(None);
            }
            if kind == SelectionKind::Unassigned {
                return Ok(Some(SelectionFacts {
                    company_id: company,
                    person_id: None,
                    engagement_id: None,
                }));
            }
            let sql = if kind == SelectionKind::Person {
                SQL_EXPLORER_PERSON
            } else {
                SQL_EXPLORER_NODE
            };
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let id = id.clone();
                Box::pin(async move {
                    let row = sqlx::query(sql)
                        .bind(id.as_str())
                        .fetch_optional(&mut *connection)
                        .await
                        .map_err(|_| unavailable())?;
                    let Some(row) = row else {
                        return Ok(None);
                    };
                    let company_id: String =
                        row.try_get("company_id").map_err(|_| unavailable())?;
                    let person_id: Option<String> = if kind == SelectionKind::Person {
                        row.try_get("person_id").map_err(|_| unavailable())?
                    } else {
                        None
                    };
                    let engagement_id: Option<String> = if kind == SelectionKind::Person {
                        row.try_get("engagement_id").map_err(|_| unavailable())?
                    } else {
                        None
                    };
                    Ok(Some(SelectionFacts {
                        company_id,
                        person_id,
                        engagement_id,
                    }))
                })
            })
            .await
            .map_err(map_err)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn statements_keep_the_retained_scopes() {
        assert!(SQL_EXPLORER_PERSON.contains("hr_people"));
        assert!(SQL_EXPLORER_PERSON.contains("merged_into_id IS NULL"));
        assert!(SQL_EXPLORER_NODE.contains("organization_nodes"));
        assert!(SQL_EXPLORER_NODE.contains("n.status='active'"));
        assert!(!SQL_EXPLORER_PERSON.contains('?'));
        assert!(!SQL_EXPLORER_NODE.contains('?'));
    }
}
