//! Concrete retained-destruction bridge and one-shot worker.
//!
//! Byte deletion stays fail-closed: no Rust `FileStore::destroyPreserved`
//! port exists yet (`LocalOriginalStore`/`MinioOriginalStore` are read-only),
//! so `destroy` returns `LEGAL_DESTRUCTION_STORE_UNAVAILABLE` until a Files
//! owner delete primitive lands. Registration awaits that primitive.
use crate::legal_owner_bridge::LegalWorkerIdentifiers;
use crate::legal_owner_policy::{ActualExternalPolicy, LegalOwnerConfiguration, scope_error};
use erpx_commercial_server::public::purchases::current_package_catalogue;
use erpx_files_server::public::files_wave1b::sql as files_sql;
use erpx_legal_server::public::{
    DestructionLedgerEntry, LegalDestructionExecution, LegalDestructionManifest,
    LockedDestructionSource, PgIndependentReview, PgLegalDestructionBridge, execute_with_sources,
    legal_destruction_candidate, read_legal_queued_authority, record_policy::*,
    require_independent_review,
};
use erpx_platform_administration_server::public::legal_release::current_legal_release_catalogue;
use erpx_platform_runtime_server::public::postgres::{
    DatabaseConfig, DatabasePool, PgTransactionError, PoolLimits, connect_pool,
};
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind, HoldingId};
use erpx_pms_server::public::scheduled_legal::ScheduledReleaseMode;
use serde::Deserialize;
use sqlx::{Connection, PgConnection, Row};
use std::{
    fs,
    io::Read,
    path::Path,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

type Error = PgTransactionError<BusinessError>;

fn unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_DESTRUCTION_STORE_UNAVAILABLE",
        "The retained destruction byte store is unavailable.",
    )
    .into()
}

async fn files_query(kind: &str) -> Result<&'static str, Error> {
    files_sql(kind).ok_or_else(unavailable)
}

pub struct ConcreteLegalDestructionBridge {
    configuration: LegalOwnerConfiguration,
    now: i64,
}

impl PgLegalDestructionBridge for ConcreteLegalDestructionBridge {
    async fn prepare(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        _destruction: &str,
    ) -> Result<(), Error> {
        self.configuration.lock_sources(c).await?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended('legal-files',0))")
            .execute(&mut *c)
            .await?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
            .bind(format!("legal:{company}"))
            .execute(&mut *c)
            .await?;
        Ok(())
    }

    async fn assert_current(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        destruction: &str,
    ) -> Result<(), Error> {
        if company != self.configuration.company_id.as_str() {
            return Err(scope_error().into());
        }
        let authority = read_legal_queued_authority(c, company, destruction).await?;
        require_independent_review(
            &mut PgIndependentReview::new(c),
            authority.actor_id(),
            authority.requested_by(),
            company,
        )
        .await?;
        let kind: Option<String> =
            sqlx::query_scalar("SELECT kind FROM legal_items WHERE id=$1 AND company_id=$2")
                .bind(authority.item_id())
                .bind(company)
                .fetch_optional(&mut *c)
                .await?;
        let kind = kind.as_deref().ok_or_else(scope_error)?;
        let mut policy = ActualExternalPolicy(self.configuration.clone());
        if !policy
            .release(c, &self.configuration.company_id, self.now)
            .await?
            .allowed
        {
            return Err(scope_error().into());
        }
        let requirements = [legal_kind_capability(kind)?, "legal.documents"]
            .into_iter()
            .map(|capability| LegalPurchaseRequirement {
                capability: capability.to_owned(),
                purpose: LegalPurchasePurpose::History,
            })
            .collect::<Vec<_>>();
        policy
            .purchases(
                c,
                &self.configuration.company_id,
                &requirements,
                self.configuration.commercial_mode,
                self.now,
            )
            .await?;
        Ok(())
    }

    async fn locked_source(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        item: &str,
        source: &str,
    ) -> Result<Option<LockedDestructionSource>, Error> {
        let statement = files_query("RD_FILES_LEGAL_LOCKED_SOURCE").await?;
        let row = sqlx::query(statement)
            .bind(source)
            .bind(company)
            .bind(item)
            .fetch_optional(&mut *c)
            .await?;
        row.map(|row| {
            Ok(LockedDestructionSource {
                object_key: row.try_get("object_key")?,
                checksum: row.try_get("checksum_sha256")?,
                state: row.try_get("source_state")?,
                legal_hold: row.try_get::<i64, _>("legal_hold")? != 0,
            })
        })
        .transpose()
    }

    async fn link_current(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        item: &str,
        source: &str,
        link: &str,
    ) -> Result<bool, Error> {
        let statement = files_query("RD_FILES_LEGAL_LINK_CURRENT").await?;
        Ok(sqlx::query(statement)
            .bind(link)
            .bind(source)
            .bind(company)
            .bind(item)
            .fetch_optional(&mut *c)
            .await?
            .is_some())
    }

    async fn source_shared(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        item: &str,
        source: &str,
    ) -> Result<bool, Error> {
        let statement = files_query("RD_FILES_LEGAL_SOURCE_SHARED").await?;
        Ok(sqlx::query(statement)
            .bind(source)
            .bind(item)
            .bind(company)
            .bind(source)
            .bind(item)
            .bind(source)
            .bind(item)
            .bind(source)
            .fetch_optional(&mut *c)
            .await?
            .is_some())
    }

    async fn retained_ledger(
        &mut self,
        c: &mut PgConnection,
        source: &str,
    ) -> Result<Vec<DestructionLedgerEntry>, Error> {
        let statement = files_query("RD_FILES_LEGAL_RETAINED_LEDGER").await?;
        let rows = sqlx::query(statement)
            .bind(source)
            .fetch_all(&mut *c)
            .await?;
        rows.into_iter()
            .map(|row| {
                Ok(DestructionLedgerEntry {
                    id: row.try_get("id")?,
                    object_key: row.try_get("object_key")?,
                    bytes: row.try_get("bytes")?,
                    variant: row.try_get("variant")?,
                })
            })
            .collect()
    }

    async fn object_shared(
        &mut self,
        c: &mut PgConnection,
        source: &str,
        key: &str,
    ) -> Result<bool, Error> {
        let statement = files_query("RD_FILES_LEGAL_OBJECT_SHARED").await?;
        Ok(sqlx::query(statement)
            .bind(key)
            .bind(source)
            .fetch_optional(&mut *c)
            .await?
            .is_some())
    }

    async fn destroy(
        &mut self,
        _c: &mut PgConnection,
        _company: &str,
        _destruction: &str,
        _manifest: &LegalDestructionManifest,
    ) -> Result<(), Error> {
        Err(unavailable())
    }

    async fn seal(
        &mut self,
        c: &mut PgConnection,
        company: &str,
        destruction: &str,
        manifest: &LegalDestructionManifest,
        now: i64,
    ) -> Result<(), Error> {
        for source in &manifest.canonical_sources {
            sqlx::query(
                "UPDATE attachments SET source_state='destroyed',destroyed_at=$1 WHERE id=$2 AND company_id=$3 AND source_state='available' AND legal_hold=0",
            )
            .bind(now)
            .bind(&source.id)
            .bind(company)
            .execute(&mut *c)
            .await?;
            sqlx::query(
                "UPDATE attachment_storage_ledger SET state='destroyed',destroyed_at=$1 WHERE attachment_id=$2 AND state='stored'",
            )
            .bind(now)
            .bind(&source.id)
            .execute(&mut *c)
            .await?;
            for action in ["source.destroyed", "source.bytes_deleted"] {
                sqlx::query(
                    "INSERT INTO attachment_events(id,company_id,attachment_id,actor_id,action,details_json,created_at) VALUES($1,$2,$3,'system:legal',$4,$5::jsonb,$6) ON CONFLICT(id) DO NOTHING",
                )
                .bind(format!(
                    "legal-destruction-{destruction}-{}-{action}",
                    source.id
                ))
                .bind(company)
                .bind(&source.id)
                .bind(action)
                .bind(serde_json::json!({"destructionId": destruction, "checksum": source.checksum}).to_string())
                .bind(now)
                .execute(&mut *c)
                .await?;
            }
        }
        Ok(())
    }
}

/// One-shot drain: select the next Company candidate, then run the native
/// two-phase execution with this bridge.
pub async fn run_once(
    pool: &DatabasePool,
    configuration: LegalOwnerConfiguration,
    company: &str,
    now: i64,
) -> Result<LegalDestructionExecution, Error> {
    if company != configuration.company_id.as_str() {
        return Err(scope_error().into());
    }
    let mut connection = pool.raw().acquire().await?;
    let mut transaction = connection
        .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
        .await?;
    let candidate = legal_destruction_candidate(&mut transaction, company).await?;
    transaction.rollback().await?;
    let Some(destruction) = candidate else {
        return Ok(LegalDestructionExecution::NoCandidate);
    };
    let bridge = ConcreteLegalDestructionBridge { configuration, now };
    let mut identifiers = LegalWorkerIdentifiers;
    execute_with_sources(pool, bridge, company, &destruction, now, &mut identifiers).await
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DestructionRuntimeDocument {
    environment: String,
    holdings: Vec<DestructionRuntimeHolding>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DestructionRuntimeHolding {
    holding_id: String,
    company_id: String,
    database_url: String,
}

fn error_code(error: Error) -> &'static str {
    match error {
        PgTransactionError::Business(error) => error.code,
        PgTransactionError::Persistence(error) => error.code,
    }
}

/// One bounded destruction drain over every configured Holding (or one exact
/// Holding), mirroring `legal_runtime_worker::run_once_file`. The runtime
/// configuration has no public entry accessor, so the validated file is
/// re-read here only to extract each Holding's database/company scope; byte
/// deletion stays fail-closed in `destroy` above.
pub async fn run_once_file(
    path: &Path,
    only: Option<&str>,
) -> Result<serde_json::Value, &'static str> {
    crate::legal_runtime_worker::RuntimeLegalWorkerConfiguration::load(path)?;
    if !path.is_absolute() {
        return Err("PRIVATE_ABSOLUTE_WORKER_CONFIGURATION_REQUIRED");
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(nix::fcntl::OFlag::O_NOFOLLOW.bits());
    }
    let file = options
        .open(path)
        .map_err(|_| "PRIVATE_WORKER_CONFIGURATION_REQUIRED")?;
    let metadata = file
        .metadata()
        .map_err(|_| "PRIVATE_WORKER_CONFIGURATION_REQUIRED")?;
    if !metadata.is_file() || metadata.len() > 32 * 1024 {
        return Err("PRIVATE_WORKER_CONFIGURATION_REQUIRED");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            return Err("PRIVATE_WORKER_CONFIGURATION_REQUIRED");
        }
    }
    let mut json = String::new();
    file.take(32 * 1024 + 1)
        .read_to_string(&mut json)
        .map_err(|_| "LEGAL_RUNTIME_CONFIGURATION_INVALID")?;
    let document: DestructionRuntimeDocument =
        serde_json::from_str(&json).map_err(|_| "LEGAL_RUNTIME_CONFIGURATION_INVALID")?;
    let limits = PoolLimits {
        max_connections: 2,
        acquire_timeout: Duration::from_secs(5),
    };
    let mut results = Vec::new();
    for holding in &document.holdings {
        if only.is_some_and(|id| id != holding.holding_id) {
            continue;
        }
        let database = DatabaseConfig::from_url(&holding.database_url)
            .map_err(|_| "LEGAL_RUNTIME_DATABASE_INVALID")?;
        let pool = connect_pool(&database, limits)
            .await
            .map_err(|_| "LEGAL_RUNTIME_DATABASE_UNAVAILABLE")?;
        let configuration = LegalOwnerConfiguration {
            holding_id: HoldingId::new(&holding.holding_id)
                .map_err(|_| "LEGAL_RUNTIME_HOLDING_INVALID")?,
            company_id: CompanyId::new(&holding.company_id)
                .map_err(|_| "LEGAL_RUNTIME_HOLDING_INVALID")?,
            release_mode: if document.environment == "production" {
                ScheduledReleaseMode::Production
            } else {
                ScheduledReleaseMode::Development
            },
            commercial_mode: LegalCommercialMode::Enforced,
            artifact_version: "unbuilt".into(),
            release_catalogue: Arc::new(
                current_legal_release_catalogue().map_err(|_| "LEGAL_RELEASE_CATALOGUE_INVALID")?,
            ),
            purchase_catalogue: Arc::new(
                current_package_catalogue().map_err(|_| "LEGAL_PURCHASE_CATALOGUE_INVALID")?,
            ),
            engineering: None,
        };
        let now = i64::try_from(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis(),
        )
        .unwrap_or(i64::MAX);
        let outcome = run_once(&pool, configuration, &holding.company_id, now).await;
        pool.close().await;
        match outcome {
            Ok(execution) => results.push(serde_json::json!({
                "holdingId": holding.holding_id,
                "companyId": holding.company_id,
                "outcome": format!("{execution:?}"),
            })),
            Err(error) => return Err(error_code(error)),
        }
    }
    Ok(serde_json::json!({
        "acceptance": false,
        "mode": "runtime-destruction",
        "holdings": results,
    }))
}
