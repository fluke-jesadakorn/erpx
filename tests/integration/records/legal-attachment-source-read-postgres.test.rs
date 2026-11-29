//! PostgreSQL integration test for the native Records command-plan read
//! `records_rd_legal_request_source_image`.
//!
//! The owner HTTP router plans the exact allow-listed statement, which is then
//! executed on the same freshly opened serializable transaction as the fixture
//! rows. The returned `image` must contain the request, its time-ordered events,
//! company-scoped children and approvals with id-ordered steps and decisions,
//! and must exclude foreign-company rows. Nothing commits.
//!
//! The planned Rust literal's SHA-256 is asserted byte-for-byte by
//! `tests/unit/records/native-records-read.test.ts`; `sha2` is not a dev
//! dependency of this crate, so the checksum is not recomputed here.
#![allow(dead_code)]
#[path = "../../support/rust-postgres.rs"]
mod fixture;

use erpx_platform_runtime_server::public::http_support::{serde_json, serve};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, MigrationTrack, load_migrations, migrate_database,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use erpx_records_server::public::record_registry_http::{
    RecordsRegistryHttpBackend, RecordsRegistryHttpFuture, RecordsRegistryHttpRequest,
    RecordsRegistryHttpResponse, RecordsRegistryHttpTarget, records_registry_http_router,
};
use sqlx::{AssertSqlSafe, Connection, Row};
use std::sync::Arc;

const ID: &str = "req-main";
const COMPANY: &str = "company";

/// The read-plan path never calls an owner backend.
struct Noop;

impl RecordsRegistryHttpBackend for Noop {
    fn execute<'a>(
        &'a self,
        _: RecordsRegistryHttpRequest<'a>,
    ) -> RecordsRegistryHttpFuture<'a, RecordsRegistryHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::NotFound,
                "NOT_FOUND",
                "Not found.",
            ))
        })
    }
}

/// The owner statement uses `?` binds; translate them to Postgres positional binds.
fn pg(sql: &str) -> String {
    let mut out = String::new();
    let mut chunks = sql.split('?');
    if let Some(first) = chunks.next() {
        out.push_str(first);
        for (index, chunk) in chunks.enumerate() {
            out.push_str(&format!("${}", index + 1));
            out.push_str(chunk);
        }
    }
    out
}

async fn http(addr: std::net::SocketAddr, raw: String) -> (u16, serde_json::Value) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream.write_all(raw.as_bytes()).await.unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await.unwrap();
    let text = String::from_utf8_lossy(&bytes);
    let status = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .unwrap();
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
    (
        status,
        serde_json::from_str(body).unwrap_or(serde_json::Value::Null),
    )
}

/// Ask the real owner router for the command plan of the source-image read.
async fn plan() -> serde_json::Value {
    let router = records_registry_http_router(vec![RecordsRegistryHttpTarget {
        host: "ezze.example.test".into(),
        holding_slug: "ezze".into(),
        origin: "https://ezze.example.test".into(),
        backend: Arc::new(Noop),
    }])
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let _ = serve(listener, router).await;
    });
    let body = format!(
        r#"{{"kind":"records_rd_legal_request_source_image","values":["{ID}","{COMPANY}"]}}"#
    );
    let raw = format!(
        "POST /api/v1/holdings/ezze/records/command-plan HTTP/1.1\r\nHost: ezze.example.test\r\nOrigin: https://ezze.example.test\r\nCookie: erpx=session\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let (status, response) = http(addr, raw).await;
    server.abort();
    assert_eq!(status, 200, "command-plan must be planned by the owner");
    response
}

async fn setup(pool: &DatabasePool) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
    let files = load_migrations(root, MigrationTrack::HoldingWrite)
        .await
        .unwrap();
    migrate_database(pool, MigrationTrack::HoldingWrite, &files)
        .await
        .unwrap();
}

#[tokio::test]
async fn planned_source_image_reads_one_snapshot_without_foreign_rows() {
    if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
        eprintln!("skipping Records source-image read: ERPX_TEST_ADMIN_URL absent");
        return;
    }
    fixture::with_database(1, |pool| async move {
        setup(&pool).await;
        let mut connection = pool.raw().acquire().await.unwrap();
        let mut tx = connection
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
            .await
            .unwrap();

        // Every fixture row lives in this one uncommitted unit; the planned read
        // must observe it all in the same snapshot.
        sqlx::raw_sql(
            "INSERT INTO employee_requests(id,company_id,kind,category,title,description,requester_user_id,created_by,parent_request_id,state,created_at,updated_at,version) VALUES \
             ('req-main','company','service','legal','Source request','main','maker','maker',NULL,'awaiting_approval',100,200,2),\
             ('req-child','company','purchase','legal','Child request','child','maker','maker','req-main','draft',110,210,1),\
             ('req-foreign','foreign','service','legal','Foreign request','foreign','maker','maker',NULL,'draft',120,220,1);\
             INSERT INTO employee_request_events(id,company_id,request_id,request_version,action,actor_id,note,created_at) VALUES \
             ('evt-2','company','req-main',2,'approve','reviewer','second',200),\
             ('evt-1','company','req-main',1,'submit','maker','first',100),\
             ('evt-foreign','foreign','req-foreign',1,'submit','maker','foreign',50);\
             INSERT INTO approval_instances(id,company_id,record_type,record_id,phase,cycle,requester_user_id,state,created_at,updated_at) VALUES \
             ('appr-2','company','task','req-main','request',2,'maker','approved',150,250),\
             ('appr-1','company','task','req-main','request',1,'maker','pending',120,220),\
             ('appr-foreign','foreign','task','req-foreign','request',1,'maker','pending',130,230);\
             INSERT INTO approval_steps(id,instance_id,ordinal,approver_user_id,authority,state) VALUES \
             ('step-2','appr-1',2,'reviewer','named','pending'),\
             ('step-1','appr-1',1,'maker','named','approved'),\
             ('step-3','appr-2',1,'reviewer','named','approved');\
             INSERT INTO approval_decisions(id,instance_id,action,actor_user_id,reason,reviewed_version,command_id,created_at) VALUES \
             ('dec-2','appr-1','approve','reviewer','approved',2,'cmd-2',210),\
             ('dec-1','appr-1','initialize','maker','started',1,'cmd-1',110);",
        )
        .execute(&mut *tx)
        .await
        .unwrap();

        let planned = plan().await;
        let statements = planned["data"]["statements"].as_array().expect("statements");
        assert_eq!(statements.len(), 1, "exactly one planned statement");
        let statement = &statements[0];
        let sql = statement["sql"].as_str().expect("planned sql");
        let values = statement["values"].as_array().expect("planned values");
        assert_eq!(values.len(), 2, "exact [id, company_id] bind count");
        assert_eq!(values[0], serde_json::json!(ID));
        assert_eq!(values[1], serde_json::json!(COMPANY));
        assert!(sql.starts_with("SELECT "), "read-only statement");
        assert!(!sql.contains(';'), "one statement only");
        assert_eq!(sql.matches('?').count(), 2, "two SQL binds");

        let row = sqlx::query(AssertSqlSafe(pg(sql)))
            .bind(ID)
            .bind(COMPANY)
            .fetch_one(&mut *tx)
            .await
            .unwrap();
        let image: serde_json::Value =
            serde_json::from_str(&row.get::<String, _>("image")).expect("image JSON");

        assert_eq!(image["request"]["id"], serde_json::json!(ID));
        assert_eq!(image["request"]["company_id"], serde_json::json!(COMPANY));

        let events = image["events"].as_array().expect("events");
        assert_eq!(events.len(), 2, "events ordered by created_at,id");
        assert_eq!(events[0]["id"], serde_json::json!("evt-1"));
        assert_eq!(events[1]["id"], serde_json::json!("evt-2"));

        let children = image["children"].as_array().expect("children");
        assert_eq!(children.len(), 1, "children ordered by id, company scoped");
        assert_eq!(children[0]["id"], serde_json::json!("req-child"));

        let approvals = image["approvals"].as_array().expect("approvals");
        assert_eq!(approvals.len(), 2, "approvals ordered by id, company scoped");
        assert_eq!(approvals[0]["instance"]["id"], serde_json::json!("appr-1"));
        assert_eq!(approvals[1]["instance"]["id"], serde_json::json!("appr-2"));

        // A whole foreign-company request tree was inserted; none of it leaked.
        assert!(
            !image.to_string().contains("foreign"),
            "foreign-company rows must be excluded"
        );

        let steps = approvals[0]["steps"].as_array().expect("steps");
        assert_eq!(steps.len(), 2, "steps ordered by id");
        assert_eq!(steps[0]["id"], serde_json::json!("step-1"));
        assert_eq!(steps[1]["id"], serde_json::json!("step-2"));

        let decisions = approvals[0]["decisions"].as_array().expect("decisions");
        assert_eq!(decisions.len(), 2, "decisions ordered by id");
        assert_eq!(decisions[0]["id"], serde_json::json!("dec-1"));
        assert_eq!(decisions[1]["id"], serde_json::json!("dec-2"));

        tx.rollback().await.unwrap();
    })
    .await;
}
