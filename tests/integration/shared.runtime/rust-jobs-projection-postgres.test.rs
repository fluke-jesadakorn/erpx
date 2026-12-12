//! Native generic projection for the labels that join the supervisor without
//! a work item: customer-notification reconcile writes the retained receipt
//! and checkpoint, while a still-TS AI family is never claimed.
#![allow(dead_code)]
#[path = "../../support/rust-postgres.rs"]
mod fixture;

use erpx_platform_composition::workflow_projection_worker::{
    ProjectionHolding, run_workflow_projection_once,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, MigrationTrack, attest_outbox_holding, load_migrations, migrate_database,
};
use erpx_platform_shared_server::public::{Clock, TimestampMillis};
use std::path::{Path, PathBuf};
use std::sync::Arc;

const NOW: i64 = 1_800_000_000_000;

struct FixedClock(i64);
impl Clock for FixedClock {
    fn now(&self) -> TimestampMillis {
        TimestampMillis::new(self.0)
    }
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../migrations/postgres")
}

async fn holding(write: &DatabasePool, read: &DatabasePool) -> ProjectionHolding {
    let files = load_migrations(root(), MigrationTrack::HoldingWrite)
        .await
        .unwrap();
    migrate_database(write, MigrationTrack::HoldingWrite, &files)
        .await
        .unwrap();
    let read_files = load_migrations(root(), MigrationTrack::HoldingRead)
        .await
        .unwrap();
    migrate_database(read, MigrationTrack::HoldingRead, &read_files)
        .await
        .unwrap();
    let attestation =
        attest_outbox_holding(write, "h001", None, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
    ProjectionHolding {
        holding_id: "h001".to_owned(),
        holding_slug: "acme".to_owned(),
        write: write.clone(),
        read: read.clone(),
        attestation,
    }
}

async fn seed(pool: &DatabasePool, id: &str, event_type: &str, created_at: i64) {
    sqlx::query(
        "INSERT INTO outbox_events(id,command_id,event_type,aggregate_type,aggregate_id,\
         aggregate_version,payload_json,created_at,attempts,next_attempt_at) \
         VALUES($1,$2,$3,'synthetic','aggregate',1,'{}',$4,0,0)",
    )
    .bind(id)
    .bind(format!("command-{id}"))
    .bind(event_type)
    .bind(created_at)
    .execute(pool.raw())
    .await
    .unwrap();
}

#[tokio::test]
async fn reconcile_is_projected_natively_and_a_ts_ai_family_is_never_claimed() {
    fixture::with_database(2, |write| async move {
        fixture::with_database(2, |read| async move {
            let holding = holding(&write, &read).await;
            seed(
                &write,
                "reconcile",
                "commerce.customer-notification.reconcile",
                10,
            )
            .await;
            seed(&write, "finance-ai", "finance.ai.prepare", 20).await;

            let report = run_workflow_projection_once(vec![holding], Arc::new(FixedClock(NOW)))
                .await
                .unwrap();
            assert_eq!(report.completed, 1);
            assert_eq!(report.retried, 0);
            assert_eq!(report.rejected, 0);

            let processed: Option<i64> =
                sqlx::query_scalar("SELECT processed_at FROM outbox_events WHERE id='reconcile'")
                    .fetch_one(write.raw())
                    .await
                    .unwrap();
            assert!(
                processed.is_some_and(|value| value >= NOW),
                "the claimed event is completed"
            );

            let receipt: Option<i64> = sqlx::query_scalar(
                "SELECT applied_at FROM projection_receipts WHERE event_id='reconcile'",
            )
            .fetch_optional(read.raw())
            .await
            .unwrap();
            assert!(
                receipt.is_some_and(|value| value >= NOW),
                "the generic receipt uses the supervisor clock plus elapsed work"
            );

            let checkpoint: String = sqlx::query_scalar(
                "SELECT last_event_id FROM projection_checkpoints WHERE projector='work-items'",
            )
            .fetch_one(read.raw())
            .await
            .unwrap();
            assert_eq!(checkpoint, "reconcile");

            let unclaimed: (Option<i64>, i64) = sqlx::query_as(
                "SELECT processed_at, attempts FROM outbox_events WHERE id='finance-ai'",
            )
            .fetch_one(write.raw())
            .await
            .unwrap();
            assert_eq!(unclaimed, (None, 0), "a TS-owned AI family is not claimed");
        })
        .await;
    })
    .await;
}
