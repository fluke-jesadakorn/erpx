//! Owner-local HTTP ingress for the native Finance trial-balance and
//! statements reads.
//!
//! Transport facts only: registered Host/Holding target, exact origin and
//! bounded exact query parsing (`periodId`, `chartId`, `startDate`,
//! `endDate`, as the TS trial-balance/statements route forwards). The
//! Account session, `finance.read` permission, Company scope and the
//! serializable owner unit (including `lock_finance_report_sources` and
//! `read_financial_report` in `finance_reports`) remain composition
//! responsibilities supplied through the backend trait; the router never
//! mints a session, actor, Company scope or permission. The trial-balance
//! `data` is the report's bare `trialBalance` array; the statements `data`
//! is the full report object, as the TS route returns them.
use crate::adapters::finance_reports::FinancialReport;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, get, header, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::{future::Future, pin::Pin, sync::Arc};

#[derive(Clone, Debug, Default, Serialize)]
#[cfg_attr(feature = "contracts", derive(ts_rs::TS, utoipa::ToSchema))]
#[serde(rename_all = "camelCase")]
pub struct FinancialReportQuery {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub period_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end_date: Option<String>,
}

pub type FinanceReportHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct FinanceReportHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub query: FinancialReportQuery,
}

/// Composition-owned session, authority and owner-unit adapter. The backend
/// resolves the full selected WorkContext (including `finance.read` and the
/// Company scope), locks the report sources, and runs
/// `read_financial_report` on that unit.
pub trait FinanceReportHttpBackend: Send + Sync {
    fn financial_report<'a>(
        &'a self,
        request: FinanceReportHttpRequest<'a>,
    ) -> FinanceReportHttpFuture<'a, FinancialReport>;
}

pub struct FinanceReportHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn FinanceReportHttpBackend>,
}

/// Explicit trusted configuration about the frontend runtime's NODE_ENV.
/// Supplied by composition, never inferred from Host or headers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FinanceReportOriginPolicy {
    Production,
    NonProduction,
}

pub struct FinanceReportHttpState {
    targets: BTreeMap<(String, String), FinanceReportHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a FinanceReportHttpTarget,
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
        "FINANCE_REPORT_QUERY_INVALID",
        "Use the financial report period, ledger and date range filters.",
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

fn valid_origin(origin: &str, host: &str, policy: FinanceReportOriginPolicy) -> bool {
    if origin == format!("https://{host}") {
        return true;
    }
    policy == FinanceReportOriginPolicy::NonProduction
        && origin == format!("https://{host}:3443")
        && host.ends_with(".erpx.localhost")
}

fn parse_query(raw: Option<&str>) -> Result<FinancialReportQuery, BusinessError> {
    let mut query = FinancialReportQuery::default();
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
            "periodId" if !value.is_empty() => query.period_id = Some(value),
            "chartId" if !value.is_empty() => query.chart_id = Some(value),
            "startDate" if !value.is_empty() => query.start_date = Some(value),
            "endDate" if !value.is_empty() => query.end_date = Some(value),
            "periodId" | "chartId" | "startDate" | "endDate" => {}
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

/// The trial-balance route's `data`: only the report's trial-balance rows.
fn trial_data(report: FinancialReport) -> Vec<Value> {
    report.trial_balance
}

impl FinanceReportHttpState {
    pub fn new(
        targets: Vec<FinanceReportHttpTarget>,
    ) -> Result<Self, BusinessError> {
        Self::new_with_origin_policy(targets, FinanceReportOriginPolicy::Production)
    }

    pub fn new_with_origin_policy(
        targets: Vec<FinanceReportHttpTarget>,
        policy: FinanceReportOriginPolicy,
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
                    "FINANCE_REPORT_HTTP_CONFIGURATION_INVALID",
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
    pub async fn trial_balance(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Response {
        match self.report_inner(headers, holding_slug, query_raw).await {
            Ok(report) => bounded(serde_json::json!({"data": trial_data(report)})),
            Err(error) => error_response(error),
        }
    }

    /// Exact GET handler used by both the Router and owner tests.
    pub async fn statements(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Response {
        match self.report_inner(headers, holding_slug, query_raw).await {
            Ok(report) => bounded(serde_json::json!({"data": report})),
            Err(error) => error_response(error),
        }
    }

    async fn report_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Result<FinancialReport, BusinessError> {
        let target = self.target(headers, holding_slug)?;
        let query = parse_query(query_raw)?;
        target
            .target
            .backend
            .financial_report(FinanceReportHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                headers,
                query,
            })
            .await
    }
}

async fn trial_balance_handler(
    State(state): State<Arc<FinanceReportHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    state
        .trial_balance(&parts.headers, &slug, parts.uri.query())
        .await
}

async fn statements_handler(
    State(state): State<Arc<FinanceReportHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    state
        .statements(&parts.headers, &slug, parts.uri.query())
        .await
}

/// Owner-local router; composition mounts it on the private native API.
pub fn finance_report_http_router(
    targets: Vec<FinanceReportHttpTarget>,
) -> Result<Router, BusinessError> {
    finance_report_http_router_with_origin_policy(
        targets,
        FinanceReportOriginPolicy::Production,
    )
}

pub fn finance_report_http_router_with_origin_policy(
    targets: Vec<FinanceReportHttpTarget>,
    policy: FinanceReportOriginPolicy,
) -> Result<Router, BusinessError> {
    let state = FinanceReportHttpState::new_with_origin_policy(targets, policy)?;
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/finance/trial-balance",
            get(trial_balance_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/finance/statements",
            get(statements_handler),
        )
        .with_state(Arc::new(state)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::finance_reports::{
        BalanceSheet, ProfitAndLoss, ReportDates,
    };

    fn sample_report() -> FinancialReport {
        FinancialReport {
            dates: ReportDates {
                start_date: Some("2026-01-01".to_owned()),
                end_date: Some("2026-01-31".to_owned()),
            },
            balance_sheet: BalanceSheet {
                assets: "10.00".to_owned(),
                liabilities: "0.00".to_owned(),
                equity: "10.00".to_owned(),
                recorded_equity: "10.00".to_owned(),
                unclosed_profit: "0.00".to_owned(),
            },
            profit_and_loss: ProfitAndLoss {
                revenue: "0.00".to_owned(),
                expenses: "0.00".to_owned(),
                other_income: "0.00".to_owned(),
                other_expenses: "0.00".to_owned(),
                net_profit: "0.00".to_owned(),
            },
            trial_balance: vec![serde_json::json!({"code": "1000", "balance": "10.00"})],
        }
    }

    #[test]
    fn parse_query_defaults_to_no_selector() {
        let query = parse_query(None).unwrap();
        assert!(query.period_id.is_none() && query.chart_id.is_none());
        assert!(query.start_date.is_none() && query.end_date.is_none());
        let query = parse_query(Some("periodId=&chartId=&startDate=&endDate=")).unwrap();
        assert!(query.period_id.is_none() && query.chart_id.is_none());
        assert!(query.start_date.is_none() && query.end_date.is_none());
    }

    #[test]
    fn parse_query_passes_filters_to_adapter() {
        let query = parse_query(Some(
            "periodId=period-1&chartId=chart-1&startDate=2026-01-01&endDate=2026-01-31",
        ))
        .unwrap();
        assert_eq!(query.period_id.as_deref(), Some("period-1"));
        assert_eq!(query.chart_id.as_deref(), Some("chart-1"));
        assert_eq!(query.start_date.as_deref(), Some("2026-01-01"));
        assert_eq!(query.end_date.as_deref(), Some("2026-01-31"));
    }

    #[test]
    fn parse_query_rejects_duplicates_unknowns_and_controls() {
        for raw in ["chartId=a&chartId=b", "bogus=1", "chartId=%ZZ", "chartId=a%01b", "chartId"] {
            let error = parse_query(Some(raw)).unwrap_err();
            assert_eq!(error.code, "FINANCE_REPORT_QUERY_INVALID", "{raw}");
        }
    }

    #[test]
    fn trial_data_projects_only_the_trial_balance_rows() {
        let rows = trial_data(sample_report());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("code").and_then(Value::as_str), Some("1000"));
        let value = serde_json::to_value(sample_report()).unwrap();
        assert!(value.get("trialBalance").is_some());
        assert!(value.get("balanceSheet").is_some());
    }

    #[test]
    fn state_rejects_duplicate_and_misorigined_targets() {
        struct Backend;
        impl FinanceReportHttpBackend for Backend {
            fn financial_report<'a>(
                &'a self,
                _request: FinanceReportHttpRequest<'a>,
            ) -> FinanceReportHttpFuture<'a, FinancialReport> {
                Box::pin(async { Ok(sample_report()) })
            }
        }
        let target = || FinanceReportHttpTarget {
            host: "acme.jesadakorn.com".to_owned(),
            holding_slug: "acme".to_owned(),
            origin: "https://acme.jesadakorn.com".to_owned(),
            backend: Arc::new(Backend),
        };
        assert!(FinanceReportHttpState::new(vec![target()]).is_ok());
        let duplicate = match FinanceReportHttpState::new(vec![target(), target()]) {
            Ok(_) => panic!("duplicate target accepted"),
            Err(error) => error,
        };
        assert_eq!(duplicate.code, "FINANCE_REPORT_HTTP_CONFIGURATION_INVALID");
        let mut misorigined = target();
        misorigined.origin = "https://other.example.com".to_owned();
        let error = match FinanceReportHttpState::new(vec![misorigined]) {
            Ok(_) => panic!("misorigined target accepted"),
            Err(error) => error,
        };
        assert_eq!(error.code, "FINANCE_REPORT_HTTP_CONFIGURATION_INVALID");
    }
}
