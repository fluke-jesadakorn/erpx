//! Native Records employee-request draft save through the Workflow ledger on a
//! disposable Holding database with current Account/IAM authority.
#![allow(dead_code)]
#[path = "../../support/finance/review-composition.rs"]
mod review;

use erpx_platform_composition::records::{RecordsConfiguration, RecordsService};
use erpx_platform_composition::records_command::RecordsCommandService;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, Clock, CommandKey, CompanyId, HoldingId};
use erpx_records_server::public::employee_request_save::SaveEmployeeRequestInput;
use serde_json::json;
use std::sync::Arc;

#[derive(Clone)]
struct TestClock(Arc<review::account::fixture::MutableClock>);

impl Clock for TestClock {
    fn now(&self) -> erpx_platform_shared_server::public::TimestampMillis {
        self.0.now()
    }
}

fn key(value: &str) -> CommandKey {
    CommandKey::new(value).unwrap()
}

fn service_input(title: &str) -> SaveEmployeeRequestInput {
    SaveEmployeeRequestInput {
        kind: "service".into(),
        category: "it".into(),
        title: title.into(),
        description: "Need access to the shared drive".into(),
        location: "Head office".into(),
        impact: "normal".into(),
        branch_id: None,
        department_id: None,
        needed_date: String::new(),
        currency: String::new(),
        items: vec![],
        parent_request_id: None,
        expected_version: 1,
    }
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        other => panic!("expected an owner business failure, got {other:?}"),
    }
}

async fn setup(
    system: review::account::System,
) -> (review::Prepared, RecordsCommandService<TestClock>) {
    let p = review::setup_without_finance_references(system).await;
    let pool = &p.system.holdings[0];
    let now = p.system.scenario.clock.now().get();
    let _ = now;
    sqlx::query("INSERT INTO iam_roles(company_id,id,name,built_in,published_revision,status) VALUES('*','custom_records_writer','Synthetic Records writer',false,1,'active') ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
    sqlx::query("INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES('*','custom_records_writer',1,'[\"records.read\",\"records.write\",\"module.support.read\"]','[]','[\"holding\",\"branch\",\"department\"]','synthetic-fixture',0) ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
    sqlx::query("UPDATE assignments SET role='custom_records_writer',modules_json='[\"support\"]',valid_from=0,valid_until=4102444800000,revoked_at=NULL WHERE user_id='fixture-a' AND company_id='company'").execute(pool.raw()).await.unwrap();
    let clock = Arc::new(TestClock(p.system.scenario.clock.clone()));
    let service = RecordsCommandService::new(
        p.authorizer.clone(),
        RecordsConfiguration::new(
            HoldingId::new("h001").unwrap(),
            CompanyId::new("company").unwrap(),
        ),
        clock,
    );
    (p, service)
}

#[tokio::test]
async fn saves_and_edits_one_request_with_receipt_audit_outbox_and_replay() {
    review::account::with_system(|system| async move {
        let (p, service) = setup(system).await;
        let pool = &p.system.holdings[0];
        let created = service
            .save_employee_request_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                None,
                service_input("  Shared drive access  "),
                key("request:create-1"),
            )
            .await
            .unwrap();
        let id = format!("request-request:create-1");
        assert_eq!(
            created.0.as_str(),
            json!({"id": id, "version": 1, "state": "draft"}).to_string()
        );
        let row: (String, String, String, String, i64, String, String) = sqlx::query_as(
            "SELECT title,description,location,state,version,category,requester_user_id \
             FROM employee_requests WHERE id=$1 AND company_id='company'",
        )
        .bind(&id)
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(
            row,
            (
                "Shared drive access".into(),
                "Need access to the shared drive".into(),
                "Head office".into(),
                "draft".into(),
                1,
                "it".into(),
                "fixture-a".into()
            )
        );
        let events: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM employee_request_events WHERE request_id=$1 AND action='create'",
        )
        .bind(&id)
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(events, 1);
        for table in ["command_receipts", "audit_events", "outbox_events"] {
            let sql = format!("SELECT count(*) FROM {table} WHERE command_id='request:create-1'");
            let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .fetch_one(pool.raw())
                .await
                .unwrap();
            assert_eq!(count, 1, "{table}");
        }
        // Exact replay returns the same receipt and writes no second row/event.
        let replay = service
            .save_employee_request_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                None,
                service_input("  Shared drive access  "),
                key("request:create-1"),
            )
            .await
            .unwrap();
        assert_eq!(replay.0.as_str(), created.0.as_str());
        let events: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM employee_request_events WHERE request_id=$1",
        )
        .bind(&id)
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(events, 1);

        let edited = service
            .save_employee_request_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                Some(id.clone()),
                SaveEmployeeRequestInput {
                    title: "Shared drive access and printer".into(),
                    description: "Need both before Monday".into(),
                    ..service_input("")
                },
                key("request:edit-1"),
            )
            .await
            .unwrap();
        assert_eq!(
            edited.0.as_str(),
            json!({"id": id, "version": 2, "state": "draft"}).to_string()
        );
        let events: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM employee_request_events WHERE request_id=$1 AND action='edit'",
        )
        .bind(&id)
        .fetch_one(pool.raw())
        .await
        .unwrap();
        assert_eq!(events, 1);
        // A stale edit is rejected before any write.
        let stale = service
            .save_employee_request_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                Some(id.clone()),
                service_input("Stale edit"),
                key("request:edit-stale"),
            )
            .await
            .unwrap_err();
        assert_eq!(business(stale).code, "VERSION_CONFLICT");
        let version: i64 =
            sqlx::query_scalar("SELECT version FROM employee_requests WHERE id=$1")
                .bind(&id)
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(version, 2);
    })
    .await;
}

#[tokio::test]
async fn rejects_non_owner_edit_and_missing_membership() {
    review::account::with_system(|system| async move {
        let (p, service) = setup(system).await;
        let pool = &p.system.holdings[0];
        let id = format!("request-request:create-3");
        service
            .save_employee_request_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                None,
                service_input("Owner request"),
                key("request:create-3"),
            )
            .await
            .unwrap();
        let denied = service
            .save_employee_request_with_context(
                "acme.example.test",
                p.reviewer.clone(),
                {
                    let selection = p.reviewer_selection.clone();
                    move || Ok(selection)
                },
                Some(id.clone()),
                SaveEmployeeRequestInput {
                    title: "Hijack".into(),
                    ..service_input("")
                },
                key("request:edit-denied"),
            )
            .await
            .unwrap_err();
        assert_eq!(business(denied).kind, erpx_platform_shared_server::public::FailureKind::Forbidden);
        let title: String =
            sqlx::query_scalar("SELECT title FROM employee_requests WHERE id=$1")
                .bind(&id)
                .fetch_one(pool.raw())
                .await
                .unwrap();
        assert_eq!(title, "Owner request");
    })
    .await;
}
