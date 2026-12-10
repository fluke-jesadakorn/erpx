//! Native PMS property cutover-facts read over real migrated PostgreSQL.
//! Owner-local read projection, not a command or acceptance claim.
//!
//! Registration note for the lead: this file needs one `[[test]]` block in
//! `modules/pms/server/Cargo.toml` (`pms_property_cutover_postgres`), which
//! is outside the worker scope that produced it.
#![allow(dead_code)]
#[path = "../../support/rust-postgres.rs"]
mod fixture;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, MigrationTrack, PgTransactionError, load_migrations, migrate_database,
};
use erpx_platform_shared_server::public::CompanyId;
use erpx_pms_server::public::pms_import::{
    PgPmsImportCommand, PmsImportActor, PmsImportCommandRepository,
};
use erpx_pms_server::public::property_cutover::*;

async fn migrate(pool: &DatabasePool) {
    let root =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
    let migrations = load_migrations(&root, MigrationTrack::HoldingWrite)
        .await
        .unwrap();
    migrate_database(pool, MigrationTrack::HoldingWrite, &migrations)
        .await
        .unwrap();
}

fn config(approved_by: Option<&str>) -> String {
    serde_json::json!({
        "country": "TH",
        "currency": "THB",
        "minorUnit": 2,
        "timezone": "Asia/Bangkok",
        "checkIn": "14:00",
        "checkOut": "12:00",
        "cancellationPolicy": "",
        "chartId": "chart-1",
        "accounts": {
            "cash": "cash", "bank": "bank", "edc": "edc", "receivable": "receivable",
            "advance": "advance", "deposit": "deposit", "revenue": "revenue",
            "service": "service", "tax": "tax", "prepaidTax": "prepaidTax",
            "inventory": "inventory", "consumption": "consumption",
            "commission": "commission", "cashDifference": "cashDifference"
        },
        "taxBps": 700,
        "serviceBps": 1000,
        "taxInclusive": false,
        "advanceTax": true,
        "preparedBy": "maker",
        "approvedBy": approved_by,
        "revision": 1
    })
    .to_string()
}

async fn property(pool: &DatabasePool, id: &str, company: &str, branch: &str, config: String) {
    sqlx::query(
        "INSERT INTO pms_properties(id,company_id,branch_id,name,business_date,state,config_json,version,created_by,updated_at) VALUES($1,$2,$3,'Riverside','2026-11-01','open',$4,3,'maker',1)",
    )
    .bind(id)
    .bind(company)
    .bind(branch)
    .bind(config)
    .execute(pool.raw())
    .await
    .unwrap();
}

#[tokio::test]
async fn cutover_facts_and_gate_read_the_property_row() {
    fixture::with_database(2, |holding| async move {
        migrate(&holding).await;
        property(
            &holding,
            "property-1",
            "company",
            "north",
            config(Some("reviewer")),
        )
        .await;
        property(&holding, "property-2", "company", "south", config(None)).await;
        property(
            &holding,
            "property-x",
            "other",
            "north",
            config(Some("reviewer")),
        )
        .await;

        let mut tx = holding.raw().begin().await.unwrap();
        let mut repo = PgPmsPropertyCutover::new(&mut tx);

        let facts = property_cutover_facts("company", "property-1", &mut repo)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(facts.property_version, 3);
        assert_eq!(facts.business_date, "2026-11-01");
        assert_eq!(facts.state, "open");
        assert_eq!(facts.currency.as_deref(), Some("THB"));
        assert_eq!(facts.chart_id.as_deref(), Some("chart-1"));
        assert_eq!(facts.approved_by.as_deref(), Some("reviewer"));
        assert_eq!(facts.branch_id, "north");
        // Nightly pricing projects from the same config row for the
        // import simulation (config taxBps 700 / serviceBps 1000).
        assert_eq!(facts.pricing.tax_bps, 700);
        assert_eq!(facts.pricing.service_bps, 1_000);
        assert!(!facts.pricing.tax_inclusive);
        assert!(
            check_cutover(&facts, 3, "2026-11-01").is_ok(),
            "the seeded approved THB property passes the retained gate"
        );

        // Unapproved config reads honestly and fails the accounting gate.
        let unapproved = property_cutover_facts("company", "property-2", &mut repo)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(unapproved.approved_by, None);
        assert_eq!(
            check_cutover(&unapproved, 3, "2026-11-01")
                .unwrap_err()
                .code,
            "PMS_IMPORT_ACCOUNTING"
        );

        // Foreign and missing properties are both concealed as absence.
        assert!(
            property_cutover_facts("company", "property-x", &mut repo)
                .await
                .unwrap()
                .is_none()
        );
        match check_property_cutover("company", "property-x", 3, "2026-11-01", &mut repo)
            .await
            .unwrap_err()
        {
            PgTransactionError::Business(error) => assert_eq!(error.code, "PMS_NOT_FOUND"),
            other => panic!("unexpected error: {other:?}"),
        }
        match check_property_cutover("company", "property-1", 2, "2026-11-01", &mut repo)
            .await
            .unwrap_err()
        {
            PgTransactionError::Business(error) => assert_eq!(error.code, "PMS_IMPORT_STALE"),
            other => panic!("unexpected error: {other:?}"),
        }
    })
    .await;
}

/// The import command's stored-batch read carries the definition's
/// property/version/cutover date, and its gate delegation resolves the
/// merged cutover port on the command connection.
#[tokio::test]
async fn import_batch_facts_and_gate_delegation_read_the_stored_rows() {
    fixture::with_database(2, |holding| async move {
        migrate(&holding).await;
        sqlx::query(
            "INSERT INTO organization_nodes(id,kind,slug,display_name,parent_id,company_id,branch_id,status) VALUES('company','company','acme','Acme',NULL,'company',NULL,'active')",
        )
        .execute(holding.raw())
        .await
        .unwrap();
        property(
            &holding,
            "property-1",
            "company",
            "north",
            config(Some("reviewer")),
        )
        .await;
        property(&holding, "property-2", "company", "south", config(None)).await;
        sqlx::query(
            "INSERT INTO pms_import_batches(id,company_id,property_id,cutover_date,property_version,definition_json,report_json,state,created_by,created_at,updated_at) VALUES('batch-1','company','property-1','2026-11-01',3,'{}','{}','preview','maker',1,1)",
        )
        .execute(holding.raw())
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO pms_import_batches(id,company_id,property_id,cutover_date,property_version,definition_json,report_json,state,created_by,approved_by,version,created_at,updated_at) VALUES('batch-2','company','property-1','2026-11-01',3,'{}','{}','approved','maker','reviewer',2,1,1)",
        )
        .execute(holding.raw())
        .await
        .unwrap();
        // Person-alias evidence for iam_same_person: maker/maker-alias share
        // person-1; reviewer is a different person.
        sqlx::query(
            "INSERT INTO iam_members(company_id,user_id,principal_id,person_id) VALUES('company','maker','principal-maker','person-1'),('company','maker-alias','principal-alias','person-1'),('company','reviewer','principal-reviewer','person-2')",
        )
        .execute(holding.raw())
        .await
        .unwrap();

        let mut tx = holding.raw().begin().await.unwrap();
        let actor = PmsImportActor::new("maker", "assignment", "company", "{}");
        let mut repo = PgPmsImportCommand::new(&mut tx, &actor);
        let company = CompanyId::new("company").unwrap();

        let batch = repo.batch(&company, "batch-1").await.unwrap().unwrap();
        assert_eq!(batch.state.as_str(), "preview");
        assert_eq!(batch.version, 1);
        assert_eq!(batch.property_id, "property-1");
        assert_eq!(batch.expected_version, 3);
        assert_eq!(batch.cutover_date, "2026-11-01");
        assert_eq!(batch.definition_json, "{}");
        assert_eq!(batch.created_by, "maker");
        assert_eq!(batch.approved_by, None);
        assert_eq!(batch.opening_journal_id, None);
        assert!(repo.batch(&company, "batch-x").await.unwrap().is_none());

        let approved = repo.batch(&company, "batch-2").await.unwrap().unwrap();
        assert_eq!(approved.state.as_str(), "approved");
        assert_eq!(approved.version, 2);
        assert_eq!(approved.created_by, "maker");
        assert_eq!(approved.approved_by.as_deref(), Some("reviewer"));
        assert_eq!(approved.opening_journal_id, None);

        // The approve independence probe is the existing iam_same_person
        // SQL function on this connection: identity and person aliases
        // match, a different person (or alias in a foreign Company) does not.
        assert!(repo.same_person("maker", "maker", "company").await.unwrap());
        assert!(
            repo.same_person("maker-alias", "maker", "company")
                .await
                .unwrap()
        );
        assert!(
            !repo
                .same_person("reviewer", "maker", "company")
                .await
                .unwrap()
        );
        assert!(
            !repo
                .same_person("maker-alias", "maker", "other-company")
                .await
                .unwrap()
        );

        repo.check_property_cutover("company", "property-1", 3, "2026-11-01")
            .await
            .unwrap();
        match repo
            .check_property_cutover("company", "property-1", 2, "2026-11-01")
            .await
            .unwrap_err()
        {
            PgTransactionError::Business(error) => assert_eq!(error.code, "PMS_IMPORT_STALE"),
            other => panic!("unexpected error: {other:?}"),
        }
        match repo
            .check_property_cutover("company", "property-2", 3, "2026-11-01")
            .await
            .unwrap_err()
        {
            PgTransactionError::Business(error) => {
                assert_eq!(error.code, "PMS_IMPORT_ACCOUNTING")
            }
            other => panic!("unexpected error: {other:?}"),
        }
        match repo
            .check_property_cutover("company", "property-x", 3, "2026-11-01")
            .await
            .unwrap_err()
        {
            PgTransactionError::Business(error) => assert_eq!(error.code, "PMS_NOT_FOUND"),
            other => panic!("unexpected error: {other:?}"),
        }
    })
    .await;
}

/// The import snapshot load returns exactly the kinds the simulation
/// planners inspect for one property — on the command connection, in
/// the owner read's kind order — and nothing from another property or
/// of a kind the planners never read.
#[tokio::test]
async fn import_snapshot_records_loads_only_planner_kinds_for_the_property() {
    fixture::with_database(2, |holding| async move {
        migrate(&holding).await;
        property(
            &holding,
            "property-1",
            "company",
            "north",
            config(Some("reviewer")),
        )
        .await;
        property(
            &holding,
            "property-2",
            "company",
            "south",
            config(Some("reviewer")),
        )
        .await;
        for (id, property_id, kind) in [
            ("rt-1", "property-1", "room_type"),
            ("rm-1", "property-1", "room"),
            ("rate-1", "property-1", "rate"),
            ("g-1", "property-1", "guest"),
            ("res-1", "property-1", "reservation"),
            ("stay-1", "property-1", "stay"),
            ("block-1", "property-1", "block"),
            ("task-1", "property-1", "task"),
            // Never read by the simulation planners.
            ("entry-1", "property-1", "entry"),
            // Another property's snapshot stays out.
            ("rt-2", "property-2", "room_type"),
        ] {
            sqlx::query(
                "INSERT INTO pms_records(id,property_id,kind,data_json,version,updated_at) VALUES($1,$2,$3,'{}',1,1)",
            )
            .bind(id)
            .bind(property_id)
            .bind(kind)
            .execute(holding.raw())
            .await
            .unwrap();
        }

        let mut tx = holding.raw().begin().await.unwrap();
        let actor = PmsImportActor::new("maker", "assignment", "company", "{}");
        let mut repo = PgPmsImportCommand::new(&mut tx, &actor);
        let records = repo.snapshot_records("property-1").await.unwrap();
        let ids: Vec<&str> = records.iter().map(|record| record.id.as_str()).collect();
        assert_eq!(
            ids,
            ["rt-1", "rm-1", "rate-1", "g-1", "res-1", "stay-1", "block-1", "task-1"]
        );
        assert_eq!(records[0].kind, "room_type");
        assert!(repo.snapshot_records("property-x").await.unwrap().is_empty());
    })
    .await;
}
