//! Native general jobs entrypoint.
//!
//! The reviewed jobs-role manifest is the only target source. The attested
//! projection supervisor claims only families with a native handler; every
//! other outbox family remains with the retained TypeScript `runOne` loop and
//! is listed in `docs/status/rust-migration-inventory.json`.
//!
//! Native worker cycles driven here:
//!
//! * `position-gpo-worker` for every reviewed Holding;
//! * `user-management-worker` for every Company with an `um_attachments` row;
//! * `request-ai-drain-worker` for Holdings with an active Control binding.
//!
//! Retained TS drains (and their owners) are documented at the call sites in
//! `scripts/local/jobs.ts`: Legal documents/AI/reminders, POS Stripe, Support
//! SLA, customer notification projection, attachments, billing, directory
//! provisioning, expense/finance AI and the scheduled People/Finance sweeps.
//! Those drains need a separate reviewed runtime configuration (Legal runtime
//! JSON, POS provider env or `DevelopmentApiConfiguration`) and are not
//! implicitly enabled by the jobs-role manifest.
use crate::records_request_ai;
use crate::user_management_worker;
use crate::{position_gpo_worker, workflow_projection_worker};
use erpx_identity_access_server::public::SystemAccountClock;
use erpx_platform_runtime_server::public::postgres::{
    DatabaseBinding, DatabaseManifest, DatabasePool, MigrationTrack, OutboxAttestation, PoolLimits,
    attest_outbox_holding, connect_pool, load_migrations,
};
use erpx_platform_shared_server::public::Clock;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::watch;

const CYCLE: Duration = Duration::from_secs(10);

struct Configuration {
    control: DatabasePool,
    holdings: Vec<(String, DatabasePool, OutboxAttestation)>,
    beta: BTreeSet<String>,
}

impl Configuration {
    async fn close(self) {
        for (_, pool, _) in self.holdings {
            pool.close().await;
        }
        self.control.close().await;
    }
}

fn pool_limits() -> PoolLimits {
    PoolLimits {
        max_connections: 3,
        acquire_timeout: Duration::from_secs(5),
    }
}

async fn open(path: &Path) -> Result<Configuration, &'static str> {
    if !path.is_absolute() {
        return Err("JOBS_ABSOLUTE_MANIFEST_REQUIRED");
    }
    let manifest = DatabaseManifest::load(path)
        .await
        .map_err(|_| "JOBS_MANIFEST_INVALID")?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations/postgres");
    let write_files = load_migrations(&root, MigrationTrack::HoldingWrite)
        .await
        .map_err(|_| "JOBS_SCHEMA_UNAVAILABLE")?;
    let control_config = manifest
        .database(DatabaseBinding::ControlWrite)
        .map_err(|_| "JOBS_CONTROL_DATABASE_INVALID")?;
    let control = connect_pool(&control_config, pool_limits())
        .await
        .map_err(|_| "JOBS_DATABASE_UNAVAILABLE")?;
    let mut holdings = Vec::new();
    for holding_id in manifest.holdings() {
        let config = manifest
            .database(DatabaseBinding::HoldingWrite(holding_id.to_owned()))
            .map_err(|_| "JOBS_HOLDING_DATABASE_INVALID")?;
        let pool = connect_pool(&config, pool_limits())
            .await
            .map_err(|_| "JOBS_DATABASE_UNAVAILABLE")?;
        let proof = attest_outbox_holding(
            &pool,
            holding_id,
            config.database_name(),
            MigrationTrack::HoldingWrite,
            &write_files,
        )
        .await
        .map_err(|_| "JOBS_SCHEMA_MISMATCH")?;
        holdings.push((holding_id.to_owned(), pool, proof));
    }
    if holdings.is_empty() {
        return Err("JOBS_HOLDING_REQUIRED");
    }
    let beta = manifest
        .holdings()
        .filter(|holding_id| manifest.holding_is_beta(holding_id))
        .map(str::to_owned)
        .collect();
    Ok(Configuration {
        control,
        holdings,
        beta,
    })
}

fn worker_report<E: std::fmt::Display>(
    worker: &str,
    holding: Option<&str>,
    result: Result<String, E>,
) -> Value {
    match result {
        Ok(_) => json!({"worker": worker, "holdingId": holding, "ok": true}),
        Err(error) => {
            let code = error.to_string();
            eprintln!(
                "{}",
                json!({
                    "event": "jobs_worker_failed",
                    "worker": worker,
                    "holdingId": holding,
                    "code": code,
                })
            );
            json!({
                "worker": worker,
                "holdingId": holding,
                "ok": false,
                "code": code,
            })
        }
    }
}

async fn run_worker_cycle(path: &Path, config: &Configuration, request_ai: bool) -> Vec<Value> {
    // The slug only selects the request-AI provider mode. Control is the
    // reviewed binding source; a missing row skips request-AI instead of
    // guessing a slug from the manifest id.
    let slugs = match sqlx::query_as::<_, (String, String)>(
        "SELECT holding_id, slug FROM holding_bindings WHERE status='active'",
    )
    .fetch_all(config.control.raw())
    .await
    {
        Ok(rows) => rows.into_iter().collect::<BTreeMap<_, _>>(),
        Err(_) => {
            eprintln!("{}", json!({"event": "jobs_holding_bindings_unavailable"}));
            BTreeMap::new()
        }
    };
    let mut reports = Vec::new();
    for (holding_id, _, _) in &config.holdings {
        if !config.beta.contains(holding_id) {
            reports.push(worker_report(
                "position-gpo",
                Some(holding_id),
                position_gpo_worker::run_once_file(path, holding_id).await,
            ));
        }
        if request_ai && let Some(slug) = slugs.get(holding_id) {
            reports.push(worker_report(
                "request-ai",
                Some(holding_id),
                records_request_ai::worker::run_once_with_slug_file(path, holding_id, slug, None)
                    .await,
            ));
        }
    }
    reports.push(worker_report(
        "user-management",
        None,
        user_management_worker::run_all_file(path).await,
    ));
    reports
}

fn pass_json(report: &erpx_platform_runtime_server::public::postgres::OutboxPassReport) -> Value {
    json!({
        "passes": 1,
        "completed": report.completed,
        "retried": report.retried,
        "deadLettered": report.dead_lettered,
        "rejected": report.rejected,
    })
}

/// Run one attested projection pass plus one bounded cycle of every native
/// worker that the jobs-role manifest fully configures.
pub async fn run_once_file(path: &Path) -> Result<String, &'static str> {
    let config = open(path).await?;
    let clock: Arc<dyn Clock + Send + Sync> = Arc::new(SystemAccountClock);
    workflow_projection_worker::record_projection_attestation(
        &config.control,
        config.holdings.clone(),
        clock.clone(),
    )
    .await?;
    let report =
        workflow_projection_worker::run_workflow_projection_once(config.holdings.clone(), clock)
            .await?;
    let workers = run_worker_cycle(path, &config, true).await;
    config.close().await;
    Ok(json!({"supervisor": pass_json(&report), "workers": workers}).to_string())
}

/// Run the native jobs supervisor until shutdown. Worker-cycle failures are
/// logged per worker and never stop the attested outbox supervisor; a
/// supervisor failure ends the process so the service manager can restart it.
pub async fn run_loop_file(
    path: &Path,
    shutdown: impl std::future::Future<Output = ()> + Send,
) -> Result<(), &'static str> {
    let config = open(path).await?;
    let clock: Arc<dyn Clock + Send + Sync> = Arc::new(SystemAccountClock);
    workflow_projection_worker::record_projection_attestation(
        &config.control,
        config.holdings.clone(),
        clock.clone(),
    )
    .await?;
    eprintln!(
        "{}",
        json!({"event": "jobs_started", "holdings": config.holdings.len()})
    );
    let (stop, mut stopped) = watch::channel(false);
    let holdings = config.holdings.clone();
    let mut supervisor = tokio::spawn(async move {
        workflow_projection_worker::run_workflow_projection_supervisor(
            holdings,
            clock,
            async move {
                let _ = stopped.changed().await;
            },
        )
        .await
    });
    let mut shutdown = Box::pin(shutdown);
    let mut ticker = tokio::time::interval(CYCLE);
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    let mut ticks = 0_u64;
    let outcome = loop {
        tokio::select! {
            _ = &mut shutdown => {
                let _ = stop.send(true);
                break supervisor.await.map_err(|_| "JOBS_SUPERVISOR_PANICKED")?;
            }
            result = &mut supervisor => {
                break result.map_err(|_| "JOBS_SUPERVISOR_PANICKED")?;
            }
            _ = ticker.tick() => {
                // The AI drain polls the provider on the retained 120s cadence;
                // directory reconciliation stays on every 10s tick.
                let _ = run_worker_cycle(path, &config, ticks % 12 == 0).await;
                ticks = ticks.wrapping_add(1);
            }
        }
    };
    config.close().await;
    outcome
}
