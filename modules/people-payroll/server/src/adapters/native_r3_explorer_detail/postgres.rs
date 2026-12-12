//! sqlx execution of selection resolution behind
//! `GET .../people/explorer-detail`.
//!
//! Person selections take the engagement id, exactly as the retained
//! `rd_directory_selected_current` / `rd_directory_selected_archived` plans
//! (`adapters/native_read_sql.rs`): a current employee engagement wins, and
//! an archived selection falls back to the archived plan scoped by the
//! actor's company/branch/department. Organization selections resolve
//! their company through `organization_nodes`; position/level company
//! resolution stays with the Organization owner statements. The detail
//! aggregate itself remains a composition port.

use super::application::{ExplorerFuture, ExplorerSelectionRead, SelectionFacts};
use super::domain::{ExplorerActor, SelectionKind, unavailable, valid_id};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::BusinessError;
use sqlx::Row;

/// Retained `rd_directory_selected_current` plan (binds: engagement id).
pub const SQL_EXPLORER_PERSON: &str = "SELECT p.id AS person_id,e.id AS engagement_id,e.company_id FROM hr_engagements e JOIN hr_people p ON p.id=e.person_id AND p.company_id=e.company_id JOIN (SELECT \"id\",\"kind\",\"slug\",\"display_name\",\"parent_id\",\"company_id\",\"branch_id\",\"status\",\"hierarchy_revision\" FROM organization_nodes) c ON c.id=e.company_id AND c.kind='company' AND c.status='active' WHERE p.status='active' AND p.merged_into_id IS NULL AND e.worker_type='employee' AND e.status IN ('active','suspended') AND e.start_date<=CURRENT_DATE::text AND (e.end_date IS NULL OR e.end_date>=CURRENT_DATE::text) AND e.id=$1";
/// Retained `rd_directory_selected_archived` plan (binds: company, branch,
/// branch, department, department, engagement id). The retained trailing
/// positions join did not affect the selected columns and is omitted.
pub const SQL_EXPLORER_PERSON_ARCHIVED: &str = "SELECT p.id AS person_id,e.id AS engagement_id,p.company_id FROM hr_people p LEFT JOIN LATERAL(SELECT x.id,x.company_id,x.branch_id,x.department_id,x.position_id,x.job_title,x.status FROM hr_engagements x WHERE x.person_id=p.id AND x.company_id=p.company_id AND x.worker_type='employee' ORDER BY CASE WHEN x.status IN ('active','onboarding','suspended') THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON true WHERE p.company_id=$1 AND p.merged_into_id IS NULL AND (EXISTS(SELECT 1 FROM hr_engagements employee WHERE employee.person_id=p.id AND employee.company_id=p.company_id AND employee.worker_type='employee') OR NOT EXISTS(SELECT 1 FROM hr_engagements any_engagement WHERE any_engagement.person_id=p.id AND any_engagement.company_id=p.company_id)) AND (p.status='archived' OR e.status='ended') AND NOT EXISTS(SELECT 1 FROM hr_engagements current WHERE current.person_id=p.id AND current.company_id=p.company_id AND current.status IN ('active','onboarding','suspended')) AND ($2::text IS NULL OR e.branch_id=$3) AND ($4::text IS NULL OR e.department_id=$5) AND e.id=$6";
/// Organization-node selection with a kind gate (binds: node id, kind).
pub const SQL_EXPLORER_NODE: &str = "SELECT n.company_id FROM organization_nodes n WHERE n.id=$1 AND n.status='active' AND n.kind=$2";
/// Position/level node selection (binds: node id); the Organization owner
/// position/level statements stay with composition.
pub const SQL_EXPLORER_NODE_ANY: &str =
    "SELECT n.company_id FROM organization_nodes n WHERE n.id=$1 AND n.status='active'";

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

fn person_facts(row: &sqlx::postgres::PgRow) -> Result<SelectionFacts, BusinessError> {
    Ok(SelectionFacts {
        company_id: row.try_get("company_id").map_err(|_| unavailable())?,
        person_id: Some(row.try_get("person_id").map_err(|_| unavailable())?),
        engagement_id: Some(row.try_get("engagement_id").map_err(|_| unavailable())?),
    })
}

impl ExplorerSelectionRead for PgExplorerSelectionRead {
    fn resolve<'a>(
        &'a self,
        actor: &'a ExplorerActor,
        kind: SelectionKind,
        id: &'a str,
        archived: bool,
    ) -> ExplorerFuture<'a, Option<SelectionFacts>> {
        let unit = PgUnitOfWork::new(self.pool.clone());
        let bad = !valid_id(&actor.company_id) || !valid_id(id);
        let (company, branch, department, id) = (
            actor.company_id.clone(),
            actor.branch_id.clone(),
            actor.department_id.clone(),
            id.to_owned(),
        );
        Box::pin(async move {
            if bad {
                return Ok(None);
            }
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let (company, branch, department, id) = (
                    company.clone(),
                    branch.clone(),
                    department.clone(),
                    id.clone(),
                );
                Box::pin(async move {
                    if kind == SelectionKind::Person {
                        let current = sqlx::query(SQL_EXPLORER_PERSON)
                            .bind(id.as_str())
                            .fetch_optional(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?;
                        if let Some(row) = current {
                            return Ok(Some(person_facts(&row)?));
                        }
                        if !archived {
                            return Ok(None);
                        }
                        let archived_row = sqlx::query(SQL_EXPLORER_PERSON_ARCHIVED)
                            .bind(company.as_str())
                            .bind(branch.as_deref())
                            .bind(branch.as_deref())
                            .bind(department.as_deref())
                            .bind(department.as_deref())
                            .bind(id.as_str())
                            .fetch_optional(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?;
                        return Ok(match archived_row {
                            Some(row) => Some(person_facts(&row)?),
                            None => None,
                        });
                    }
                    // Retained: company and unassigned both resolve a
                    // company node; branch/department/team resolve their
                    // own node kind.
                    let node_kind = match kind {
                        SelectionKind::Company | SelectionKind::Unassigned => Some("company"),
                        SelectionKind::Branch => Some("branch"),
                        SelectionKind::Department => Some("department"),
                        SelectionKind::Team => Some("team"),
                        SelectionKind::Position | SelectionKind::Level | SelectionKind::Person => {
                            None
                        }
                    };
                    let row = match node_kind {
                        Some(node_kind) => {
                            sqlx::query(SQL_EXPLORER_NODE)
                                .bind(id.as_str())
                                .bind(node_kind)
                                .fetch_optional(&mut *connection)
                                .await
                        }
                        None => {
                            sqlx::query(SQL_EXPLORER_NODE_ANY)
                                .bind(id.as_str())
                                .fetch_optional(&mut *connection)
                                .await
                        }
                    }
                    .map_err(|_| unavailable())?;
                    let Some(row) = row else {
                        return Ok(None);
                    };
                    Ok(Some(SelectionFacts {
                        company_id: row.try_get("company_id").map_err(|_| unavailable())?,
                        person_id: None,
                        engagement_id: None,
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
        assert!(SQL_EXPLORER_PERSON.contains("hr_engagements e"));
        assert!(SQL_EXPLORER_PERSON.contains("e.status IN ('active','suspended')"));
        assert!(SQL_EXPLORER_PERSON.contains("e.worker_type='employee'"));
        assert!(SQL_EXPLORER_PERSON.contains("e.id=$1"));
        assert!(SQL_EXPLORER_PERSON_ARCHIVED.contains("p.status='archived' OR e.status='ended'"));
        assert!(SQL_EXPLORER_PERSON_ARCHIVED.contains("e.id=$6"));
        assert!(SQL_EXPLORER_NODE.contains("n.status='active'"));
        assert!(SQL_EXPLORER_NODE.contains("n.kind=$2"));
        assert!(SQL_EXPLORER_NODE_ANY.contains("n.status='active'"));
        for sql in [
            SQL_EXPLORER_PERSON,
            SQL_EXPLORER_PERSON_ARCHIVED,
            SQL_EXPLORER_NODE,
            SQL_EXPLORER_NODE_ANY,
        ] {
            assert!(!sql.contains('?'));
        }
    }
}
