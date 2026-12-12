//! PostgreSQL execution for the native system-evidence bind.
//!
//! Lock and advance execute the registered control-plan statements verbatim
//! (`pc_system_evidence_lock_*` / `pc_system_evidence_update_*`) on the
//! caller's transaction connection. Files attachment preparation behind the
//! bind is a composition port and fails closed here, never falling back to
//! TypeScript or advancing the owner version without a prepared binding.

use crate::adapters::native_system_evidence::application::{
    SystemEvidencePorts, SystemEvidenceFuture, authorize_company_with_mfa, authorize_permission,
    bind_system_evidence,
};
use crate::adapters::native_system_evidence::domain::{
    SystemEvidenceActor, SystemEvidenceInput, SystemEvidenceTarget,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use sqlx::{PgConnection, Row};

fn persistence(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => BusinessError::new(
            FailureKind::Unavailable,
            "SYSTEM_EVIDENCE_PERSISTENCE_UNAVAILABLE",
            "System evidence storage is unavailable.",
        ),
    }
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ATTACHMENT_BINDING_COMPOSITION_REQUIRED",
        "Sanitized attachment binding is owned by the files composition layer.",
    )
}

/// Transaction-bound ports on one Holding connection.
pub struct PgSystemEvidenceBind<'c> {
    connection: &'c mut PgConnection,
}

impl<'c> PgSystemEvidenceBind<'c> {
    pub fn new(connection: &'c mut PgConnection) -> Self {
        Self { connection }
    }
}

impl SystemEvidencePorts for PgSystemEvidenceBind<'_> {
    fn authorize_company_with_mfa<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        now: i64,
    ) -> SystemEvidenceFuture<'a, ()> {
        Box::pin(async move { authorize_company_with_mfa(actor, now) })
    }

    fn authorize_permission<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
    ) -> SystemEvidenceFuture<'a, ()> {
        Box::pin(async move { authorize_permission(actor, target) })
    }

    fn lock_target<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        id: &'a str,
    ) -> SystemEvidenceFuture<'a, Option<(i64, String)>> {
        Box::pin(async move {
            let row = sqlx::query(target.lock_sql())
                .bind(id)
                .bind(&actor.company_id)
                .fetch_optional(&mut *self.connection)
                .await
                .map_err(PgTransactionError::from)
                .map_err(persistence)?;
            match row {
                Some(row) => Ok(Some((
                    row.try_get::<i64, _>("version").map_err(|error| {
                        persistence(PgTransactionError::from(error))
                    })?,
                    row.try_get::<String, _>("status").map_err(|error| {
                        persistence(PgTransactionError::from(error))
                    })?,
                ))),
                None => Ok(None),
            }
        })
    }

    fn prepare<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        id: &'a str,
        input: &'a SystemEvidenceInput,
        version: i64,
        purpose: &'a str,
        binding_id: &'a str,
    ) -> SystemEvidenceFuture<'a, Value> {
        let _ = (actor, target, id, input, version, purpose, binding_id);
        Box::pin(async move { Err(unavailable()) })
    }

    fn commit_prepared<'a>(&'a mut self) -> SystemEvidenceFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }

    fn advance_target<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        id: &'a str,
        now: Option<i64>,
    ) -> SystemEvidenceFuture<'a, ()> {
        Box::pin(async move {
            let query = sqlx::query(target.advance_sql()).bind(id).bind(&actor.company_id);
            let query = match now {
                Some(now) => query.bind(now),
                None => query,
            };
            query
                .execute(&mut *self.connection)
                .await
                .map_err(PgTransactionError::from)
                .map_err(persistence)?;
            Ok(())
        })
    }
}

/// Run one bind on the owner's pool inside a single unit of work.
pub async fn bind_system_evidence_on_pool(
    pool: DatabasePool,
    actor: SystemEvidenceActor,
    target: SystemEvidenceTarget,
    id: &str,
    raw: &Value,
    now: i64,
) -> Result<Value, BusinessError> {
    let unit = PgUnitOfWork::new(pool);
    let id = id.to_owned();
    let raw = raw.clone();
    unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
        let actor = actor.clone();
        let id = id.clone();
        let raw = raw.clone();
        Box::pin(async move {
            let mut ports = PgSystemEvidenceBind::new(connection);
            bind_system_evidence(&mut ports, &actor, target, &id, &raw, now)
                .await
                .map_err(PgTransactionError::Business)
        })
    })
    .await
    .map_err(persistence)
}
