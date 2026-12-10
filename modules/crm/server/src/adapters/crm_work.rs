//! PostgreSQL adapter for the combined CRM work-queue read.
//!
//! Lead rows execute the registered `crm_rd_lead_records` /
//! `crm_rd_lead_records_filtered` owner plans (the exact statements
//! the retained TypeScript `records()` read ran through
//! `nativeCrmReadAll`, selected by enforcement mode) on the caller's
//! serializable Holding transaction; activity rows delegate to the
//! landed `PgActivityWorkspace` work-rows read on the same
//! connection. No SQL is duplicated: lead plans resolve from the
//! owner registry and only their `?` markers are converted to
//! Postgres positional binds. The caller owns the transaction; this
//! adapter never commits.
use crate::adapters::activity_workspace::PgActivityWorkspace;
use crate::adapters::native_read_records_sql::{CRM_RD_LEAD_RECORDS, CRM_RD_LEAD_RECORDS_FILTERED};
use crate::adapters::native_read_sql::read_statement;
use crate::application::crm_work::{CrmWorkFuture, CrmWorkRead};
use crate::domain::activities_native::ActivityActor;
use crate::domain::activity_workspace::CrmActivityRow;
use crate::domain::crm_work::{CrmLeadWorkRow, source_invalid};
use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError};
use erpx_platform_shared_server::public::BusinessError;
use sqlx::{AssertSqlSafe, Connection, PgConnection, Row};

type Error = PgTransactionError<BusinessError>;

/// Convert a registered plan's `?` markers to Postgres `$n` binds, in
/// placeholder order. No lead-records statement contains a literal
/// `?` beyond these markers.
fn positional(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut chunks = sql.split('?');
    if let Some(first) = chunks.next() {
        out.push_str(first);
        for (index, chunk) in chunks.enumerate() {
            out.push_str(&format!("${}", index + 1));
            out.push_str(chunk);
        }
    }
    out
}

/// Retained `records()` bind order for the work list (no single id):
/// `[company, branch, branch, department, department, null, null]`.
fn lead_binds(actor: &ActivityActor) -> Vec<Option<String>> {
    vec![
        Some(actor.company_id.clone()),
        actor.branch_id.clone(),
        actor.branch_id.clone(),
        actor.department_id.clone(),
        actor.department_id.clone(),
        None,
        None,
    ]
}

pub struct PgCrmWork<'c> {
    connection: &'c mut PgConnection,
}

impl<'c> PgCrmWork<'c> {
    pub fn new(connection: &'c mut PgConnection) -> Self {
        Self { connection }
    }

    async fn ready(&mut self) -> Result<(), Error> {
        if !self.connection.is_in_transaction() {
            return Err(PersistenceError::new("CRM_WORK_TRANSACTION_REQUIRED").into());
        }
        if sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
            .fetch_one(&mut *self.connection)
            .await?
            != "serializable"
        {
            return Err(PersistenceError::new("CRM_WORK_SERIALIZABLE_REQUIRED").into());
        }
        Ok(())
    }

    async fn lead_rows(
        &mut self,
        actor: &ActivityActor,
        filtered: bool,
    ) -> Result<Vec<CrmLeadWorkRow>, Error> {
        self.ready().await?;
        let kind = if filtered {
            CRM_RD_LEAD_RECORDS_FILTERED
        } else {
            CRM_RD_LEAD_RECORDS
        };
        let statement = read_statement(kind).ok_or_else(|| Error::from(source_invalid()))?;
        if statement.bind_count != 7 {
            return Err(source_invalid().into());
        }
        let binds = lead_binds(actor);
        let mut query = sqlx::query(AssertSqlSafe(positional(statement.sql)));
        for value in &binds {
            query = query.bind(value.as_deref());
        }
        let rows = query.fetch_all(&mut *self.connection).await?;
        let mut out = Vec::with_capacity(rows.len());
        for raw in rows {
            let row = (|| -> Result<CrmLeadWorkRow, sqlx::Error> {
                Ok(CrmLeadWorkRow {
                    id: raw.try_get("id")?,
                    opportunity_id: raw.try_get("opportunity_id")?,
                    title: raw.try_get("title")?,
                    brief: raw.try_get("brief")?,
                    status: raw.try_get("status")?,
                    stage: raw.try_get("stage")?,
                    owner_id: raw.try_get("owner_id")?,
                    owner_name: raw.try_get("owner_name")?,
                    owner_eligible: i64::from(raw.try_get::<i32, _>("owner_eligible")?),
                    created_by: raw.try_get("created_by")?,
                    updated_at: raw.try_get("updated_at")?,
                    close_date: raw.try_get("close_date")?,
                    due_date: raw.try_get("due_date")?,
                })
            })();
            let row = row.map_err(Error::from)?;
            row.validate_source().map_err(Error::from)?;
            out.push(row);
        }
        Ok(out)
    }

    async fn activity_rows(
        &mut self,
        actor: &ActivityActor,
    ) -> Result<Vec<CrmActivityRow>, BusinessError> {
        // The landed activity-workspace adapter owns its statement,
        // binds and serializable guard on this same connection.
        let mut workspace = PgActivityWorkspace::new(&mut *self.connection);
        match workspace.work_rows(actor).await {
            Ok(rows) => Ok(rows),
            Err(PgTransactionError::Business(error)) => Err(error),
            Err(PgTransactionError::Persistence(_)) => Err(source_invalid()),
        }
    }
}

impl CrmWorkRead for PgCrmWork<'_> {
    fn lead_rows<'a>(
        &'a mut self,
        actor: &'a ActivityActor,
        filtered: bool,
    ) -> CrmWorkFuture<'a, Vec<CrmLeadWorkRow>> {
        Box::pin(async move {
            match self.lead_rows(actor, filtered).await {
                Ok(rows) => Ok(rows),
                Err(PgTransactionError::Business(error)) => Err(error),
                Err(PgTransactionError::Persistence(_)) => Err(source_invalid()),
            }
        })
    }

    fn activity_rows<'a>(
        &'a mut self,
        actor: &'a ActivityActor,
    ) -> CrmWorkFuture<'a, Vec<CrmActivityRow>> {
        Box::pin(async move { self.activity_rows(actor).await })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lead_plans_are_reused_verbatim_with_seven_binds() {
        for kind in [CRM_RD_LEAD_RECORDS, CRM_RD_LEAD_RECORDS_FILTERED] {
            let statement = read_statement(kind).expect("registered lead records plan");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.bind_count, 7);
            assert_eq!(statement.sql.matches('?').count(), 7);
            assert!(statement.sql.contains("owner_eligible"), "{kind}");
            assert!(statement.sql.contains("opportunity_id"), "{kind}");
        }
        let filtered = read_statement(CRM_RD_LEAD_RECORDS_FILTERED).unwrap();
        assert!(
            filtered.sql.contains("EXISTS(SELECT 1 FROM"),
            "filtered variant carries the purchase scope witness"
        );
        assert_eq!(
            positional("SELECT ?::text IS NULL OR x=?"),
            "SELECT $1::text IS NULL OR x=$2"
        );
    }

    #[test]
    fn lead_binds_follow_the_retained_records_order() {
        let actor = ActivityActor {
            user_id: "owner".into(),
            company_id: "company".into(),
            branch_id: Some("branch".into()),
            department_id: Some("dept".into()),
            can_sales: true,
            can_manage: false,
            has_read: true,
            same_person_ids: vec![],
        };
        assert_eq!(
            lead_binds(&actor),
            vec![
                Some("company".to_owned()),
                Some("branch".to_owned()),
                Some("branch".to_owned()),
                Some("dept".to_owned()),
                Some("dept".to_owned()),
                None,
                None,
            ]
        );
        let wide = ActivityActor {
            branch_id: None,
            department_id: None,
            ..actor
        };
        assert_eq!(
            lead_binds(&wide),
            vec![
                Some("company".to_owned()),
                None,
                None,
                None,
                None,
                None,
                None
            ]
        );
    }
}
