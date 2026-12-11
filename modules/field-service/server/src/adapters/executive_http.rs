//! Native Field executive axum ingress (owner-local port).
//!
//! Exact path (composition mounts the router; retained routes are not
//! deleted by this crate):
//! - `GET /api/v1/holdings/{holding_slug}/field-service/executive`
//!
//! Transport facts only: exact registered Host/Holding pair, exact browser
//! Origin when present, the closed registered query keys (parsed and
//! domain-validated in [`crate::application::executive_http`]), empty body,
//! and error mapping — mirroring `workspace_detail_http`. The backend is the
//! composition port: it resolves the Account session/current Company scope
//! and executes the existing owner Postgres candidates
//! (`read_field_executive_candidates` / `read_field_evidence_candidates` in
//! [`crate::adapters::executive`]) on a serializable unit under the current
//! Records/IAM witnesses. No SQL, scope selector or label authority is
//! accepted from the wire beyond the registered query. Returned payload
//! keeps the retained `{context,data}` envelope pinned by the domain witness.
use crate::application::executive_http::{parse_query, project};
use crate::domain::executive::FieldExecutiveQuery;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router,
    State, StatusCode, body::to_bytes, header, routing::get, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

pub type FieldExecutiveFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct FieldExecutiveRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub holding_id: &'a str,
    pub query: &'a FieldExecutiveQuery,
    pub headers: &'a HeaderMap,
}

/// Composition executes the owner Postgres executive read above and returns
/// the exact `{context,data}` payload the retained route returned.
pub trait FieldExecutiveBackend: Send + Sync {
    fn executive<'a>(
        &'a self,
        request: FieldExecutiveRequest<'a>,
    ) -> FieldExecutiveFuture<'a, Value>;
}

pub struct FieldExecutiveTarget {
    pub host: String,
    pub holding_slug: String,
    pub holding_id: String,
    pub origin: String,
    pub backend: Arc<dyn FieldExecutiveBackend>,
}

pub struct FieldExecutiveState {
    targets: BTreeMap<(String, String), FieldExecutiveTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "FIELD_SERVICE_EXECUTIVE_INVALID",
        "Use one bounded Field executive read.",
    )
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "FIELD_SERVICE_EXECUTIVE_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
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
fn bounded(value: Value) -> Response {
    let mut response = (StatusCode::OK, Json(value)).into_response();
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
fn unique_header<'a>(
    headers: &'a HeaderMap,
    name: HeaderName,
) -> Result<Option<&'a str>, BusinessError> {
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

impl FieldExecutiveState {
    pub fn new(targets: Vec<FieldExecutiveTarget>) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || !valid_slug(&target.holding_slug)
                || target.holding_id.is_empty()
                || target.holding_id.len() > 200
                || !valid_origin(&target.origin)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(configuration_invalid());
            }
        }
        Ok(Self { targets: configured })
    }

    fn target<'a>(
        &'a self,
        headers: &'a HeaderMap,
        slug: &str,
    ) -> Result<&'a FieldExecutiveTarget, BusinessError> {
        let host = unique_header(headers, header::HOST)?
            .filter(|value| !value.is_empty())
            .ok_or_else(missing)?;
        let target = self
            .targets
            .get(&(host.to_owned(), slug.to_owned()))
            .ok_or_else(missing)?;
        if unique_header(headers, header::ORIGIN)?.is_some_and(|origin| origin != target.origin) {
            return Err(BusinessError::new(
                FailureKind::Forbidden,
                "ORIGIN_FORBIDDEN",
                "Use the application origin.",
            ));
        }
        Ok(target)
    }

    /// Socket-free dispatch used by the axum handler and parity tests.
    pub async fn executive(
        &self,
        headers: &HeaderMap,
        slug: &str,
        raw_query: Option<&str>,
    ) -> Response {
        match self.executive_inner(headers, slug, raw_query).await {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }
    async fn executive_inner(
        &self,
        headers: &HeaderMap,
        slug: &str,
        raw_query: Option<&str>,
    ) -> Result<Value, BusinessError> {
        let query = parse_query(raw_query)?;
        let target = self.target(headers, slug)?;
        let value = target
            .backend
            .executive(FieldExecutiveRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                holding_id: &target.holding_id,
                query: &query,
                headers,
            })
            .await?;
        project(value, &query)
    }
}

/// Build the exact Holding-target executive router. Every target must be a
/// distinct registered host/slug pair with a valid browser Origin and a
/// non-empty Holding identifier.
pub fn field_executive_router(targets: Vec<FieldExecutiveTarget>) -> Result<Router, BusinessError> {
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/field-service/executive",
            get(read_executive),
        )
        .with_state(Arc::new(FieldExecutiveState::new(targets)?)))
}

async fn read_executive(
    State(state): State<Arc<FieldExecutiveState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let raw_query = request.uri().query().map(str::to_owned);
    let headers = request.headers().clone();
    if to_bytes(request.into_body(), 0).await.is_err() {
        return error_response(malformed());
    }
    state
        .executive(&headers, &slug, raw_query.as_deref())
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_and_slug_admission_is_closed() {
        assert!(valid_origin("https://acme.jesadakorn.com"));
        assert!(!valid_origin("http://acme.jesadakorn.com"));
        assert!(!valid_origin("https://acme.jesadakorn.com/path"));
        assert!(valid_slug("acme"));
        assert!(!valid_slug("Acme"));
    }

    struct Noop;
    impl FieldExecutiveBackend for Noop {
        fn executive<'a>(
            &'a self,
            _: FieldExecutiveRequest<'a>,
        ) -> FieldExecutiveFuture<'a, Value> {
            Box::pin(async {
                Err(BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found."))
            })
        }
    }

    #[test]
    fn configured_targets_must_be_distinct() {
        let target = || FieldExecutiveTarget {
            host: "acme.jesadakorn.com".into(),
            holding_slug: "acme".into(),
            holding_id: "holding".into(),
            origin: "https://acme.jesadakorn.com".into(),
            backend: Arc::new(Noop),
        };
        assert!(FieldExecutiveState::new(vec![target()]).is_ok());
        assert!(FieldExecutiveState::new(vec![target(), target()]).is_err());
        let mut bad = target();
        bad.origin = "http://acme.jesadakorn.com".into();
        assert!(FieldExecutiveState::new(vec![bad]).is_err());
    }
}
