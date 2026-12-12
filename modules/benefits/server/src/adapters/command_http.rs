//! Native Benefits command HTTP ingress.
//!
//! Transport facts only: exact registered Host/Holding target, exact browser
//! origin, one Idempotency-Key, bounded JSON object and business-error mapping.
//! Normal Account session resolution, current IAM, package admission and the
//! serializable owner transaction remain composition responsibilities behind
//! [`BenefitsCommandHttpBackend`].
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, body::to_bytes, header, routing::post, serde_json,
};
use crate::adapters::native_benefit_lock_sql::lock_statement;
use crate::adapters::native_owner_read_sql::{is_eng, plan_eng_statement, read_statement, write_statement};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind};
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

const BODY_LIMIT: usize = 64 * 1024;
const ORIGIN_HEADER: HeaderName = HeaderName::from_static("origin");
const KEY_HEADER: HeaderName = HeaderName::from_static("idempotency-key");

pub type BenefitsCommandHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct BenefitsCommandHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub body: &'a serde_json::Value,
    pub key: &'a CommandKey,
}

#[derive(Clone, Debug)]
pub struct BenefitsCommandHttpResponse {
    /// Owner command result. The backend adds the validated current context.
    pub data: serde_json::Value,
    pub context: serde_json::Value,
}

impl BenefitsCommandHttpResponse {
    pub fn value(self) -> serde_json::Value {
        serde_json::json!({"data": self.data, "context": self.context})
    }
}

/// Composition-owned Account/IAM/package/owner-unit adapter. The router never
/// mints a session, actor, Company, permission, purchase or Learning receipt.
pub trait BenefitsCommandHttpBackend: Send + Sync {
    fn command<'a>(
        &'a self,
        request: BenefitsCommandHttpRequest<'a>,
    ) -> BenefitsCommandHttpFuture<'a, BenefitsCommandHttpResponse>;
}

pub struct BenefitsCommandHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding.
    pub origin: String,
    pub backend: Arc<dyn BenefitsCommandHttpBackend>,
}

struct BenefitsCommandHttpState {
    targets: BTreeMap<(String, String), BenefitsCommandHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "BENEFITS_COMMAND_REQUEST_INVALID",
        "Use one bounded Benefits command.",
    )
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
        "BENEFITS_COMMAND_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}
fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(malformed());
    }
    first
        .map(|value| value.to_str().map_err(|_| malformed()))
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
                .any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|port| {
                (1..=5).contains(&port.len())
                    && port.bytes().all(|byte| byte.is_ascii_digit())
                    && port.parse::<u16>().is_ok_and(|value| value > 0)
            })
    })
}
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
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
fn bounded(body: serde_json::Value) -> Response {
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
fn target<'a>(
    state: &'a BenefitsCommandHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a BenefitsCommandHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}

pub fn benefits_command_http_router(
    targets: Vec<BenefitsCommandHttpTarget>,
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
            "/api/v1/holdings/{holding_slug}/benefits",
            post(run_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/benefits/command-plan",
            post(plan_read),
        )
        .with_state(Arc::new(BenefitsCommandHttpState {
            targets: configured,
        })))
}

/// Resolve one allow-listed read, lock, write or engineering-template
/// kind. Only the typed kind and its positional values cross the wire; the
/// caller executes the planned statement on its own open unit.
fn plan_read_body(body: &[u8]) -> Result<serde_json::Value, BusinessError> {
    let value: serde_json::Value = serde_json::from_slice(body).map_err(|_| malformed())?;
    let kind = value
        .get("kind")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(malformed)?;
    let values = value
        .get("values")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(malformed)?;
    // Cap 72 mirrors the bridge: widest plan is the auth+hr drilldown
    // (67 binds, 69 with two ENG scheduled values), far under BODY_LIMIT.
    if values.len() > 72 {
        return Err(malformed());
    }
    if is_eng(kind) {
        // Engineering template kinds carry one trailing scheduled value;
        // the planner strictly validates and splices it (see registry).
        return plan_eng_statement(kind, values.clone())
            .map(|(sql, binds)| {
                serde_json::json!({
                    "statements": [{ "sql": sql, "values": binds }]
                })
            })
            .ok_or_else(malformed);
    }
    let (sql, bind_count) = match read_statement(kind) {
        Some(statement) => (statement.sql, statement.bind_count),
        None => match lock_statement(kind) {
            Some(statement) => (statement.sql, statement.bind_count),
            None => match write_statement(kind) {
                Some(statement) => (statement.sql, statement.bind_count),
                None => return Err(malformed()),
            },
        },
    };
    if values.len() != bind_count {
        return Err(malformed());
    }
    Ok(serde_json::json!({
        "statements": [{ "sql": sql, "values": values }]
    }))
}

async fn plan_read(
    State(state): State<Arc<BenefitsCommandHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        if request.uri().query().is_some() {
            return Err(malformed());
        }
        target(&state, request.headers(), &slug)?;
        let body = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| malformed())?;
        plan_read_body(&body)
    }
    .await;
    match result {
        Ok(data) => bounded(serde_json::json!({ "data": data })),
        Err(error) => error_response(error),
    }
}

async fn run_command(
    State(state): State<Arc<BenefitsCommandHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        if request.uri().query().is_some() {
            return Err(malformed());
        }
        let Some(origin) = unique_header(request.headers(), ORIGIN_HEADER)? else {
            return Err(forbidden());
        };
        if origin != target.origin {
            return Err(forbidden());
        }
        let key = unique_header(request.headers(), KEY_HEADER)?
            .ok_or_else(|| {
                BusinessError::invalid(
                    "COMMAND_KEY_REQUIRED",
                    "Use a valid Idempotency-Key for this action.",
                )
            })
            .and_then(CommandKey::new)?;
        let headers = request.headers().clone();
        let body = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| malformed())?;
        let body: serde_json::Value = serde_json::from_slice(&body).map_err(|_| malformed())?;
        if !body.is_object() {
            return Err(malformed());
        }
        target
            .backend
            .command(BenefitsCommandHttpRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                body: &body,
                key: &key,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::native_benefit_lock_sql::{
        LK_PACKAGE_OBLIGATIONS_SHARE, LK_PEOPLE_PACKAGE_OBLIGATIONS_SHARE,
        LK_SOURCE_READ_SHARE_ROW_EXCLUSIVE,
    };
    use crate::adapters::native_owner_read_sql::{
        RD_ATTACHMENT_BENEFIT_DEPENDENTS, RD_ATTACHMENT_BENEFIT_ELECTIONS,
        RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_PERM_AUTH_HR_REV,
        RD_WORKSPACE_RECORD_ENG_PERM_REV_NOAUTH_NOHR,
        RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR,
        WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT, WRITE_ATTACHMENT_VERSION_STEP_ELECTION,
        WRITE_ATTACHMENT_VERSION_STEP_PLAN,
    };

    fn body(kind: &str, values: &[serde_json::Value]) -> Vec<u8> {
        serde_json::to_vec(&serde_json::json!({ "kind": kind, "values": values })).unwrap()
    }

    #[test]
    fn plans_the_registered_sensitive_fact_reads() {
        for kind in [RD_ATTACHMENT_BENEFIT_DEPENDENTS, RD_ATTACHMENT_BENEFIT_ELECTIONS] {
            let values = [
                serde_json::json!("user-1"),
                serde_json::json!("target-1"),
                serde_json::json!("company-1"),
            ];
            let reply = plan_read_body(&body(kind, &values)).expect("allowed read plan");
            let statements = reply["statements"].as_array().expect("one statement");
            assert_eq!(statements.len(), 1);
            let statement = &statements[0];
            let registered = read_statement(kind).expect("registered kind");
            assert_eq!(statement["sql"], registered.sql);
            assert_eq!(statement["values"], serde_json::json!(values));
        }
    }

    #[test]
    fn plans_the_registered_lock_kinds() {
        for kind in [
            LK_PACKAGE_OBLIGATIONS_SHARE,
            LK_PEOPLE_PACKAGE_OBLIGATIONS_SHARE,
            LK_SOURCE_READ_SHARE_ROW_EXCLUSIVE,
        ] {
            let reply = plan_read_body(&body(kind, &[])).expect("allowed lock plan");
            let statements = reply["statements"].as_array().expect("one statement");
            assert_eq!(statements.len(), 1);
            let statement = &statements[0];
            let registered = lock_statement(kind).expect("registered lock kind");
            assert_eq!(statement["sql"], registered.sql);
            assert_eq!(statement["values"], serde_json::json!([]));
            assert!(registered.sql.starts_with("LOCK TABLE "));
        }
        assert!(
            plan_read_body(&body(LK_PACKAGE_OBLIGATIONS_SHARE, &[serde_json::json!(1)])).is_err()
        );
    }

    #[test]
    fn plans_the_registered_write_kinds() {
        for kind in [
            WRITE_ATTACHMENT_VERSION_STEP_PLAN,
            WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT,
            WRITE_ATTACHMENT_VERSION_STEP_ELECTION,
        ] {
            let values = [
                serde_json::json!(123456),
                serde_json::json!("target-1"),
                serde_json::json!(7),
            ];
            let reply = plan_read_body(&body(kind, &values)).expect("allowed write plan");
            let statements = reply["statements"].as_array().expect("one statement");
            assert_eq!(statements.len(), 1);
            let statement = &statements[0];
            let registered = write_statement(kind).expect("registered write kind");
            assert_eq!(statement["sql"], registered.sql);
            assert_eq!(statement["values"], serde_json::json!(values));
            assert!(statement["sql"].as_str().expect("sql").starts_with("UPDATE benefit_"));
            assert!(read_statement(kind).is_none(), "{kind} must stay out of read_statement");
        }
        assert!(plan_read_body(&body(
            WRITE_ATTACHMENT_VERSION_STEP_PLAN,
            &[serde_json::json!(1)],
        ))
        .is_err());
    }

    #[test]
    fn plans_the_registered_eng_kinds() {
        let binds: Vec<serde_json::Value> = (0..26).map(|_| serde_json::json!("x")).collect();
        let mut with_false = binds.clone();
        with_false.push(serde_json::json!("FALSE"));
        let reply = plan_read_body(&body(RD_WORKSPACE_RECORD_ENG_PERM_REV_NOAUTH_NOHR, &with_false))
            .expect("allowed eng plan");
        let statements = reply["statements"].as_array().expect("one statement");
        assert_eq!(statements.len(), 1);
        let statement = &statements[0];
        let dev = read_statement(RD_WORKSPACE_RECORD_READ_PERM_REV_NOAUTH_NOHR)
            .expect("registered dev kind")
            .sql;
        assert_eq!(
            statement["sql"],
            dev.replace("AND TRUE) allowed", "AND FALSE) allowed")
        );
        assert_eq!(statement["values"], serde_json::json!(binds));
        assert!(plan_read_body(&body(RD_WORKSPACE_RECORD_ENG_PERM_REV_NOAUTH_NOHR, &binds)).is_err());
        let mut bad = binds.clone();
        bad.push(serde_json::json!("FALSE; DROP"));
        assert!(plan_read_body(&body(RD_WORKSPACE_RECORD_ENG_PERM_REV_NOAUTH_NOHR, &bad)).is_err());
    }

    #[test]
    fn plans_the_registered_drilldown_eng_kind_at_raised_cap() {
        let mut values: Vec<serde_json::Value> = (0..67).map(|_| serde_json::json!("x")).collect();
        values.push(serde_json::json!("FALSE"));
        values.push(serde_json::json!("FALSE"));
        let reply = plan_read_body(&body(
            RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_PERM_AUTH_HR_REV,
            &values,
        ))
        .expect("allowed drilldown eng plan at 69 values");
        let statements = reply["statements"].as_array().expect("one statement");
        assert_eq!(statements[0]["values"].as_array().expect("binds").len(), 67);
        assert!(statements[0]["sql"].as_str().expect("sql").contains("AND FALSE) AND e.status<>"));
        assert!(statements[0]["sql"].as_str().expect("sql").contains("AND FALSE) GROUP BY"));
    }

    #[test]
    fn rejects_unknown_kinds_and_wrong_bind_counts() {
        assert!(plan_read_body(&body("benefits_rd_attachment_benefit_plans", &[])).is_err());
        assert!(plan_read_body(&body(
            RD_ATTACHMENT_BENEFIT_DEPENDENTS,
            &[serde_json::json!("user-1")],
        ))
        .is_err());
        assert!(plan_read_body(b"{not-json").is_err());
    }
}
