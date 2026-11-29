//! Native Operations staff-settings commands over real migrated PostgreSQL.
//! The test authority is a fixed attestation; production IAM authority is a
//! composition port. Each case proves owner CAS, level history, head upsert,
//! receipt replay, audit/outbox and fail-closed cross-owner behaviour.
#![allow(dead_code)]
#[path = "../../support/operations/rust-operations-database.rs"]
mod fixture;
use erpx_operations_server::public::native_staff_settings::{
    StaffSettingsActor, StaffSettingsAuthority, StaffSettingsCommand, StaffSettingsFuture,
    StaffSettingsHandler, StaffSettingsReceipt, StaffSettingsRequest,
};
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, MigrationTrack, load_migrations, migrate_database,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::json;

async fn migrate(pool: &DatabasePool) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
    let migrations = load_migrations(&root, MigrationTrack::HoldingWrite)
        .await
        .unwrap();
    migrate_database(pool, MigrationTrack::HoldingWrite, &migrations)
        .await
        .unwrap();
}

struct Authority;

impl StaffSettingsAuthority for Authority {
    fn authorize<'a>(
        &'a self,
        _: StaffSettingsRequest<'a>,
    ) -> StaffSettingsFuture<'a, StaffSettingsActor> {
        Box::pin(async {
            Ok(StaffSettingsActor {
                user_id: "hr-user".into(),
                assignment_id: "hr-assignment".into(),
                company_id: "co-native".into(),
                branch_id: None,
                department_id: None,
                permissions: vec!["organization.manage".into()],
                expires_at: 9_000_000_000_000,
            })
        })
    }
}

struct NoAuthority;

impl StaffSettingsAuthority for NoAuthority {
    fn authorize<'a>(
        &'a self,
        _: StaffSettingsRequest<'a>,
    ) -> StaffSettingsFuture<'a, StaffSettingsActor> {
        Box::pin(async {
            Err(BusinessError::new(
                erpx_platform_shared_server::public::FailureKind::Forbidden,
                "COMPANY_AUTHORITY_REQUIRED",
                "A company-authorized HR administrator or owner is required.",
            ))
        })
    }
}

fn handler(pool: &DatabasePool) -> StaffSettingsHandler {
    StaffSettingsHandler::new(
        std::sync::Arc::new(Authority),
        std::sync::Arc::new(
            erpx_operations_server::public::native_staff_settings::PgStaffSettingsStore::new(
                pool.clone(),
            ),
        ),
    )
}

fn headers() -> HeaderMap {
    HeaderMap::new()
}

async fn save(
    handler: &StaffSettingsHandler,
    key: &str,
    id: Option<&str>,
    value: serde_json::Value,
) -> Result<StaffSettingsReceipt, BusinessError> {
    handler
        .execute(
            StaffSettingsRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers(),
            },
            key,
            StaffSettingsCommand::SaveLevel {
                id: id.map(Into::into),
                input: serde_json::from_value(value).unwrap(),
            },
            1_700_000_000_000,
        )
        .await
}

async fn assign(
    handler: &StaffSettingsHandler,
    level_id: &str,
    key: &str,
    version: i64,
) -> Result<StaffSettingsReceipt, BusinessError> {
    let h = headers();
    handler
        .execute(
            StaffSettingsRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &h,
            },
            key,
            StaffSettingsCommand::AssignLevel {
                id: "eng-native".into(),
                input: serde_json::from_value(json!({
                    "levelId": level_id, "expectedVersion": version,
                    "reason": "Reviewed level during sync"
                }))
                .unwrap(),
            },
            1_700_000_000_000,
        )
        .await
}

async fn head(
    handler: &StaffSettingsHandler,
    key: &str,
    version: i64,
) -> Result<StaffSettingsReceipt, BusinessError> {
    let h = headers();
    handler
        .execute(
            StaffSettingsRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &h,
            },
            key,
            StaffSettingsCommand::SetDepartmentHead {
                id: "dept-native".into(),
                input: serde_json::from_value(json!({
                    "personId": "person-head", "expectedVersion": version,
                    "reason": "Appointed after review"
                }))
                .unwrap(),
            },
            1_700_000_000_000,
        )
        .await
}

async fn seed(pool: &DatabasePool) {
    sqlx::raw_sql(
        "INSERT INTO organization_nodes(id,kind,slug,display_name,company_id) VALUES('co-native','company','co-native','Native company','co-native');\
         INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,created_by,created_at,updated_at) VALUES('person-head','head-user','co-native','Head','TH','fixture',1,1);\
         INSERT INTO hr_engagements(id,person_id,company_id,worker_type,employment_type,status,start_date,job_title,currency,created_by,created_at,updated_at) VALUES('eng-native','person-head','co-native','employee','salaried','active','2020-01-01','Test','THB','fixture',1,1);\
         INSERT INTO organization_nodes(id,kind,slug,display_name,company_id) VALUES('dept-native','department','native','Native','co-native');",
    )
    .execute(pool.raw())
    .await
    .unwrap();
}

#[tokio::test]
async fn level_create_update_immutability_version_and_replay() {
    fixture::with_database(2, |pool| async move {
        migrate(&pool).await;
        let owner = handler(&pool);
        let first = save(
            &owner,
            "01234567-89ab-cdef-0123-456789abcdef",
            None,
            json!({"code":" l3 ","name":" Level 3 ","rank":3,"levelNumber":3}),
        )
        .await
        .unwrap();
        assert_eq!(first.version, 1);
        assert!(first.id.starts_with("level-"));
        let replay = save(
            &owner,
            "01234567-89ab-cdef-0123-456789abcdef",
            None,
            json!({"code":" L3 ","name":" Level 3 ","rank":3,"levelNumber":3}),
        )
        .await
        .unwrap();
        assert_eq!(replay, first);
        let receipts: i64 =
            sqlx::query_scalar("SELECT count(*) FROM command_receipts WHERE command_id=$1")
                .bind("01234567-89ab-cdef-0123-456789abcdef")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(receipts, 1);
        let audits: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_events WHERE record_id=$1")
            .bind(&first.id)
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(audits, 1);

        let stale = save(
            &owner,
            "11234567-89ab-cdef-0123-456789abcdef",
            Some(&first.id),
            json!({"code":"L3","name":"Renamed","rank":3,"levelNumber":3,"expectedVersion":9}),
        )
        .await
        .unwrap_err();
        assert_eq!(stale.code, "VERSION_CONFLICT");

        let immutable = save(
            &owner,
            "21234567-89ab-cdef-0123-456789abcdef",
            Some(&first.id),
            json!({"code":"L3","name":"Renamed","rank":3,"levelNumber":5,"expectedVersion":1}),
        )
        .await
        .unwrap_err();
        assert_eq!(immutable.code, "LEVEL_NUMBER_IMMUTABLE");

        let updated = save(
            &owner,
            "31234567-89ab-cdef-0123-456789abcdef",
            Some(&first.id),
            json!({"code":"L3","name":"Renamed","rank":4,"levelNumber":3,"expectedVersion":1}),
        )
        .await
        .unwrap();
        assert_eq!(updated.version, 2);
        let version: i64 = sqlx::query_scalar("SELECT version FROM staff_levels WHERE id=$1")
            .bind(&first.id)
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(version, 2);
    })
    .await;
}

#[tokio::test]
async fn assignment_writes_history_and_refuses_stale_or_unauthorized_writes() {
    fixture::with_database(2, |pool| async move {
        migrate(&pool).await;
        seed(&pool).await;
        let level = save(
            &handler(&pool),
            "41234567-89ab-cdef-0123-456789abcdef",
            None,
            json!({"code":"L2","name":"Two","rank":2,"levelNumber":2}),
        )
        .await
        .unwrap();
        let owner = handler(&pool);
        assert_eq!(
            assign(&owner, &level.id, "51234567-89ab-cdef-0123-456789abcdef", 9)
                .await
                .unwrap_err()
                .code,
            "VERSION_CONFLICT"
        );
        let assigned = assign(&owner, &level.id, "61234567-89ab-cdef-0123-456789abcdef", 1)
            .await
            .unwrap();
        assert_eq!(assigned.version, 2);
        assert_eq!(
            assign(&owner, &level.id, "61234567-89ab-cdef-0123-456789abcdef", 1)
                .await
                .unwrap(),
            assigned
        );
        let history: i64 =
            sqlx::query_scalar("SELECT count(*) FROM staff_level_history WHERE engagement_id='eng-native'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(history, 1);
        let denied = StaffSettingsHandler::new(
            std::sync::Arc::new(NoAuthority),
            std::sync::Arc::new(
                erpx_operations_server::public::native_staff_settings::PgStaffSettingsStore::new(
                    pool.clone(),
                ),
            ),
        );
        assert_eq!(
            assign(&denied, &level.id, "71234567-89ab-cdef-0123-456789abcdef", 2)
                .await
                .unwrap_err()
                .code,
            "COMPANY_AUTHORITY_REQUIRED"
        );
    })
    .await;
}

#[tokio::test]
async fn department_head_upserts_seat_and_legacy_row() {
    fixture::with_database(2, |pool| async move {
        migrate(&pool).await;
        seed(&pool).await;
        let owner = handler(&pool);
        let first = head(&owner, "81234567-89ab-cdef-0123-456789abcdef", 0)
            .await
            .unwrap();
        assert_eq!(first.version, 1);
        let person: String = sqlx::query_scalar(
            "SELECT person_id FROM authority_seats WHERE company_id='co-native' AND kind='head' AND scope_id='dept-native'",
        )
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(person, "person-head");
        let updated = head(&owner, "91234567-89ab-cdef-0123-456789abcdef", 1)
            .await
            .unwrap();
        assert_eq!(updated.version, 2);
        let version: i64 = sqlx::query_scalar(
            "SELECT version FROM department_heads WHERE department_id='dept-native'",
        )
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(version, 2);
    })
    .await;
}
