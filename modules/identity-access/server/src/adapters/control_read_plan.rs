//! Owner-local read-plan registry for identity_access statements retired from
//! TypeScript. A closed discriminator resolves to a byte-pinned statement; the
//! TS caller executes the reply on its own already-open Control or Holding
//! transaction, so the caller's lease/snapshot semantics are preserved and no
//! SQL literal remains in the TypeScript owner. No SQL is accepted from the
//! wire and no business authority is minted here.
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode,
    body::to_bytes, header, routing::post,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

pub const PC_REVOKED_SESSION: &str = "pc_revoked_session";
pub const PC_PLATFORM_ASSIGNMENTS: &str = "pc_platform_assignments";
pub const PC_PROVIDER_CONTEXT: &str = "pc_provider_context";
pub const PC_WORKSPACE_PREFERENCE: &str = "pc_workspace_preference";
pub const PC_CONTEXT_RECEIPT: &str = "pc_context_receipt";
pub const PC_CONNECTION_ROUTE: &str = "pc_connection_route";
pub const PC_MFA_ENABLED: &str = "pc_mfa_enabled";
pub const PC_INVITATION_WAITING: &str = "pc_invitation_waiting";
pub const PC_DELIVERABLE_INVITATION: &str = "pc_deliverable_invitation";
pub const PC_FRESH_MFA: &str = "pc_fresh_mfa";
pub const PC_PREF_BINDING_PROBE: &str = "pc_pref_binding_probe";
pub const PC_PREF_SESSION_SHARE: &str = "pc_pref_session_share";
pub const PC_PREF_SESSION_IMAGE: &str = "pc_pref_session_image";
pub const PC_PREF_BINDING_SHARE: &str = "pc_pref_binding_share";
pub const PC_PREF_PARENT_BINDING_SHARE: &str = "pc_pref_parent_binding_share";
pub const PC_WORKFLOW_ACTIVE_CONTEXT: &str = "pc_workflow_active_context";
pub const PC_QUEUED_ASSIGNMENT_VERSION: &str = "pc_queued_assignment_version";
pub const PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS: &str = "pc_diagnosis_platform_assignments";
pub const PC_DIAGNOSIS_MEMBER_PROBE: &str = "pc_diagnosis_member_probe";
pub const PC_DIAGNOSIS_ASSIGNMENTS: &str = "pc_diagnosis_assignments";
pub const PC_WORKER_STARTUP_MEMBERS: &str = "pc_worker_startup_members";
pub const PC_WORKER_STARTUP_LINKAGE: &str = "pc_worker_startup_linkage";
pub const PC_WORKER_STARTUP_RETAINED: &str = "pc_worker_startup_retained";
pub const PC_WORKER_STARTUP_EVIDENCE: &str = "pc_worker_startup_evidence";

/// Byte-identical successors of the TypeScript statements pinned in the
/// identity_access read-tail oracles. `?` markers are preserved for the
/// caller's `SqlDatabase.prepare`.
pub const SQL_REVOKED_SESSION: &str =
    "SELECT 1 FROM iam_revoked_sessions revocation WHERE revocation.company_id='platform' AND revocation.user_id=? AND revocation.session_id IN(?,(SELECT parent_session_id FROM sso_session_bindings WHERE session_id=?))";
pub const SQL_PLATFORM_ASSIGNMENTS: &str =
    "SELECT assignment.id,assignment.role,assignment.version FROM platform_assignments assignment WHERE assignment.user_id=? AND iam_assignment_active(assignment.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(assignment.user_id,'platform',floor(extract(epoch FROM clock_timestamp())*1000)::bigint) ORDER BY assignment.valid_until,assignment.id";
pub const SQL_PROVIDER_CONTEXT: &str =
    "SELECT user_id,assignment_id,revision,updated_at FROM admin_provider_contexts WHERE session_id=?";
pub const SQL_WORKSPACE_PREFERENCE: &str =
    "SELECT platform_assignment_id FROM account_workspace_preferences WHERE user_id=?";
pub const SQL_CONTEXT_RECEIPT: &str =
    "SELECT company_id,actor_id,request_hash,result FROM iam_receipts WHERE id=?";
pub const SQL_CONNECTION_ROUTE: &str =
    "SELECT * FROM iam_connection_routes WHERE connection_id=?";
pub const SQL_MFA_ENABLED: &str = "SELECT enabled FROM iam_mfa WHERE user_id=?";
pub const SQL_INVITATION_WAITING: &str =
    "SELECT id,invitation_id FROM account_invitation_delivery_jobs WHERE holding_id=? AND state='awaiting_approval' ORDER BY created_at LIMIT 100";
pub const SQL_DELIVERABLE_INVITATION: &str =
    "SELECT email,name,status,expires_at FROM account_invitations WHERE id=?";
pub const SQL_FRESH_MFA: &str =
    "SELECT 1 FROM iam_mfa_sessions f JOIN iam_mfa m ON m.user_id=f.user_id AND m.enabled=true JOIN session s ON s.id=f.session_id AND s.\"userId\"=f.user_id WHERE f.user_id=? AND f.session_id=? AND f.verified_at>? AND s.\"expiresAt\"::timestamptz>?::timestamptz";
/// Lock-aware account-preference session reads. The three `FOR SHARE` plans are
/// executed on the caller's own Control unit, so the parent-first lock order is
/// unchanged; the owner only pins the bytes and never opens a transaction.
pub const SQL_PREF_BINDING_PROBE: &str =
    "SELECT * FROM sso_session_bindings WHERE session_id=?";
pub const SQL_PREF_SESSION_SHARE: &str =
    "SELECT id FROM session WHERE id=? FOR SHARE";
pub const SQL_PREF_SESSION_IMAGE: &str =
    "SELECT \"userId\" user_id,\"expiresAt\" expires_at FROM session WHERE id=?";
pub const SQL_PREF_BINDING_SHARE: &str =
    "SELECT * FROM sso_session_bindings WHERE session_id=? FOR SHARE";
pub const SQL_PREF_PARENT_BINDING_SHARE: &str =
    "SELECT b.*,s.\"userId\" user_id,s.\"expiresAt\" expires_at\n    FROM sso_session_bindings b JOIN session s ON s.id=b.session_id WHERE b.session_id=? FOR SHARE OF b";
/// Cross-owner authorization-image reads used by the queued-command authority.
pub const SQL_WORKFLOW_ACTIVE_CONTEXT: &str =
    "SELECT revision,assignment_id,assignment_version FROM active_work_contexts WHERE session_id=? AND company_id=?";
pub const SQL_QUEUED_ASSIGNMENT_VERSION: &str =
    "SELECT version FROM assignments WHERE id=? AND company_id=? AND user_id=? AND role=?";
/// Access-diagnosis reads. The Control or Holding database is chosen by the
/// caller; the plan owns only the bytes and one bounded user-id bind.
pub const SQL_DIAGNOSIS_PLATFORM_ASSIGNMENTS: &str =
    "SELECT role,valid_from,valid_until,revoked_at FROM platform_assignments WHERE user_id=?";
pub const SQL_DIAGNOSIS_MEMBER_PROBE: &str =
    "SELECT 1 FROM assignments WHERE user_id=? LIMIT 1";
pub const SQL_DIAGNOSIS_ASSIGNMENTS: &str =
    "SELECT role,company_id,branch_id,scope_kind,scope_node_id,valid_from,valid_until,revoked_at FROM assignments WHERE user_id=?";
/// Project-worker startup subject reads. The caller supplies only the already
/// authorized Company/account (or Company/case) pair and executes the plan on
/// its own Holding unit; no membership is inferred from the bind values.
pub const SQL_WORKER_STARTUP_MEMBERS: &str =
    "SELECT a.* FROM assignments a WHERE a.company_id=? AND a.user_id=? AND iam_assignment_active(a.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(a.user_id,a.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) ORDER BY a.id";
pub const SQL_WORKER_STARTUP_LINKAGE: &str =
    "SELECT * FROM iam_members WHERE company_id=? AND user_id=? ORDER BY user_id";
pub const SQL_WORKER_STARTUP_RETAINED: &str =
    "SELECT * FROM assignments WHERE company_id=? AND user_id=? ORDER BY id";
pub const SQL_WORKER_STARTUP_EVIDENCE: &str =
    "SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id)::text image FROM iam_audit a WHERE a.company_id=? AND a.target_id=? AND a.action='people.lifecycle.applied'";

const BODY_LIMIT: usize = 8 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");

/// A planned Control read. `sql` is a byte-pinned owner constant; `values` is
/// the positional payload in the statement's bind order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlReadPlan {
    pub sql: &'static str,
    pub values: Vec<Value>,
}

fn invalid() -> BusinessError {
    BusinessError::invalid(
        "IDENTITY_CONTROL_READ_PLAN_INVALID",
        "Use one bounded native Control read plan.",
    )
}

fn valid_string(value: Option<&str>) -> bool {
    value.is_some_and(|text| !text.is_empty() && text.len() <= 512)
}

/// Resolve one registered kind. Callers never supply SQL, a relation, a
/// predicate or an unbound value type.
pub fn plan(kind: &str, values: &[Value]) -> Result<ControlReadPlan, BusinessError> {
    let (sql, expected) = match kind {
        PC_REVOKED_SESSION => (SQL_REVOKED_SESSION, 3),
        PC_PLATFORM_ASSIGNMENTS => (SQL_PLATFORM_ASSIGNMENTS, 1),
        PC_PROVIDER_CONTEXT => (SQL_PROVIDER_CONTEXT, 1),
        PC_WORKSPACE_PREFERENCE => (SQL_WORKSPACE_PREFERENCE, 1),
        PC_CONTEXT_RECEIPT => (SQL_CONTEXT_RECEIPT, 1),
        PC_CONNECTION_ROUTE => (SQL_CONNECTION_ROUTE, 1),
        PC_MFA_ENABLED => (SQL_MFA_ENABLED, 1),
        PC_INVITATION_WAITING => (SQL_INVITATION_WAITING, 1),
        PC_DELIVERABLE_INVITATION => (SQL_DELIVERABLE_INVITATION, 1),
        PC_FRESH_MFA => (SQL_FRESH_MFA, 4),
        PC_PREF_BINDING_PROBE => (SQL_PREF_BINDING_PROBE, 1),
        PC_PREF_SESSION_SHARE => (SQL_PREF_SESSION_SHARE, 1),
        PC_PREF_SESSION_IMAGE => (SQL_PREF_SESSION_IMAGE, 1),
        PC_PREF_BINDING_SHARE => (SQL_PREF_BINDING_SHARE, 1),
        PC_PREF_PARENT_BINDING_SHARE => (SQL_PREF_PARENT_BINDING_SHARE, 1),
        PC_WORKFLOW_ACTIVE_CONTEXT => (SQL_WORKFLOW_ACTIVE_CONTEXT, 2),
        PC_QUEUED_ASSIGNMENT_VERSION => (SQL_QUEUED_ASSIGNMENT_VERSION, 4),
        PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS => (SQL_DIAGNOSIS_PLATFORM_ASSIGNMENTS, 1),
        PC_DIAGNOSIS_MEMBER_PROBE => (SQL_DIAGNOSIS_MEMBER_PROBE, 1),
        PC_DIAGNOSIS_ASSIGNMENTS => (SQL_DIAGNOSIS_ASSIGNMENTS, 1),
        PC_WORKER_STARTUP_MEMBERS => (SQL_WORKER_STARTUP_MEMBERS, 2),
        PC_WORKER_STARTUP_LINKAGE => (SQL_WORKER_STARTUP_LINKAGE, 2),
        PC_WORKER_STARTUP_RETAINED => (SQL_WORKER_STARTUP_RETAINED, 2),
        PC_WORKER_STARTUP_EVIDENCE => (SQL_WORKER_STARTUP_EVIDENCE, 2),
        _ => return Err(invalid()),
    };
    if values.len() != expected {
        return Err(invalid());
    }
    if kind == PC_FRESH_MFA {
        // The verified-at cutoff is a bounded epoch number; all other binds
        // remain non-empty strings. No caller value reaches the SQL text.
        let strings_ok = [0usize, 1, 3]
            .iter()
            .all(|index| valid_string(values[*index].as_str()));
        let cutoff_ok = values[2]
            .as_i64()
            .is_some_and(|value| value > 0 && value <= 9_000_000_000_000_000);
        if !strings_ok || !cutoff_ok {
            return Err(invalid());
        }
    } else if !values.iter().all(Value::is_string)
        || values
            .iter()
            .any(|value| !valid_string(value.as_str()))
    {
        return Err(invalid());
    }
    Ok(ControlReadPlan {
        sql,
        values: values.to_vec(),
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ControlReadTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
}

struct StateData {
    targets: BTreeMap<(String, String), ControlReadTarget>,
}

fn unique(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(invalid());
    }
    first.map(|value| value.to_str().map_err(|_| invalid())).transpose()
}

fn valid_origin(value: &str) -> bool {
    value.strip_prefix("https://").is_some_and(|rest| {
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        };
        !host.is_empty()
            && !host
                .bytes()
                .any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|port| {
                (1..=5).contains(&port.len())
                    && port.bytes().all(|byte| byte.is_ascii_digit())
                    && port.parse::<u16>().is_ok_and(|value| value > 0)
            })
    })
}

fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_'))
}

fn decode(body: &[u8]) -> Result<(String, Vec<Value>), BusinessError> {
    #[derive(Deserialize)]
    struct Wire {
        kind: String,
        #[serde(default)]
        values: Vec<Value>,
    }
    let wire: Wire = serde_json::from_slice(body).map_err(|_| invalid())?;
    if wire.kind.is_empty() || wire.kind.len() > 160 || wire.values.len() > 4 {
        return Err(invalid());
    }
    Ok((wire.kind, wire.values))
}

async fn read_plan(
    State(state): State<Arc<StateData>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let headers = request.headers().clone();
        let host = unique(&headers, header::HOST)?
            .filter(|value| !value.is_empty())
            .ok_or_else(invalid)?;
        let target = state
            .targets
            .get(&(host.to_owned(), slug.clone()))
            .ok_or_else(invalid)?;
        if unique(&headers, ORIGIN_HEADER)?.is_some_and(|value| value != target.origin) {
            return Err(BusinessError::new(
                FailureKind::Forbidden,
                "ORIGIN_FORBIDDEN",
                "Use the application origin.",
            ));
        }
        if request.uri().query().is_some() {
            return Err(invalid());
        }
        let body = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| invalid())?;
        let (kind, values) = decode(&body)?;
        let planned = plan(&kind, &values)?;
        Ok(json!({"data":{"sql":planned.sql,"values":planned.values}}))
    }
    .await;
    match result {
        Ok(value) => {
            let mut response = (StatusCode::OK, Json(value)).into_response();
            response.headers_mut().insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("private, no-store"),
            );
            response
        }
        Err(error) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({"error":{"code":error.code,"message":error.message}})),
        )
            .into_response(),
    }
}

/// Composition-owned mount point. Targets are exact `(host, holding_slug)`
/// pairs with a matching application origin; duplicates and malformed targets
/// fail closed before any route is built.
pub fn router_for_holdings(
    targets: Vec<ControlReadTarget>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || !valid_origin(&target.origin)
            || configured
                .insert(
                    (target.host.clone(), target.holding_slug.clone()),
                    target,
                )
                .is_some()
        {
            return Err(invalid());
        }
    }
    if configured.is_empty() {
        return Err(invalid());
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/identity-access/control-read-plan",
            post(read_plan),
        )
        .with_state(Arc::new(StateData { targets: configured })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::serve;
    use std::net::SocketAddr;

    fn target(host: &str) -> ControlReadTarget {
        ControlReadTarget {
            host: host.into(),
            holding_slug: "acme".into(),
            origin: format!("https://{host}"),
        }
    }

    #[test]
    fn plans_are_byte_identical_to_the_pinned_control_statements() {
        for (kind, sql, count) in [
            (PC_REVOKED_SESSION, SQL_REVOKED_SESSION, 3),
            (PC_PLATFORM_ASSIGNMENTS, SQL_PLATFORM_ASSIGNMENTS, 1),
            (PC_PROVIDER_CONTEXT, SQL_PROVIDER_CONTEXT, 1),
            (PC_WORKSPACE_PREFERENCE, SQL_WORKSPACE_PREFERENCE, 1),
            (PC_CONTEXT_RECEIPT, SQL_CONTEXT_RECEIPT, 1),
            (PC_CONNECTION_ROUTE, SQL_CONNECTION_ROUTE, 1),
            (PC_MFA_ENABLED, SQL_MFA_ENABLED, 1),
            (PC_INVITATION_WAITING, SQL_INVITATION_WAITING, 1),
            (PC_DELIVERABLE_INVITATION, SQL_DELIVERABLE_INVITATION, 1),
            (PC_PREF_BINDING_PROBE, SQL_PREF_BINDING_PROBE, 1),
            (PC_PREF_SESSION_SHARE, SQL_PREF_SESSION_SHARE, 1),
            (PC_PREF_SESSION_IMAGE, SQL_PREF_SESSION_IMAGE, 1),
            (PC_PREF_BINDING_SHARE, SQL_PREF_BINDING_SHARE, 1),
            (PC_PREF_PARENT_BINDING_SHARE, SQL_PREF_PARENT_BINDING_SHARE, 1),
            (PC_WORKFLOW_ACTIVE_CONTEXT, SQL_WORKFLOW_ACTIVE_CONTEXT, 2),
            (PC_QUEUED_ASSIGNMENT_VERSION, SQL_QUEUED_ASSIGNMENT_VERSION, 4),
            (PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS, SQL_DIAGNOSIS_PLATFORM_ASSIGNMENTS, 1),
            (PC_DIAGNOSIS_MEMBER_PROBE, SQL_DIAGNOSIS_MEMBER_PROBE, 1),
            (PC_DIAGNOSIS_ASSIGNMENTS, SQL_DIAGNOSIS_ASSIGNMENTS, 1),
            (PC_WORKER_STARTUP_MEMBERS, SQL_WORKER_STARTUP_MEMBERS, 2),
            (PC_WORKER_STARTUP_LINKAGE, SQL_WORKER_STARTUP_LINKAGE, 2),
            (PC_WORKER_STARTUP_RETAINED, SQL_WORKER_STARTUP_RETAINED, 2),
            (PC_WORKER_STARTUP_EVIDENCE, SQL_WORKER_STARTUP_EVIDENCE, 2),
        ] {
            let values = vec![Value::from("v"); count];
            let planned = plan(kind, &values).unwrap();
            assert_eq!(planned.sql, sql, "{kind}");
            assert_eq!(planned.values.len(), count, "{kind}");
            assert!(planned.sql.starts_with("SELECT "), "{kind}");
            assert!(!planned.sql.contains("INSERT INTO"), "{kind}");
            assert!(!planned.sql.contains("DELETE FROM"), "{kind}");
            assert!(!planned.sql.contains("UPDATE "), "{kind}");
        }
        assert_eq!(plan("unknown", &[]).unwrap_err().code, "IDENTITY_CONTROL_READ_PLAN_INVALID");
    }

    fn sha256(value: &str) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(value.as_bytes());
        let mut out = String::with_capacity(64);
        for byte in digest {
            use std::fmt::Write;
            let _ = write!(out, "{byte:02x}");
        }
        out
    }

    #[test]
    fn diagnosis_plans_pin_three_static_single_bind_reads() {
        for (kind, sql, sha, bytes) in [
            (
                PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS,
                SQL_DIAGNOSIS_PLATFORM_ASSIGNMENTS,
                "b7c983288f3c6cf06570336190a5b8a2d51623bcbfcaa1889eabae82aa124306",
                87,
            ),
            (
                PC_DIAGNOSIS_MEMBER_PROBE,
                SQL_DIAGNOSIS_MEMBER_PROBE,
                "de943279962f366dbf7a96ff64802a8adfcf31237d3e629acbb0daca3b22b813",
                49,
            ),
            (
                PC_DIAGNOSIS_ASSIGNMENTS,
                SQL_DIAGNOSIS_ASSIGNMENTS,
                "9725070043e9c2c53adf3b00a903855ecb8ae3285087503d28b3fd9ff5e647b0",
                124,
            ),
        ] {
            let planned = plan(kind, &[Value::from("user-1")]).unwrap();
            assert_eq!(planned.sql, sql, "{kind}");
            assert_eq!(planned.sql.matches('?').count(), 1, "{kind}");
            assert_eq!(planned.sql.len(), bytes, "{kind}");
            assert_eq!(sha256(planned.sql), sha, "{kind}");
            assert!(planned.sql.starts_with("SELECT "), "{kind}");
            assert!(!planned.sql.contains("FOR "), "{kind}");
        }
        assert!(plan(PC_DIAGNOSIS_MEMBER_PROBE, &[]).is_err());
        assert!(plan(PC_DIAGNOSIS_MEMBER_PROBE, &[Value::from("a"), Value::from("b")]).is_err());
        assert!(plan(PC_DIAGNOSIS_MEMBER_PROBE, &[Value::from(7)]).is_err());
    }

    #[test]
    fn worker_startup_plans_pin_static_membership_reads() {
        for (kind, sql, sha, bytes) in [
            (
                PC_WORKER_STARTUP_MEMBERS,
                SQL_WORKER_STARTUP_MEMBERS,
                "92c4f60bca00bc3bfa07fe04c84eae276bddd36d816c9aa82ae16fc71d62e9be",
                277,
            ),
            (
                PC_WORKER_STARTUP_LINKAGE,
                SQL_WORKER_STARTUP_LINKAGE,
                "8374c1e99c38d57a54078409425d49e0321913ddaac3dbf5749f8fadded59e61",
                75,
            ),
            (
                PC_WORKER_STARTUP_RETAINED,
                SQL_WORKER_STARTUP_RETAINED,
                "8cde328363f32f8325a6540cc7449545a6f10c38aa1f5e0fbf1b4ca4514b2fb2",
                70,
            ),
            (
                PC_WORKER_STARTUP_EVIDENCE,
                SQL_WORKER_STARTUP_EVIDENCE,
                "aba09605d11c4a2f912d280cba795b15dfe703d7dd903eca39374419ca2d3ce9",
                151,
            ),
        ] {
            let planned = plan(kind, &[Value::from("company-1"), Value::from("account-1")]).unwrap();
            assert_eq!(planned.sql, sql, "{kind}");
            assert_eq!(planned.sql.matches('?').count(), 2, "{kind}");
            assert_eq!(planned.sql.len(), bytes, "{kind}");
            assert_eq!(sha256(planned.sql), sha, "{kind}");
            assert!(planned.sql.starts_with("SELECT "), "{kind}");
            assert!(!planned.sql.contains("FOR "), "{kind}");
            assert!(plan(kind, &[Value::from("company-1")]).is_err(), "{kind}");
        }
    }

    #[test]
    fn lock_aware_plans_keep_their_lock_suffixes() {
        for (kind, suffix) in [
            (PC_PREF_SESSION_SHARE, "FOR SHARE"),
            (PC_PREF_BINDING_SHARE, "FOR SHARE"),
            (PC_PREF_PARENT_BINDING_SHARE, "FOR SHARE OF b"),
        ] {
            let planned = plan(kind, &[Value::from("session-1")]).unwrap();
            assert!(planned.sql.ends_with(suffix), "{kind}");
            assert!(planned.sql.starts_with("SELECT "), "{kind}");
            assert_eq!(planned.values.len(), 1, "{kind}");
        }
    }

    #[test]
    fn fresh_mfa_plan_binds_a_bounded_numeric_cutoff() {
        let values = vec![
            Value::from("user-1"),
            Value::from("session-1"),
            Value::from(1_700_000_000_000_i64),
            Value::from("2026-11-26T00:00:00.000Z"),
        ];
        let planned = plan(PC_FRESH_MFA, &values).unwrap();
        assert_eq!(planned.sql, SQL_FRESH_MFA);
        assert_eq!(planned.values.len(), 4);
        assert!(planned.sql.contains("f.verified_at>?"));
        assert!(plan(PC_FRESH_MFA, &[Value::from("u"), Value::from("s"), Value::from("bad"), Value::from("iso")]).is_err());
        assert!(plan(PC_FRESH_MFA, &[Value::from("u"), Value::from("s"), Value::from(-1), Value::from("iso")]).is_err());
        assert!(plan(PC_FRESH_MFA, &values[..3]).is_err());
    }

    #[test]
    fn plan_arity_and_value_types_are_closed() {
        assert!(plan(PC_REVOKED_SESSION, &[Value::from("a"), Value::from("b")]).is_err());
        assert!(plan(PC_REVOKED_SESSION, &vec![Value::from("a"); 4]).is_err());
        assert!(plan(PC_CONTEXT_RECEIPT, &[Value::from(7)]).is_err());
        assert!(plan(PC_CONTEXT_RECEIPT, &[Value::from("")]).is_err());
        assert!(plan(PC_CONTEXT_RECEIPT, &[]).is_err());
    }

    #[test]
    fn router_targets_are_exact_and_distinct() {
        assert!(router_for_holdings(vec![target("acme.example.test")]).is_ok());
        assert!(router_for_holdings(vec![
            target("acme.example.test"),
            target("acme.example.test"),
        ])
        .is_err());
        assert!(router_for_holdings(vec![]).is_err());
        assert!(router_for_holdings(vec![ControlReadTarget {
            origin: "http://acme.example.test".into(),
            ..target("acme.example.test")
        }])
        .is_err());
        assert!(router_for_holdings(vec![ControlReadTarget {
            holding_slug: "Acme".into(),
            ..target("acme.example.test")
        }])
        .is_err());
    }

    fn post(path: &str, host: &str, origin: Option<&str>, body: &str) -> String {
        let origin = origin
            .map(|value| format!("Origin: {value}\r\n"))
            .unwrap_or_default();
        format!(
            "POST {path} HTTP/1.1\r\nHost: {host}\r\n{origin}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        )
    }

    async fn http(addr: SocketAddr, raw: String) -> (u16, Value) {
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
    async fn http_router_returns_only_a_bounded_statement_reply() {
        let router = router_for_holdings(vec![target("acme.example.test")]).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = serve(listener, router).await;
        });
        let body = json!({"kind": PC_CONTEXT_RECEIPT, "values": ["key-1"]}).to_string();
        let path = "/api/v1/holdings/acme/identity-access/control-read-plan";
        let (status, reply) = http(
            addr,
            post(path, "acme.example.test", Some("https://acme.example.test"), &body),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(reply["data"]["sql"], SQL_CONTEXT_RECEIPT);
        assert_eq!(reply["data"]["values"], json!(["key-1"]));

        let (status, reply) = http(
            addr,
            post(
                path,
                "acme.example.test",
                Some("https://other.example.test"),
                &body,
            ),
        )
        .await;
        assert_eq!(status, 422);
        assert_eq!(reply["error"]["code"], "ORIGIN_FORBIDDEN");

        let (status, reply) = http(
            addr,
            post(path, "other.example.test", None, &body),
        )
        .await;
        assert_eq!(status, 422);
        assert_eq!(reply["error"]["code"], "IDENTITY_CONTROL_READ_PLAN_INVALID");

        let bad = json!({"kind": "arbitrary_sql", "values": ["DROP TABLE x"]}).to_string();
        let (status, reply) = http(
            addr,
            post(path, "acme.example.test", None, &bad),
        )
        .await;
        assert_eq!(status, 422);
        assert_eq!(reply["error"]["code"], "IDENTITY_CONTROL_READ_PLAN_INVALID");
    }
}
