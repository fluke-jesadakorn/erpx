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
    HoldingWorkAuthorizer, QueuedWorkBinding,
};
use erpx_platform_composition::{
    executive_generation::{ExecutiveGenerationTarget, executive_generation_router},
    finance_journal_detail_http::FinanceJournalReadScopeHeaders,
};
use erpx_platform_shared_server::public::{Clock, CompanyId, HoldingId};
use serde_json::{Value, json};
use std::sync::Arc;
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
        holding,
        company: CompanyId::new("company").unwrap(),
        policy: Arc::new(policy),
        scopes: Arc::new(FinanceJournalReadScopeHeaders),
        authorizer: Arc::new(authorizer),
        clock,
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
    let (revision, raw, provider, job_state): (String, String, String, String) = sqlx::query_as(
            "SELECT input_json,actor_json,provider_json,state FROM executive_generation_jobs WHERE id='queue-fixture-01'",
        ).fetch_one(pool.raw()).await.unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&revision).unwrap()["version"],
        5
    );
    assert_eq!(job_state, "queued");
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

    let ledger: (i64, i64, i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM executive_generation_jobs), \
             (SELECT count(*) FROM command_receipts WHERE operation='executive.generation.queue'), \
             (SELECT count(*) FROM audit_events WHERE action='executive.generation.queue'), \
             (SELECT count(*) FROM outbox_events WHERE event_type='executive.generation.queue')",
    )
    .fetch_one(pool.raw())
    .await
    .unwrap();
    assert_eq!(ledger, (1, 1, 1, 1));
}
