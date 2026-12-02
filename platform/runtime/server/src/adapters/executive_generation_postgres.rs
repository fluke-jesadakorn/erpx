//! Executive report and job persistence on the caller's Holding transaction.

use crate::public::{
    executive_generation::ExecutiveGenerationInput,
    postgres::{PersistenceError, PgTransactionError},
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::{Value, json};
use sqlx::{Connection, PgConnection, Row};

type Error = PgTransactionError<BusinessError>;

pub struct ExecutiveGenerationReport {
    pub version: i64,
    pub definition: Value,
    pub filters: Value,
}

impl ExecutiveGenerationReport {
    pub fn generation_snapshot(
        &self,
        input: &ExecutiveGenerationInput,
    ) -> Result<String, BusinessError> {
        if let Some(id) = &input.selected_widget {
            let has_widget = self
                .definition
                .get("widgets")
                .and_then(Value::as_array)
                .is_some_and(|widgets| {
                    widgets
                        .iter()
                        .any(|widget| widget.get("id").and_then(Value::as_str) == Some(id))
                });
            if !has_widget {
                return Err(BusinessError::invalid(
                    "WIDGET_INVALID",
                    "Select a widget in this report.",
                ));
            }
        }
        Ok(json!({
            "question": input.question,
            "selectedWidget": input.selected_widget,
            "definition": self.definition,
            "filters": self.filters,
            "version": self.version,
        })
        .to_string())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueuedExecutiveGeneration {
    pub report_id: String,
    pub company_id: String,
    pub user_id: String,
    pub assignment_id: String,
    pub scope_key: String,
    pub question: String,
    pub input_json: String,
    pub actor_json: String,
    pub provider_json: String,
}

pub struct PgExecutiveGeneration<'c>(&'c mut PgConnection);

impl<'c> PgExecutiveGeneration<'c> {
    pub fn new(connection: &'c mut PgConnection) -> Self {
        Self(connection)
    }

    /// An active editor share uses its immutable definition and date filters,
    /// while the report's current version anchors the queued generation.
    pub async fn report(
        &mut self,
        company: &str,
        user: &str,
        report: &str,
        now: i64,
        active_engagement: bool,
    ) -> Result<ExecutiveGenerationReport, Error> {
        let missing = || {
            BusinessError::new(
                FailureKind::NotFound,
                "NOT_FOUND",
                "This report is unavailable.",
            )
        };
        let row = sqlx::query(
            "SELECT owner_id,version,definition_json,filters_json FROM executive_reports \
             WHERE company_id=$1 AND id=$2 FOR SHARE",
        )
        .bind(company)
        .bind(report)
        .fetch_optional(&mut *self.0)
        .await?
        .ok_or_else(missing)?;
        let version = row.try_get("version")?;
        let contents = if row.try_get::<String, _>("owner_id")? == user {
            row
        } else {
            if !active_engagement {
                return Err(missing().into());
            }
            let share = sqlx::query(
                "SELECT role,definition_json,filters_json FROM executive_report_shares \
                 WHERE report_id=$1 AND company_id=$2 AND recipient_id=$3 AND revoked_at IS NULL \
                 AND (expires_at IS NULL OR expires_at>$4) FOR SHARE",
            )
            .bind(report)
            .bind(company)
            .bind(user)
            .bind(now)
            .fetch_optional(&mut *self.0)
            .await?
            .ok_or_else(missing)?;
            if share.try_get::<String, _>("role")? != "editor" {
                return Err(BusinessError::new(
                    FailureKind::Forbidden,
                    "REPORT_READ_ONLY",
                    "Only report editors can generate widgets.",
                )
                .into());
            }
            share
        };
        let parse = |field| -> Result<Value, Error> {
            serde_json::from_str(contents.try_get(field)?).map_err(|_| {
                BusinessError::new(
                    FailureKind::Unavailable,
                    "EXECUTIVE_UNAVAILABLE",
                    "The saved report is unavailable.",
                )
                .into()
            })
        };
        Ok(ExecutiveGenerationReport {
            version,
            definition: parse("definition_json")?,
            filters: parse("filters_json")?,
        })
    }

    pub async fn job(&mut self, id: &str) -> Result<Option<QueuedExecutiveGeneration>, Error> {
        let row = sqlx::query(
            "SELECT report_id,company_id,user_id,assignment_id,scope_key,question,input_json, \
             actor_json,provider_json FROM executive_generation_jobs WHERE id=$1 FOR SHARE",
        )
        .bind(id)
        .fetch_optional(&mut *self.0)
        .await?;
        row.map(|row| {
            Ok(QueuedExecutiveGeneration {
                report_id: row.try_get("report_id")?,
                company_id: row.try_get("company_id")?,
                user_id: row.try_get("user_id")?,
                assignment_id: row.try_get("assignment_id")?,
                scope_key: row.try_get("scope_key")?,
                question: row.try_get("question")?,
                input_json: row.try_get("input_json")?,
                actor_json: row.try_get("actor_json")?,
                provider_json: row.try_get("provider_json")?,
            })
        })
        .transpose()
    }

    /// Call with the same shared AI budget lock as all request producers.
    pub async fn require_available(&mut self, company: &str, now: i64) -> Result<(), Error> {
        let (recent, active) = sqlx::query_as::<_, (i64, i64)>(
            "SELECT count(*) FILTER(WHERE created_at>$2), \
             count(*) FILTER(WHERE state IN ('queued','running')) \
             FROM executive_generation_jobs WHERE company_id=$1",
        )
        .bind(company)
        .bind(now - 60_000)
        .fetch_one(&mut *self.0)
        .await?;
        if recent >= 10 || active >= 3 {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "EXECUTIVE_GENERATION_LIMIT",
                "Wait for the current report generation requests before retrying.",
            )
            .into());
        }
        Ok(())
    }

    pub async fn enqueue(
        &mut self,
        id: &str,
        job: &QueuedExecutiveGeneration,
        now: i64,
    ) -> Result<(), Error> {
        if !self.0.is_in_transaction() {
            return Err(PersistenceError::new("EXECUTIVE_GENERATION_TRANSACTION_REQUIRED").into());
        }
        let written = sqlx::query(
            "INSERT INTO executive_generation_jobs(id,report_id,company_id,user_id,assignment_id, \
             scope_key,question,input_json,actor_json,provider_json,state,created_at,updated_at) \
             VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,'queued',$11,$11) ON CONFLICT(id) DO NOTHING",
        )
        .bind(id)
        .bind(&job.report_id)
        .bind(&job.company_id)
        .bind(&job.user_id)
        .bind(&job.assignment_id)
        .bind(&job.scope_key)
        .bind(&job.question)
        .bind(&job.input_json)
        .bind(&job.actor_json)
        .bind(&job.provider_json)
        .bind(now)
        .execute(&mut *self.0)
        .await?
        .rows_affected();
        if written != 1 {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "IDEMPOTENCY_CONFLICT",
                "This request key belongs to another generation.",
            )
            .into());
        }
        Ok(())
    }
}
