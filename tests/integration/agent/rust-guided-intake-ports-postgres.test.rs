//! Native Agent guided-intake ports over a leased PostgreSQL database. The
//! governance context, validation, evidence write, provider snapshot and rate
//! guard are exercised on one caller-owned serializable unit.
use super::fixture;
use erpx_agent_server::public::guided_intake_ports::*;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, MigrationTrack, PgTransactionError, PgUnitOfWork, TransactionOptions,
    load_migrations, migrate_database,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{Value, json};
use sqlx::Row;

const NOW: i64 = 1_700_000_000_000;

async fn migrate(pool: &DatabasePool) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
    let files = load_migrations(root, MigrationTrack::HoldingWrite)
        .await
        .unwrap();
    migrate_database(pool, MigrationTrack::HoldingWrite, &files)
        .await
        .unwrap();
}

async fn seed_governance(pool: &DatabasePool, settings: bool) {
    let mut connection = pool.raw().acquire().await.unwrap();
    sqlx::raw_sql(
        "INSERT INTO organization_nodes(id,kind,slug,display_name,parent_id,company_id,status) VALUES\
         ('company','company','acme','Acme',NULL,'company','active');\
         INSERT INTO agent_catalog(id,company_id,name,purpose,status,created_by,version,created_at,updated_at)\
         VALUES('agent','company','Agent','Purpose','approved','owner',1,1,1);\
         INSERT INTO agent_versions(id,agent_id,version_number,prompt,allowed_sources_json,status,created_by,version,created_at,updated_at)\
         VALUES('version','agent',1,'Approved prompt','[\"/\"]','approved','owner',1,1,1);\
         INSERT INTO agent_assignments(id,company_id,agent_version_id,user_id,scope_path,status,created_by,version,created_at,updated_at)\
         VALUES('assignment','company','version','user','/','active','owner',1,1,1);",
    )
    .execute(&mut *connection)
    .await
    .unwrap();
    if settings {
        sqlx::query(
            "INSERT INTO ai_company_settings(company_id,version,mode,updated_by,updated_at)\
             VALUES('company',9,'deployment','owner',1)",
        )
        .execute(&mut *connection)
        .await
        .unwrap();
    }
}

fn actor() -> GuidedIntakeActor {
    GuidedIntakeActor::new("company", "user", "actor-assignment")
}

#[tokio::test]
async fn governance_context_reuses_the_session_and_records_evidence() {
    fixture::with_database(4, |pool| async move {
        migrate(&pool).await;
        seed_governance(&pool, false).await;
        let result: Result<_, PgTransactionError<BusinessError>> = PgUnitOfWork::new(pool)
            .run::<_, BusinessError, _>(TransactionOptions::default(), |connection| {
                Box::pin(async move {
                    let now = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_millis() as i64;
                    let first = assistant_governance_context(
                        connection,
                        &actor(),
                        "intake:/home",
                        "scope",
                        "/home",
                        now,
                    )
                    .await?;
                    assert_eq!(first.policy.assignment_id.as_deref(), Some("assignment"));
                    assert_eq!(first.policy.agent_version_id.as_deref(), Some("version"));
                    assert_eq!(first.policy.agent_version_revision, Some(1));
                    assert_eq!(first.policy.catalog_version, Some(1));
                    assert_eq!(first.policy.prompt.as_deref(), Some("Approved prompt"));
                    assert_eq!(first.policy.allowed_sources, vec!["/".to_owned()]);
                    let second = assistant_governance_context(
                        connection,
                        &actor(),
                        "intake:/home",
                        "scope",
                        "/home",
                        now,
                    )
                    .await?;
                    assert_eq!(first.session_id, second.session_id);
                    validate_assistant_governance(connection, &actor(), "/home", &first).await?;
                    let guards = assistant_governance_guards(
                        connection,
                        &actor(),
                        "key:reserve",
                        "/home",
                        &first,
                    );
                    // User-bound assignment: no pool lock, four statements.
                    assert_eq!(guards.len(), 4);
                    assert_eq!(guards[0].kind, GuidedIntakeStatementKind::Lock);
                    assert_eq!(guards[3].label, "approved-agent");
                    let turn = AssistantInvocationTurn {
                        governance: first.clone(),
                        turn_id: "turn-1".to_owned(),
                        question: "Prepare a task".to_owned(),
                        sources: json!([{"id":"page:home","title":"Home","version":"1"}]),
                        provider: json!({"model":"model"}),
                        outcome: AssistantInvocationOutcome::Succeeded {
                            input_tokens: 12,
                            output_tokens: 4,
                        },
                    };
                    record_assistant_invocation(connection, &actor(), &turn, NOW).await?;
                    let row = sqlx::query(
                        "SELECT session_id,outcome,input_tokens,output_tokens,governance_snapshot_json \
                         FROM ai_invocation_evidence WHERE turn_id='turn-1'",
                    )
                    .fetch_one(&mut *connection)
                    .await?;
                    assert_eq!(row.try_get::<String, _>("session_id")?, first.session_id);
                    assert_eq!(row.try_get::<String, _>("outcome")?, "succeeded");
                    assert_eq!(row.try_get::<i64, _>("input_tokens")?, 12);
                    assert_eq!(row.try_get::<i64, _>("output_tokens")?, 4);
                    let snapshot: Value =
                        serde_json::from_str(&row.try_get::<String, _>("governance_snapshot_json")?)
                            .unwrap();
                    assert_eq!(snapshot["assignmentId"], json!("assignment"));
                    Ok(())
                })
            })
            .await;
        result.unwrap();
    })
    .await;
}

#[tokio::test]
async fn provider_snapshot_rate_guard_and_usage_are_caller_unit_writes() {
    fixture::with_database(4, |pool| async move {
        migrate(&pool).await;
        seed_governance(&pool, true).await;
        let result: Result<_, PgTransactionError<BusinessError>> = PgUnitOfWork::new(pool)
            .run::<_, BusinessError, _>(TransactionOptions::default(), |connection| {
                Box::pin(async move {
                    let env = AiProviderEnv {
                        production: false,
                        deployment_base_url: Some("https://provider.example/v1".to_owned()),
                        deployment_model: Some("model".to_owned()),
                        deployment_api_key: Some("key".to_owned()),
                        simulation_enabled: false,
                    };
                    let snapshot = resolve_ai_provider(
                        connection,
                        "company",
                        &env,
                        AiProviderKind::Text,
                        Some("acme"),
                    )
                    .await?;
                    assert_eq!(snapshot.settings_version, 9);
                    assert_eq!(snapshot.revision, 0);
                    assert_eq!(snapshot.model, "model");
                    assert_eq!(snapshot.deployment_digest.as_deref().unwrap().len(), 64);
                    assert!(ai_snapshot_holds(connection, &snapshot).await?);
                    let guard = ai_snapshot_guard(connection, "key:complete", &snapshot);
                    assert_eq!(guard.label, "ai-provider-revision");
                    sqlx::query("UPDATE ai_company_settings SET version=10 WHERE company_id='company'")
                        .execute(&mut *connection)
                        .await?;
                    assert!(!ai_snapshot_holds(connection, &snapshot).await?);
                    ai_usage_statement(
                        connection,
                        "usage-1",
                        &snapshot,
                        "guided-intake",
                        AiUsageStatus::Succeeded,
                        7,
                        3,
                        None,
                        NOW,
                    )
                    .await?;
                    let funding: String = sqlx::query_scalar(
                        "SELECT funding_source FROM ai_provider_usage WHERE id='usage-1'",
                    )
                    .fetch_one(&mut *connection)
                    .await?;
                    assert_eq!(funding, "erpx");
                    for index in 0..20 {
                        let id = format!("turn-{index}");
                        sqlx::query(
                            "INSERT INTO ai_workspace_turns(id,company_id,user_id,assignment_id,\
                             scope_key,conversation_key,question,paths_json,state,created_at,updated_at)\
                             VALUES($1,'company','user','actor-assignment','scope','intake:/home','q','[]','ready',999999,999999)",
                        )
                        .bind(id)
                        .execute(&mut *connection)
                        .await?;
                    }
                    assert!(!assistant_rate_allows(connection, "company", 1_000_000).await?);
                    let rate = assistant_rate_guard(connection, "key:reserve", "company", 1_000_000);
                    assert_eq!(rate.label, "assistant-rate");
                    assert_eq!(rate.values.len(), 2);
                    Ok(())
                })
            })
            .await;
        result.unwrap();
    })
    .await;
}
