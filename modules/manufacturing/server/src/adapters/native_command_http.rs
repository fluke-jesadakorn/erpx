//! Native Manufacturing read-plan axum ingress.
//!
//! Transport facts only: an exact registered Host/Holding target, browser
//! Origin, a closed `RD_*` read kind and a bounded caller scope. The scope is
//! planned by the owner against the frozen `ReadPlan` registry; no SQL is
//! accepted from the wire and no TypeScript fallback exists. The returned
//! statement is executed by the caller on its own unit, so caller filters and
//! the caller's single SQL snapshot stay inside the caller's transaction.
use crate::adapters::native_command_sql::{ReadScope, bind, bind_guard};
use crate::public::native_command::{invalid, is_owner_guard, is_owner_read, lock_plan};
use crate::public::native_plan::plan_write;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;
/// Read-plan envelopes may carry one explicit source-witness bind (≤16384
/// bytes; ≤2×32768 once JSON-escaped in the body) plus a modules bind
/// (≤512 bytes: the closed 33-module registry serializes to ≤407) and the
/// remaining ≤200-byte scope fields, all inside this 64 KiB cap; the lock
/// route keeps the 8 KiB limit.
const PLAN_BODY_LIMIT: usize = 64 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");

/// The owner-planned statement for one closed read kind.
pub type NativeReadPlanFuture<'a> =
    Pin<Box<dyn Future<Output = Result<serde_json::Value, BusinessError>> + Send + 'a>>;

/// Scope facts the live caller already resolved from its WorkContext.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NativeReadPlanScope {
    pub id: Option<String>,
    pub company_id: Option<String>,
    pub branch_id: Option<String>,
    pub specification_id: Option<String>,
    pub order_id: Option<String>,
    pub version: Option<i64>,
    pub product_id: Option<String>,
    pub status: Option<String>,
    pub user_id: Option<String>,
    pub now: Option<i64>,
    pub ordinal: Option<i64>,
    pub assignment_id: Option<String>,
    pub module: Option<String>,
    pub command_id: Option<String>,
    pub operation: Option<String>,
    pub record_id: Option<String>,
    pub actor_id: Option<String>,
    pub currency: Option<String>,
    pub from_ms: Option<i64>,
    pub to_ms: Option<i64>,
    pub query: Option<String>,
    pub cursor_posted_at: Option<i64>,
    pub cursor_id: Option<String>,
    pub department_id: Option<String>,
    pub role: Option<String>,
    pub limit: Option<i64>,
    pub kind: Option<String>,
    pub witness: Option<String>,
    pub modules_json: Option<String>,
    pub full: Option<bool>,
    pub assignment_version: Option<i64>,
    pub role_revision: Option<i64>,
    pub session_id: Option<String>,
    pub identity_version: Option<i64>,
    pub emergency_until: Option<i64>,
    pub revision: Option<i64>,
    pub hr_appointment_version: Option<i64>,
    pub eng_scheduled: Option<String>,
}

impl NativeReadPlanScope {
    fn as_scope(&self) -> ReadScope<'_> {
        ReadScope {
            id: self.id.as_deref(),
            company_id: self.company_id.as_deref(),
            branch_id: self.branch_id.as_deref(),
            specification_id: self.specification_id.as_deref(),
            order_id: self.order_id.as_deref(),
            version: self.version,
            product_id: self.product_id.as_deref(),
            status: self.status.as_deref(),
            user_id: self.user_id.as_deref(),
            now: self.now,
            ordinal: self.ordinal,
            assignment_id: self.assignment_id.as_deref(),
            module: self.module.as_deref(),
            command_id: self.command_id.as_deref(),
            operation: self.operation.as_deref(),
            record_id: self.record_id.as_deref(),
            actor_id: self.actor_id.as_deref(),
            currency: self.currency.as_deref(),
            from_ms: self.from_ms,
            to_ms: self.to_ms,
            query: self.query.as_deref(),
            cursor_posted_at: self.cursor_posted_at,
            cursor_id: self.cursor_id.as_deref(),
            department_id: self.department_id.as_deref(),
            role: self.role.as_deref(),
            limit: self.limit,
            kind: self.kind.as_deref(),
            witness: self.witness.as_deref(),
            modules_json: self.modules_json.as_deref(),
            full: self.full,
            assignment_version: self.assignment_version,
            role_revision: self.role_revision,
            session_id: self.session_id.as_deref(),
            identity_version: self.identity_version,
            emergency_until: self.emergency_until,
            revision: self.revision,
            hr_appointment_version: self.hr_appointment_version,
            eng_scheduled: self.eng_scheduled.as_deref(),
        }
    }
}

pub struct NativeReadPlanRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub kind: &'a str,
    pub scope: &'a NativeReadPlanScope,
}

/// Pure owner backend. Composition injects it; it plans one exact static
/// statement and never opens a connection, commits or locks.
pub trait NativeReadPlanBackend: Send + Sync {
    fn plan<'a>(&'a self, request: NativeReadPlanRequest<'a>) -> NativeReadPlanFuture<'a>;
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanEnvelope {
    kind: String,
    #[serde(default)]
    scope: NativeReadPlanScope,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LockEnvelope {
    kind: String,
    #[serde(default)]
    values: Vec<serde_json::Value>,
}

pub struct NativeReadPlanTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn NativeReadPlanBackend>,
}

struct AppState {
    targets: BTreeMap<(String, String), NativeReadPlanTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the registered application origin.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "MANUFACTURING_READ_ROUTE_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| invalid()))
        .transpose()
}

fn valid_origin(origin: &str) -> bool {
    origin.strip_prefix("https://").is_some_and(|rest| {
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        };
        !host.is_empty()
            && !host
                .bytes()
                .any(|b| matches!(b, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|p| {
                (1..=5).contains(&p.len())
                    && p.bytes().all(|b| b.is_ascii_digit())
                    && p.parse::<u16>().is_ok_and(|v| v > 0)
            })
    })
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'))
}

fn bounded_scope(scope: &NativeReadPlanScope) -> Result<(), BusinessError> {
    for value in [
        scope.id.as_deref(),
        scope.company_id.as_deref(),
        scope.branch_id.as_deref(),
        scope.specification_id.as_deref(),
        scope.order_id.as_deref(),
        scope.product_id.as_deref(),
        scope.status.as_deref(),
        scope.user_id.as_deref(),
        scope.assignment_id.as_deref(),
        scope.module.as_deref(),
        scope.command_id.as_deref(),
        scope.operation.as_deref(),
        scope.record_id.as_deref(),
        scope.actor_id.as_deref(),
        scope.currency.as_deref(),
        scope.query.as_deref(),
        scope.cursor_id.as_deref(),
        scope.department_id.as_deref(),
        scope.role.as_deref(),
        scope.kind.as_deref(),
        scope.session_id.as_deref(),
    ]
    .into_iter()
    .flatten()
    {
        if value.is_empty() || value.len() > 200 {
            return Err(invalid());
        }
    }
    if let Some(witness) = scope.witness.as_deref() {
        if witness.is_empty() || witness.len() > 16384 {
            return Err(invalid());
        }
    }
    if let Some(modules) = scope.modules_json.as_deref() {
        if modules.is_empty() || modules.len() > 512 {
            return Err(invalid());
        }
    }
    if let Some(segment) = scope.eng_scheduled.as_deref() {
        if segment.is_empty() || segment.len() > 32768 {
            return Err(invalid());
        }
    }
    Ok(())
}

/// Plan a closed read kind on the owner registry. The caller receives the exact
/// static SQL and its ordered binds; the owner never sees a live row.
pub fn plan(kind: &str, scope: &NativeReadPlanScope) -> Result<serde_json::Value, BusinessError> {
    bounded_scope(scope)?;
    let bound = if is_owner_read(kind) {
        bind(kind, &scope.as_scope())?
    } else if is_owner_guard(kind) {
        bind_guard(kind, &scope.as_scope())?
    } else {
        return Err(invalid());
    };
    Ok(serde_json::json!({
        "kind": bound.kind,
        "caller": bound.caller,
        "statement": {"sql": bound.sql, "values": bound.binds},
    }))
}

fn status(kind: FailureKind) -> StatusCode {
    match kind {
        FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY,
        FailureKind::Unauthenticated => StatusCode::UNAUTHORIZED,
        FailureKind::Forbidden => StatusCode::FORBIDDEN,
        FailureKind::NotFound => StatusCode::NOT_FOUND,
        FailureKind::Conflict => StatusCode::CONFLICT,
        FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
    }
}

fn error_response(error: BusinessError) -> Response {
    (
        status(error.kind),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

fn bounded_response(body: serde_json::Value) -> Response {
    let mut response = (StatusCode::OK, Json(body)).into_response();
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}

/// Build the exact Holding-target read-plan router. Every target must be a
/// distinct registered host/slug pair with a valid browser Origin.
pub fn native_manufacturing_read_router(
    targets: Vec<NativeReadPlanTarget>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || !valid_origin(&target.origin)
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    if configured.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/manufacturing/read-plan",
            post(read_plan),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/manufacturing/lock-plan",
            post(plan_lock),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/manufacturing/write-plan",
            post(plan_write_handler),
        )
        .with_state(Arc::new(AppState {
            targets: configured,
        })))
}

async fn read_plan(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let headers = request.headers().clone();
        let host = unique_header(&headers, header::HOST)?
            .filter(|v| !v.is_empty())
            .ok_or_else(missing)?
            .to_owned();
        let origin = unique_header(&headers, ORIGIN_HEADER)?.ok_or_else(forbidden)?;
        // fetch() forbids overriding Host, so native loopback POSTs arrive with a
        // loopback Host. Fall back to the validated Origin host; the exact Origin
        // check below still applies to the selected target.
        let target = state
            .targets
            .get(&(host, slug.clone()))
            .or_else(|| {
                origin
                    .strip_prefix("https://")
                    .and_then(|rest| match rest.rsplit_once(':') {
                        Some((h, _)) => Some(h),
                        None => Some(rest),
                    })
                    .and_then(|h| state.targets.get(&(h.to_owned(), slug.clone())))
            })
            .ok_or_else(missing)?;
        if origin != target.origin {
            return Err(forbidden());
        }
        if request.uri().query().is_some() {
            return Err(invalid());
        }
        let bytes = to_bytes(request.into_body(), PLAN_BODY_LIMIT)
            .await
            .map_err(|_| invalid())?;
        let envelope: PlanEnvelope = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if envelope.kind.is_empty() || envelope.kind.len() > 120 {
            return Err(invalid());
        }
        target
            .backend
            .plan(NativeReadPlanRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                kind: &envelope.kind,
                scope: &envelope.scope,
            })
            .await
    }
    .await;
    match result {
        Ok(data) => bounded_response(serde_json::json!({"data": data})),
        Err(error) => error_response(error),
    }
}

/// Plan one fixed caller-unit lock. The owner returns the registered statement
/// and the caller executes it on its already-open unit, preserving lock order.
async fn plan_lock(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let headers = request.headers().clone();
        let host = unique_header(&headers, header::HOST)?
            .filter(|v| !v.is_empty())
            .ok_or_else(missing)?
            .to_owned();
        let origin = unique_header(&headers, ORIGIN_HEADER)?.ok_or_else(forbidden)?;
        let target = state
            .targets
            .get(&(host, slug.clone()))
            .or_else(|| {
                origin
                    .strip_prefix("https://")
                    .and_then(|rest| match rest.rsplit_once(':') {
                        Some((h, _)) => Some(h),
                        None => Some(rest),
                    })
                    .and_then(|h| state.targets.get(&(h.to_owned(), slug.clone())))
            })
            .ok_or_else(missing)?;
        if origin != target.origin {
            return Err(forbidden());
        }
        if request.uri().query().is_some() {
            return Err(invalid());
        }
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| invalid())?;
        let envelope: LockEnvelope = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if !envelope.kind.starts_with("manufacturing_lock_")
            || envelope.kind.len() > 120
            || envelope.values.len() > 8
            || envelope
                .values
                .iter()
                .any(|value| !value.is_string() && !value.is_number() && !value.is_null())
        {
            return Err(invalid());
        }
        let lock = lock_plan(&envelope.kind).ok_or_else(invalid)?;
        if envelope.values.len() != lock.bind_count {
            return Err(invalid());
        }
        Ok(serde_json::json!({
            "statements": [{"sql": lock.sql, "values": envelope.values}]
        }))
    }
    .await;
    match result {
        Ok(data) => bounded_response(serde_json::json!({"data": data})),
        Err(error) => error_response(error),
    }
}

/// Plan one fixed caller-unit write. The owner returns the registered
/// statement and the validated positional values; the caller executes it on
/// its already-open unit, preserving bind order and transaction scope. No
/// caller SQL is accepted and no TypeScript fallback exists.
async fn plan_write_handler(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let headers = request.headers().clone();
        let host = unique_header(&headers, header::HOST)?
            .filter(|v| !v.is_empty())
            .ok_or_else(missing)?
            .to_owned();
        let origin = unique_header(&headers, ORIGIN_HEADER)?.ok_or_else(forbidden)?;
        let target = state
            .targets
            .get(&(host, slug.clone()))
            .or_else(|| {
                origin
                    .strip_prefix("https://")
                    .and_then(|rest| match rest.rsplit_once(':') {
                        Some((h, _)) => Some(h),
                        None => Some(rest),
                    })
                    .and_then(|h| state.targets.get(&(h.to_owned(), slug.clone())))
            })
            .ok_or_else(missing)?;
        if origin != target.origin {
            return Err(forbidden());
        }
        if request.uri().query().is_some() {
            return Err(invalid());
        }
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| invalid())?;
        let envelope: LockEnvelope = serde_json::from_slice(&bytes).map_err(|_| invalid())?;
        if !envelope.kind.starts_with("manufacturing_write_")
            || envelope.kind.len() > 120
            || !envelope.kind["manufacturing_write_".len()..]
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            || envelope.values.len() > 8
            || envelope
                .values
                .iter()
                .any(|value| !value.is_string() && !value.is_number() && !value.is_null())
        {
            return Err(invalid());
        }
        let sql =
            plan_write(&envelope.kind, envelope.values.len()).ok_or_else(invalid)?;
        Ok(serde_json::json!({
            "statements": [{"sql": sql, "values": envelope.values}]
        }))
    }
    .await;
    match result {
        Ok(data) => bounded_response(serde_json::json!({"data": data})),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::public::native_command as kinds;

    const ENG_HTTP_SEGMENT: &str = "(SELECT (FALSE OR (current_database() IN ('erpx_browser_0123456789ab_h001_db','erpx_browser_0123456789ab_h002_db','erpx_browser_0123456789ab_h003_db') AND EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=engineering_subject.company_id AND engineering.run_id='0123456789ab' AND engineering.source_fingerprint='a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90' AND engineering.software_version='release-a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90' AND engineering.release_manifest_sha256='0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))) FROM (SELECT manufacturing_setup_scope.company_id::text company_id) engineering_subject) AND (SELECT (EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='inventory' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) OR (current_database() IN ('erpx_browser_0123456789ab_h001_db','erpx_browser_0123456789ab_h002_db','erpx_browser_0123456789ab_h003_db') AND EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=engineering_subject.company_id AND engineering.run_id='0123456789ab' AND engineering.source_fingerprint='a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90' AND engineering.software_version='release-a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90' AND engineering.release_manifest_sha256='0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))) FROM (SELECT manufacturing_setup_scope.company_id::text company_id) engineering_subject) AND (SELECT (EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='finance' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END)) OR (current_database() IN ('erpx_browser_0123456789ab_h001_db','erpx_browser_0123456789ab_h002_db','erpx_browser_0123456789ab_h003_db') AND EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=engineering_subject.company_id AND engineering.run_id='0123456789ab' AND engineering.source_fingerprint='a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90' AND engineering.software_version='release-a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f90' AND engineering.release_manifest_sha256='0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))) FROM (SELECT manufacturing_setup_scope.company_id::text company_id) engineering_subject)";

    fn scope() -> NativeReadPlanScope {
        NativeReadPlanScope {
            id: Some("record-1".into()),
            company_id: Some("company-1".into()),
            branch_id: Some("branch-1".into()),
            specification_id: Some("spec-1".into()),
            order_id: Some("order-1".into()),
            version: Some(3),
            product_id: Some("product-1".into()),
            status: Some("released".into()),
            user_id: Some("user-1".into()),
            now: Some(1000),
            ordinal: Some(2),
            assignment_id: Some("assignment-1".into()),
            module: Some("manufacturing".into()),
            command_id: Some("command-1".into()),
            operation: Some("manufacturing.order.reserve".into()),
            record_id: Some("record-1".into()),
            actor_id: Some("user-1".into()),
            currency: Some("THB".into()),
            from_ms: Some(1767225600000),
            to_ms: Some(1798761600000),
            query: Some("abc".into()),
            cursor_posted_at: Some(1750000000000),
            cursor_id: Some("m-cursor-1".into()),
            department_id: Some("dept-1".into()),
            role: Some("role-1".into()),
            limit: Some(26),
            kind: Some("specification".into()),
            witness: Some("witness-1".into()),
            modules_json: Some("[\"manufacturing\"]".into()),
            full: Some(true),
            assignment_version: Some(7),
            role_revision: Some(11),
            session_id: Some("session-1".into()),
            identity_version: Some(13),
            emergency_until: Some(1798761600000),
            revision: Some(5),
            hr_appointment_version: Some(3),
            eng_scheduled: Some(ENG_HTTP_SEGMENT.into()),
        }
    }

    #[test]
    fn every_registered_kind_plans_an_exact_static_statement() {
        for kind in kinds::kinds() {
            let value = plan(kind, &scope()).unwrap_or_else(|e| panic!("{kind}: {e:?}"));
            let statement = &value["statement"];
            let sql = statement["sql"].as_str().unwrap();
            if kind == kinds::RD_POSTING_SETUP_ENTRY_ENG {
                assert_eq!(sql, kinds::plan(kind).unwrap().sql.replace("__ENG_SCHEDULED__", ENG_HTTP_SEGMENT), "{kind}");
            } else {
                assert_eq!(sql, kinds::plan(kind).unwrap().sql, "{kind}");
            }
            let values = statement["values"].as_array().unwrap();
            assert_eq!(values.len(), sql.matches('?').count(), "{kind}");
        }
        for kind in kinds::guard_kinds() {
            let value = plan(kind, &scope()).unwrap_or_else(|e| panic!("{kind}: {e:?}"));
            let statement = &value["statement"];
            let sql = statement["sql"].as_str().unwrap();
            assert_eq!(sql, kinds::guard_plan(kind).unwrap().sql, "{kind}");
            let values = statement["values"].as_array().unwrap();
            assert_eq!(values.len(), sql.matches('?').count(), "{kind}");
        }
    }

    #[test]
    fn branch_scope_binding_keeps_the_unscoped_predicate() {
        let value = plan(
            kinds::RD_ORDERS,
            &NativeReadPlanScope {
                company_id: Some("company-1".into()),
                ..NativeReadPlanScope::default()
            },
        )
        .unwrap();
        assert_eq!(
            value["statement"]["values"],
            serde_json::json!(["company-1", null, null])
        );
        assert!(
            value["statement"]["sql"]
                .as_str()
                .unwrap()
                .contains("(?::text IS NULL OR o.branch_id=?)")
        );
    }

    #[test]
    fn unknown_kind_and_invalid_scope_fail_closed() {
        assert_eq!(
            plan("bogus.read", &scope()).unwrap_err().code,
            "MANUFACTURING_READ_PLAN_INVALID"
        );
        assert_eq!(
            plan(kinds::RD_SPECIFICATION, &NativeReadPlanScope::default())
                .unwrap_err()
                .code,
            "MANUFACTURING_READ_SCOPE_REQUIRED"
        );
        let long = NativeReadPlanScope {
            id: Some("x".repeat(201)),
            ..scope()
        };
        assert_eq!(
            plan(kinds::RD_SPECIFICATION, &long).unwrap_err().code,
            "MANUFACTURING_READ_PLAN_INVALID"
        );
        // Attachment-purchase witness/modules byte bounds fail closed.
        for bad in [
            NativeReadPlanScope {
                witness: Some("x".repeat(16385)),
                ..scope()
            },
            NativeReadPlanScope {
                witness: Some(String::new()),
                ..scope()
            },
            NativeReadPlanScope {
                modules_json: Some("x".repeat(513)),
                ..scope()
            },
            NativeReadPlanScope {
                modules_json: Some(String::new()),
                ..scope()
            },
        ] {
            assert_eq!(
                plan(kinds::RD_ATTACHMENT_PURCHASE_ALLOWED_READ, &bad)
                    .unwrap_err()
                    .code,
                "MANUFACTURING_READ_PLAN_INVALID"
            );
            assert_eq!(
                plan(kinds::GUARD_ATTACHMENT_PURCHASE_SOURCE, &bad)
                    .unwrap_err()
                    .code,
                "MANUFACTURING_READ_PLAN_INVALID"
            );
        }
        // Exactly at both bounds plans successfully.
        let at_bounds = NativeReadPlanScope {
            witness: Some("x".repeat(16384)),
            modules_json: Some("x".repeat(512)),
            ..scope()
        };
        assert!(plan(kinds::RD_ATTACHMENT_PURCHASE_ALLOWED_READ, &at_bounds).is_ok());
        assert!(plan(kinds::GUARD_ATTACHMENT_PURCHASE_SOURCE, &at_bounds).is_ok());
    }

    #[test]
    fn guard_kinds_plan_the_exact_assertion_condition() {
        let value = plan(kinds::GUARD_APPROVED_SPECIFICATION, &scope()).unwrap();
        assert_eq!(
            value["statement"]["sql"],
            kinds::GUARD_PLAN_APPROVED_SPECIFICATION.sql
        );
        assert_eq!(
            value["statement"]["values"],
            serde_json::json!(["record-1", "company-1", "3"])
        );
        assert!(
            plan(
                kinds::GUARD_APPROVED_SPECIFICATION,
                &NativeReadPlanScope::default()
            )
            .is_err()
        );
    }

    #[test]
    fn lock_registry_is_closed_and_bounded() {
        for kind in kinds::lock_kinds() {
            let lock = kinds::lock_plan(kind).unwrap();
            assert_eq!(lock.bind_count, lock.sql.matches('?').count(), "{kind}");
            assert!(
                lock.sql.starts_with("LOCK TABLE ") || lock.sql.ends_with(" FOR UPDATE"),
                "{kind}"
            );
        }
        assert!(!kinds::is_owner_lock("manufacturing_lock_bogus"));
        assert!(!kinds::is_owner_lock("inventory_lock_sources"));
    }

    #[test]
    fn route_configuration_requires_distinct_registered_targets() {
        struct Noop;
        impl NativeReadPlanBackend for Noop {
            fn plan<'a>(&'a self, request: NativeReadPlanRequest<'a>) -> NativeReadPlanFuture<'a> {
                let value = plan(request.kind, request.scope);
                Box::pin(async move { value })
            }
        }
        let target = || NativeReadPlanTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend: Arc::new(Noop),
        };
        assert!(native_manufacturing_read_router(vec![target()]).is_ok());
        assert!(native_manufacturing_read_router(vec![]).is_err());
        assert!(native_manufacturing_read_router(vec![target(), target()]).is_err());
        assert!(valid_origin("https://acme.example.test:3443"));
        assert!(!valid_origin("http://acme.example.test"));
        assert!(valid_slug("acme-dev_1"));
        assert!(!valid_slug("Acme"));
    }
    #[test]
    fn posting_eng_kind_assembles_and_requires_segment() {
        let good = NativeReadPlanScope {
            eng_scheduled: Some(ENG_HTTP_SEGMENT.into()),
            ..scope()
        };
        let value = plan(kinds::RD_POSTING_SETUP_ENTRY_ENG, &good).unwrap();
        let sql = value["statement"]["sql"].as_str().unwrap();
        assert!(sql.contains(ENG_HTTP_SEGMENT));
        assert!(!sql.contains("__ENG_SCHEDULED__"));
        assert_eq!(value["statement"]["values"].as_array().unwrap().len(), 14);
        let missing = NativeReadPlanScope {
            eng_scheduled: None,
            ..scope()
        };
        assert_eq!(
            plan(kinds::RD_POSTING_SETUP_ENTRY_ENG, &missing).unwrap_err().code,
            "MANUFACTURING_READ_SCOPE_REQUIRED"
        );
        let bad = NativeReadPlanScope {
            eng_scheduled: Some("FALSE".into()),
            ..scope()
        };
        assert_eq!(
            plan(kinds::RD_POSTING_SETUP_ENTRY_ENG, &bad).unwrap_err().code,
            "MANUFACTURING_READ_PLAN_INVALID"
        );
    }

}
