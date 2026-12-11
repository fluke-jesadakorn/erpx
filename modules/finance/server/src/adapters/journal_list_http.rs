//! Owner-local HTTP ingress for the native Finance journal list read.
//!
//! Transport facts only: registered Host/Holding target, exact origin and
//! bounded exact query parsing (`chart`, `status`, `cursor`, as the TS
//! journals route forwards). The Account session, `finance.read`
//! permission, Company scope and the serializable owner unit (including
//! `lock_journal_list_sources`) remain composition responsibilities supplied
//! through the backend trait; the router never mints a session, actor,
//! Company scope or permission. The `data` envelope is the full
//! `JournalList` page context the native journal client validates
//! (charts, chart, accounts, periods, dimensions, journals, nextCursor).
use crate::adapters::journal_list::JournalList;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, get, header, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::{future::Future, pin::Pin, sync::Arc};

#[derive(Clone, Debug, Default, Serialize)]
#[cfg_attr(feature = "contracts", derive(ts_rs::TS, utoipa::ToSchema))]
#[serde(rename_all = "camelCase")]
pub struct JournalListQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart: Option<String>,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

pub type FinanceJournalListHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct FinanceJournalListHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub query: JournalListQuery,
}

/// Composition-owned session, authority and owner-unit adapter. The backend
/// resolves the full selected WorkContext (including `finance.read` and the
/// Company scope), locks the list sources, and runs `read_journal_list`
/// on that unit.
pub trait FinanceJournalListHttpBackend: Send + Sync {
    fn journal_list<'a>(
        &'a self,
        request: FinanceJournalListHttpRequest<'a>,
    ) -> FinanceJournalListHttpFuture<'a, JournalList>;
}

pub struct FinanceJournalListHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn FinanceJournalListHttpBackend>,
}

/// Explicit trusted configuration about the frontend runtime's NODE_ENV.
/// Supplied by composition, never inferred from Host or headers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinanceJournalOriginPolicy {
    Production,
    NonProduction,
}

pub struct FinanceJournalListHttpState {
    targets: BTreeMap<(String, String), FinanceJournalListHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a FinanceJournalListHttpTarget,
    host: &'a str,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin.",
    )
}

fn query_invalid() -> BusinessError {
    BusinessError::invalid(
        "FINANCE_JOURNAL_QUERY_INVALID",
        "Use the journal list filters.",
    )
}

fn unique_header<'a>(
    headers: &'a HeaderMap,
    name: &str,
) -> Result<Option<&'a str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(query_invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| query_invalid()))
        .transpose()
}

fn valid_origin(origin: &str, host: &str, policy: FinanceJournalOriginPolicy) -> bool {
    if origin == format!("https://{host}") {
        return true;
    }
    policy == FinanceJournalOriginPolicy::NonProduction
        && origin == format!("https://{host}:3443")
        && host.ends_with(".erpx.localhost")
}

fn parse_query(raw: Option<&str>) -> Result<JournalListQuery, BusinessError> {
    let mut query = JournalListQuery {
        chart: None,
        status: String::new(),
        cursor: None,
    };
    let Some(raw) = raw.filter(|value| !value.is_empty()) else {
        return Ok(query);
    };
    let mut seen = BTreeSet::new();
    for pair in raw.split('&') {
        let (key, value) = pair.split_once('=').ok_or_else(query_invalid)?;
        let key = percent_decode(key).ok_or_else(query_invalid)?;
        let value = percent_decode(value).ok_or_else(query_invalid)?;
        if value.len() > 2000
            || value.chars().any(char::is_control)
            || key.chars().any(char::is_control)
            || !seen.insert(key.clone())
        {
            return Err(query_invalid());
        }
        match key.as_str() {
            "chart" if !value.is_empty() => query.chart = Some(value),
            "status" => query.status = value,
            "cursor" if !value.is_empty() => query.cursor = Some(value),
            "chart" | "cursor" => {}
            _ => return Err(query_invalid()),
        }
    }
    Ok(query)
}

fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => decoded.push(b' '),
            b'%' => {
                let hex = bytes.get(index + 1..index + 3)?;
                let digit = |byte: u8| -> Option<u8> {
                    match byte {
                        b'0'..=b'9' => Some(byte - b'0'),
                        b'a'..=b'f' => Some(byte - b'a' + 10),
                        b'A'..=b'F' => Some(byte - b'A' + 10),
                        _ => None,
                    }
                };
                decoded.push((digit(hex[0])? << 4) | digit(hex[1])?);
                index += 2;
            }
            byte => decoded.push(byte),
        }
        index += 1;
    }
    String::from_utf8(decoded).ok()
}

fn status_code(kind: FailureKind) -> StatusCode {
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
        status_code(error.kind),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

fn bounded(body: impl serde::Serialize) -> Response {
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

impl FinanceJournalListHttpState {
    pub fn new(
        targets: Vec<FinanceJournalListHttpTarget>,
    ) -> Result<Self, BusinessError> {
        Self::new_with_origin_policy(targets, FinanceJournalOriginPolicy::Production)
    }

    pub fn new_with_origin_policy(
        targets: Vec<FinanceJournalListHttpTarget>,
        policy: FinanceJournalOriginPolicy,
    ) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || target.holding_slug.is_empty()
                || target.holding_slug.len() > 128
                || !target.holding_slug.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-')
                })
                || target.host.contains('/')
                || target.host.contains(':')
                || !valid_origin(&target.origin, &target.host, policy)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(BusinessError::invalid(
                    "FINANCE_JOURNAL_HTTP_CONFIGURATION_INVALID",
                    "Use exact distinct registered Holding targets.",
                ));
            }
        }
        Ok(Self {
            targets: configured,
        })
    }

    fn target<'a>(
        &'a self,
        headers: &'a HeaderMap,
        holding_slug: &str,
    ) -> Result<ParsedTarget<'a>, BusinessError> {
        let host = unique_header(headers, "host")?
            .filter(|value| !value.is_empty())
            .ok_or_else(missing)?;
        let target = self
            .targets
            .get(&(host.to_owned(), holding_slug.to_owned()))
            .ok_or_else(missing)?;
        let origin = unique_header(headers, "origin")?;
        if origin.is_some_and(|value| value != target.origin) {
            return Err(origin_forbidden());
        }
        Ok(ParsedTarget { target, host })
    }

    /// Exact GET handler used by both the Router and owner tests.
    pub async fn journal_list(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Response {
        match self.journal_list_inner(headers, holding_slug, query_raw).await {
            Ok(data) => bounded(serde_json::json!({"data": data})),
            Err(error) => error_response(error),
        }
    }

    async fn journal_list_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Result<JournalList, BusinessError> {
        let target = self.target(headers, holding_slug)?;
        let query = parse_query(query_raw)?;
        target
            .target
            .backend
            .journal_list(FinanceJournalListHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                headers,
                query,
            })
            .await
    }
}

async fn journal_list_handler(
    State(state): State<Arc<FinanceJournalListHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    state
        .journal_list(&parts.headers, &slug, parts.uri.query())
        .await
}

/// Owner-local router; composition mounts it on the private native API.
pub fn finance_journal_list_http_router(
    targets: Vec<FinanceJournalListHttpTarget>,
) -> Result<Router, BusinessError> {
    finance_journal_list_http_router_with_origin_policy(
        targets,
        FinanceJournalOriginPolicy::Production,
    )
}

pub fn finance_journal_list_http_router_with_origin_policy(
    targets: Vec<FinanceJournalListHttpTarget>,
    policy: FinanceJournalOriginPolicy,
) -> Result<Router, BusinessError> {
    let state = FinanceJournalListHttpState::new_with_origin_policy(targets, policy)?;
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/finance/journals",
            get(journal_list_handler),
        )
        .with_state(Arc::new(state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_query_defaults_to_all_statuses() {
        let query = parse_query(None).unwrap();
        assert_eq!(query.status, "");
        assert!(query.chart.is_none() && query.cursor.is_none());
        let query = parse_query(Some("chart=&cursor=42%3Ajournal-1")).unwrap();
        assert!(query.chart.is_none());
        assert_eq!(query.cursor.as_deref(), Some("42:journal-1"));
    }

    #[test]
    fn parse_query_passes_filters_to_adapter() {
        let query = parse_query(Some("chart=chart-1&status=draft&cursor=7%3Aj-2")).unwrap();
        assert_eq!(query.chart.as_deref(), Some("chart-1"));
        assert_eq!(query.status, "draft");
        assert_eq!(query.cursor.as_deref(), Some("7:j-2"));
    }

    #[test]
    fn parse_query_rejects_duplicates_unknowns_and_controls() {
        for raw in ["status=a&status=b", "bogus=1", "cursor=%ZZ", "chart=a%01b", "status"] {
            let error = parse_query(Some(raw)).unwrap_err();
            assert_eq!(error.code, "FINANCE_JOURNAL_QUERY_INVALID", "{raw}");
        }
    }
}
