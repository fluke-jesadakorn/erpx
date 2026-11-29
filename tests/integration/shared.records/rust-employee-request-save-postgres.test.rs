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
use erpx_platform_composition::records_command::ActEmployeeRequestInput;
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
    sqlx::query("INSERT INTO iam_role_revisions(company_id,role_id,revision,permissions_json,grantable_json,scopes_json,created_by,created_at) VALUES('*','custom_records_writer',1,'[\"records.read\"]','[]','[\"holding\",\"branch\",\"department\"]','synthetic-fixture',0) ON CONFLICT DO NOTHING").execute(pool.raw()).await.unwrap();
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

#[tokio::test]
async fn acts_on_simple_request_actions_with_events_and_notifications() {
    review::account::with_system(|system| async move {
        let (p, service) = setup(system).await;
        let pool = &p.system.holdings[0];
        sqlx::query("INSERT INTO service_teams(id,company_id,name,active,version,configuration_json,created_by,created_at,updated_at) VALUES('team-1','company','IT',1,1,'{}','fixture-a',0,0)").execute(pool.raw()).await.unwrap();
        sqlx::query("INSERT INTO service_team_members(company_id,team_id,user_id,responsibility) VALUES('company','team-1','fixture-a','lead')").execute(pool.raw()).await.unwrap();
        sqlx::query("INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES('assignment-other','other-user','custom_records_writer','[\"support\"]','company',NULL,0,4102444800000,NULL,1,'holding',NULL,NULL,'manual',NULL)").execute(pool.raw()).await.unwrap();
        let seed = |id: &str, state: &str, team: Option<&str>, assignee: Option<&str>, requester: &str| {
            "INSERT INTO employee_requests(id,company_id,kind,category,title,description,location,impact,items_json,currency,state,team_id,assignee_user_id,requester_user_id,created_by,version,evidence_version,created_at,updated_at) VALUES('{id}','company','service','it','Native action','Need help','Office','normal','[]','','{state}',{team},{assignee},'{requester}','{requester}',1,1,0,0)"
                .replace("{id}", id)
                .replace("{state}", state)
                .replace("{requester}", requester)
                .replace("{team}", team.map(|value| format!("'{value}'")).as_deref().unwrap_or("NULL"))
                .replace("{assignee}", assignee.map(|value| format!("'{value}'")).as_deref().unwrap_or("NULL"))
        };
        for (id, state, team, assignee, requester) in [
            ("request-start", "queued", Some("team-1"), Some("fixture-a"), "fixture-a"),
            ("request-ask", "in_progress", Some("team-1"), Some("fixture-a"), "other-user"),
            ("request-reply", "waiting_requester", Some("team-1"), Some("fixture-a"), "fixture-a"),
            ("request-comment", "in_progress", Some("team-1"), Some("fixture-a"), "other-user"),
            ("request-foreign", "draft", None, None, "other-user"),
        ] {
            sqlx::query(sqlx::AssertSqlSafe(seed(id, state, team, assignee, requester)))
                .execute(pool.raw())
                .await
                .unwrap();
        }
        let act = |id: &str, action: &str, note: &str, version: i64, command: &str| {
            let clock = p.system.scenario.clock.clone();
            let _ = clock;
            service.act_employee_request_with_context(
                "acme.example.test",
                p.maker.clone(),
                {
                    let selection = p.maker_selection.clone();
                    move || Ok(selection)
                },
                id.to_owned(),
                ActEmployeeRequestInput {
                    action: action.into(),
                    expected_version: version,
                    note: note.into(),
                    asset_reference: String::new(),
                },
                key(command),
            )
        };
        let started = act("request-start", "start", "", 1, "act:start-1").await.unwrap();
        assert_eq!(started.0.as_str(), json!({"id": "request-start", "version": 2, "state": "in_progress"}).to_string());
        let asked = act("request-ask", "ask", "Which drive?", 1, "act:ask-1").await.unwrap();
        assert_eq!(asked.0.as_str(), json!({"id": "request-ask", "version": 2, "state": "waiting_requester"}).to_string());
        let replied = act("request-reply", "reply", "The finance share", 1, "act:reply-1").await.unwrap();
        assert_eq!(replied.0.as_str(), json!({"id": "request-reply", "version": 2, "state": "in_progress"}).to_string());
        let commented = act("request-comment", "comment", "Waiting on IT", 1, "act:comment-1").await.unwrap();
        assert_eq!(commented.0.as_str(), json!({"id": "request-comment", "version": 2, "state": "in_progress"}).to_string());
        let events: i64 = sqlx::query_scalar("SELECT count(*) FROM employee_request_events WHERE request_id LIKE 'request-%' AND action IN ('start','ask','reply','comment')").fetch_one(pool.raw()).await.unwrap();
        assert_eq!(events, 4);
        let notices: i64 = sqlx::query_scalar("SELECT count(*) FROM staff_notifications WHERE record_id='request-ask' AND user_id='other-user'").fetch_one(pool.raw()).await.unwrap();
        assert_eq!(notices, 1);
        let denied = act("request-foreign", "cancel", "", 1, "act:forbidden-1").await.unwrap_err();
        assert_eq!(business(denied).kind, erpx_platform_shared_server::public::FailureKind::Forbidden);
        let stale = act("request-start", "start", "", 1, "act:stale-1").await.unwrap_err();
        assert_eq!(business(stale).code, "VERSION_CONFLICT");
    })
    .await;
}
