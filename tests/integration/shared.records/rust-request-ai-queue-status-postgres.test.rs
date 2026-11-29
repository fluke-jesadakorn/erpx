//! Native Records request-AI queue/status parity on the disposable Holding
//! database with current Account/IAM authority and the deterministic AI double.
//!
//! The lead must register this file as a `[[test]]` target in
//! `platform/composition/Cargo.toml` (registration is deliberately outside
//! this worker's edit scope).
#![allow(dead_code)]
#[path = "../../support/finance/review-composition.rs"]
mod review;

use erpx_platform_composition::records_request_ai::{
    QueueRequestAiInput, RequestAiConfiguration, RequestAiService,
};
use erpx_platform_composition::records_request_ai_provider::RequestAiProviderConfig;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{CommandKey, CompanyId, HoldingId};
use serde_json::json;

fn business(error: PgTransactionError<erpx_platform_shared_server::public::BusinessError>) -> erpx_platform_shared_server::public::BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        other => panic!("expected an owner business failure, got {other:?}"),
    }
}

fn simulation_config() -> RequestAiProviderConfig {
    RequestAiProviderConfig {
        mode: erpx_platform_composition::records_request_ai_provider::RequestAiProviderMode::Simulation,
    }
}

#[tokio::test]
async fn queues_and_reads_request_ai_status_with_the_retained_wire_shape() {
    review::account::with_system(|system| async move {
        let p = review::setup_without_finance_references(system).await;
        let pool = &p.system.holdings[0];
        sqlx::query("INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES('*','custom_records_writer','Synthetic Records writer',false,1,'active') ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
        sqlx::query("INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES('*','custom_records_writer',1,'[\"records.read\"]','[]','[\"holding\"]','synthetic-fixture',0) ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
        sqlx::query("UPDATE assignments SET role='custom_records_writer',modules_json='[\"support\"]',valid_from=0,valid_until=4102444800000,revoked_at=NULL WHERE user_id='fixture-a' AND company_id='company'").execute(pool.raw()).await.unwrap();
        sqlx::query("INSERT INTO employee_requests(id,company_id,kind,category,title,description,location,impact,items_json,currency,state,requester_user_id,created_by,version,evidence_version,created_at,updated_at) VALUES('request-ai-parity','company','service','it','Shared drive','Need access to the shared drive','Office','normal','[]','','draft','fixture-a','fixture-a',1,1,0,0)").execute(pool.raw()).await.unwrap();

        let simulation = simulation_config();
        let service = RequestAiService::new(
            p.authorizer.clone(),
            RequestAiConfiguration::new(
                HoldingId::new("h001").unwrap(),
                CompanyId::new("company").unwrap(),
                "riverside-lantern".into(),
            ),
            p.system.scenario.clock.clone(),
        )
        .with_provider_config(simulation.clone());
        let provider_json = simulation.snapshot_json("company").unwrap();

        let (data, context, view) = service
            .queue_request_ai_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                "request-ai-parity".into(),
                QueueRequestAiInput {
                    expected_version: 1,
                    retry: false,
                },
                CommandKey::new("ai:queue-1").unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(
            data,
            json!({"id": "request-ai-parity", "proposalId": "request-ai-ai:queue-1", "state": "queued"})
        );
        assert_eq!(data, view);
        assert_eq!(context["userId"], "fixture-a");

        let row: (String, String, i64, String, String) = sqlx::query_as(
            "SELECT id,state,source_version,provider_json,actor_json FROM request_ai_proposals WHERE id=$1",
        )
        .bind("request-ai-ai:queue-1")
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(row.0, "request-ai-ai:queue-1");
        assert_eq!(row.1, "queued");
        assert_eq!(row.2, 1);
        assert_eq!(row.3, provider_json);
        let actor: serde_json::Value = serde_json::from_str(&row.4).unwrap();
        assert_eq!(actor["userId"], "fixture-a");
        assert_eq!(actor["assignmentId"], "finance-fixture-a");

        let (status, _) = service
            .request_ai_status_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                "request-ai-parity".into(),
            )
            .await
            .unwrap();
        assert_eq!(
            status,
            json!({
                "allowed": true,
                "unavailable": null,
                "state": "queued",
                "proposalId": "request-ai-ai:queue-1",
                "sourceVersion": 1,
                "error": null,
                "result": null,
            })
        );

        // Exact replay returns the receipt result without a second proposal.
        let replay = service
            .queue_request_ai_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                "request-ai-parity".into(),
                QueueRequestAiInput {
                    expected_version: 1,
                    retry: false,
                },
                CommandKey::new("ai:queue-1").unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(replay.0, data);
        let proposals: i64 =
            sqlx::query_scalar("SELECT count(*) FROM request_ai_proposals WHERE request_id='request-ai-parity'")
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(proposals, 1);
        let receipts: i64 = sqlx::query_scalar("SELECT count(*) FROM command_receipts WHERE command_id='ai:queue-1'")
            .fetch_one(pool.raw())
            .await
            .unwrap();
        assert_eq!(receipts, 1);

        // A ready proposal with a valid result is projected back to the UI.
        let result = json!({
            "title": "Review draft: Shared drive",
            "description": "Need access to the shared drive",
            "category": null,
            "summary": "Simulation-only draft based on the saved request. A person must review and confirm it.",
            "sources": ["request"],
        })
        .to_string();
        sqlx::query("UPDATE request_ai_proposals SET state='ready',result_json=$1 WHERE id=$2")
            .bind(result)
            .bind("request-ai-ai:queue-1")
            .execute(pool.raw())
            .await
            .unwrap();
        let (ready, _) = service
            .request_ai_status_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                "request-ai-parity".into(),
            )
            .await
            .unwrap();
        assert_eq!(ready["state"], "ready");
        assert_eq!(ready["result"], json!({
            "title": "Review draft: Shared drive",
            "description": "Need access to the shared drive",
            "category": null,
            "summary": "Simulation-only draft based on the saved request. A person must review and confirm it.",
            "sources": ["request"],
        }));
    })
    .await;
}

#[tokio::test]
async fn a_stale_version_and_a_short_description_are_business_errors() {
    review::account::with_system(|system| async move {
        let p = review::setup_without_finance_references(system).await;
        let pool = &p.system.holdings[0];
        sqlx::query("INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES('*','custom_records_writer','Synthetic Records writer',false,1,'active') ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
        sqlx::query("INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES('*','custom_records_writer',1,'[\"records.read\"]','[]','[\"holding\"]','synthetic-fixture',0) ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
        sqlx::query("UPDATE assignments SET role='custom_records_writer',modules_json='[\"support\"]',valid_from=0,valid_until=4102444800000,revoked_at=NULL WHERE user_id='fixture-a' AND company_id='company'").execute(pool.raw()).await.unwrap();
        sqlx::query("INSERT INTO employee_requests(id,company_id,kind,category,title,description,location,impact,items_json,currency,state,requester_user_id,created_by,version,evidence_version,created_at,updated_at) VALUES('request-ai-short','company','service','it','Short','no','Office','normal','[]','','draft','fixture-a','fixture-a',1,1,0,0)").execute(pool.raw()).await.unwrap();
        let service = RequestAiService::new(
            p.authorizer.clone(),
            RequestAiConfiguration::new(
                HoldingId::new("h001").unwrap(),
                CompanyId::new("company").unwrap(),
                "riverside-lantern".into(),
            ),
            p.system.scenario.clock.clone(),
        )
        .with_provider_config(simulation_config());
        let queue = |version: i64, key: &str| {
            service.queue_request_ai_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                "request-ai-short".into(),
                QueueRequestAiInput {
                    expected_version: version,
                    retry: false,
                },
                CommandKey::new(key).unwrap(),
            )
        };
        assert_eq!(
            business(queue(1, "ai:short").await.unwrap_err()).code,
            "REQUEST_TEXT_REQUIRED"
        );
        assert_eq!(
            business(queue(2, "ai:stale").await.unwrap_err()).code,
            "VERSION_CONFLICT"
        );
    })
    .await;
}
