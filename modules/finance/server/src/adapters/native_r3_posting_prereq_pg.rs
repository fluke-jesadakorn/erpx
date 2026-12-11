//! Owner-local PostgreSQL `PostingPrereqHttpBackend` for the native R3
//! Finance posting prerequisites (supply + sales families).
//!
//! Composition mounts [`super::native_r3_posting_prereq_http::posting_prerequisites_router`]
//! with one [`PgPostingPrereqBackend`] built by
//! [`PgPostingPrereqBackend::for_holdings`]: per-Holding pools keyed by
//! holding slug (dispatched from `request.holding_slug`), the control
//! pool, the clock, and the two composition ports below. Every view
//! read and every create runs on one serializable Holding transaction
//! (`PgUnitOfWork` + `lock_finance_setup_sources`), mirroring the TS
//! owners (`supply-posting-prerequisites.ts`, `sales-posting-setup.ts`,
//! `commerce-posting-setup.ts`).
//!
//! Session proof stays composition-owned behind
//! [`PostingPrereqSessionPort`]; [`BridgePostingPrereqSessionPort`] is
//! the production binding and parses the exact bridge headers the TS
//! bridge sent (`x-erpx-context-*` / `x-erpx-workspace-*` + cookie),
//! delegating the proof to the composition
//! [`PostingPrereqSessionResolver`] and rejecting a session that
//! contradicts those facts, exactly like
//! `finance_chart_accounts_backend`. Purchased-capability reads stay
//! Commercial-owned behind [`PostingPrereqPurchasePort`] (the
//! `document_history` port shape; finance takes no Commercial
//! dependency), always in enforced mode and never consulting generic
//! `finance.accounting`: supply is the conjunction over
//! `SUPPLY_CAPABILITIES`, sales is strict `SALES_CAPABILITY`.
//! Unbound ports fail closed with
//! `FINANCE_POSTING_PREREQUISITES_UNAVAILABLE`.
//!
//! The `contextKey` image is byte-identical to the TS derivation: the
//! native-read row projections (explicit columns plus
//! `to_jsonb(row)::text source`, PG-rendered) serialized in TS key
//! order, the money image rows, the Commerce
//! `{configured,history}` state for supply, and the authority tuple
//! from the resolved session. Creates run the W369 family guards in
//! TS order (purchase verdict, then the supply chart/account history
//! guard, then the `contextKey` image) and then the `finance_setup`
//! writers under the supplied command key; a pre-existing receipt
//! switches the purchase purpose to `history` and skips the
//! history/context guards, as TS replay does (the writer itself
//! replays the stored result).
use super::document_history::{
    FinanceCapabilityPurpose, FinanceEnforcementMode, FinancePurchasedAccess,
};
use super::finance_setup::{
    AccountResult, ChartResult, CreateAccountInput, CreateChartInput, CreatePeriodInput,
    PeriodResult, create_account, create_chart, create_period, lock_finance_setup_sources,
};
use super::native_r3_posting_prereq::{
    AccountRef, ChartRef, PeriodRef, PostingKind, PurchaseVerdict, RateRef, SALES_CAPABILITY,
    SUPPLY_CAPABILITIES, SalesDefaultRef, SalesViewFacts, SupplyViewFacts, data_unavailable,
    sales_context_changed, sales_require_command, sales_view, supply_context_changed,
    supply_require_command, supply_view,
};
use super::native_r3_posting_prereq_http::{
    PostingPrereqCreateHttpRequest, PostingPrereqHttpBackend, PostingPrereqHttpFuture,
    PostingPrereqViewHttpRequest,
};
use super::sales_invoice_create::SalesInvoiceCommandActor;
use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderName, header};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, PgWorkFuture, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "FINANCE_POSTING_PREREQUISITES_CONFIGURATION_INVALID",
        "Use exact distinct per-Holding posting prerequisite pools.",
    )
}

fn session_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "FINANCE_POSTING_PREREQUISITES_SESSION_REQUIRED",
        "Your session could not be confirmed for posting prerequisites.",
    )
}

fn session_mismatch() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "FINANCE_POSTING_PREREQUISITES_SESSION_MISMATCH",
        "The Finance session does not match this request context.",
    )
}

fn to_business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => data_unavailable(),
    }
}

/// Resolved Account session for one posting prerequisites request: the
/// command actor composition proved from the retained Account/Holding
/// session, the current effective permissions, and the WorkContext
/// authority facts the TS `contextKey` image hashes. Composition maps
/// its selected-work actor onto this projection; this backend never
/// mints an actor, a Company, a permission or an authority value.
#[derive(Clone, Debug)]
pub struct PostingPrereqSession {
    pub actor: SalesInvoiceCommandActor,
    pub permissions: Vec<String>,
    pub holding_id: String,
    /// TS `actor.authority ?? null`, carried as the exact JSON value.
    pub authority: Option<Value>,
    pub queued_assignment_version: Option<i64>,
    pub identity_version: Option<i64>,
    pub role_revision: Option<i64>,
    pub hr_appointment_version: Option<i64>,
    /// Every user id of the same person, for the sales
    /// `canReview`/`canApprove`/`canReject` self-review exclusion.
    pub person_user_ids: Vec<String>,
}

impl PostingPrereqSession {
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|value| value == permission)
    }

    /// TS view pre-check permission: `finance.write` when granted,
    /// otherwise `finance.approve`.
    pub fn view_permission(&self) -> &'static str {
        if self.has_permission("finance.write") {
            "finance.write"
        } else {
            "finance.approve"
        }
    }

    /// TS view authority gate (`authority-required`): holding scope, no
    /// branch/department narrowing, `finance.read` plus the view
    /// permission above.
    pub fn authority_ready(&self) -> bool {
        self.actor.scope_kind == "holding"
            && self.actor.branch_id.is_none()
            && self.actor.department_id.is_none()
            && self.has_permission("finance.read")
            && self.has_permission(self.view_permission())
    }
}

/// Session port supplied by composition. `host` and `holding_slug` are
/// the registered target the router already proved; `headers` carry
/// the Account session proof. An unresolvable session is an error,
/// never a default actor.
pub trait PostingPrereqSessionPort: Send + Sync {
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> PostingPrereqHttpFuture<'a, PostingPrereqSession>;
}

/// Fail-closed session port: no session, no actor, no owner call.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailablePostingPrereqSessionPort;

impl PostingPrereqSessionPort for UnavailablePostingPrereqSessionPort {
    fn resolve<'a>(
        &'a self,
        _host: &'a str,
        _holding_slug: &'a str,
        _headers: &'a HeaderMap,
    ) -> PostingPrereqHttpFuture<'a, PostingPrereqSession> {
        Box::pin(async move { Err(data_unavailable()) })
    }
}

/// Typed bridge facts handed to the composition session resolver: the
/// exact `x-erpx-context-*` / `x-erpx-workspace-*` header facts the
/// retained TS bridge sent, plus the raw session cookie. The resolver
/// must bind the returned session to these facts; the bridge port
/// re-checks the id facts it can compare owner-locally.
#[derive(Clone, Copy, Debug)]
pub struct PostingPrereqSessionContext<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub company_id: Option<&'a str>,
    pub assignment_id: Option<&'a str>,
    pub revision: Option<i64>,
    pub assignment_version: Option<i64>,
    pub branch_slug: Option<&'a str>,
    pub department_slug: Option<&'a str>,
    pub cookie: Option<&'a str>,
}

/// Composition-owned session proof (session cookie + selected work
/// context -> [`PostingPrereqSession`]). The default fails closed: an
/// unbound resolver never fabricates an actor, a Company or a
/// permission.
pub trait PostingPrereqSessionResolver: Send + Sync {
    fn resolve<'a>(
        &'a self,
        _context: PostingPrereqSessionContext<'a>,
    ) -> PostingPrereqHttpFuture<'a, PostingPrereqSession> {
        Box::pin(async move { Err(data_unavailable()) })
    }
}

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const CONTEXT_REVISION: HeaderName = HeaderName::from_static("x-erpx-context-revision");
const CONTEXT_ASSIGNMENT_VERSION: HeaderName =
    HeaderName::from_static("x-erpx-context-assignment-version");
const WORKSPACE_BRANCH: HeaderName = HeaderName::from_static("x-erpx-workspace-branch");
const WORKSPACE_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-workspace-department");

fn unique_header<'a>(
    headers: &'a HeaderMap,
    name: HeaderName,
) -> Result<Option<&'a str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(session_required());
    }
    first
        .map(|value| value.to_str().map_err(|_| session_required()))
        .transpose()
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 200
        && !value.chars().any(char::is_control)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b':'))
}

fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
}

fn context_revision(value: Option<&str>) -> Result<Option<i64>, BusinessError> {
    let Some(value) = value else {
        return Ok(None);
    };
    if value.is_empty() || value.len() > 19 || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(session_required());
    }
    value
        .parse::<i64>()
        .map(Some)
        .map_err(|_| session_required())
}

fn required_id<'a>(headers: &'a HeaderMap, name: HeaderName) -> Result<&'a str, BusinessError> {
    unique_header(headers, name)?
        .filter(|value| valid_id(value))
        .ok_or_else(session_required)
}

fn optional_slug<'a>(
    headers: &'a HeaderMap,
    name: HeaderName,
) -> Result<Option<&'a str>, BusinessError> {
    let value = unique_header(headers, name)?;
    match value {
        None => Ok(None),
        Some(value) if valid_slug(value) => Ok(Some(value)),
        Some(_) => Err(session_required()),
    }
}

/// Parse the bridge facts fail-closed: a duplicate or malformed
/// selector is an error, never a dropped narrowing.
fn session_context<'a>(
    host: &'a str,
    holding_slug: &'a str,
    headers: &'a HeaderMap,
) -> Result<PostingPrereqSessionContext<'a>, BusinessError> {
    if host.is_empty()
        || host.len() > 253
        || host.chars().any(char::is_control)
        || !valid_slug(holding_slug)
    {
        return Err(session_required());
    }
    let cookie = unique_header(headers, header::COOKIE)?;
    if cookie.is_some_and(|value| value.len() > 8192) {
        return Err(session_required());
    }
    Ok(PostingPrereqSessionContext {
        host,
        holding_slug,
        company_id: Some(required_id(headers, CONTEXT_COMPANY)?),
        assignment_id: Some(required_id(headers, CONTEXT_ASSIGNMENT)?),
        revision: context_revision(unique_header(headers, CONTEXT_REVISION)?)?,
        assignment_version: context_revision(unique_header(headers, CONTEXT_ASSIGNMENT_VERSION)?)?,
        branch_slug: optional_slug(headers, WORKSPACE_BRANCH)?,
        department_slug: optional_slug(headers, WORKSPACE_DEPARTMENT)?,
        cookie,
    })
}

/// Real session port lead can bind: parse the bridge facts, delegate
/// the session proof to the composition resolver, then fail closed
/// when the resolved actor contradicts the Company, assignment,
/// revision or assignment-version facts.
pub struct BridgePostingPrereqSessionPort {
    resolver: Arc<dyn PostingPrereqSessionResolver>,
}

impl BridgePostingPrereqSessionPort {
    pub fn new(resolver: Arc<dyn PostingPrereqSessionResolver>) -> Self {
        Self { resolver }
    }
}

impl PostingPrereqSessionPort for BridgePostingPrereqSessionPort {
    fn resolve<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> PostingPrereqHttpFuture<'a, PostingPrereqSession> {
        let context = session_context(host, holding_slug, headers);
        Box::pin(async move {
            let context = context?;
            let session = self.resolver.resolve(context).await?;
            let actor = &session.actor;
            let mismatch = |expected: Option<&str>, actual: &str| {
                expected.is_some_and(|value| value != actual)
            };
            if mismatch(context.company_id, &actor.company_id)
                || mismatch(context.assignment_id, &actor.assignment_id)
                || context
                    .revision
                    .is_some_and(|value| value != actor.revision)
                || context
                    .assignment_version
                    .is_some_and(|value| value != actor.assignment_version)
            {
                return Err(session_mismatch());
            }
            Ok(session)
        })
    }
}

/// Commercial purchase port, bound by composition on the caller's
/// Holding connection (`document_history` shape). Both default to
/// fail-closed unavailable; an unbound purchase gate can never pass,
/// skip or fabricate an outcome. Implementations must return an entry
/// for every requested capability.
pub trait PostingPrereqPurchasePort: Send + Sync {
    fn read_purchased_accesses<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _mode: FinanceEnforcementMode,
        _company_id: &'a str,
        _capabilities: &'a [&'static str],
    ) -> PgWorkFuture<'a, BTreeMap<String, FinancePurchasedAccess>, BusinessError> {
        Box::pin(async move { Err(data_unavailable().into()) })
    }
}

/// Fail-closed purchase port.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailablePostingPrereqPurchasePort;

impl PostingPrereqPurchasePort for UnavailablePostingPrereqPurchasePort {}

// ---------------------------------------------------------------------------
// Owner SQL: the retained native-read literals (`?` -> `$n`), plus the
// Commerce prerequisite-state witness and the posting receipt probe.
// ---------------------------------------------------------------------------

pub const CHARTS_SQL: &str = "SELECT c.id,c.name,c.base_currency,c.status,c.version,to_jsonb(c)::text source FROM finance_charts c WHERE c.company_id=$1 ORDER BY c.id";
pub const ACCOUNTS_SQL: &str = "SELECT a.id,a.chart_id,a.code,a.name,a.category,a.currency,a.control_kind,a.status,a.version,to_jsonb(a)::text source FROM finance_accounts a WHERE a.company_id=$1 ORDER BY a.id";
pub const PERIODS_SQL: &str = "SELECT p.id,p.name,p.start_date,p.end_date,p.state,p.close_version version,to_jsonb(p)::text source FROM finance_periods p WHERE p.company_id=$1 ORDER BY p.id";
pub const RATES_SQL: &str = "SELECT r.id,r.currency,r.effective_date::text effective_date,r.currency_per_usd::text currency_per_usd,r.confirmed_at,to_jsonb(r)::text source FROM company_fx_rates r WHERE r.company_id=$1 ORDER BY r.id";
pub const MONEY_SQL: &str = "SELECT 'settings' kind,to_jsonb(s)::text source FROM company_money_settings s WHERE s.company_id=$1 UNION ALL SELECT 'scale:'||s.currency kind,to_jsonb(s)::text source FROM company_currency_scales s WHERE s.company_id=$1 ORDER BY kind";
pub const DEFAULTS_SQL: &str = "SELECT d.id,d.company_id,d.chart_id,d.currency,d.receivable_account_id,d.revenue_account_id,d.tax_account_id,d.status,d.reason,d.created_by,d.reviewed_by,d.review_reason,d.version,d.created_at,d.updated_at,to_jsonb(d)::text source FROM finance_sales_defaults d WHERE d.company_id=$1 ORDER BY d.id";
pub const COMMERCE_STATE_SQL: &str = "SELECT EXISTS(SELECT 1 FROM commerce_settings WHERE company_id=$1) configured, EXISTS(SELECT 1 FROM commerce_orders WHERE company_id=$1) OR EXISTS(SELECT 1 FROM commerce_stock_moves m JOIN commerce_warehouses w ON w.id=m.warehouse_id WHERE w.company_id=$1) OR EXISTS(SELECT 1 FROM commerce_stock s JOIN commerce_warehouses w ON w.id=s.warehouse_id WHERE w.company_id=$1 AND (s.quantity_milli<>0 OR s.value_minor<>0)) OR EXISTS(SELECT 1 FROM commerce_goods_valuations WHERE company_id=$1) history";
pub const RECEIPT_SQL: &str = "SELECT record_id FROM command_receipts WHERE command_id=$1 AND operation=$2 AND actor_id=$3 AND authority_json::jsonb->>'companyId'=$4";

#[derive(Clone, Debug)]
struct ChartRow {
    id: String,
    name: String,
    base_currency: String,
    status: String,
    version: i64,
    source: String,
}

#[derive(Clone, Debug)]
struct AccountRow {
    id: String,
    chart_id: String,
    code: String,
    name: String,
    category: String,
    currency: Option<String>,
    control_kind: String,
    status: String,
    version: i64,
    source: String,
}

#[derive(Clone, Debug)]
struct PeriodRow {
    id: String,
    name: String,
    start_date: String,
    end_date: String,
    state: String,
    version: i64,
    source: String,
}

#[derive(Clone, Debug)]
struct RateRow {
    id: String,
    currency: String,
    effective_date: String,
    currency_per_usd: String,
    confirmed_at: i64,
    source: String,
}

#[derive(Clone, Debug)]
struct MoneyRow {
    kind: String,
    source: String,
}

#[derive(Clone, Debug)]
struct DefaultRow {
    id: String,
    company_id: String,
    chart_id: String,
    currency: String,
    receivable_account_id: String,
    revenue_account_id: String,
    tax_account_id: Option<String>,
    status: String,
    reason: String,
    created_by: String,
    reviewed_by: Option<String>,
    review_reason: Option<String>,
    version: i64,
    created_at: i64,
    updated_at: i64,
    source: String,
}

/// Image rows for one Company, in TS native-read key order. The
/// `source` field is the PG `to_jsonb(row)::text` rendering, carried
/// verbatim exactly as the TS rows carry it.
#[derive(Clone, Debug, Default)]
struct PostingRefs {
    charts: Vec<ChartRow>,
    accounts: Vec<AccountRow>,
    periods: Vec<PeriodRow>,
    rates: Vec<RateRow>,
    money: Vec<MoneyRow>,
    defaults: Vec<DefaultRow>,
}

fn json_str(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn json_opt_str(value: &Option<String>) -> String {
    match value {
        Some(value) => json_str(value),
        None => "null".to_owned(),
    }
}

fn json_opt_i64(value: Option<i64>) -> String {
    match value {
        Some(value) => value.to_string(),
        None => "null".to_owned(),
    }
}

fn json_authority(value: &Option<Value>) -> String {
    match value {
        Some(value) => serde_json::to_string(value).unwrap_or_else(|_| "null".to_owned()),
        None => "null".to_owned(),
    }
}

fn field(name: &str, rendered: String) -> String {
    format!("\"{name}\":{rendered}")
}

fn chart_row_json(row: &ChartRow) -> String {
    format!(
        "{{{},{},{},{},{},{}}}",
        field("id", json_str(&row.id)),
        field("name", json_str(&row.name)),
        field("base_currency", json_str(&row.base_currency)),
        field("status", json_str(&row.status)),
        field("version", row.version.to_string()),
        field("source", json_str(&row.source)),
    )
}

fn account_row_json(row: &AccountRow) -> String {
    format!(
        "{{{},{},{},{},{},{},{},{},{},{}}}",
        field("id", json_str(&row.id)),
        field("chart_id", json_str(&row.chart_id)),
        field("code", json_str(&row.code)),
        field("name", json_str(&row.name)),
        field("category", json_str(&row.category)),
        field("currency", json_opt_str(&row.currency)),
        field("control_kind", json_str(&row.control_kind)),
        field("status", json_str(&row.status)),
        field("version", row.version.to_string()),
        field("source", json_str(&row.source)),
    )
}

fn period_row_json(row: &PeriodRow) -> String {
    format!(
        "{{{},{},{},{},{},{},{}}}",
        field("id", json_str(&row.id)),
        field("name", json_str(&row.name)),
        field("start_date", json_str(&row.start_date)),
        field("end_date", json_str(&row.end_date)),
        field("state", json_str(&row.state)),
        field("version", row.version.to_string()),
        field("source", json_str(&row.source)),
    )
}

fn rate_row_json(row: &RateRow) -> String {
    format!(
        "{{{},{},{},{},{},{}}}",
        field("id", json_str(&row.id)),
        field("currency", json_str(&row.currency)),
        field("effective_date", json_str(&row.effective_date)),
        field("currency_per_usd", json_str(&row.currency_per_usd)),
        field("confirmed_at", row.confirmed_at.to_string()),
        field("source", json_str(&row.source)),
    )
}

fn money_row_json(row: &MoneyRow) -> String {
    format!(
        "{{{},{}}}",
        field("kind", json_str(&row.kind)),
        field("source", json_str(&row.source)),
    )
}

fn default_row_json(row: &DefaultRow) -> String {
    format!(
        "{{{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}}}",
        field("id", json_str(&row.id)),
        field("company_id", json_str(&row.company_id)),
        field("chart_id", json_str(&row.chart_id)),
        field("currency", json_str(&row.currency)),
        field(
            "receivable_account_id",
            json_str(&row.receivable_account_id)
        ),
        field("revenue_account_id", json_str(&row.revenue_account_id)),
        field("tax_account_id", json_opt_str(&row.tax_account_id)),
        field("status", json_str(&row.status)),
        field("reason", json_str(&row.reason)),
        field("created_by", json_str(&row.created_by)),
        field("reviewed_by", json_opt_str(&row.reviewed_by)),
        field("review_reason", json_opt_str(&row.review_reason)),
        field("version", row.version.to_string()),
        field("created_at", row.created_at.to_string()),
        field("updated_at", row.updated_at.to_string()),
        field("source", json_str(&row.source)),
    )
}

fn array_json(rows: &[String]) -> String {
    format!("[{}]", rows.join(","))
}

impl PostingRefs {
    /// TS supply `image(rows)`: `[chart, account, period, rate, money]`.
    fn supply_image(&self) -> String {
        array_json(&[
            array_json(&self.charts.iter().map(chart_row_json).collect::<Vec<_>>()),
            array_json(
                &self
                    .accounts
                    .iter()
                    .map(account_row_json)
                    .collect::<Vec<_>>(),
            ),
            array_json(&self.periods.iter().map(period_row_json).collect::<Vec<_>>()),
            array_json(&self.rates.iter().map(rate_row_json).collect::<Vec<_>>()),
            array_json(&self.money.iter().map(money_row_json).collect::<Vec<_>>()),
        ])
    }

    /// TS sales `image(rows)`: the whole references object.
    fn sales_image(&self) -> String {
        format!(
            "{{\"chart\":{},\"account\":{},\"period\":{},\"rate\":{},\"money\":{},\"defaults\":{}}}",
            array_json(&self.charts.iter().map(chart_row_json).collect::<Vec<_>>()),
            array_json(
                &self
                    .accounts
                    .iter()
                    .map(account_row_json)
                    .collect::<Vec<_>>()
            ),
            array_json(&self.periods.iter().map(period_row_json).collect::<Vec<_>>()),
            array_json(&self.rates.iter().map(rate_row_json).collect::<Vec<_>>()),
            array_json(&self.money.iter().map(money_row_json).collect::<Vec<_>>()),
            array_json(
                &self
                    .defaults
                    .iter()
                    .map(default_row_json)
                    .collect::<Vec<_>>()
            ),
        )
    }

    fn chart_refs(&self) -> Vec<ChartRef> {
        self.charts
            .iter()
            .map(|row| ChartRef {
                id: row.id.clone(),
                name: row.name.clone(),
                base_currency: row.base_currency.clone(),
                status: row.status.clone(),
            })
            .collect()
    }

    fn account_refs(&self) -> Vec<AccountRef> {
        let base_currency: BTreeMap<String, String> = self
            .charts
            .iter()
            .map(|row| (row.id.clone(), row.base_currency.clone()))
            .collect();
        self.accounts
            .iter()
            .map(|row| AccountRef {
                id: row.id.clone(),
                chart_id: row.chart_id.clone(),
                code: row.code.clone(),
                name: row.name.clone(),
                category: row.category.clone(),
                // Legacy rows may carry a NULL currency meaning the
                // chart base currency (TS created-row check).
                currency: row
                    .currency
                    .clone()
                    .or_else(|| base_currency.get(&row.chart_id).cloned())
                    .unwrap_or_default(),
                control_kind: row.control_kind.clone(),
                status: row.status.clone(),
            })
            .collect()
    }

    fn period_refs(&self) -> Vec<PeriodRef> {
        self.periods
            .iter()
            .map(|row| PeriodRef {
                id: row.id.clone(),
                name: row.name.clone(),
                start_date: row.start_date.clone(),
                end_date: row.end_date.clone(),
                state: row.state.clone(),
                version: row.version,
            })
            .collect()
    }

    fn rate_refs(&self) -> Vec<RateRef> {
        self.rates
            .iter()
            .map(|row| RateRef {
                id: row.id.clone(),
                currency: row.currency.clone(),
                effective_date: row.effective_date.clone(),
                currency_per_usd: row.currency_per_usd.clone(),
                confirmed_at: row.confirmed_at,
            })
            .collect()
    }

    fn default_refs(&self) -> Vec<SalesDefaultRef> {
        self.defaults
            .iter()
            .map(|row| SalesDefaultRef {
                id: row.id.clone(),
                chart_id: row.chart_id.clone(),
                currency: row.currency.clone(),
                receivable_account_id: row.receivable_account_id.clone(),
                revenue_account_id: row.revenue_account_id.clone(),
                tax_account_id: row.tax_account_id.clone(),
                status: row.status.clone(),
                version: row.version,
                reason: row.reason.clone(),
                review_reason: row.review_reason.clone(),
                created_by: row.created_by.clone(),
            })
            .collect()
    }
}

fn sha256_hex(parts: &[String]) -> String {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part.as_bytes());
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// TS supply `authorityImage` (re-resolve comparison only).
fn supply_authority_image(session: &PostingPrereqSession) -> String {
    let actor = &session.actor;
    format!(
        "[{},{},{},{},{},{},{},{},{},{},{}]",
        json_str(&actor.user_id),
        json_str(&actor.assignment_id),
        json_str(&actor.role),
        json_str(&actor.company_id),
        json_opt_str(&actor.branch_id),
        json_opt_str(&actor.department_id),
        json_authority(&session.authority),
        json_opt_i64(session.queued_assignment_version),
        json_opt_i64(session.identity_version),
        json_opt_i64(session.role_revision),
        json_opt_i64(session.hr_appointment_version),
    )
}

/// TS sales `authorityImage`, the `contextKey` preimage prefix.
fn sales_authority_image(session: &PostingPrereqSession) -> String {
    let actor = &session.actor;
    format!(
        "[{},{},{},{},{},{},{},{},{},{},{},{}]",
        json_str(&session.holding_id),
        json_str(&actor.company_id),
        json_opt_str(&actor.branch_id),
        json_opt_str(&actor.department_id),
        json_str(&actor.user_id),
        json_str(&actor.assignment_id),
        json_str(&actor.role),
        json_authority(&session.authority),
        json_opt_i64(session.queued_assignment_version),
        json_opt_i64(session.identity_version),
        json_opt_i64(session.role_revision),
        json_opt_i64(session.hr_appointment_version),
    )
}

/// TS supply `contextKey(current, rows, state)`.
fn supply_context_key(
    session: &PostingPrereqSession,
    refs: &PostingRefs,
    configured: bool,
    history: bool,
) -> String {
    let actor = &session.actor;
    let preimage = format!(
        "[{},{},{},{},{},{},{},{},{},{},{},{}]",
        json_str(&session.holding_id),
        json_str(&actor.company_id),
        json_str(&actor.user_id),
        json_str(&actor.assignment_id),
        json_str(&actor.role),
        json_authority(&session.authority),
        json_opt_i64(session.queued_assignment_version),
        json_opt_i64(session.identity_version),
        json_opt_i64(session.role_revision),
        json_opt_i64(session.hr_appointment_version),
        json_str(&refs.supply_image()),
        format!(
            "{{\"configured\":{},\"history\":{}}}",
            if configured { "true" } else { "false" },
            if history { "true" } else { "false" }
        ),
    );
    sha256_hex(&[preimage])
}

/// TS sales `contextKey(current, rows)`: sha256 of
/// `authorityImage` then `image(rows)`, updated in that order.
fn sales_context_key(session: &PostingPrereqSession, refs: &PostingRefs) -> String {
    sha256_hex(&[sales_authority_image(session), refs.sales_image()])
}

fn access_for<'a>(
    accesses: &'a BTreeMap<String, FinancePurchasedAccess>,
    capability: &str,
) -> Result<&'a FinancePurchasedAccess, BusinessError> {
    accesses.get(capability).ok_or_else(data_unavailable)
}

fn every_allowed(
    accesses: &BTreeMap<String, FinancePurchasedAccess>,
    capabilities: &[&str],
    purpose: FinanceCapabilityPurpose,
) -> Result<bool, BusinessError> {
    let mut allowed = true;
    for capability in capabilities {
        let access = access_for(accesses, capability)?;
        let (flag, code) = match purpose {
            FinanceCapabilityPurpose::NewWork => (access.new_work, &access.codes.new_work),
            FinanceCapabilityPurpose::SettleExisting => {
                (access.settle_existing, &access.codes.settle_existing)
            }
            FinanceCapabilityPurpose::History => (access.history, &access.codes.history),
        };
        let _ = code;
        allowed = allowed && flag;
    }
    Ok(allowed)
}

/// First-denial verdict in capability order (TS checks each capability
/// in order and throws the first denial). Unknown codes collapse to
/// `PACKAGE_REQUIRED`, as the W369 verdict does.
fn purchase_verdict(
    accesses: &BTreeMap<String, FinancePurchasedAccess>,
    capabilities: &[&str],
    purpose: FinanceCapabilityPurpose,
) -> Result<PurchaseVerdict, BusinessError> {
    for capability in capabilities {
        let access = access_for(accesses, capability)?;
        let (flag, code) = match purpose {
            FinanceCapabilityPurpose::NewWork => (access.new_work, &access.codes.new_work),
            FinanceCapabilityPurpose::SettleExisting => {
                (access.settle_existing, &access.codes.settle_existing)
            }
            FinanceCapabilityPurpose::History => (access.history, &access.codes.history),
        };
        if !flag {
            return Ok(PurchaseVerdict::from_access(false, denial_code(code)));
        }
    }
    Ok(PurchaseVerdict::granted())
}

fn denial_code(code: &str) -> &'static str {
    match code {
        "PACKAGE_DRAINING" => "PACKAGE_DRAINING",
        "PACKAGE_INACTIVE" => "PACKAGE_INACTIVE",
        "DEPENDENCY_REQUIRED" => "DEPENDENCY_REQUIRED",
        _ => "PACKAGE_REQUIRED",
    }
}

fn permission_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PERMISSION_REQUIRED",
        "Your selected role does not grant this permission.",
    )
}

fn company_finance_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "COMPANY_FINANCE_REQUIRED",
        "Use a current Company Finance assignment for shared posting prerequisites.",
    )
}

fn company_scope_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "COMPANY_SCOPE_REQUIRED",
        "Use a Company Finance assignment for sales configuration.",
    )
}

/// Create authority gate in TS order: `finance.read`, then the command
/// permission (`finance.write`), then Company scope. The family codes
/// differ (`COMPANY_FINANCE_REQUIRED` supply, `COMPANY_SCOPE_REQUIRED`
/// sales) exactly as the TS owners throw them.
fn require_create_authority(
    session: &PostingPrereqSession,
    sales: bool,
) -> Result<(), BusinessError> {
    if !session.has_permission("finance.read") || !session.has_permission("finance.write") {
        return Err(permission_required());
    }
    let actor = &session.actor;
    if actor.scope_kind != "holding" || actor.branch_id.is_some() || actor.department_id.is_some() {
        return Err(if sales {
            company_scope_required()
        } else {
            company_finance_required()
        });
    }
    Ok(())
}

fn validate_holding_slugs<'a>(slugs: impl Iterator<Item = &'a str>) -> Result<(), BusinessError> {
    let mut seen = BTreeSet::new();
    for slug in slugs {
        if slug.is_empty() || !valid_slug(slug) || !seen.insert(slug.to_owned()) {
            return Err(configuration_invalid());
        }
    }
    if seen.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(())
}

fn text(row: &sqlx::postgres::PgRow, key: &str) -> Result<String, BusinessError> {
    row.try_get::<String, _>(key)
        .map_err(|_| data_unavailable())
}

fn opt_text(row: &sqlx::postgres::PgRow, key: &str) -> Result<Option<String>, BusinessError> {
    row.try_get::<Option<String>, _>(key)
        .map_err(|_| data_unavailable())
}

fn integer(row: &sqlx::postgres::PgRow, key: &str) -> Result<i64, BusinessError> {
    row.try_get::<i64, _>(key).map_err(|_| data_unavailable())
}

async fn read_refs(
    connection: &mut PgConnection,
    company_id: &str,
    include_defaults: bool,
) -> Result<PostingRefs, PgTransactionError<BusinessError>> {
    let mut refs = PostingRefs::default();
    for row in sqlx::query(CHARTS_SQL)
        .bind(company_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?
    {
        refs.charts.push(ChartRow {
            id: text(&row, "id")?,
            name: text(&row, "name")?,
            base_currency: text(&row, "base_currency")?,
            status: text(&row, "status")?,
            version: integer(&row, "version")?,
            source: text(&row, "source")?,
        });
    }
    for row in sqlx::query(ACCOUNTS_SQL)
        .bind(company_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?
    {
        refs.accounts.push(AccountRow {
            id: text(&row, "id")?,
            chart_id: text(&row, "chart_id")?,
            code: text(&row, "code")?,
            name: text(&row, "name")?,
            category: text(&row, "category")?,
            currency: opt_text(&row, "currency")?,
            control_kind: text(&row, "control_kind")?,
            status: text(&row, "status")?,
            version: integer(&row, "version")?,
            source: text(&row, "source")?,
        });
    }
    for row in sqlx::query(PERIODS_SQL)
        .bind(company_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?
    {
        refs.periods.push(PeriodRow {
            id: text(&row, "id")?,
            name: text(&row, "name")?,
            start_date: text(&row, "start_date")?,
            end_date: text(&row, "end_date")?,
            state: text(&row, "state")?,
            version: integer(&row, "version")?,
            source: text(&row, "source")?,
        });
    }
    for row in sqlx::query(RATES_SQL)
        .bind(company_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?
    {
        refs.rates.push(RateRow {
            id: text(&row, "id")?,
            currency: text(&row, "currency")?,
            effective_date: text(&row, "effective_date")?,
            currency_per_usd: text(&row, "currency_per_usd")?,
            confirmed_at: integer(&row, "confirmed_at")?,
            source: text(&row, "source")?,
        });
    }
    for row in sqlx::query(MONEY_SQL)
        .bind(company_id)
        .bind(company_id)
        .fetch_all(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?
    {
        refs.money.push(MoneyRow {
            kind: text(&row, "kind")?,
            source: text(&row, "source")?,
        });
    }
    if include_defaults {
        for row in sqlx::query(DEFAULTS_SQL)
            .bind(company_id)
            .fetch_all(&mut *connection)
            .await
            .map_err(|_| data_unavailable())?
        {
            refs.defaults.push(DefaultRow {
                id: text(&row, "id")?,
                company_id: text(&row, "company_id")?,
                chart_id: text(&row, "chart_id")?,
                currency: text(&row, "currency")?,
                receivable_account_id: text(&row, "receivable_account_id")?,
                revenue_account_id: text(&row, "revenue_account_id")?,
                tax_account_id: opt_text(&row, "tax_account_id")?,
                status: text(&row, "status")?,
                reason: text(&row, "reason")?,
                created_by: text(&row, "created_by")?,
                reviewed_by: opt_text(&row, "reviewed_by")?,
                review_reason: opt_text(&row, "review_reason")?,
                version: integer(&row, "version")?,
                created_at: integer(&row, "created_at")?,
                updated_at: integer(&row, "updated_at")?,
                source: text(&row, "source")?,
            });
        }
    }
    Ok(refs)
}

async fn read_commerce_state(
    connection: &mut PgConnection,
    company_id: &str,
) -> Result<(bool, bool), PgTransactionError<BusinessError>> {
    let row = sqlx::query(COMMERCE_STATE_SQL)
        .bind(company_id)
        .fetch_one(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?;
    Ok((
        row.try_get::<bool, _>("configured")
            .map_err(|_| data_unavailable())?,
        row.try_get::<bool, _>("history")
            .map_err(|_| data_unavailable())?,
    ))
}

async fn receipt_exists(
    connection: &mut PgConnection,
    key: &str,
    operation: &str,
    actor: &SalesInvoiceCommandActor,
) -> Result<bool, PgTransactionError<BusinessError>> {
    let row = sqlx::query_scalar::<_, Option<String>>(RECEIPT_SQL)
        .bind(key)
        .bind(operation)
        .bind(&actor.user_id)
        .bind(&actor.company_id)
        .fetch_optional(&mut *connection)
        .await
        .map_err(|_| data_unavailable())?;
    Ok(row.is_some_and(|record_id| record_id.is_some()))
}

/// Postgres posting prerequisites backend. Compose with
/// [`Self::for_holdings`], or [`Self::fail_closed`] until composition
/// binds pools and ports: every request then fails closed with
/// `FINANCE_POSTING_PREREQUISITES_UNAVAILABLE` before any owner call.
pub struct PgPostingPrereqBackend {
    pools: BTreeMap<String, DatabasePool>,
    // Control-plane pool retained for the PgPortalSnapshotSource
    // construction shape (lead passes pools[0]); session proof itself
    // runs through the composition session port on headers, so no
    // control query executes inside this unit.
    #[allow(dead_code)]
    control: Option<DatabasePool>,
    clock: Arc<dyn Clock + Send + Sync>,
    sessions: Arc<dyn PostingPrereqSessionPort>,
    purchases: Arc<dyn PostingPrereqPurchasePort>,
}

impl PgPostingPrereqBackend {
    /// Per-Holding dispatch table, following
    /// `PgPortalSnapshotSource::for_holdings`: entries keyed by holding
    /// slug, the control pool, the clock, and the session/purchase
    /// ports. Empty or duplicate slugs fail closed.
    pub fn for_holdings(
        entries: Vec<(String, DatabasePool)>,
        control: DatabasePool,
        clock: Arc<dyn Clock + Send + Sync>,
        sessions: Arc<dyn PostingPrereqSessionPort>,
        purchases: Arc<dyn PostingPrereqPurchasePort>,
    ) -> Result<Self, BusinessError> {
        validate_holding_slugs(entries.iter().map(|(slug, _)| slug.as_str()))?;
        Ok(Self {
            pools: entries.into_iter().collect(),
            control: Some(control),
            clock,
            sessions,
            purchases,
        })
    }

    /// Every request fails closed unavailable before any session,
    /// purchase or owner function is trusted.
    pub fn fail_closed() -> Self {
        Self {
            pools: BTreeMap::new(),
            control: None,
            clock: Arc::new(FixedPostingPrereqClock(0)),
            sessions: Arc::new(UnavailablePostingPrereqSessionPort),
            purchases: Arc::new(UnavailablePostingPrereqPurchasePort),
        }
    }

    fn pool_for(&self, holding_slug: &str) -> Result<DatabasePool, BusinessError> {
        self.pools
            .get(holding_slug)
            .cloned()
            .ok_or_else(data_unavailable)
    }

    async fn resolve(
        &self,
        host: &str,
        holding_slug: &str,
        headers: &HeaderMap,
    ) -> Result<PostingPrereqSession, BusinessError> {
        self.sessions.resolve(host, holding_slug, headers).await
    }
}

struct FixedPostingPrereqClock(i64);

impl Clock for FixedPostingPrereqClock {
    fn now(&self) -> erpx_platform_shared_server::public::TimestampMillis {
        erpx_platform_shared_server::public::TimestampMillis::new(self.0)
    }
}

type PgResult<T> = Result<T, PgTransactionError<BusinessError>>;

async fn supply_view_unit(
    connection: &mut PgConnection,
    purchases: &Arc<dyn PostingPrereqPurchasePort>,
    sessions: &Arc<dyn PostingPrereqSessionPort>,
    host: String,
    holding_slug: String,
    headers: HeaderMap,
    session: PostingPrereqSession,
) -> PgResult<Value> {
    lock_finance_setup_sources(connection).await?;
    let company_id = session.actor.company_id.clone();
    let accesses = purchases
        .read_purchased_accesses(
            connection,
            FinanceEnforcementMode::Enforced,
            &company_id,
            &SUPPLY_CAPABILITIES,
        )
        .await?;
    let purchase_history = every_allowed(
        &accesses,
        &SUPPLY_CAPABILITIES,
        FinanceCapabilityPurpose::History,
    )?;
    let facts = SupplyViewFacts {
        company_id: company_id.clone(),
        authority_ready: true,
        purchase_history,
        purchase_new_work: purchase_history
            && every_allowed(
                &accesses,
                &SUPPLY_CAPABILITIES,
                FinanceCapabilityPurpose::NewWork,
            )?,
        can_write: session.has_permission("finance.write"),
        can_approve: session.has_permission("finance.approve"),
        configured: false,
        history: false,
        context_key: String::new(),
    };
    if !purchase_history {
        return Ok(supply_view(&facts, &[], &[], &[], &[])?);
    }
    let refs = read_refs(connection, &company_id, false).await?;
    let (configured, history) = read_commerce_state(connection, &company_id).await?;
    let current = sessions
        .resolve(&host, &holding_slug, &headers)
        .await
        .map_err(PgTransactionError::Business)?;
    if supply_authority_image(&session) != supply_authority_image(&current) {
        return Err(supply_context_changed().into());
    }
    let facts = SupplyViewFacts {
        configured,
        history,
        context_key: supply_context_key(&session, &refs, configured, history),
        ..facts
    };
    Ok(supply_view(
        &facts,
        &refs.chart_refs(),
        &refs.account_refs(),
        &refs.period_refs(),
        &refs.rate_refs(),
    )?)
}

async fn sales_view_unit(
    connection: &mut PgConnection,
    purchases: &Arc<dyn PostingPrereqPurchasePort>,
    sessions: &Arc<dyn PostingPrereqSessionPort>,
    host: String,
    holding_slug: String,
    headers: HeaderMap,
    session: PostingPrereqSession,
) -> PgResult<Value> {
    lock_finance_setup_sources(connection).await?;
    let company_id = session.actor.company_id.clone();
    let capabilities: [&str; 1] = [SALES_CAPABILITY];
    let accesses = purchases
        .read_purchased_accesses(
            connection,
            FinanceEnforcementMode::Enforced,
            &company_id,
            &capabilities,
        )
        .await?;
    let purchase_history =
        every_allowed(&accesses, &capabilities, FinanceCapabilityPurpose::History)?;
    let facts = SalesViewFacts {
        company_id: company_id.clone(),
        authority_ready: true,
        purchase_history,
        purchase_new_work: purchase_history
            && every_allowed(&accesses, &capabilities, FinanceCapabilityPurpose::NewWork)?,
        purchase_settle_existing: purchase_history
            && every_allowed(
                &accesses,
                &capabilities,
                FinanceCapabilityPurpose::SettleExisting,
            )?,
        can_write: session.has_permission("finance.write"),
        can_approve: session.has_permission("finance.approve"),
        current_user_id: session.actor.user_id.clone(),
        person_user_ids: session.person_user_ids.clone(),
        context_key: String::new(),
    };
    if !purchase_history {
        return Ok(sales_view(&facts, &[], &[], &[], &[], &[])?);
    }
    let refs = read_refs(connection, &company_id, true).await?;
    let current = sessions
        .resolve(&host, &holding_slug, &headers)
        .await
        .map_err(PgTransactionError::Business)?;
    if sales_authority_image(&session) != sales_authority_image(&current) {
        return Err(sales_context_changed().into());
    }
    let facts = SalesViewFacts {
        context_key: sales_context_key(&session, &refs),
        ..facts
    };
    Ok(sales_view(
        &facts,
        &refs.chart_refs(),
        &refs.account_refs(),
        &refs.period_refs(),
        &refs.rate_refs(),
        &refs.default_refs(),
    )?)
}

/// One create inside the Holding unit, in TS guard order: receipt
/// probe (replay switches the purchase purpose to `history`), the
/// purchase verdict, then — non-replay only — the family guard
/// (supply chart/account history guard, then the `contextKey` image;
/// sales has no history guard), then the `finance_setup` writer. A
/// final authority re-resolve mismatch rolls the writer back, as TS
/// does before commit.
async fn create_unit<T, F>(
    connection: &mut PgConnection,
    purchases: &Arc<dyn PostingPrereqPurchasePort>,
    sessions: &Arc<dyn PostingPrereqSessionPort>,
    host: String,
    holding_slug: String,
    headers: HeaderMap,
    session: PostingPrereqSession,
    kind: PostingKind,
    sales: bool,
    key: erpx_platform_shared_server::public::CommandKey,
    context_key: String,
    now: i64,
    run: &F,
) -> PgResult<T>
where
    F: for<'c> Fn(
        &'c mut PgConnection,
        &SalesInvoiceCommandActor,
        erpx_platform_shared_server::public::CommandKey,
        i64,
    ) -> PgWorkFuture<'c, T, BusinessError>,
{
    lock_finance_setup_sources(connection).await?;
    let company_id = session.actor.company_id.clone();
    let replay = receipt_exists(connection, key.as_str(), kind.operation(), &session.actor).await?;
    let capabilities: &[&str] = if sales {
        &[SALES_CAPABILITY]
    } else {
        &SUPPLY_CAPABILITIES
    };
    let accesses = purchases
        .read_purchased_accesses(
            connection,
            FinanceEnforcementMode::Enforced,
            &company_id,
            capabilities,
        )
        .await?;
    let purpose = if replay {
        FinanceCapabilityPurpose::History
    } else {
        FinanceCapabilityPurpose::NewWork
    };
    let verdict = purchase_verdict(&accesses, capabilities, purpose)?;
    verdict.require()?;
    if !replay {
        let refs = read_refs(connection, &company_id, sales).await?;
        if sales {
            let expected = sales_context_key(&session, &refs);
            sales_require_command(kind, verdict, &expected, &context_key)?;
        } else {
            let (configured, history) = read_commerce_state(connection, &company_id).await?;
            let expected = supply_context_key(&session, &refs, configured, history);
            supply_require_command(kind, verdict, configured, history, &expected, &context_key)?;
        }
    }
    let result = run(connection, &session.actor, key, now).await?;
    let current = sessions
        .resolve(&host, &holding_slug, &headers)
        .await
        .map_err(PgTransactionError::Business)?;
    let changed = if sales {
        sales_authority_image(&session) != sales_authority_image(&current)
    } else {
        supply_authority_image(&session) != supply_authority_image(&current)
    };
    if changed {
        return Err(if sales {
            sales_context_changed().into()
        } else {
            supply_context_changed().into()
        });
    }
    Ok(result)
}

impl PostingPrereqHttpBackend for PgPostingPrereqBackend {
    fn supply_prerequisites<'a>(
        &'a self,
        request: PostingPrereqViewHttpRequest<'a>,
    ) -> PostingPrereqHttpFuture<'a, Value> {
        Box::pin(async move {
            let session = self
                .resolve(request.host, request.holding_slug, request.headers)
                .await?;
            if !session.authority_ready() {
                let facts = SupplyViewFacts {
                    company_id: session.actor.company_id.clone(),
                    authority_ready: false,
                    purchase_history: false,
                    purchase_new_work: false,
                    can_write: false,
                    can_approve: false,
                    configured: false,
                    history: false,
                    context_key: String::new(),
                };
                return supply_view(&facts, &[], &[], &[], &[]);
            }
            let pool = self.pool_for(request.holding_slug)?;
            let purchases = self.purchases.clone();
            let sessions = self.sessions.clone();
            let host = request.host.to_owned();
            let holding_slug = request.holding_slug.to_owned();
            let headers = request.headers.clone();
            PgUnitOfWork::new(pool)
                .run::<Value, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let purchases = purchases.clone();
                    let sessions = sessions.clone();
                    let host = host.clone();
                    let holding_slug = holding_slug.clone();
                    let headers = headers.clone();
                    let session = session.clone();
                    Box::pin(async move {
                        supply_view_unit(
                            connection,
                            &purchases,
                            &sessions,
                            host,
                            holding_slug,
                            headers,
                            session,
                        )
                        .await
                    })
                })
                .await
                .map_err(to_business)
        })
    }

    fn sales_posting_setup<'a>(
        &'a self,
        request: PostingPrereqViewHttpRequest<'a>,
    ) -> PostingPrereqHttpFuture<'a, Value> {
        Box::pin(async move {
            let session = self
                .resolve(request.host, request.holding_slug, request.headers)
                .await?;
            if !session.authority_ready() {
                let facts = SalesViewFacts {
                    company_id: session.actor.company_id.clone(),
                    authority_ready: false,
                    purchase_history: false,
                    purchase_new_work: false,
                    purchase_settle_existing: false,
                    can_write: false,
                    can_approve: false,
                    current_user_id: session.actor.user_id.clone(),
                    person_user_ids: Vec::new(),
                    context_key: String::new(),
                };
                return sales_view(&facts, &[], &[], &[], &[], &[]);
            }
            let pool = self.pool_for(request.holding_slug)?;
            let purchases = self.purchases.clone();
            let sessions = self.sessions.clone();
            let host = request.host.to_owned();
            let holding_slug = request.holding_slug.to_owned();
            let headers = request.headers.clone();
            PgUnitOfWork::new(pool)
                .run::<Value, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let purchases = purchases.clone();
                    let sessions = sessions.clone();
                    let host = host.clone();
                    let holding_slug = holding_slug.clone();
                    let headers = headers.clone();
                    let session = session.clone();
                    Box::pin(async move {
                        sales_view_unit(
                            connection,
                            &purchases,
                            &sessions,
                            host,
                            holding_slug,
                            headers,
                            session,
                        )
                        .await
                    })
                })
                .await
                .map_err(to_business)
        })
    }

    fn create_supply_chart<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreateChartInput>,
    ) -> PostingPrereqHttpFuture<'a, ChartResult> {
        self.create_chart(request, false)
    }

    fn create_supply_account<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreateAccountInput>,
    ) -> PostingPrereqHttpFuture<'a, AccountResult> {
        self.create_account(request, false)
    }

    fn create_supply_period<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreatePeriodInput>,
    ) -> PostingPrereqHttpFuture<'a, PeriodResult> {
        self.create_period(request, false)
    }

    fn create_sales_chart<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreateChartInput>,
    ) -> PostingPrereqHttpFuture<'a, ChartResult> {
        self.create_chart(request, true)
    }

    fn create_sales_account<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreateAccountInput>,
    ) -> PostingPrereqHttpFuture<'a, AccountResult> {
        self.create_account(request, true)
    }

    fn create_sales_period<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreatePeriodInput>,
    ) -> PostingPrereqHttpFuture<'a, PeriodResult> {
        self.create_period(request, true)
    }
}

impl PgPostingPrereqBackend {
    fn create_chart<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreateChartInput>,
        sales: bool,
    ) -> PostingPrereqHttpFuture<'a, ChartResult> {
        let input = request.input.clone();
        self.create(
            request,
            PostingKind::Chart,
            sales,
            move |connection, actor, key, now| {
                let actor = actor.clone();
                let input = input.clone();
                Box::pin(async move { create_chart(connection, &actor, &key, &input, now).await })
            },
        )
    }

    fn create_account<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreateAccountInput>,
        sales: bool,
    ) -> PostingPrereqHttpFuture<'a, AccountResult> {
        let input = request.input.clone();
        self.create(
            request,
            PostingKind::Account,
            sales,
            move |connection, actor, key, now| {
                let actor = actor.clone();
                let input = input.clone();
                Box::pin(async move { create_account(connection, &actor, &key, &input, now).await })
            },
        )
    }

    fn create_period<'a>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, CreatePeriodInput>,
        sales: bool,
    ) -> PostingPrereqHttpFuture<'a, PeriodResult> {
        let input = request.input.clone();
        self.create(
            request,
            PostingKind::Period,
            sales,
            move |connection, actor, key, now| {
                let actor = actor.clone();
                let input = input.clone();
                Box::pin(async move { create_period(connection, &actor, &key, &input, now).await })
            },
        )
    }

    fn create<'a, T, F>(
        &'a self,
        request: PostingPrereqCreateHttpRequest<'a, impl Send + 'a>,
        kind: PostingKind,
        sales: bool,
        run: F,
    ) -> PostingPrereqHttpFuture<'a, T>
    where
        T: Send + 'static,
        F: for<'c> Fn(
                &'c mut PgConnection,
                &SalesInvoiceCommandActor,
                erpx_platform_shared_server::public::CommandKey,
                i64,
            ) -> PgWorkFuture<'c, T, BusinessError>
            + Send
            + Sync
            + 'static,
    {
        // The retained input rides in the writer closure above; this
        // helper only needs the typed request envelope fields.
        let _ = &request.input;
        let run = Arc::new(run);
        Box::pin(async move {
            let session = self
                .resolve(request.host, request.holding_slug, request.headers)
                .await?;
            require_create_authority(&session, sales)?;
            let pool = self.pool_for(request.holding_slug)?;
            let purchases = self.purchases.clone();
            let sessions = self.sessions.clone();
            let host = request.host.to_owned();
            let holding_slug = request.holding_slug.to_owned();
            let headers = request.headers.clone();
            let key = request.key.clone();
            let context_key = request.context_key.to_owned();
            let now = self.clock.now().get();
            PgUnitOfWork::new(pool)
                .run::<T, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let purchases = purchases.clone();
                    let sessions = sessions.clone();
                    let host = host.clone();
                    let holding_slug = holding_slug.clone();
                    let headers = headers.clone();
                    let key = key.clone();
                    let context_key = context_key.clone();
                    let session = session.clone();
                    let run = run.clone();
                    Box::pin(async move {
                        create_unit(
                            connection,
                            &purchases,
                            &sessions,
                            host,
                            holding_slug,
                            headers,
                            session,
                            kind,
                            sales,
                            key,
                            context_key,
                            now,
                            &*run,
                        )
                        .await
                    })
                })
                .await
                .map_err(to_business)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::document_history::FinancePurchaseCodes;
    use crate::adapters::native_r3_posting_prereq_http::PostingPrereqViewHttpRequest;
    use erpx_platform_runtime_server::public::http_support::{HeaderName, HeaderValue};

    fn actor() -> SalesInvoiceCommandActor {
        SalesInvoiceCommandActor {
            user_id: "user-1".to_owned(),
            assignment_id: "assignment-1".to_owned(),
            role: "finance".to_owned(),
            session_id: "session-1".to_owned(),
            revision: 1,
            assignment_version: 1,
            company_id: "company-1".to_owned(),
            branch_id: None,
            department_id: None,
            scope_kind: "holding".to_owned(),
            scope_node_id: "company-1".to_owned(),
            iam_json: "{}".to_owned(),
        }
    }

    fn session(permissions: &[&str]) -> PostingPrereqSession {
        PostingPrereqSession {
            actor: actor(),
            permissions: permissions.iter().map(|value| value.to_string()).collect(),
            holding_id: "holding-1".to_owned(),
            authority: None,
            queued_assignment_version: Some(3),
            identity_version: Some(5),
            role_revision: Some(7),
            hr_appointment_version: Some(11),
            person_user_ids: vec!["user-1-alias".to_owned()],
        }
    }

    fn refs() -> PostingRefs {
        PostingRefs {
            charts: vec![ChartRow {
                id: "chart-1".into(),
                name: "Main".into(),
                base_currency: "THB".into(),
                status: "active".into(),
                version: 1,
                source: "{\"id\":\"chart-1\",\"version\":1}".into(),
            }],
            accounts: vec![AccountRow {
                id: "acct-1".into(),
                chart_id: "chart-1".into(),
                code: "1100".into(),
                name: "Receivable".into(),
                category: "asset".into(),
                currency: Some("THB".into()),
                control_kind: "receivable".into(),
                status: "active".into(),
                version: 1,
                source: "{\"id\":\"acct-1\"}".into(),
            }],
            periods: vec![PeriodRow {
                id: "period-1".into(),
                name: "2026".into(),
                start_date: "2026-01-01".into(),
                end_date: "2026-12-31".into(),
                state: "open".into(),
                version: 0,
                source: "{\"id\":\"period-1\"}".into(),
            }],
            rates: vec![RateRow {
                id: "rate-1".into(),
                currency: "USD".into(),
                effective_date: "2026-01-02".into(),
                currency_per_usd: "36.500000000000000000".into(),
                confirmed_at: 1_700_000_000_000,
                source: "{\"id\":\"rate-1\"}".into(),
            }],
            money: vec![MoneyRow {
                kind: "settings".into(),
                source: "{\"company_id\":\"company-1\"}".into(),
            }],
            defaults: vec![DefaultRow {
                id: "default-1".into(),
                company_id: "company-1".into(),
                chart_id: "chart-1".into(),
                currency: "THB".into(),
                receivable_account_id: "acct-1".into(),
                revenue_account_id: "acct-2".into(),
                tax_account_id: None,
                status: "approved".into(),
                reason: "Primary sales ledger".into(),
                created_by: "user-1".into(),
                reviewed_by: Some("reviewer-1".into()),
                review_reason: None,
                version: 2,
                created_at: 1_700_000_000_000,
                updated_at: 1_700_000_001_000,
                source: "{\"id\":\"default-1\"}".into(),
            }],
        }
    }

    #[test]
    fn posting_prereq_context_keys_match_the_ts_image_pins() {
        let session = session(&["finance.read", "finance.write"]);
        let refs = refs();
        assert_eq!(
            supply_authority_image(&session),
            "[\"user-1\",\"assignment-1\",\"finance\",\"company-1\",null,null,null,3,5,7,11]"
        );
        assert_eq!(
            sales_authority_image(&session),
            "[\"holding-1\",\"company-1\",null,null,\"user-1\",\"assignment-1\",\"finance\",null,3,5,7,11]"
        );
        assert_eq!(
            supply_context_key(&session, &refs, false, false),
            "b58bc82d88a8fed038bfda4d521a5d71a41bf579121f8737c976506eb7f5da36"
        );
        assert_eq!(
            sales_context_key(&session, &refs),
            "7c5e4ed32f4a342c66414bfe3295c4c690d83e7f9aae4b2dbf7288e05ca25616"
        );
        // A changed reference row changes both images.
        let mut changed = refs.clone();
        changed.charts[0].name = "Other".into();
        assert_ne!(
            supply_context_key(&session, &changed, false, false),
            supply_context_key(&session, &refs, false, false)
        );
        assert_ne!(
            sales_context_key(&session, &changed),
            sales_context_key(&session, &refs)
        );
    }

    #[test]
    fn posting_prereq_holding_dispatch_fails_closed_on_empty_or_duplicate() {
        for slugs in [
            Vec::<&str>::new(),
            vec!["acme", "acme"],
            vec![""],
            vec!["Acme"],
            vec!["acme", ""],
        ] {
            let error = validate_holding_slugs(slugs.iter().copied()).unwrap_err();
            assert_eq!(
                error.code, "FINANCE_POSTING_PREREQUISITES_CONFIGURATION_INVALID",
                "{slugs:?}"
            );
        }
        assert!(validate_holding_slugs(["acme", "beta-1"].into_iter()).is_ok());
    }

    fn access(new_work: (&str, bool), history: (&str, bool)) -> FinancePurchasedAccess {
        FinancePurchasedAccess {
            new_work: new_work.1,
            settle_existing: history.1,
            history: history.1,
            revision: "rev".into(),
            codes: FinancePurchaseCodes {
                new_work: new_work.0.into(),
                settle_existing: history.0.into(),
                history: history.0.into(),
            },
        }
    }

    #[test]
    fn posting_prereq_purchase_verdict_first_denial_in_capability_order_wins() {
        let mut accesses = BTreeMap::new();
        accesses.insert(
            "supply.receiving".to_owned(),
            access(("GRANTED", true), ("GRANTED", true)),
        );
        accesses.insert(
            "finance.inventory-valuation".to_owned(),
            access(("PACKAGE_DRAINING", false), ("GRANTED", true)),
        );
        let verdict = purchase_verdict(
            &accesses,
            &SUPPLY_CAPABILITIES,
            FinanceCapabilityPurpose::NewWork,
        )
        .unwrap();
        assert_eq!(verdict, PurchaseVerdict::denied("PACKAGE_DRAINING"));
        assert_eq!(verdict.require().unwrap_err().code, "PACKAGE_DRAINING");
        // History purpose sees the granted history codes, not new-work.
        assert_eq!(
            purchase_verdict(
                &accesses,
                &SUPPLY_CAPABILITIES,
                FinanceCapabilityPurpose::History
            )
            .unwrap(),
            PurchaseVerdict::granted()
        );
        // First capability denied wins even when the second is too.
        accesses.insert(
            "supply.receiving".to_owned(),
            access(("PACKAGE_INACTIVE", false), ("PACKAGE_REQUIRED", false)),
        );
        assert_eq!(
            purchase_verdict(
                &accesses,
                &SUPPLY_CAPABILITIES,
                FinanceCapabilityPurpose::NewWork
            )
            .unwrap(),
            PurchaseVerdict::denied("PACKAGE_INACTIVE")
        );
        // Unknown denial codes collapse to PACKAGE_REQUIRED.
        accesses.insert(
            "supply.receiving".to_owned(),
            access(("SOMETHING_ELSE", false), ("GRANTED", true)),
        );
        assert_eq!(
            purchase_verdict(
                &accesses,
                &[SALES_CAPABILITY],
                FinanceCapabilityPurpose::NewWork
            ),
            Err(data_unavailable())
        );
        accesses.insert(
            SALES_CAPABILITY.to_owned(),
            access(("SOMETHING_ELSE", false), ("GRANTED", true)),
        );
        assert_eq!(
            purchase_verdict(
                &accesses,
                &[SALES_CAPABILITY],
                FinanceCapabilityPurpose::NewWork
            )
            .unwrap(),
            PurchaseVerdict::denied("PACKAGE_REQUIRED")
        );
    }

    #[test]
    fn posting_prereq_create_authority_order_permission_then_family_scope() {
        // Permission beats scope in both families.
        let mut narrowed = session(&["finance.read"]);
        narrowed.actor.branch_id = Some("branch-1".into());
        assert_eq!(
            require_create_authority(&narrowed, false).unwrap_err().code,
            "PERMISSION_REQUIRED"
        );
        assert_eq!(
            require_create_authority(&narrowed, true).unwrap_err().code,
            "PERMISSION_REQUIRED"
        );
        // Missing finance.read also fails as permission.
        let no_read = session(&["finance.write"]);
        assert_eq!(
            require_create_authority(&no_read, false).unwrap_err().code,
            "PERMISSION_REQUIRED"
        );
        // Scope failures carry the family code.
        let mut scoped = session(&["finance.read", "finance.write"]);
        scoped.actor.branch_id = Some("branch-1".into());
        assert_eq!(
            require_create_authority(&scoped, false).unwrap_err().code,
            "COMPANY_FINANCE_REQUIRED"
        );
        assert_eq!(
            require_create_authority(&scoped, true).unwrap_err().code,
            "COMPANY_SCOPE_REQUIRED"
        );
        let mut department = session(&["finance.read", "finance.write"]);
        department.actor.scope_kind = "company".into();
        assert_eq!(
            require_create_authority(&department, true)
                .unwrap_err()
                .code,
            "COMPANY_SCOPE_REQUIRED"
        );
        // Clean Company session passes both.
        let clean = session(&["finance.read", "finance.write"]);
        assert!(require_create_authority(&clean, false).is_ok());
        assert!(require_create_authority(&clean, true).is_ok());
        assert!(clean.authority_ready());
        assert!(!session(&["finance.read"]).authority_ready());
        assert!(!session(&["finance.write"]).authority_ready());
        assert!(session(&["finance.read", "finance.approve"]).authority_ready());
    }

    #[test]
    fn posting_prereq_owner_statements_are_pinned_with_exact_binds() {
        assert_eq!(
            CHARTS_SQL,
            "SELECT c.id,c.name,c.base_currency,c.status,c.version,to_jsonb(c)::text source FROM finance_charts c WHERE c.company_id=$1 ORDER BY c.id"
        );
        assert_eq!(
            ACCOUNTS_SQL,
            "SELECT a.id,a.chart_id,a.code,a.name,a.category,a.currency,a.control_kind,a.status,a.version,to_jsonb(a)::text source FROM finance_accounts a WHERE a.company_id=$1 ORDER BY a.id"
        );
        assert_eq!(
            PERIODS_SQL,
            "SELECT p.id,p.name,p.start_date,p.end_date,p.state,p.close_version version,to_jsonb(p)::text source FROM finance_periods p WHERE p.company_id=$1 ORDER BY p.id"
        );
        assert_eq!(
            MONEY_SQL,
            "SELECT 'settings' kind,to_jsonb(s)::text source FROM company_money_settings s WHERE s.company_id=$1 UNION ALL SELECT 'scale:'||s.currency kind,to_jsonb(s)::text source FROM company_currency_scales s WHERE s.company_id=$1 ORDER BY kind"
        );
        assert_eq!(
            RECEIPT_SQL,
            "SELECT record_id FROM command_receipts WHERE command_id=$1 AND operation=$2 AND actor_id=$3 AND authority_json::jsonb->>'companyId'=$4"
        );
        for (sql, binds) in [
            (CHARTS_SQL, 1),
            (ACCOUNTS_SQL, 1),
            (PERIODS_SQL, 1),
            (RATES_SQL, 1),
            (MONEY_SQL, 2),
            (DEFAULTS_SQL, 1),
            (COMMERCE_STATE_SQL, 5),
            (RECEIPT_SQL, 4),
        ] {
            assert_eq!(sql.matches('$').count(), binds, "{sql}");
        }
        assert!(DEFAULTS_SQL.contains("to_jsonb(d)::text source"));
        assert!(COMMERCE_STATE_SQL.contains("commerce_settings"));
        assert!(COMMERCE_STATE_SQL.contains("commerce_stock_moves"));
    }

    #[test]
    fn posting_prereq_account_currency_falls_back_to_chart_base() {
        let mut refs = refs();
        refs.accounts[0].currency = None;
        assert_eq!(refs.account_refs()[0].currency, "THB");
        refs.accounts[0].currency = Some("USD".into());
        assert_eq!(refs.account_refs()[0].currency, "USD");
    }

    struct FixedResolver(PostingPrereqSession);

    impl PostingPrereqSessionResolver for FixedResolver {
        fn resolve<'a>(
            &'a self,
            _context: PostingPrereqSessionContext<'a>,
        ) -> PostingPrereqHttpFuture<'a, PostingPrereqSession> {
            let session = self.0.clone();
            Box::pin(async move { Ok(session) })
        }
    }

    fn bridge_headers(entries: &[(&'static str, &'static str)]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in entries {
            headers.insert(
                HeaderName::from_static(name),
                HeaderValue::from_static(value),
            );
        }
        headers
    }

    fn bridge(session: PostingPrereqSession) -> BridgePostingPrereqSessionPort {
        BridgePostingPrereqSessionPort::new(Arc::new(FixedResolver(session)))
    }

    #[tokio::test]
    async fn posting_prereq_bridge_headers_match_and_mismatch_fail_closed() {
        let port = bridge(session(&["finance.read", "finance.write"]));
        let matching = bridge_headers(&[
            ("x-erpx-context-company", "company-1"),
            ("x-erpx-context-assignment", "assignment-1"),
            ("x-erpx-context-revision", "1"),
            ("x-erpx-context-assignment-version", "1"),
        ]);
        let resolved = port
            .resolve("acme.example.test", "acme", &matching)
            .await
            .unwrap();
        assert_eq!(resolved.actor.company_id, "company-1");

        let mut duplicate = matching.clone();
        duplicate.append(
            HeaderName::from_static("x-erpx-context-company"),
            HeaderValue::from_static("company-1"),
        );
        assert_eq!(
            port.resolve("acme.example.test", "acme", &duplicate)
                .await
                .unwrap_err()
                .code,
            "FINANCE_POSTING_PREREQUISITES_SESSION_REQUIRED"
        );

        let mismatched = bridge_headers(&[
            ("x-erpx-context-company", "company-1"),
            ("x-erpx-context-assignment", "assignment-2"),
        ]);
        assert_eq!(
            port.resolve("acme.example.test", "acme", &mismatched)
                .await
                .unwrap_err()
                .code,
            "FINANCE_POSTING_PREREQUISITES_SESSION_MISMATCH"
        );

        let missing = bridge_headers(&[("x-erpx-context-assignment", "assignment-1")]);
        assert_eq!(
            port.resolve("acme.example.test", "acme", &missing)
                .await
                .unwrap_err()
                .code,
            "FINANCE_POSTING_PREREQUISITES_SESSION_REQUIRED"
        );
    }

    #[tokio::test]
    async fn posting_prereq_fail_closed_backend_never_reaches_owner_calls() {
        let backend = PgPostingPrereqBackend::fail_closed();
        let headers = HeaderMap::new();
        let error = backend
            .supply_prerequisites(PostingPrereqViewHttpRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "FINANCE_POSTING_PREREQUISITES_UNAVAILABLE");
    }
}
