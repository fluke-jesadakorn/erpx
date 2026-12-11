//! sqlx execution of the People-owned roster data reads behind
//! `GET .../people/roster`.
//!
//! Each statement is the retained native read plan
//! `people_payroll_rd_roster_data_*` (`adapters/native_read_sql.rs`) with
//! `?` renumbered to `$n`, wrapped in `to_jsonb(...)` so the raw row objects
//! the TypeScript handler returned are preserved. The shift/assignment/history
//! joins and ordering are unchanged. Department self-selection, staffing
//! people, coverage gaps and conflict checks need Organization/Operations
//! facts and stay with composition (see `mod.rs`).

use super::application::{RosterFuture, RosterRead};
use super::domain::{RosterActor, add_days, invalid, unavailable, valid_id, valid_monday};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{Value, json};
use sqlx::Row;

/// Retained `rd_roster_data_weeks` plan (binds: company, department,
/// manager, from, to).
pub const SQL_ROSTER_WEEKS: &str = "SELECT to_jsonb(w) row_json FROM (SELECT * FROM people_roster_weeks WHERE company_id=$1 AND department_id=$2 AND ($3 OR state='published') AND week_start BETWEEN $4::date AND $5::date ORDER BY week_start) w";
/// Retained `rd_roster_data_shifts` plan (binds: week ids).
pub const SQL_ROSTER_SHIFTS: &str = "SELECT to_jsonb(s) row_json FROM (SELECT * FROM people_roster_shifts WHERE week_id=ANY($1::text[]) ORDER BY starts_at,name,id) s";
/// Retained `rd_roster_data_assignments` plan (binds: week ids).
pub const SQL_ROSTER_ASSIGNMENTS: &str = "SELECT to_jsonb(a) row_json FROM (SELECT a.*,p.legal_name person_name FROM people_roster_assignments a JOIN hr_people p ON p.id=a.person_id JOIN people_roster_shifts s ON s.id=a.shift_id WHERE s.week_id=ANY($1::text[]) AND a.state='assigned' ORDER BY p.legal_name) a";
/// Retained `rd_roster_data_templates` plan (binds: company, department).
pub const SQL_ROSTER_TEMPLATES: &str = "SELECT to_jsonb(t) row_json FROM (SELECT * FROM people_roster_templates WHERE company_id=$1 AND department_id=$2 ORDER BY start_time,name) t";
/// Retained `rd_roster_data_requests` plan (binds: company, department,
/// manager, person, person).
pub const SQL_ROSTER_REQUESTS: &str = "SELECT to_jsonb(r) row_json FROM (SELECT r.*,p.legal_name requester_name,c.legal_name coworker_name FROM people_roster_requests r JOIN hr_people p ON p.id=r.requester_person_id LEFT JOIN hr_people c ON c.id=r.coworker_person_id WHERE r.company_id=$1 AND r.department_id=$2 AND ($3 OR r.requester_person_id=$4 OR r.coworker_person_id=$5) ORDER BY r.created_at DESC LIMIT 200) r";
/// Retained `rd_roster_data_history` plan (binds: company, department,
/// manager, week, company, person, person).
pub const SQL_ROSTER_HISTORY: &str = "SELECT to_jsonb(h) row_json FROM (SELECT h.id,h.record_id,h.action,h.reason,h.created_at,COALESCE(p.legal_name,'Roster manager') actor_name FROM people_roster_history h LEFT JOIN hr_people p ON p.user_id=h.actor_id AND p.company_id=h.company_id AND p.merged_into_id IS NULL WHERE h.company_id=$1 AND h.department_id=$2 AND (($3 AND (h.week_id=$4 OR h.request_id IS NOT NULL)) OR h.request_id IN (SELECT id FROM people_roster_requests WHERE company_id=$5 AND (requester_person_id=$6 OR coworker_person_id=$7))) ORDER BY h.created_at DESC LIMIT 60) h";

fn map_err(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn rows_json(rows: Vec<sqlx::postgres::PgRow>) -> Result<Vec<Value>, BusinessError> {
    rows.iter()
        .map(|row| {
            row.try_get::<Option<Value>, _>("row_json")
                .map_err(|_| unavailable())
                .map(|value| value.unwrap_or(Value::Null))
        })
        .collect()
}

fn week_id(row: &Value) -> Option<String> {
    row.get("id").and_then(Value::as_str).map(str::to_owned)
}

pub struct PgRosterRead {
    pool: DatabasePool,
}

impl PgRosterRead {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl RosterRead for PgRosterRead {
    fn data<'a>(
        &'a self,
        actor: &'a RosterActor,
        department_id: Option<&'a str>,
        week_start: &'a str,
        self_person_id: Option<&'a str>,
    ) -> RosterFuture<'a, Value> {
        let unit = PgUnitOfWork::new(self.pool.clone());
        let bad = !valid_id(&actor.company_id)
            || !valid_id(&actor.user_id)
            || !valid_monday(week_start)
            || department_id.is_some_and(|d| !valid_id(d))
            || self_person_id.is_some_and(|p| !valid_id(p));
        let (company, department, week, person, manager) = (
            actor.company_id.clone(),
            department_id.map(str::to_owned),
            week_start.to_owned(),
            self_person_id.map(str::to_owned),
            actor.manager(),
        );
        Box::pin(async move {
            if bad {
                return Err(invalid("ROSTER_WEEK", "Choose a valid Monday."));
            }
            let Some(from) = add_days(&week, -35) else {
                return Err(invalid("ROSTER_WEEK", "Choose a valid Monday."));
            };
            let Some(to) = add_days(&week, 35) else {
                return Err(invalid("ROSTER_WEEK", "Choose a valid Monday."));
            };
            let empty = |department: Option<String>| {
                json!({
                    "departmentId": department,
                    "weekStart": week,
                    "week": null,
                    "weeks": [], "templates": [], "shifts": [],
                    "assignments": [], "requests": [], "history": [],
                })
            };
            let Some(department) = department else {
                return Ok(empty(None));
            };
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let (company, person) = (company.clone(), person.clone());
                let (department, week, from, to) =
                    (department.clone(), week.clone(), from.clone(), to.clone());
                Box::pin(async move {
                    let weeks = rows_json(
                        sqlx::query(SQL_ROSTER_WEEKS)
                            .bind(company.as_str())
                            .bind(department.as_str())
                            .bind(manager)
                            .bind(from.as_str())
                            .bind(to.as_str())
                            .fetch_all(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?,
                    )
                    .map_err(PgTransactionError::Business)?;
                    let ids: Vec<String> = weeks.iter().filter_map(week_id).collect();
                    let shifts = rows_json(
                        sqlx::query(SQL_ROSTER_SHIFTS)
                            .bind(&ids)
                            .fetch_all(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?,
                    )
                    .map_err(PgTransactionError::Business)?;
                    let assignments = rows_json(
                        sqlx::query(SQL_ROSTER_ASSIGNMENTS)
                            .bind(&ids)
                            .fetch_all(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?,
                    )
                    .map_err(PgTransactionError::Business)?;
                    let templates = rows_json(
                        sqlx::query(SQL_ROSTER_TEMPLATES)
                            .bind(company.as_str())
                            .bind(department.as_str())
                            .fetch_all(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?,
                    )
                    .map_err(PgTransactionError::Business)?;
                    let requests = rows_json(
                        sqlx::query(SQL_ROSTER_REQUESTS)
                            .bind(company.as_str())
                            .bind(department.as_str())
                            .bind(manager)
                            .bind(person.as_deref())
                            .bind(person.as_deref())
                            .fetch_all(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?,
                    )
                    .map_err(PgTransactionError::Business)?;
                    let selected = weeks
                        .iter()
                        .find(|row| row.get("week_start").and_then(Value::as_str) == Some(week.as_str()))
                        .cloned();
                    let week_key = selected
                        .as_ref()
                        .and_then(|row| row.get("id"))
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    let history = rows_json(
                        sqlx::query(SQL_ROSTER_HISTORY)
                            .bind(company.as_str())
                            .bind(department.as_str())
                            .bind(manager)
                            .bind(week_key.as_deref())
                            .bind(company.as_str())
                            .bind(person.as_deref())
                            .bind(person.as_deref())
                            .fetch_all(&mut *connection)
                            .await
                            .map_err(|_| unavailable())?,
                    )
                    .map_err(PgTransactionError::Business)?;
                    Ok(json!({
                        "departmentId": department,
                        "weekStart": week,
                        "week": selected,
                        "weeks": weeks,
                        "templates": templates,
                        "shifts": shifts,
                        "assignments": assignments,
                        "requests": requests,
                        "history": history,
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
    fn statements_keep_the_retained_shapes() {
        assert!(SQL_ROSTER_WEEKS.contains("people_roster_weeks"));
        assert!(SQL_ROSTER_WEEKS.contains("week_start BETWEEN $4::date AND $5::date"));
        assert!(SQL_ROSTER_SHIFTS.contains("week_id=ANY($1::text[])"));
        assert!(SQL_ROSTER_ASSIGNMENTS.contains("person_name"));
        assert!(SQL_ROSTER_REQUESTS.contains("LIMIT 200"));
        assert!(SQL_ROSTER_HISTORY.contains("LIMIT 60"));
        for sql in [
            SQL_ROSTER_WEEKS,
            SQL_ROSTER_SHIFTS,
            SQL_ROSTER_ASSIGNMENTS,
            SQL_ROSTER_TEMPLATES,
            SQL_ROSTER_REQUESTS,
            SQL_ROSTER_HISTORY,
        ] {
            assert!(!sql.contains('?'));
        }
    }
}
