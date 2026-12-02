//! Executive generation captures current Account and Holding authority atomically.
#![allow(dead_code)]
#[path = "../../support/rust-account-revocation.rs"]
mod account;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use erpx_agent_server::public::guided_intake_ports::AiProviderEnv;
use erpx_identity_access_server::public::effective_authority::{
    AuthorizedWorkContext, HoldingWorkAuthorizer, PgQueuedWorkAuthorizer, QueuedWorkBinding,
};
use erpx_platform_composition::{
    executive_generation::{
        ExecutiveGenerationDispatch, ExecutiveGenerationTarget, executive_generation_router,
        with_current_executive_generation,
    },
    finance_journal_detail_http::FinanceJournalReadScopeHeaders,
};
use erpx_platform_runtime_server::public::{
    executive_generation::{ExecutiveGenerationLease, PgExecutiveGeneration},
    native_command::{FeaturePredicateConfig, interruption_sql, lease_claim_sql},
    postgres::{DatabasePool, PgTransactionError, PgUnitOfWork, PgWorkFuture, TransactionOptions},
};
use erpx_platform_shared_server::public::{BusinessError, Clock, CompanyId, HoldingId, RecordId};
use serde_json::{Value, json};
use sqlx::{AssertSqlSafe, PgConnection};
use std::sync::{Arc, atomic::Ordering};
use tower::ServiceExt;

const HOST: &str = "acme.example.test";
const ORIGIN: &str = "https://acme.example.test";

struct GenerationRequest<'a> {
    cookie: Option<&'a str>,
    company: &'a str,
    report: &'a str,
    key: &'a str,
    revision: &'a str,
    body: Value,
}

async fn send(router: &Router, input: GenerationRequest<'_>) -> (StatusCode, Value) {
    let mut request = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/holdings/acme/executive/{}/generate",
            input.report
        ))
        .header("host", HOST)
        .header("origin", ORIGIN)
        .header("content-type", "application/json")
        .header("idempotency-key", input.key)
        .header("x-erpx-context-company", input.company)
        .header("x-erpx-context-assignment", "executive-assignment")
        .header("x-erpx-context-assignment-version", "3")
        .header("x-erpx-context-revision", input.revision);
    if let Some(cookie) = input.cookie {
        request = request.header("cookie", cookie);
    }
    let response = router
        .clone()
        .oneshot(request.body(Body::from(input.body.to_string())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 8192).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

#[tokio::test]
async fn enqueue_binds_the_authenticated_selection_and_workflow_receipt() {
    account::with_system(exercise).await;
}

async fn exercise(system: account::System) {
    let central = account::login(&system, "a@example.test", None).await;
    let child = account::child(&system, &central, account::ACME).await;
    let cookie = format!("__Host-erpx-product={}", child.token.expose());
    let pool = &system.holdings[0];
    let clock = system.scenario.clock.clone();
    let now = clock.now().get();
    let mut transaction = pool.raw().begin().await.unwrap();
    sqlx::raw_sql(r#"
            INSERT INTO organization_nodes(id,kind,slug,display_name,parent_id,company_id,branch_id,status)
            VALUES('company','company','acme','Synthetic Acme',NULL,'company',NULL,'active');
            INSERT INTO executive_reports(id,company_id,owner_id,definition_json,filters_json,version,created_at,updated_at)
            VALUES('own-report','company','fixture-a','{"widgets":[{"id":"widget-1"}]}','{"currency":"THB","from":"2026-01-01","to":"2026-01-31"}',5,0,0),
                   ('foreign-report','elsewhere','fixture-a','{"widgets":[]}','{}',3,0,0);
        "#).execute(&mut *transaction).await.unwrap();
    sqlx::query(
            r#"INSERT INTO assignments(id,user_id,role,modules_json,company_id,valid_from,valid_until,version,scope_kind)
            VALUES('executive-assignment','fixture-a','holding_owner','["operations","agent"]','company',$1,$2,3,'holding')"#,
        ).bind(now - 1000).bind(now + 3_600_000).execute(&mut *transaction).await.unwrap();
    sqlx::query(
            "INSERT INTO active_work_contexts(session_id,user_id,company_id,assignment_id,assignment_version,revision,expires_at,updated_at)
             VALUES($1,'fixture-a','company','executive-assignment',3,7,$2,$3)",
        ).bind(&child.result.session_id).bind(now + 3_600_000).bind(now).execute(&mut *transaction).await.unwrap();
    transaction.commit().await.unwrap();

    let policy = account::fixture::account::policy();
    let holding = HoldingId::new("h001").unwrap();
    let authorizer = HoldingWorkAuthorizer::new(
        system.control.clone(),
        pool.clone(),
        holding.clone(),
        policy.clone(),
        clock.clone(),
        account::fixture::account::holding_registry(),
    )
    .unwrap();
    let router = executive_generation_router(vec![ExecutiveGenerationTarget {
        host: HOST.into(),
        holding_slug: "acme".into(),
        holding: holding.clone(),
        company: CompanyId::new("company").unwrap(),
        policy: Arc::new(policy),
        scopes: Arc::new(FinanceJournalReadScopeHeaders),
        authorizer: Arc::new(authorizer),
        clock: clock.clone(),
        provider: Arc::new(AiProviderEnv {
            production: false,
            deployment_base_url: Some("https://synthetic-provider.example.test/v1".into()),
            deployment_model: Some("synthetic-model".into()),
            deployment_api_key: Some("fixture-provider-key".into()),
            simulation_enabled: false,
        }),
    }])
    .unwrap();

    let request = || GenerationRequest {
        cookie: Some(&cookie),
        company: "company",
        report: "own-report",
        key: "queue-fixture-01",
        revision: "7",
        body: json!({"question":"Summarize completed Learning", "selectedWidget":"widget-1"}),
    };
    let expected = json!({"data":{"id":"queue-fixture-01"}});
    for _ in 0..2 {
        let (status, body) = send(&router, request()).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body, expected);
    }
    let (revision, raw, provider, enqueued_state): (String, String, String, String) = sqlx::query_as(
            "SELECT input_json,actor_json,provider_json,state FROM executive_generation_jobs WHERE id='queue-fixture-01'",
        ).fetch_one(pool.raw()).await.unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&revision).unwrap()["version"],
        5
    );
    assert_eq!(enqueued_state, "queued");
    let binding = QueuedWorkBinding::parse(&raw).unwrap();
    assert_eq!(binding.user_id.as_str(), "fixture-a");
    assert_eq!(binding.holding_id.as_str(), "h001");
    assert_eq!(binding.company_id.as_str(), "company");
    assert_eq!(binding.assignment_id.as_str(), "executive-assignment");
    assert_eq!(binding.assignment_version, 3);
    assert_eq!(binding.selection_revision, 7);
    assert_eq!(binding.session_id.as_str(), child.result.session_id);
    assert!(!raw.contains(child.token.expose()));
    assert_eq!(
        serde_json::from_str::<Value>(&provider).unwrap()["model"],
        "synthetic-model"
    );
    assert!(!provider.contains("fixture-provider-key"));

    let mismatched = GenerationRequest {
        body: json!({"question":"Another report"}),
        ..request()
    };
    assert_eq!(send(&router, mismatched).await.0, StatusCode::CONFLICT);
    let stale = GenerationRequest {
        revision: "6",
        ..request()
    };
    assert_eq!(send(&router, stale).await.0, StatusCode::CONFLICT);
    let foreign = GenerationRequest {
        report: "foreign-report",
        key: "queue-fixture-02",
        ..request()
    };
    assert_eq!(send(&router, foreign).await.0, StatusCode::NOT_FOUND);
    let missing_widget = GenerationRequest {
        key: "queue-fixture-03",
        body: json!({"question":"Summarize completed Learning","selectedWidget":"removed"}),
        ..request()
    };
    assert_eq!(
        send(&router, missing_widget).await.0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let unsigned = GenerationRequest {
        cookie: None,
        ..request()
    };
    assert_eq!(send(&router, unsigned).await.0, StatusCode::UNAUTHORIZED);

    // Finance counts the persisted business month even when the creation
    // clock is outside that month. One job and 99 Finance usage rows must
    // exhaust the default monthly allowance without opting into public beta.
    sqlx::raw_sql(r#"
            INSERT INTO finance_ai_proposals(id,company_id,kind,source_id,source_version,source_hash,source_json,
              source_query_json,company_revision,policy_version,provider_json,actor_json,state,created_at,updated_at)
            VALUES('finance-quota-fixture','company','today_brief','source',1,'synthetic','{}','{}',1,1,'{}','{}','ready',0,0);
            INSERT INTO finance_ai_usage(id,proposal_id,company_id,actor_id,month,business_date,state,lease_until,created_at)
            SELECT 'finance-usage-fixture-'||n,'finance-quota-fixture','company','fixture-a','2027-01','2027-01-01','succeeded',0,0
            FROM generate_series(1,99) n;
        "#).execute(pool.raw()).await.unwrap();
    let over_quota = GenerationRequest {
        key: "queue-fixture-04",
        ..request()
    };
    let (status, body) = send(&router, over_quota).await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["error"]["code"], "AI_QUOTA_EXHAUSTED");

    let queued = PgQueuedWorkAuthorizer::new(
        system.control.clone(),
        pool.clone(),
        holding.clone(),
        clock.clone(),
        account::fixture::account::holding_registry(),
    );
    let lease = prove_live_lease(pool, &queued, &holding, clock.clone()).await;

    sqlx::query("UPDATE assignments SET revoked_at=$1,version=4 WHERE id='executive-assignment'")
        .bind(now)
        .execute(pool.raw())
        .await
        .unwrap();
    let (status, _) = send(&router, request()).await;
    assert!(matches!(
        status,
        StatusCode::FORBIDDEN | StatusCode::CONFLICT
    ));

    let error = with_current_executive_generation(
        &queued,
        holding.clone(),
        lease.clone(),
        clock.clone(),
        read_snapshot,
    )
    .await
    .unwrap_err();
    assert_ne!(
        error_code(error),
        "REPORT_CHANGED",
        "revoked authority must stop before report access"
    );

    let expired = now + 120_001;
    clock.0.store(expired, Ordering::SeqCst);
    let error = with_current_executive_generation(&queued, holding, lease, clock, read_snapshot)
        .await
        .unwrap_err();
    assert_eq!(error_code(error), "EXECUTIVE_GENERATION_LEASE_CHANGED");
    sqlx::query(AssertSqlSafe(
        interruption_sql(&development_policy()).unwrap(),
    ))
    .bind(expired)
    .bind(expired)
    .execute(pool.raw())
    .await
    .unwrap();
    assert_eq!(job_state(pool).await, "running");
    assert!(
        claim_native(pool, "native-after-expiry", expired)
            .await
            .is_none()
    );
    assert_eq!(job_state(pool).await, "failed");

    let ledger: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM executive_generation_jobs WHERE id != 'legacy-queue-fixture'), \
             (SELECT count(*) FROM command_receipts WHERE operation='executive.generation.queue'), \
             (SELECT count(*) FROM audit_events WHERE action='executive.generation.queue'), \
             (SELECT count(*) FROM outbox_events WHERE event_type='executive.generation.queue')",
    )
    .fetch_one(pool.raw())
    .await
    .unwrap();
    assert_eq!(ledger, (1, 1, 1, 1));
}

fn development_policy() -> FeaturePredicateConfig {
    FeaturePredicateConfig {
        production: false,
        rollout_active_sql: String::new(),
        engineering_sql: None,
        engineering_modules: Vec::new(),
        release_modules: Vec::new(),
    }
}

fn error_code(error: PgTransactionError<BusinessError>) -> &'static str {
    match error {
        PgTransactionError::Business(error) => error.code,
        PgTransactionError::Persistence(error) => panic!("unexpected persistence error: {error:?}"),
    }
}

fn read_snapshot<'c>(
    _: &'c mut PgConnection,
    current: &'c AuthorizedWorkContext,
    dispatch: &'c ExecutiveGenerationDispatch,
) -> PgWorkFuture<'c, String, BusinessError> {
    Box::pin(async move {
        assert_eq!(current.user_id().as_str(), "fixture-a");
        assert_eq!(dispatch.job_id.as_str(), "queue-fixture-01");
        assert_eq!(dispatch.report_id.as_str(), "own-report");
        assert_eq!(dispatch.snapshot.version, 5);
        assert_eq!(
            dispatch.snapshot.selected_widget.as_deref(),
            Some("widget-1")
        );
        assert_eq!(dispatch.provider.model, "synthetic-model");
        Ok(dispatch.snapshot.question.clone())
    })
}

async fn job_state(pool: &DatabasePool) -> String {
    sqlx::query_scalar("SELECT state FROM executive_generation_jobs WHERE id='queue-fixture-01'")
        .fetch_one(pool.raw())
        .await
        .unwrap()
}

async fn claim_native(
    pool: &DatabasePool,
    token: &'static str,
    now: i64,
) -> Option<ExecutiveGenerationLease> {
    PgUnitOfWork::new(pool.clone())
        .run(TransactionOptions::default(), move |connection| {
            Box::pin(async move {
                PgExecutiveGeneration::new(connection)
                    .claim_native(
                        &development_policy(),
                        CompanyId::new("company")?,
                        RecordId::new(token)?,
                        now,
                    )
                    .await
            })
        })
        .await
        .unwrap()
}

async fn prove_live_lease(
    pool: &DatabasePool,
    queued: &PgQueuedWorkAuthorizer,
    holding: &HoldingId,
    clock: Arc<account::fixture::MutableClock>,
) -> ExecutiveGenerationLease {
    let now = clock.now().get();
    sqlx::query(
        "INSERT INTO executive_generation_jobs(id,report_id,company_id,user_id,assignment_id,scope_key,question, \
         input_json,actor_json,provider_json,state,created_at,updated_at) \
         SELECT 'legacy-queue-fixture',report_id,company_id,user_id,assignment_id,scope_key,question, \
         input_json,'{\"userId\":\"fixture-a\",\"authority\":{\"revision\":7}}',provider_json,'queued',$1,$1 \
         FROM executive_generation_jobs WHERE id='queue-fixture-01'",
    ).bind(now + 1).execute(pool.raw()).await.unwrap();
    let legacy: String = sqlx::query_scalar(AssertSqlSafe(
        lease_claim_sql(&development_policy()).unwrap(),
    ))
    .bind("legacy-lease")
    .bind(now + 120_000)
    .bind(now)
    .fetch_one(pool.raw())
    .await
    .unwrap();
    assert_eq!(legacy, "legacy-queue-fixture");
    assert_eq!(job_state(pool).await, "queued");

    // Make the legacy row the oldest queued job. Rust still selects its own row.
    sqlx::query("UPDATE executive_generation_jobs SET state='queued',created_at=0 WHERE id='legacy-queue-fixture'")
        .execute(pool.raw()).await.unwrap();
    let lease = claim_native(pool, "current-native-lease", now)
        .await
        .unwrap();
    assert_eq!(lease.job_id.as_str(), "queue-fixture-01");
    let replay = claim_native(pool, "current-native-lease", now + 1)
        .await
        .unwrap();
    assert_eq!(replay.job_id, lease.job_id);
    assert!(
        claim_native(pool, "second-native-lease", now)
            .await
            .is_none()
    );

    for invalid in [
        ExecutiveGenerationLease {
            token: RecordId::new("different-token").unwrap(),
            ..lease.clone()
        },
        ExecutiveGenerationLease {
            company_id: CompanyId::new("elsewhere").unwrap(),
            ..lease.clone()
        },
        ExecutiveGenerationLease {
            job_id: RecordId::new("legacy-queue-fixture").unwrap(),
            ..lease.clone()
        },
    ] {
        let error = with_current_executive_generation(
            queued,
            holding.clone(),
            invalid,
            clock.clone(),
            read_snapshot,
        )
        .await
        .unwrap_err();
        assert_eq!(error_code(error), "EXECUTIVE_GENERATION_LEASE_CHANGED");
    }
    let foreign_holding = with_current_executive_generation(
        queued,
        HoldingId::new("h002").unwrap(),
        lease.clone(),
        clock.clone(),
        read_snapshot,
    )
    .await
    .unwrap_err();
    assert_eq!(
        error_code(foreign_holding),
        "EXECUTIVE_GENERATION_SOURCE_CHANGED"
    );
    for _ in 0..2 {
        let question = with_current_executive_generation(
            queued,
            holding.clone(),
            lease.clone(),
            clock.clone(),
            read_snapshot,
        )
        .await
        .unwrap();
        assert_eq!(question, "Summarize completed Learning");
    }
    let error = with_current_executive_generation(
        queued, holding.clone(), lease.clone(), clock.clone(), |connection, _, _| Box::pin(async move {
            sqlx::query("UPDATE executive_generation_jobs SET lease_token='replaced-lease' WHERE id='queue-fixture-01'")
                .execute(connection).await?;
            Ok(())
        }),
    ).await.unwrap_err();
    assert_eq!(error_code(error), "EXECUTIVE_GENERATION_LEASE_CHANGED");
    with_current_executive_generation(
        queued,
        holding.clone(),
        lease.clone(),
        clock.clone(),
        read_snapshot,
    )
    .await
    .unwrap();

    sqlx::query("UPDATE executive_reports SET version=6 WHERE id='own-report'")
        .execute(pool.raw())
        .await
        .unwrap();
    let error = with_current_executive_generation(
        queued,
        holding.clone(),
        lease.clone(),
        clock,
        read_snapshot,
    )
    .await
    .unwrap_err();
    assert_eq!(error_code(error), "REPORT_CHANGED");
    lease
}
