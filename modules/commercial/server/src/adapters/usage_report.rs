//! Owner-local router for the two retained usage report reads:
//! `GET /api/v1/holdings/{holding_slug}/usage` and
//! `GET /api/v1/platform/billing/usage`.
//!
//! Both reports are projection-backed: the control-DB snapshot headers and
//! meter rows already refreshed by the wave-2 owner writes (the same facts
//! lane 37 serves as `usage-projection-facts`). Month resolution mirrors the
//! retained TypeScript `resolveUsageMonth`: absent means the registered
//! current month, otherwise a valid `YYYY-MM` not after the current month
//! (`INVALID_MONTH`, 422). Actor permission and Holding binding registries
//! stay composition responsibilities; targets repeat the Holding identity in
//! the `x-erpx-context-holding` header exactly as lane 37 requires.

use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, header, routing::get,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use sqlx::Row;

use crate::adapters::native_lane_37::domain::{
    MeterRowFact, SQL_PROJECTION_METERS_PG, SQL_PROJECTION_SNAPSHOTS_PG, SnapshotHeaderFact,
    valid_id, valid_month, valid_slug,
};

const CONTEXT_HOLDING: HeaderName = HeaderName::from_static("x-erpx-context-holding");

/// Holding-filtered projection statements: the lane 37 month statements with
/// one additional exact Holding bind, keeping column order byte-identical.
pub const SQL_SNAPSHOTS_BY_HOLDING_PG: &str = concat!(
    "SELECT holding_id,ai_coverage,storage_coverage,seat_coverage,seat_source_count,unreconciled_originals,\n",
    "      active_seat_count,active_seat_observed_at\n",
    "      FROM billing_usage_snapshots WHERE month=$1 AND holding_id=$2"
);
pub const SQL_METERS_BY_HOLDING_PG: &str = concat!(
    "SELECT holding_id,month,source_key,company_id,company_name,branch_id,branch_name,\n",
    "      meter_kind,funding_source,pricing_status,quantity,input_tokens,output_tokens,\n",
    "      average_daily_bytes,active_at_period_end,request_status,gateway_status,provider,model,\n",
    "      units_json::text units_json,cost_status,verified_cost_satang,cost_evidence_key,\n",
    "      cost_reconciled_at,active_from,active_until,byte_milliseconds::text byte_milliseconds\n",
    "      FROM billing_usage_meters WHERE month=$1 AND holding_id=$2"
);

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct UsageReportData {
    pub snapshots: Vec<SnapshotHeaderFact>,
    pub meters: Vec<MeterRowFact>,
}

pub type UsageReportFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Composition injects the control-DB projection reader. `holding_id: None`
/// is the platform-wide month read; `Some` filters every row to one Holding.
pub trait UsageReportRead: Send + Sync {
    fn report<'a>(
        &'a self,
        month: &'a str,
        holding_id: Option<&'a str>,
    ) -> UsageReportFuture<'a, UsageReportData>;
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "USAGE_REPORT_UNAVAILABLE",
        "The native Commercial usage report is unavailable.",
    )
}

fn invalid_month() -> BusinessError {
    BusinessError::invalid(
        "INVALID_MONTH",
        "Choose this month or an earlier month in YYYY-MM format.",
    )
}

fn invalid(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::invalid(code, message)
}

/// Resolve the report month against the composition-registered current month.
pub fn resolve_month(value: Option<&str>, current_month: &str) -> Result<String, BusinessError> {
    debug_assert!(valid_month(current_month));
    let month = value.unwrap_or(current_month);
    if !valid_month(month) || month > current_month {
        return Err(invalid_month());
    }
    Ok(month.to_owned())
}

fn text(row: &sqlx::postgres::PgRow, column: &str) -> Result<String, BusinessError> {
    row.try_get::<String, _>(column).map_err(|_| unavailable())
}
fn optional_text(
    row: &sqlx::postgres::PgRow,
    column: &str,
) -> Result<Option<String>, BusinessError> {
    row.try_get::<Option<String>, _>(column)
        .map_err(|_| unavailable())
}
fn integer(row: &sqlx::postgres::PgRow, column: &str) -> Result<i64, BusinessError> {
    row.try_get::<i64, _>(column).map_err(|_| unavailable())
}
fn optional_integer(
    row: &sqlx::postgres::PgRow,
    column: &str,
) -> Result<Option<i64>, BusinessError> {
    row.try_get::<Option<i64>, _>(column)
        .map_err(|_| unavailable())
}

fn snapshot(row: &sqlx::postgres::PgRow) -> Result<SnapshotHeaderFact, BusinessError> {
    Ok(SnapshotHeaderFact {
        holding_id: text(row, "holding_id")?,
        ai_coverage: text(row, "ai_coverage")?,
        storage_coverage: text(row, "storage_coverage")?,
        seat_coverage: text(row, "seat_coverage")?,
        seat_source_count: integer(row, "seat_source_count")?,
        unreconciled_originals: integer(row, "unreconciled_originals")?,
        active_seat_count: optional_integer(row, "active_seat_count")?,
        active_seat_observed_at: optional_integer(row, "active_seat_observed_at")?,
    })
}

fn meter(row: &sqlx::postgres::PgRow) -> Result<MeterRowFact, BusinessError> {
    Ok(MeterRowFact {
        holding_id: text(row, "holding_id")?,
        month: text(row, "month")?,
        source_key: text(row, "source_key")?,
        company_id: text(row, "company_id")?,
        company_name: text(row, "company_name")?,
        branch_id: optional_text(row, "branch_id")?,
        branch_name: optional_text(row, "branch_name")?,
        meter_kind: text(row, "meter_kind")?,
        funding_source: text(row, "funding_source")?,
        pricing_status: text(row, "pricing_status")?,
        quantity: integer(row, "quantity")?,
        input_tokens: integer(row, "input_tokens")?,
        output_tokens: integer(row, "output_tokens")?,
        average_daily_bytes: integer(row, "average_daily_bytes")?,
        active_at_period_end: row
            .try_get::<bool, _>("active_at_period_end")
            .map_err(|_| unavailable())?,
        request_status: optional_text(row, "request_status")?,
        gateway_status: optional_text(row, "gateway_status")?,
        provider: optional_text(row, "provider")?,
        model: optional_text(row, "model")?,
        units_json: optional_text(row, "units_json")?,
        cost_status: text(row, "cost_status")?,
        verified_cost_satang: optional_integer(row, "verified_cost_satang")?,
        cost_evidence_key: optional_text(row, "cost_evidence_key")?,
        cost_reconciled_at: optional_integer(row, "cost_reconciled_at")?,
        active_from: optional_integer(row, "active_from")?,
        active_until: optional_integer(row, "active_until")?,
        byte_milliseconds: optional_text(row, "byte_milliseconds")?,
    })
}

/// Owner Postgres reader over the injected control pool.
pub struct PgUsageReportRead {
    pool: DatabasePool,
}

impl PgUsageReportRead {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl UsageReportRead for PgUsageReportRead {
    fn report<'a>(
        &'a self,
        month: &'a str,
        holding_id: Option<&'a str>,
    ) -> UsageReportFuture<'a, UsageReportData> {
        let unit = PgUnitOfWork::new(self.pool.clone());
        let month = month.to_owned();
        let holding_id = holding_id.map(str::to_owned);
        Box::pin(async move {
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let month = month.clone();
                let holding_id = holding_id.clone();
                Box::pin(async move {
                    let (snapshots_sql, meters_sql) = match holding_id.as_deref() {
                        Some(_) => (SQL_SNAPSHOTS_BY_HOLDING_PG, SQL_METERS_BY_HOLDING_PG),
                        None => (SQL_PROJECTION_SNAPSHOTS_PG, SQL_PROJECTION_METERS_PG),
                    };
                    let mut snapshots_query = sqlx::query(snapshots_sql).bind(&month);
                    let mut meters_query = sqlx::query(meters_sql).bind(&month);
                    if let Some(holding) = holding_id.as_deref() {
                        snapshots_query = snapshots_query.bind(holding);
                        meters_query = meters_query.bind(holding);
                    }
                    let snapshots = snapshots_query
                        .fetch_all(&mut *connection)
                        .await
                        .map_err(|_| unavailable())?
                        .iter()
                        .map(snapshot)
                        .collect::<Result<Vec<_>, BusinessError>>()?;
                    let meters = meters_query
                        .fetch_all(&mut *connection)
                        .await
                        .map_err(|_| unavailable())?
                        .iter()
                        .map(meter)
                        .collect::<Result<Vec<_>, BusinessError>>()?;
                    Ok(UsageReportData { snapshots, meters })
                })
            })
            .await
            .map_err(|error| match error {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => unavailable(),
            })
        })
    }
}

/// Assemble the retained route payload: one holding header per snapshot and
/// the meter rows as items, `measured` with `partial` projection coverage.
pub fn report_value(month: &str, scope: &str, data: UsageReportData) -> serde_json::Value {
    let holdings: Vec<serde_json::Value> = data
        .snapshots
        .iter()
        .map(|s| {
            serde_json::json!({
                "holdingId": s.holding_id,
                "aiCoverage": s.ai_coverage,
                "storageCoverage": s.storage_coverage,
                "seatCoverage": s.seat_coverage,
                "seatSourceCount": s.seat_source_count,
                "unreconciledOriginals": s.unreconciled_originals,
                "activeSeatCount": s.active_seat_count,
                "activeSeatObservedAt": s.active_seat_observed_at,
            })
        })
        .collect();
    let items = serde_json::to_value(&data.meters).unwrap_or_else(|_| serde_json::json!([]));
    serde_json::json!({
        "data": {
            "month": month,
            "scope": scope,
            "holdings": holdings,
            "items": items,
            "measured": true,
            "coverage": "partial",
        }
    })
}

/// One exact registered Holding target (host + slug + Holding identity).
pub struct UsageHoldingTarget {
    pub host: String,
    pub holding_slug: String,
    pub holding_id: String,
    pub reader: Arc<dyn UsageReportRead>,
}

/// One exact registered platform host. The platform reader is shared; the
/// optional `holdingId` query filters its projection rows.
pub struct UsagePlatformTarget {
    pub host: String,
    pub reader: Arc<dyn UsageReportRead>,
}

struct UsageReportState {
    current_month: String,
    holdings: BTreeMap<(String, String), UsageHoldingTarget>,
    platforms: BTreeMap<String, UsagePlatformTarget>,
}

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "USAGE_REPORT_CONFIG_INVALID",
        "Use exact distinct registered Holding and platform targets.",
    )
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn request_invalid() -> BusinessError {
    invalid(
        "USAGE_REPORT_REQUEST_INVALID",
        "Use one bounded Commercial usage report read.",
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

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(request_invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| request_invalid()))
        .transpose()
}

/// Parse at most one `month` and, when allowed, one `holdingId`; reject any
/// duplicated or unknown key. Values are transport ids, never decoded SQL.
fn report_query(
    query: Option<&str>,
    allow_holding: bool,
) -> Result<(Option<String>, Option<String>), BusinessError> {
    let (mut month, mut holding) = (None, None);
    let Some(query) = query.filter(|value| !value.is_empty()) else {
        return Ok((None, None));
    };
    if query.len() > 256 {
        return Err(request_invalid());
    }
    for pair in query.split('&') {
        let (name, value) = pair.split_once('=').ok_or_else(request_invalid)?;
        if value.is_empty() || value.contains('%') {
            return Err(request_invalid());
        }
        match name {
            "month" if month.is_none() => month = Some(value.to_owned()),
            "holdingId" if allow_holding && holding.is_none() && valid_id(value) => {
                holding = Some(value.to_owned())
            }
            _ => return Err(request_invalid()),
        }
    }
    Ok((month, holding))
}

/// Build the usage report router. `current_month` is the composition clock's
/// `YYYY-MM`, registered once so month resolution never reads a wall clock.
pub fn router_with_readers(
    current_month: String,
    holdings: Vec<UsageHoldingTarget>,
    platforms: Vec<UsagePlatformTarget>,
) -> Result<Router, BusinessError> {
    if !valid_month(&current_month) {
        return Err(configuration_invalid());
    }
    let mut holding_map = BTreeMap::new();
    for target in holdings {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || !valid_id(&target.holding_id)
            || holding_map
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    let mut platform_map = BTreeMap::new();
    for target in platforms {
        if target.host.is_empty() || platform_map.insert(target.host.clone(), target).is_some() {
            return Err(configuration_invalid());
        }
    }
    if holding_map.is_empty() && platform_map.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(Router::new()
        .route("/api/v1/holdings/{holding_slug}/usage", get(holding_usage))
        .route("/api/v1/platform/billing/usage", get(platform_usage))
        .with_state(Arc::new(UsageReportState {
            current_month,
            holdings: holding_map,
            platforms: platform_map,
        })))
}

async fn holding_usage(
    State(state): State<Arc<UsageReportState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let host = unique_header(request.headers(), header::HOST)?
            .filter(|host| !host.is_empty())
            .ok_or_else(missing)?;
        let target = state
            .holdings
            .get(&(host.to_owned(), slug.clone()))
            .ok_or_else(missing)?;
        let context = unique_header(request.headers(), CONTEXT_HOLDING)?
            .filter(|value| valid_id(value))
            .ok_or_else(request_invalid)?;
        if context != target.holding_id {
            return Err(request_invalid());
        }
        let (month_value, _) = report_query(request.uri().query(), false)?;
        let month = resolve_month(month_value.as_deref(), &state.current_month)?;
        let data = target
            .reader
            .report(&month, Some(&target.holding_id))
            .await?;
        Ok::<_, BusinessError>(report_value(&month, "holding", data))
    }
    .await;
    match result {
        Ok(body) => bounded(body),
        Err(error) => error_response(error),
    }
}

async fn platform_usage(State(state): State<Arc<UsageReportState>>, request: Request) -> Response {
    let result = async move {
        let host = unique_header(request.headers(), header::HOST)?
            .filter(|host| !host.is_empty())
            .ok_or_else(missing)?;
        let target = state.platforms.get(host).ok_or_else(missing)?;
        let (month_value, holding_id) = report_query(request.uri().query(), true)?;
        let month = resolve_month(month_value.as_deref(), &state.current_month)?;
        let data = target.reader.report(&month, holding_id.as_deref()).await?;
        Ok::<_, BusinessError>(report_value(&month, "platform", data))
    }
    .await;
    match result {
        Ok(body) => bounded(body),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubRead;

    impl UsageReportRead for StubRead {
        fn report<'a>(
            &'a self,
            _month: &'a str,
            _holding_id: Option<&'a str>,
        ) -> UsageReportFuture<'a, UsageReportData> {
            Box::pin(async move { Ok(UsageReportData::default()) })
        }
    }

    fn holding_target() -> UsageHoldingTarget {
        UsageHoldingTarget {
            host: "acme.jesadakorn.com".to_owned(),
            holding_slug: "acme".to_owned(),
            holding_id: "h-1".to_owned(),
            reader: Arc::new(StubRead),
        }
    }

    fn platform_target() -> UsagePlatformTarget {
        UsagePlatformTarget {
            host: "admin.jesadakorn.com".to_owned(),
            reader: Arc::new(StubRead),
        }
    }

    #[test]
    fn configuration_requires_exact_distinct_targets_and_month() {
        assert!(
            router_with_readers(
                "2026-11".to_owned(),
                vec![holding_target()],
                vec![platform_target()],
            )
            .is_ok()
        );
        assert_eq!(
            router_with_readers("2026-13".to_owned(), vec![holding_target()], vec![])
                .unwrap_err()
                .code,
            "USAGE_REPORT_CONFIG_INVALID"
        );
        assert_eq!(
            router_with_readers("2026-11".to_owned(), vec![], vec![])
                .unwrap_err()
                .code,
            "USAGE_REPORT_CONFIG_INVALID"
        );
        assert_eq!(
            router_with_readers(
                "2026-11".to_owned(),
                vec![holding_target(), holding_target()],
                vec![],
            )
            .unwrap_err()
            .code,
            "USAGE_REPORT_CONFIG_INVALID"
        );
    }

    #[test]
    fn month_resolution_mirrors_the_retained_usage_period() {
        assert_eq!(resolve_month(None, "2026-11").expect("current"), "2026-11");
        assert_eq!(
            resolve_month(Some("2026-01"), "2026-11").expect("past"),
            "2026-01"
        );
        for bad in ["2026-12", "2026-13", "2026-1", "nov-2026", ""] {
            assert_eq!(
                resolve_month(Some(bad), "2026-11").unwrap_err().code,
                "INVALID_MONTH",
                "{bad}"
            );
        }
    }

    #[test]
    fn report_query_is_bounded_and_closed() {
        let (month, holding) =
            report_query(Some("month=2026-10&holdingId=h-1"), true).expect("query");
        assert_eq!(
            (month.as_deref(), holding.as_deref()),
            (Some("2026-10"), Some("h-1"))
        );
        assert_eq!(
            report_query(Some("holdingId=h-1"), false).unwrap_err().code,
            "USAGE_REPORT_REQUEST_INVALID"
        );
        for bad in [
            "month=2026-10&month=2026-10",
            "month=2026-10&scope=x",
            "month=%32%30%32%36",
        ] {
            assert_eq!(
                report_query(Some(bad), true).unwrap_err().code,
                "USAGE_REPORT_REQUEST_INVALID",
                "{bad}"
            );
        }
    }

    #[test]
    fn holding_statements_keep_lane37_columns_with_one_extra_bind() {
        for sql in [SQL_SNAPSHOTS_BY_HOLDING_PG, SQL_METERS_BY_HOLDING_PG] {
            assert!(sql.starts_with("SELECT "), "{sql}");
            assert_eq!(sql.matches("$1").count(), 1, "{sql}");
            assert_eq!(sql.matches("$2").count(), 1, "{sql}");
            assert!(sql.contains("holding_id=$2"), "{sql}");
            assert!(!sql.contains('?'), "{sql}");
            assert!(!sql.contains("INSERT"), "{sql}");
        }
        assert!(SQL_METERS_BY_HOLDING_PG.contains("units_json::text units_json"));
        assert!(SQL_METERS_BY_HOLDING_PG.contains("byte_milliseconds::text byte_milliseconds"));
    }

    #[test]
    fn report_value_pins_the_retained_route_shape() {
        let value = report_value("2026-11", "platform", UsageReportData::default());
        assert_eq!(
            value,
            serde_json::json!({"data": {
                "month": "2026-11", "scope": "platform", "holdings": [],
                "items": [], "measured": true, "coverage": "partial",
            }})
        );
    }

    #[test]
    fn error_status_mapping_is_closed() {
        assert_eq!(
            status(FailureKind::InvalidInput),
            StatusCode::UNPROCESSABLE_ENTITY
        );
        assert_eq!(
            status(FailureKind::Unavailable),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }
}
