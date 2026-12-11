//! Native system-evidence bind: application orchestration parity with the
//! retained TypeScript `createSystemEvidenceApplication`, plus the owner
//! router's target/origin/key/body/error mapping over a real socket.
#![allow(dead_code)]

use erpx_platform_administration_server::public::native_system_evidence::*;
use erpx_platform_shared_server::public::FailureKind;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const NOW: i64 = 1_700_000_100_000;

fn actor(permissions: &[&str]) -> SystemEvidenceActor {
    SystemEvidenceActor {
        company_id: "company-001".into(),
        permissions: permissions.iter().map(|value| (*value).to_owned()).collect(),
        fresh_until: Some(NOW + 60_000),
    }
}

#[derive(Default)]
struct FakePorts {
    locked: Option<(i64, String)>,
    calls: Mutex<Vec<String>>,
    prepared: Mutex<Vec<(String, String, i64)>>,
    advanced_now: Mutex<Vec<Option<i64>>>,
}

impl FakePorts {
    fn found(version: i64) -> Self {
        Self {
            locked: Some((version, "pending".into())),
            ..Self::default()
        }
    }
    fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }
}

impl SystemEvidencePorts for FakePorts {
    fn authorize_company_with_mfa<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        now: i64,
    ) -> SystemEvidenceFuture<'a, ()> {
        self.calls.lock().unwrap().push("mfa".into());
        Box::pin(async move { authorize_company_with_mfa(actor, now) })
    }
    fn authorize_permission<'a>(
        &'a mut self,
        actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
    ) -> SystemEvidenceFuture<'a, ()> {
        self.calls.lock().unwrap().push("permission".into());
        Box::pin(async move { authorize_permission(actor, target) })
    }
    fn lock_target<'a>(
        &'a mut self,
        _actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        _id: &'a str,
    ) -> SystemEvidenceFuture<'a, Option<(i64, String)>> {
        self.calls.lock().unwrap().push(format!("lock:{target:?}"));
        Box::pin(async move { Ok(self.locked.clone()) })
    }
    fn prepare<'a>(
        &'a mut self,
        _actor: &'a SystemEvidenceActor,
        _target: SystemEvidenceTarget,
        _id: &'a str,
        _input: &'a SystemEvidenceInput,
        version: i64,
        purpose: &'a str,
        binding_id: &'a str,
    ) -> SystemEvidenceFuture<'a, Value> {
        self.calls.lock().unwrap().push("prepare".into());
        self.prepared
            .lock()
            .unwrap()
            .push((purpose.to_owned(), binding_id.to_owned(), version));
        Box::pin(async move { Ok(json!([{"linkId": "link-1"}])) })
    }
    fn commit_prepared<'a>(&'a mut self) -> SystemEvidenceFuture<'a, ()> {
        self.calls.lock().unwrap().push("commit".into());
        Box::pin(async move { Ok(()) })
    }
    fn advance_target<'a>(
        &'a mut self,
        _actor: &'a SystemEvidenceActor,
        target: SystemEvidenceTarget,
        _id: &'a str,
        now: Option<i64>,
    ) -> SystemEvidenceFuture<'a, ()> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("advance:{target:?}"));
        self.advanced_now.lock().unwrap().push(now);
        Box::pin(async move { Ok(()) })
    }
}

fn raw_input() -> Value {
    json!({
        "expectedVersion": 3,
        "attachmentSetIds": ["set-1", "set-2"],
        "reason": "Sanitized evidence attached."
    })
}

#[tokio::test]
async fn bind_advances_after_prepare_with_retained_binding_id_and_purpose() {
    let mut ports = FakePorts::found(3);
    let result = bind_system_evidence(
        &mut ports,
        &actor(&["iam.directory.apply"]),
        SystemEvidenceTarget::PeopleProvisionOperation,
        "operation-1",
        &raw_input(),
        NOW,
    )
    .await
    .unwrap();
    assert_eq!(result["id"], "operation-1");
    assert_eq!(result["version"], 4);
    assert_eq!(result["status"], "pending");
    assert_eq!(result["manifest"][0]["linkId"], "link-1");
    assert_eq!(
        ports.calls(),
        vec![
            "mfa",
            "permission",
            "lock:PeopleProvisionOperation",
            "prepare",
            "commit",
            "advance:PeopleProvisionOperation"
        ]
    );
    assert_eq!(
        *ports.prepared.lock().unwrap(),
        vec![(
            "sanitized_provisioning_evidence".to_owned(),
            "operation-1:evidence:4".to_owned(),
            4
        )]
    );
    // Provisioning advance carries the transaction clock.
    assert_eq!(*ports.advanced_now.lock().unwrap(), vec![Some(NOW)]);
}

#[tokio::test]
async fn bind_review_advance_carries_no_clock() {
    let mut ports = FakePorts::found(3);
    bind_system_evidence(
        &mut ports,
        &actor(&["iam.manage"]),
        SystemEvidenceTarget::IamReview,
        "review-1",
        &raw_input(),
        NOW,
    )
    .await
    .unwrap();
    assert_eq!(*ports.advanced_now.lock().unwrap(), vec![None]);
    assert_eq!(
        ports.prepared.lock().unwrap()[0].0,
        "sanitized_review_evidence"
    );
}

#[tokio::test]
async fn bind_fails_closed_on_missing_owner_stale_version_and_authority() {
    let mut missing = FakePorts::default();
    let error = bind_system_evidence(
        &mut missing,
        &actor(&["iam.manage"]),
        SystemEvidenceTarget::IamReview,
        "nope",
        &raw_input(),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "SYSTEM_EVIDENCE_OWNER_NOT_FOUND");
    assert_eq!(error.kind, FailureKind::NotFound);
    assert!(missing.prepared.lock().unwrap().is_empty());

    let mut stale = FakePorts::found(2);
    let error = bind_system_evidence(
        &mut stale,
        &actor(&["iam.manage"]),
        SystemEvidenceTarget::IamReview,
        "review-1",
        &raw_input(),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "STALE_VERSION");
    assert_eq!(error.kind, FailureKind::Conflict);
    assert!(stale.prepared.lock().unwrap().is_empty());

    // Stale MFA is refused before any lock/prepare.
    let mut stale_mfa = FakePorts::found(3);
    let mut no_fresh = actor(&["iam.manage"]);
    no_fresh.fresh_until = Some(NOW);
    let error = bind_system_evidence(
        &mut stale_mfa,
        &no_fresh,
        SystemEvidenceTarget::IamReview,
        "review-1",
        &raw_input(),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "FRESH_MFA_REQUIRED");
    assert_eq!(stale_mfa.calls(), vec!["mfa"]);

    // Wrong permission for the target is refused before prepare.
    let mut denied = FakePorts::found(3);
    let error = bind_system_evidence(
        &mut denied,
        &actor(&["iam.manage"]),
        SystemEvidenceTarget::PeopleProvisionOperation,
        "operation-1",
        &raw_input(),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "PERMISSION_REQUIRED");
    assert!(denied.prepared.lock().unwrap().is_empty());

    // Malformed input is refused before authorization ports run.
    let mut malformed_ports = FakePorts::found(3);
    let error = bind_system_evidence(
        &mut malformed_ports,
        &actor(&["iam.manage"]),
        SystemEvidenceTarget::IamReview,
        "review-1",
        &json!({"expectedVersion": 3, "attachmentSetIds": ["set-1"]}),
        NOW,
    )
    .await
    .unwrap_err();
    assert_eq!(error.code, "SYSTEM_EVIDENCE_INPUT_INVALID");
    assert!(malformed_ports.calls().is_empty());
}

#[test]
fn owner_sql_is_the_registered_lock_and_advance_rendering() {
    assert_eq!(
        LOCK_IAM_REVIEW_SQL,
        "SELECT version,status FROM iam_reviews WHERE id=$1 AND company_id=$2 FOR UPDATE"
    );
    assert_eq!(
        LOCK_IAM_MIGRATION_SQL,
        "SELECT version,status FROM iam_migrations WHERE id=$1 AND company_id=$2 FOR UPDATE"
    );
    assert_eq!(
        ADVANCE_IAM_MIGRATION_SQL,
        "UPDATE iam_migrations SET version=version+1 WHERE id=$1 AND company_id=$2"
    );
    for target in SystemEvidenceTarget::all() {
        assert!(target.lock_sql().contains("FOR UPDATE"), "{target:?}");
        assert!(target.advance_sql().starts_with("UPDATE "), "{target:?}");
        assert!(target.operation().ends_with(".evidence.bind"), "{target:?}");
    }
}

struct Probe {
    seen: Mutex<Vec<String>>,
}

impl SystemEvidenceHttpBackend for Probe {
    fn bind<'a>(
        &'a self,
        request: SystemEvidenceHttpRequest<'a>,
    ) -> SystemEvidenceHttpFuture<'a, SystemEvidenceHttpResponse> {
        self.seen.lock().unwrap().push(format!(
            "{:?}:{}:{}",
            request.command.target, request.command.id, request.command.idempotency_key
        ));
        Box::pin(async {
            Ok(SystemEvidenceHttpResponse {
                data: json!({"id": "operation-1", "version": 4, "status": "pending", "manifest": []}),
                context: json!({"companyId": "company-001"}),
            })
        })
    }
}

async fn http(addr: std::net::SocketAddr, raw: String) -> (u16, Value) {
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
    (status, serde_json::from_str(body).unwrap_or(Value::Null))
}

#[tokio::test]
async fn router_binds_provisioning_evidence_and_fails_closed() {
    let probe = Arc::new(Probe {
        seen: Mutex::new(Vec::new()),
    });
    let router = system_evidence_router(vec![SystemEvidenceHttpTarget {
        host: "erpx-internal.example.test".into(),
        holding_slug: "erpx".into(),
        origin: "https://erpx-internal.example.test".into(),
        backend: probe.clone(),
    }])
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let _ =
            erpx_platform_runtime_server::public::http_support::serve(listener, router).await;
    });
    let body = raw_input().to_string();
    let post = |extra: &str, key: Option<&str>| {
        format!(
            "POST /api/v1/holdings/erpx/technology/provisioning/operation-1/evidence HTTP/1.1\r\nHost: erpx-internal.example.test\r\nOrigin: https://erpx-internal.example.test\r\nContent-Type: application/json\r\n{}Connection: close\r\nContent-Length: {}\r\n\r\n{}",
            key.map(|key| format!("Idempotency-Key: {key}\r\n")).unwrap_or_default(),
            body.len(),
            extra.replace("{body}", &body),
        )
    };
    let (status, value) = http(addr, post("{body}", Some("evidence-bind-key-1"))).await;
    assert_eq!(status, 200, "{value}");
    assert_eq!(value["data"]["version"], 4);
    assert_eq!(
        *probe.seen.lock().unwrap(),
        vec!["PeopleProvisionOperation:operation-1:evidence-bind-key-1".to_owned()]
    );

    // Missing Idempotency-Key is a typed 422 before the backend runs.
    let (status, value) = http(addr, post("{body}", None)).await;
    assert_eq!(status, 422);
    assert_eq!(value["error"]["code"], "COMMAND_KEY_REQUIRED");

    // A foreign Origin is a typed 403 before the backend runs.
    let foreign = post("{body}", Some("evidence-bind-key-1"))
        .replace("https://erpx-internal.example.test\r\nContent-Type", "https://evil.example.test\r\nContent-Type");
    let (status, value) = http(addr, foreign).await;
    assert_eq!(status, 403);
    assert_eq!(value["error"]["code"], "ORIGIN_FORBIDDEN");
    assert_eq!(probe.seen.lock().unwrap().len(), 1);

    // Unknown Holding host is a typed 404.
    let unknown = post("{body}", Some("evidence-bind-key-1")).replace(
        "Host: erpx-internal.example.test",
        "Host: missing.example.test",
    );
    let (status, value) = http(addr, unknown).await;
    assert_eq!(status, 404);
    assert_eq!(value["error"]["code"], "NOT_FOUND");

    server.abort();
}
