//! Owner executor core for the native Manufacturing production order
//! command: the backend, the request authority check and the
//! prepare/apply/retain effects that run inside one serializable Holding
//! transaction.
//!
//! Slice boundary (S1+S2 of the OC579 packet): session resolution and
//! purchased-package admission stay composition ports (`ProductionOrder-
//! ActorSource`, `ProductionOrderPurchaseGate`). The workflow
//! `PgCommandLedger` lives in `erpx-workflow-server`, which this crate
//! does not depend on, so the backend mirrors its `execute` sequence
//! step-for-step instead (lock sources, authorize, receipt replay read,
//! purchase verify, prepare, fingerprint, receipt/audit/outbox writes,
//! retain, assertion cleanup) inside the one serializable Holding
//! transaction; swapping in the real ledger is a composition follow-up.
//! The fingerprint preimage shape is unit-pinned here; live parity with
//! retained TS receipts is not claimed (S4 golden). What runs here is
//! the retained application plan (`change_manufacturing_order`) plus the
//! exact owner-write SQL texts (`kind_sql`) and frozen guard plans (`?`
//! converted to `$n`) in TS step order. `report` runs its routing,
//! profile and currency guards and output-report write at zero posting
//! total; a positive total fails closed in `prepare` (posting slice S3)
//! and attachment binding fails closed there too (S4); native-owned
//! actions fail closed in the application plan, exactly as retained TS.

use crate::adapters::owner_write_wave3_postgres::kind_sql;
use crate::adapters::production_order_command_http::{
    ProductionOrderHttpBackend, ProductionOrderHttpFuture, ProductionOrderHttpRequest,
};
use crate::adapters::production_order_command_postgres::PgProductionOrderRead;
use crate::application::production_order_command::{
    OrderCommandPlan, ProductionOrderRepository, change_manufacturing_order,
};
use crate::domain::production_order_command::{
    OrderAction, OrderCommand, ProductionOrderActor, order_not_found, request_invalid,
    version_conflict,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PersistenceError, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{
    BusinessError, Clock, CompanyId, FailureKind, TimestampMillis,
};
use serde_json::Value;
use sqlx::{Connection, PgConnection, Row};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub type ExecError = PgTransactionError<BusinessError>;
pub type ProductionOrderGateFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), ExecError>> + Send + 'a>>;

/// S2 source fence: every table `prepare`/`apply` touches for the retained
/// non-report actions. Report posting tables join with the S3 slice.
pub const LOCK_SOURCES_SQL: &str = "LOCK TABLE manufacturing_orders,manufacturing_order_events,manufacturing_operation_events,manufacturing_material_reservations,manufacturing_specification_lines,manufacturing_specification_operations,commerce_stock,inventory_active_reservations IN SHARE ROW EXCLUSIVE MODE";

/// `LOCK_ORDER` plan (`SELECT id FROM manufacturing_orders WHERE id=? FOR
/// UPDATE`) with `$n` binds.
pub const LOCK_ORDER_SQL: &str = "SELECT id FROM manufacturing_orders WHERE id=$1 FOR UPDATE";

/// `GUARD_PLAN_ORDER_VERSION` with `$n` binds: `[order_id, expected_version,
/// row_status]`.
pub const GUARD_ORDER_VERSION_SQL: &str =
    "SELECT EXISTS(SELECT 1 FROM manufacturing_orders WHERE id=$1 AND version=$2 AND status=$3)";

/// `GUARD_PLAN_INDEPENDENT_QC` with `$n` binds: `[order_id, expected_version,
/// user_id]`.
pub const GUARD_INDEPENDENT_QC_SQL: &str =
    "SELECT EXISTS(SELECT 1 FROM manufacturing_order_events WHERE order_id=$1 AND action='report' AND version=$2 AND actor_id<>$3)";

/// `GUARD_PLAN_ROUTING_SEQUENCE` with `$n` binds:
/// `[specification_id, ordinal, order_id]`.
pub const GUARD_ROUTING_SEQUENCE_SQL: &str = "SELECT NOT EXISTS(SELECT 1 FROM manufacturing_specification_operations op WHERE op.specification_id=$1 AND op.ordinal<$2 )AND NOT EXISTS(SELECT 1 FROM manufacturing_operation_events e WHERE e.order_id=$3 AND e.operation_id=op.id))";

/// Commerce stock row lock for one warehouse/product (`FOR UPDATE`).
pub const STOCK_LOCK_SQL: &str =
    "SELECT warehouse_id,product_id FROM commerce_stock WHERE warehouse_id=$1 AND product_id=$2 FOR UPDATE";

/// Commerce-owned reserve-availability guard expression, verbatim `?` form
/// (`commerce_rd_guard_stock_reserve_availability`).
pub const STOCK_AVAILABILITY_GUARD_RAW: &str = "COALESCE((SELECT quantity_milli FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=? AND product_id=?),0)-COALESCE((SELECT sum(quantity_milli) FROM inventory_active_reservations WHERE warehouse_id=? AND product_id=?),0)>=?";

/// The availability guard with `$n` binds:
/// `[warehouse, product, warehouse, product, required_milli]`.
pub const STOCK_AVAILABILITY_GUARD_SQL: &str = "SELECT COALESCE((SELECT quantity_milli FROM (SELECT \"warehouse_id\",\"product_id\",\"quantity_milli\",\"value_minor\",\"version\" FROM commerce_stock) commerce_stock WHERE warehouse_id=$1 AND product_id=$2),0)-COALESCE((SELECT sum(quantity_milli) FROM inventory_active_reservations WHERE warehouse_id=$3 AND product_id=$4),0)>=$5";

/// `GUARD_PLAN_COMPLETED_ROUTING` with `$n` binds:
/// `[specification_id, order_id]`.
pub const GUARD_COMPLETED_ROUTING_SQL: &str = "SELECT NOT EXISTS(SELECT 1 FROM manufacturing_specification_operations op WHERE op.specification_id=$1 )AND NOT EXISTS(SELECT 1 FROM manufacturing_operation_events e WHERE e.order_id=$2 AND e.operation_id=op.id))";

/// `GUARD_PLAN_APPROVED_ACCOUNTING_PROFILE` with `$n` binds:
/// `[profile_id, company_id, profile_version]`.
pub const GUARD_APPROVED_PROFILE_SQL: &str =
    "SELECT EXISTS(SELECT 1 FROM manufacturing_accounting_profiles WHERE id=$1 AND company_id=$2 AND status='approved' AND version=$3)";

/// Commerce-owned functional-currency guard, verbatim `?` form
/// (`commerce_rd_guard_mfg_functional_currency`).
pub const GUARD_FUNCTIONAL_CURRENCY_RAW: &str = "EXISTS(SELECT 1 FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id WHERE s.company_id=? AND s.chart_id=? AND c.base_currency='THB' AND s.inventory_account_id=?)";

/// The currency guard with `$n` binds: `[company_id, chart_id,
/// inventory_account_id]`.
pub const GUARD_FUNCTIONAL_CURRENCY_SQL: &str = "SELECT EXISTS(SELECT 1 FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id WHERE s.company_id=$1 AND s.chart_id=$2 AND c.base_currency='THB' AND s.inventory_account_id=$3)";

/// `PLAN_ACCOUNTING_PROFILE_APPROVED` with `$n` binds: `[company_id]`.
pub const PROFILE_APPROVED_SQL: &str =
    "SELECT * FROM manufacturing_accounting_profiles WHERE company_id=$1 AND status='approved'";

/// Sequential `?` -> `$n` conversion for frozen guard/lock plan SQL.
pub fn to_pg_binds(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut index = 0usize;
    for ch in sql.chars() {
        if ch == '?' {
            index += 1;
            out.push('$');
            out.push_str(&index.to_string());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Retained commit key shape `/^[a-zA-Z0-9:_.-]{8,180}$/` (the router guard
/// alone is weaker: presence and length only).
pub fn valid_command_key(key: &str) -> bool {
    (8..=180).contains(&key.len())
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'.' | b'-'))
}

fn key_required() -> BusinessError {
    BusinessError::new(
        FailureKind::InvalidInput,
        "COMMAND_KEY_REQUIRED",
        "Use a valid Idempotency-Key for this action.",
    )
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PRODUCTION_ORDER_UNAVAILABLE",
        "The production order command is unavailable.",
    )
}

fn context_changed() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "MANUFACTURING_ORDER_CONTEXT_CHANGED",
        "Review the production command before retrying.",
    )
}

fn source_changed() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "PRODUCTION_SOURCE_CHANGED",
        "The original production source changed before commit.",
    )
}

fn work_context_changed() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "WORK_CONTEXT_CHANGED",
        "Current authority changed during this command.",
    )
}

fn idempotency_conflict() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "IDEMPOTENCY_CONFLICT",
        "This command key belongs to another request.",
    )
}

fn invalid_actor() -> BusinessError {
    BusinessError::invalid(
        "COMMAND_ACTOR_INVALID",
        "A current trusted command actor is required.",
    )
}

fn accounting_required() -> BusinessError {
    BusinessError::invalid(
        "MANUFACTURING_ACCOUNTING_REQUIRED",
        "Finance must independently approve a production account map before materials or costs can be posted.",
    )
}

fn money_overflow() -> BusinessError {
    BusinessError::invalid(
        "MONEY_OVERFLOW",
        "Production costs exceed ledger precision.",
    )
}

/// The order id travels outside the parsed command (TS route reads raw
/// `i.id`); it must be a non-empty string of at most 200 chars.
pub fn order_id_from_input(input: &Value) -> Result<String, BusinessError> {
    let id = input
        .get("id")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty() && text.chars().count() <= 200)
        .ok_or_else(request_invalid)?;
    Ok(id.to_owned())
}

async fn ready(connection: &mut PgConnection) -> Result<(), ExecError> {
    if !connection.is_in_transaction() {
        return Err(PersistenceError::new("PRODUCTION_ORDER_TRANSACTION_REQUIRED").into());
    }
    if sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
        .fetch_one(&mut *connection)
        .await?
        != "serializable"
    {
        return Err(PersistenceError::new("PRODUCTION_ORDER_SERIALIZABLE_REQUIRED").into());
    }
    Ok(())
}

/// Fence every S2 source table on the caller's serializable connection.
pub async fn lock_sources(connection: &mut PgConnection) -> Result<(), ExecError> {
    ready(connection).await?;
    sqlx::query(LOCK_SOURCES_SQL).execute(&mut *connection).await?;
    Ok(())
}

/// Whether the ledger is replaying a committed receipt or executing fresh.
/// Mirrors the workflow ledger disposition one-to-one for the composition
/// follow-up; replay purposes resolve to history in the purchase gate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProductionOrderDisposition {
    Execute,
    Replay,
}

/// Composition-owned purchased-package admission port. The gate reads the
/// current purchase state on the executor connection; replay disposition
/// maps to the history purpose there, never here.
pub trait ProductionOrderPurchaseGate: Send + Sync {
    fn verify<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a ProductionOrderActor,
        command: &'a OrderCommand,
        disposition: ProductionOrderDisposition,
    ) -> ProductionOrderGateFuture<'a>;
}

/// Presence of an optional command-actor field, retained independently
/// of JSON null (mirrors the workflow ledger `CommandField`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Field<T> {
    Omitted,
    Null,
    Value(T),
}

/// Session/assignment revision facts bound into the receipt authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorkAuthorityFacts {
    pub session_id: String,
    pub revision: i64,
    pub assignment_version: i64,
}

/// Trusted facts the session port resolves for one command: the domain
/// production actor plus the assignment identity the ledger fingerprint
/// and receipt authority bind. Supplied by composition; never accepted
/// from the request body.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedActor {
    pub production: ProductionOrderActor,
    pub assignment_id: String,
    pub role: String,
    pub branch: Field<String>,
    pub department: Field<String>,
    pub authority: Field<WorkAuthorityFacts>,
    pub scope_kind: String,
    pub scope_node_id: Option<String>,
}

/// Mirror of the workflow ledger actor validation.
pub fn validate_resolved(actor: &ResolvedActor) -> Result<(), ExecError> {
    let invalid = || ExecError::from(invalid_actor());
    if actor.role.is_empty()
        || actor.role.len() > 128
        || actor.role.chars().any(char::is_control)
        || !matches!(
            actor.scope_kind.as_str(),
            "platform" | "holding" | "branch" | "department"
        )
    {
        return Err(invalid());
    }
    if let Field::Value(authority) = &actor.authority
        && (authority.session_id.is_empty()
            || authority.revision < 1
            || authority.assignment_version < 1
            || authority.revision > 9_007_199_254_740_991
            || authority.assignment_version > 9_007_199_254_740_991)
    {
        return Err(invalid());
    }
    Ok(())
}

fn json_text(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn push_field(parts: &mut Vec<String>, key: &str, value: &str) {
    parts.push(format!("\"{key}\":{}", json_text(value)));
}

fn push_presence(parts: &mut Vec<String>, key: &str, value: &Field<String>) {
    match value {
        Field::Omitted => {}
        Field::Null => parts.push(format!("\"{key}\":null")),
        Field::Value(text) => push_field(parts, key, text),
    }
}

fn authority_value(authority: &WorkAuthorityFacts) -> String {
    format!(
        "{{\"sessionId\":{},\"revision\":{},\"assignmentVersion\":{}}}",
        json_text(&authority.session_id),
        authority.revision,
        authority.assignment_version,
    )
}

/// Ledger fingerprint preimage, field order mirroring the workflow
/// `command_fingerprint` (`actor`, `assignment`, `role`, `authority`,
/// `company`, `branch`, `department`, `operation`, `recordId`, `input`)
/// with `input` embedded as the canonical wire JSON text. Unit-pinned
/// shape only; live parity with retained TS receipts is not claimed.
pub fn fingerprint_preimage(
    actor: &ResolvedActor,
    operation: &str,
    record_id: &str,
    wire: &str,
) -> String {
    let mut parts = Vec::new();
    push_field(&mut parts, "actor", &actor.production.user_id);
    push_field(&mut parts, "assignment", &actor.assignment_id);
    push_field(&mut parts, "role", &actor.role);
    match &actor.authority {
        Field::Omitted => {}
        Field::Null => parts.push("\"authority\":null".to_owned()),
        Field::Value(authority) => {
            parts.push(format!("\"authority\":{}", authority_value(authority)))
        }
    }
    push_field(&mut parts, "company", actor.production.company_id.as_str());
    push_presence(&mut parts, "branch", &actor.branch);
    push_presence(&mut parts, "department", &actor.department);
    push_field(&mut parts, "operation", operation);
    push_field(&mut parts, "recordId", record_id);
    parts.push(format!("\"input\":{wire}"));
    format!("{{{}}}", parts.join(","))
}

fn authority_fields(actor: &ResolvedActor) -> Vec<String> {
    let mut parts = Vec::new();
    push_field(&mut parts, "role", &actor.role);
    push_field(&mut parts, "assignmentId", &actor.assignment_id);
    if let Field::Value(authority) = &actor.authority {
        parts.push(format!("\"sessionId\":{}", json_text(&authority.session_id)));
        parts.push(format!("\"revision\":{}", authority.revision));
        parts.push(format!(
            "\"assignmentVersion\":{}",
            authority.assignment_version
        ));
    }
    parts
}

/// Receipt `authority_json` text, mirroring the workflow ledger
/// `receipt_authority` field order (the optional `iam` block is not
/// carried by this slice's session port).
pub fn receipt_authority_json(actor: &ResolvedActor) -> String {
    let mut parts = authority_fields(actor);
    push_field(&mut parts, "companyId", actor.production.company_id.as_str());
    push_presence(&mut parts, "branchId", &actor.branch);
    push_presence(&mut parts, "departmentId", &actor.department);
    push_field(&mut parts, "scopeKind", &actor.scope_kind);
    match &actor.scope_node_id {
        Some(node) => push_field(&mut parts, "scopeNodeId", node),
        None => parts.push("\"scopeNodeId\":null".to_owned()),
    }
    format!("{{{}}}", parts.join(","))
}

/// Outbox `payload_json` text, mirroring the workflow ledger outbox
/// payload field order (`authority`, `id`, `state`, `companyId`,
/// `branchId`, `departmentId`, `version`).
pub fn outbox_payload_json(
    actor: &ResolvedActor,
    record_id: &str,
    version: i64,
    state: &str,
) -> String {
    let mut parts = vec![format!(
        "\"authority\":{{{}}}",
        authority_fields(actor).join(",")
    )];
    push_field(&mut parts, "id", record_id);
    push_field(&mut parts, "state", state);
    push_field(&mut parts, "companyId", actor.production.company_id.as_str());
    push_presence(&mut parts, "branchId", &actor.branch);
    push_presence(&mut parts, "departmentId", &actor.department);
    parts.push(format!("\"version\":{version}"));
    format!("{{{}}}", parts.join(","))
}

/// Composition-owned session port: resolves the Account proof and Holding
/// workspace from the inbound headers (now carried on the request) into the
/// domain actor. No owner-local default exists.
pub trait ProductionOrderActorSource: Send + Sync {
    fn resolve<'a>(
        &'a self,
        request: &'a ProductionOrderHttpRequest<'a>,
        command: &'a OrderCommand,
    ) -> ProductionOrderHttpFuture<'a, ResolvedActor>;
}

/// Authority facts for one command: the resolved actor plus the exact
/// request identity (key, operation, record id, canonical wire) the ledger
/// fingerprint binds. `authorize` re-checks that identity before any
/// purchase verification, mirroring the composition ledger authority.
pub struct ProductionOrderAuthority {
    actor: ResolvedActor,
    command: OrderCommand,
    key: String,
    operation: String,
    record_id: String,
    wire: String,
    gate: Arc<dyn ProductionOrderPurchaseGate>,
}

impl ProductionOrderAuthority {
    pub fn new(
        actor: ResolvedActor,
        command: OrderCommand,
        key: &str,
        order_id: &str,
        gate: Arc<dyn ProductionOrderPurchaseGate>,
    ) -> Self {
        Self {
            operation: command.operation(),
            wire: command.canonical_wire(),
            actor,
            command,
            key: key.to_owned(),
            record_id: order_id.to_owned(),
            gate,
        }
    }

    pub fn actor(&self) -> &ProductionOrderActor {
        &self.actor.production
    }

    pub fn facts(&self) -> &ResolvedActor {
        &self.actor
    }

    /// Exact request-identity check: key, operation, record id and wire
    /// must equal the facts this authority was built from.
    pub fn authorize(
        &self,
        key: &str,
        operation: &str,
        record_id: &str,
        wire: &str,
    ) -> Result<(), ExecError> {
        if self.key != key
            || self.operation != operation
            || self.record_id != record_id
            || self.wire != wire
        {
            return Err(context_changed().into());
        }
        Ok(())
    }

    /// Delegate purchased-package admission to the composition gate.
    pub async fn verify(
        &self,
        connection: &mut PgConnection,
        disposition: ProductionOrderDisposition,
    ) -> Result<(), ExecError> {
        self.gate.verify(connection, &self.actor.production, &self.command, disposition).await
    }

    pub async fn lock_sources(&self, connection: &mut PgConnection) -> Result<(), ExecError> {
        lock_sources(connection).await
    }
}

/// Approved accounting profile facts `apply` binds into the profile and
/// functional-currency guards (report only).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccountingProfileFacts {
    pub id: String,
    pub version: i64,
    pub chart_id: String,
    pub inventory_account_id: String,
}

/// Owner effects for one command on the caller's connection: read-only
/// `prepare` (application plan plus captured warehouse/specification/status
/// facts the plan drops), `apply` in retained TS step order, and `retain`
/// re-asserting the written status/version before commit.
pub struct ProductionOrderEffects {
    actor: ProductionOrderActor,
    command: OrderCommand,
    order_id: String,
    key: String,
    now: TimestampMillis,
    plan: Option<OrderCommandPlan>,
    warehouse_id: Option<String>,
    specification_id: Option<String>,
    row_status: String,
    profile: Option<AccountingProfileFacts>,
}

impl ProductionOrderEffects {
    pub fn new(
        actor: ProductionOrderActor,
        command: OrderCommand,
        order_id: &str,
        key: &str,
        now: TimestampMillis,
    ) -> Self {
        Self {
            actor,
            command,
            order_id: order_id.to_owned(),
            key: key.to_owned(),
            now,
            plan: None,
            warehouse_id: None,
            specification_id: None,
            row_status: String::new(),
            profile: None,
        }
    }

    pub fn plan(&self) -> Option<&OrderCommandPlan> {
        self.plan.as_ref()
    }

    pub async fn lock_sources(&mut self, connection: &mut PgConnection) -> Result<(), ExecError> {
        lock_sources(connection).await
    }

    /// Read-only preparation: run the retained application plan, then
    /// re-read the scoped order on the same connection to capture the
    /// warehouse/specification/status facts `apply` binds (the plan drops
    /// them). For `report`, read the approved accounting profile (a
    /// missing profile fails 422 exactly as retained TS) and fail closed
    /// when the posting total is positive: journal/posting/movement/money
    /// writes belong to the S3 posting slice, so no partial report
    /// commits here. Attachment-bearing plans fail closed for the S4
    /// evidence slice. Native-owned actions already fail closed inside
    /// the plan.
    pub async fn prepare(&mut self, connection: &mut PgConnection) -> Result<(), ExecError> {
        ready(connection).await?;
        let plan = {
            let mut repo = PgProductionOrderRead::new(connection);
            change_manufacturing_order(
                &self.actor,
                &mut repo,
                &self.order_id,
                &self.command,
                &self.key,
                self.now,
            )
            .await?
        };
        if let Some(posting) = &plan.posting {
            let row = sqlx::query(PROFILE_APPROVED_SQL)
                .bind(self.actor.company_id.as_str())
                .fetch_optional(&mut *connection)
                .await?;
            let Some(row) = row else {
                return Err(accounting_required().into());
            };
            self.profile = Some(AccountingProfileFacts {
                id: row.try_get("id")?,
                version: row.try_get("version")?,
                chart_id: row.try_get("chart_id")?,
                inventory_account_id: row.try_get("inventory_account_id")?,
            });
            let total = posting
                .labor_minor
                .checked_add(posting.overhead_minor)
                .ok_or_else(|| ExecError::from(money_overflow()))?;
            if total > 0 {
                return Err(unavailable().into());
            }
        }
        if plan.attachment.is_some() {
            return Err(unavailable().into());
        }
        let scoped = {
            let mut repo = PgProductionOrderRead::new(connection);
            repo.scoped_order(&self.order_id, &self.actor.company_id, self.actor.branch_id.as_deref())
                .await?
        }
        .ok_or_else(|| ExecError::from(version_conflict()))?;
        self.warehouse_id = scoped.warehouse_id;
        self.specification_id = scoped.specification_id;
        self.row_status = scoped.status;
        self.plan = Some(plan);
        Ok(())
    }

    /// Retained `steps` order (`production.ts` seed then per-action steps,
    /// transition, event): lock the order row, version guard, per-action
    /// guards/writes reusing `kind_sql` texts verbatim, transition, event.
    /// Guard-false maps to the retained reload conflict (composition
    /// precedent); the lead confirms against TS assertion surfacing.
    pub async fn apply(&mut self, connection: &mut PgConnection) -> Result<(), ExecError> {
        ready(connection).await?;
        let plan = self
            .plan
            .clone()
            .ok_or_else(|| ExecError::from(PersistenceError::new("PRODUCTION_ORDER_APPLY_BEFORE_PREPARE")))?;
        let expected = self.command.expected_version;
        let locked = sqlx::query_scalar::<_, String>(LOCK_ORDER_SQL)
            .bind(&self.order_id)
            .fetch_optional(&mut *connection)
            .await?;
        if locked.is_none() {
            return Err(order_not_found().into());
        }
        let version_ok = sqlx::query_scalar::<_, bool>(GUARD_ORDER_VERSION_SQL)
            .bind(&self.order_id)
            .bind(expected)
            .bind(&self.row_status)
            .fetch_one(&mut *connection)
            .await?;
        if !version_ok {
            return Err(version_conflict().into());
        }
        if plan.action == OrderAction::Reserve {
            let warehouse = self
                .warehouse_id
                .clone()
                .ok_or_else(|| ExecError::from(version_conflict()))?;
            for (n, requirement) in plan.reservations.iter().enumerate() {
                sqlx::query(STOCK_LOCK_SQL)
                    .bind(&warehouse)
                    .bind(&requirement.product_id)
                    .execute(&mut *connection)
                    .await?;
                let available = sqlx::query_scalar::<_, bool>(STOCK_AVAILABILITY_GUARD_SQL)
                    .bind(&warehouse)
                    .bind(&requirement.product_id)
                    .bind(&warehouse)
                    .bind(&requirement.product_id)
                    .bind(requirement.required_milli)
                    .fetch_one(&mut *connection)
                    .await?;
                if !available {
                    return Err(version_conflict().into());
                }
                sqlx::query(kind_sql("order_reservation"))
                    .bind(format!("mfg-reservation-{}-{n}", self.key))
                    .bind(&self.order_id)
                    .bind(&warehouse)
                    .bind(&requirement.product_id)
                    .bind(requirement.required_milli)
                    .bind(self.command.expires_at.unwrap_or(0))
                    .bind(&self.actor.user_id)
                    .bind(self.now.get())
                    .execute(&mut *connection)
                    .await?;
            }
        }
        if plan.action == OrderAction::FailQc {
            let independent = sqlx::query_scalar::<_, bool>(GUARD_INDEPENDENT_QC_SQL)
                .bind(&self.order_id)
                .bind(expected)
                .bind(&self.actor.user_id)
                .fetch_one(&mut *connection)
                .await?;
            if !independent {
                return Err(version_conflict().into());
            }
        }
        if let Some(operation) = &plan.operation_event {
            let specification = self
                .specification_id
                .clone()
                .ok_or_else(|| ExecError::from(version_conflict()))?;
            let sequenced = sqlx::query_scalar::<_, bool>(GUARD_ROUTING_SEQUENCE_SQL)
                .bind(&specification)
                .bind(operation.ordinal)
                .bind(&self.order_id)
                .fetch_one(&mut *connection)
                .await?;
            if !sequenced {
                return Err(version_conflict().into());
            }
            sqlx::query(kind_sql("order_operation_event"))
                .bind(format!("mfg-operation-event-{}", self.key))
                .bind(&self.order_id)
                .bind(&operation.operation_id)
                .bind(plan.version)
                .bind(operation.labor_minutes)
                .bind(operation.machine_minutes)
                .bind(&self.command.reason)
                .bind(&self.actor.user_id)
                .bind(self.now.get())
                .execute(&mut *connection)
                .await?;
        }
        if let Some(report) = &plan.output_report {
            let specification = self
                .specification_id
                .clone()
                .ok_or_else(|| ExecError::from(version_conflict()))?;
            let profile = self
                .profile
                .clone()
                .ok_or_else(|| ExecError::from(version_conflict()))?;
            let routing_ok = sqlx::query_scalar::<_, bool>(GUARD_COMPLETED_ROUTING_SQL)
                .bind(&specification)
                .bind(&self.order_id)
                .fetch_one(&mut *connection)
                .await?;
            if !routing_ok {
                return Err(version_conflict().into());
            }
            let profile_ok = sqlx::query_scalar::<_, bool>(GUARD_APPROVED_PROFILE_SQL)
                .bind(&profile.id)
                .bind(self.actor.company_id.as_str())
                .bind(profile.version)
                .fetch_one(&mut *connection)
                .await?;
            if !profile_ok {
                return Err(version_conflict().into());
            }
            let currency_ok = sqlx::query_scalar::<_, bool>(GUARD_FUNCTIONAL_CURRENCY_SQL)
                .bind(self.actor.company_id.as_str())
                .bind(&profile.chart_id)
                .bind(&profile.inventory_account_id)
                .fetch_one(&mut *connection)
                .await?;
            if !currency_ok {
                return Err(version_conflict().into());
            }
            sqlx::query(kind_sql("order_output_report"))
                .bind(report.output_milli)
                .bind(report.scrap_milli)
                .bind(report.labor_cost_minor_total)
                .bind(report.overhead_cost_minor_total)
                .bind(&self.order_id)
                .execute(&mut *connection)
                .await?;
        }
        sqlx::query(kind_sql("order_transition"))
            .bind(plan.status)
            .bind(self.now.get())
            .bind(&self.order_id)
            .execute(&mut *connection)
            .await?;
        sqlx::query(kind_sql("order_event"))
            .bind(format!("mfg-event-{}", self.key))
            .bind(&self.order_id)
            .bind(plan.version)
            .bind(plan.action.as_str())
            .bind(&self.actor.user_id)
            .bind(&self.command.reason)
            .bind(plan.status)
            .bind(self.command.canonical_wire())
            .bind(self.now.get())
            .execute(&mut *connection)
            .await?;
        Ok(())
    }

    /// Post-apply witness: the scoped order must now carry exactly the
    /// planned status/version, else the source changed under this unit.
    pub async fn retain(&mut self, connection: &mut PgConnection) -> Result<(), ExecError> {
        ready(connection).await?;
        let plan = self
            .plan
            .clone()
            .ok_or_else(|| ExecError::from(PersistenceError::new("PRODUCTION_ORDER_APPLY_BEFORE_PREPARE")))?;
        let mut repo = PgProductionOrderRead::new(connection);
        let scoped = repo
            .scoped_order(&self.order_id, &self.actor.company_id, self.actor.branch_id.as_deref())
            .await?
            .ok_or_else(|| ExecError::from(source_changed()))?;
        if scoped.status != plan.status || scoped.version != plan.version {
            return Err(source_changed().into());
        }
        Ok(())
    }

    /// Retained `{id,status,version,journalId}` result (`journalId` null
    /// until the S3 posting slice prepares a journal).
    pub fn result_value(&self) -> Result<Value, ExecError> {
        match &self.plan {
            Some(plan) => Ok(plan.result_value()),
            None => Err(PersistenceError::new("PRODUCTION_ORDER_APPLY_BEFORE_PREPARE").into()),
        }
    }
}

async fn sha_hex(connection: &mut PgConnection, preimage: &str) -> Result<String, ExecError> {
    Ok(sqlx::query_scalar("SELECT encode(sha256(convert_to($1,'UTF8')),'hex')")
        .bind(preimage)
        .fetch_one(&mut *connection)
        .await?)
}

async fn resolve_current(
    actors: &dyn ProductionOrderActorSource,
    request: &ProductionOrderHttpRequest<'_>,
    command: &OrderCommand,
    company: &CompanyId,
) -> Result<ResolvedActor, ExecError> {
    let resolved = actors.resolve(request, command).await.map_err(ExecError::from)?;
    validate_resolved(&resolved)?;
    if resolved.production.company_id != *company {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "WORK_CONTEXT_CHANGED",
            "The command belongs to another Company.",
        )
        .into());
    }
    Ok(resolved)
}

async fn require_same(
    actors: &dyn ProductionOrderActorSource,
    request: &ProductionOrderHttpRequest<'_>,
    command: &OrderCommand,
    company: &CompanyId,
    baseline: &ResolvedActor,
) -> Result<(), ExecError> {
    let again = resolve_current(actors, request, command, company).await?;
    if again != *baseline {
        return Err(work_context_changed().into());
    }
    Ok(())
}

/// Pool-backed `ProductionOrderHttpBackend`: one serializable Holding
/// transaction mirroring the workflow ledger `execute` sequence (lock
/// sources, authorize, receipt replay read, purchase verify, prepare,
/// fingerprint + receipt insert, apply, audit/outbox, retain, assertion
/// cleanup). Fresh authority/effects are built per attempt because the
/// unit may retry its callback. Persistence failures surface as the
/// unavailable business error.
pub struct PgProductionOrderBackend {
    pool: DatabasePool,
    company: CompanyId,
    actors: Arc<dyn ProductionOrderActorSource>,
    gate: Arc<dyn ProductionOrderPurchaseGate>,
    clock: Arc<dyn Clock + Send + Sync>,
}

impl PgProductionOrderBackend {
    pub fn new(
        pool: DatabasePool,
        company: CompanyId,
        actors: Arc<dyn ProductionOrderActorSource>,
        gate: Arc<dyn ProductionOrderPurchaseGate>,
        clock: Arc<dyn Clock + Send + Sync>,
    ) -> Self {
        Self { pool, company, actors, gate, clock }
    }
}

impl ProductionOrderHttpBackend for PgProductionOrderBackend {
    fn change_order<'a>(
        &'a self,
        request: ProductionOrderHttpRequest<'a>,
        command: &'a OrderCommand,
        input: Value,
        key: &'a str,
    ) -> ProductionOrderHttpFuture<'a, Value> {
        Box::pin(async move {
            let order_id = order_id_from_input(&input)?;
            if !valid_command_key(key) {
                return Err(key_required());
            }
            let command_owned = command.clone();
            let operation = command_owned.operation();
            let wire = command_owned.canonical_wire();
            let gate = self.gate.clone();
            let actors = self.actors.clone();
            let company = self.company.clone();
            let host = request.host.to_owned();
            let slug = request.holding_slug.to_owned();
            let headers = request.headers.clone();
            let now = self.clock.now();
            let key_owned = key.to_owned();
            let unit = PgUnitOfWork::new(self.pool.clone());
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let actors = actors.clone();
                let command_owned = command_owned.clone();
                let gate = gate.clone();
                let company = company.clone();
                let host = host.clone();
                let slug = slug.clone();
                let headers = headers.clone();
                let key_owned = key_owned.clone();
                let order_id = order_id.clone();
                let operation = operation.clone();
                let wire = wire.clone();
                Box::pin(async move {
                    let probe = ProductionOrderHttpRequest {
                        host: &host,
                        holding_slug: &slug,
                        headers: &headers,
                    };
                    lock_sources(&mut *connection).await?;
                    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1,0))")
                        .bind(format!("workflow.command:{key_owned}"))
                        .execute(&mut *connection)
                        .await?;
                    let current =
                        resolve_current(&*actors, &probe, &command_owned, &company).await?;
                    let authority = ProductionOrderAuthority::new(
                        current.clone(),
                        command_owned.clone(),
                        &key_owned,
                        &order_id,
                        gate,
                    );
                    authority.authorize(&key_owned, &operation, &order_id, &wire)?;
                    let row = sqlx::query(
                        "SELECT request_hash,result_json FROM command_receipts WHERE command_id=$1 FOR SHARE",
                    )
                    .bind(&key_owned)
                    .fetch_optional(&mut *connection)
                    .await?;
                    if let Some(row) = row {
                        let stored_hash: String = row.try_get("request_hash")?;
                        let digest = sha_hex(
                            &mut *connection,
                            &fingerprint_preimage(&current, &operation, &order_id, &wire),
                        )
                        .await?;
                        if stored_hash != digest {
                            return Err(idempotency_conflict().into());
                        }
                        authority
                            .verify(&mut *connection, ProductionOrderDisposition::Replay)
                            .await?;
                        require_same(&*actors, &probe, &command_owned, &company, &current).await?;
                        let stored: String = row.try_get("result_json")?;
                        return serde_json::from_str(&stored).map_err(|_| {
                            ExecError::from(PersistenceError::new(
                                "PRODUCTION_ORDER_RECEIPT_INVALID",
                            ))
                        });
                    }
                    authority
                        .verify(&mut *connection, ProductionOrderDisposition::Execute)
                        .await?;
                    require_same(&*actors, &probe, &command_owned, &company, &current).await?;
                    let mut effects = ProductionOrderEffects::new(
                        current.production.clone(),
                        command_owned.clone(),
                        &order_id,
                        &key_owned,
                        now,
                    );
                    effects.prepare(&mut *connection).await?;
                    let plan = effects.plan().cloned().ok_or_else(|| {
                        ExecError::from(PersistenceError::new(
                            "PRODUCTION_ORDER_APPLY_BEFORE_PREPARE",
                        ))
                    })?;
                    if !(0..=9_007_199_254_740_991).contains(&plan.version) {
                        return Err(BusinessError::invalid(
                            "COMMAND_OUTPUT_INVALID",
                            "Provide a valid owner result version.",
                        )
                        .into());
                    }
                    authority
                        .verify(&mut *connection, ProductionOrderDisposition::Execute)
                        .await?;
                    require_same(&*actors, &probe, &command_owned, &company, &current).await?;
                    let digest = sha_hex(
                        &mut *connection,
                        &fingerprint_preimage(&current, &operation, &order_id, &wire),
                    )
                    .await?;
                    let result_json = serde_json::to_string(&plan.result_value()).map_err(|_| {
                        ExecError::from(PersistenceError::new("PRODUCTION_ORDER_RESULT_INVALID"))
                    })?;
                    let inserted: String = sqlx::query_scalar("INSERT INTO command_receipts(command_id,operation,actor_id,request_hash,record_id,result_json,created_at,authority_json) VALUES($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT(command_id) DO UPDATE SET command_id=excluded.command_id RETURNING request_hash")
                        .bind(&key_owned)
                        .bind(&operation)
                        .bind(current.production.user_id.as_str())
                        .bind(&digest)
                        .bind(&order_id)
                        .bind(&result_json)
                        .bind(now.get())
                        .bind(receipt_authority_json(&current))
                        .fetch_one(&mut *connection)
                        .await?;
                    if inserted != digest {
                        return Err(idempotency_conflict().into());
                    }
                    effects.apply(&mut *connection).await?;
                    let aggregate = operation.split('.').take(2).collect::<Vec<_>>().join("_");
                    sqlx::query("INSERT INTO audit_events(id,command_id,actor_id,assignment_id,action,record_type,record_id,record_version,purpose,created_at,authority_json) VALUES(gen_random_uuid()::text,$1,$2,$3,$4,$5,$6,$7,$4,$8,(SELECT authority_json FROM command_receipts WHERE command_id=$1))")
                        .bind(&key_owned)
                        .bind(current.production.user_id.as_str())
                        .bind(current.assignment_id.as_str())
                        .bind(&operation)
                        .bind(&aggregate)
                        .bind(&order_id)
                        .bind(plan.version)
                        .bind(now.get())
                        .execute(&mut *connection)
                        .await?;
                    let payload = outbox_payload_json(&current, &order_id, plan.version, plan.status);
                    sqlx::query("INSERT INTO outbox_events(id,command_id,event_type,aggregate_type,aggregate_id,aggregate_version,payload_json,created_at) VALUES(gen_random_uuid()::text,$1,$2,$3,$4,$5,$6,$7)")
                        .bind(&key_owned)
                        .bind(&operation)
                        .bind(&aggregate)
                        .bind(&order_id)
                        .bind(plan.version)
                        .bind(payload)
                        .bind(now.get())
                        .execute(&mut *connection)
                        .await?;
                    effects.retain(&mut *connection).await?;
                    authority
                        .verify(&mut *connection, ProductionOrderDisposition::Execute)
                        .await?;
                    sqlx::query("DELETE FROM command_assertions WHERE command_id=$1")
                        .bind(&key_owned)
                        .execute(&mut *connection)
                        .await?;
                    require_same(&*actors, &probe, &command_owned, &company, &current).await?;
                    effects.result_value()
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::production_order_command::parse_order_command;
    use crate::public::native_command::{
        GUARD_PLAN_APPROVED_ACCOUNTING_PROFILE, GUARD_PLAN_COMPLETED_ROUTING,
        GUARD_PLAN_INDEPENDENT_QC, GUARD_PLAN_ORDER_VERSION, GUARD_PLAN_ROUTING_SEQUENCE,
        LOCK_ORDER, PLAN_ACCOUNTING_PROFILE_APPROVED, lock_plan,
    };
    use erpx_platform_shared_server::public::CompanyId;
    use serde_json::json;

    #[test]
    fn guard_and_lock_sql_match_frozen_plans() {
        assert_eq!(
            GUARD_ORDER_VERSION_SQL,
            to_pg_binds(&format!("SELECT {}", GUARD_PLAN_ORDER_VERSION.sql))
        );
        assert_eq!(
            GUARD_INDEPENDENT_QC_SQL,
            to_pg_binds(&format!("SELECT {}", GUARD_PLAN_INDEPENDENT_QC.sql))
        );
        assert_eq!(
            GUARD_ROUTING_SEQUENCE_SQL,
            to_pg_binds(&format!("SELECT {}", GUARD_PLAN_ROUTING_SEQUENCE.sql))
        );
        assert_eq!(
            GUARD_COMPLETED_ROUTING_SQL,
            to_pg_binds(&format!("SELECT {}", GUARD_PLAN_COMPLETED_ROUTING.sql))
        );
        assert_eq!(
            GUARD_APPROVED_PROFILE_SQL,
            to_pg_binds(&format!("SELECT {}", GUARD_PLAN_APPROVED_ACCOUNTING_PROFILE.sql))
        );
        assert_eq!(
            GUARD_FUNCTIONAL_CURRENCY_SQL,
            format!("SELECT {}", to_pg_binds(GUARD_FUNCTIONAL_CURRENCY_RAW))
        );
        assert_eq!(PROFILE_APPROVED_SQL, to_pg_binds(PLAN_ACCOUNTING_PROFILE_APPROVED.sql));
        assert_eq!(LOCK_ORDER_SQL, to_pg_binds(lock_plan(LOCK_ORDER).unwrap().sql));
        assert_eq!(
            STOCK_AVAILABILITY_GUARD_SQL,
            format!("SELECT {}", to_pg_binds(STOCK_AVAILABILITY_GUARD_RAW))
        );
        assert_eq!(to_pg_binds("a?b??c?"), "a$1b$2$3c$4");
        assert_eq!(to_pg_binds("no binds"), "no binds");
    }

    #[test]
    fn kind_sql_reuse_pins_placeholder_counts() {
        for (kind, count) in [
            ("order_reservation", 8),
            ("order_output_report", 5),
            ("order_operation_event", 9),
            ("order_transition", 3),
            ("order_event", 9),
        ] {
            let sql = kind_sql(kind);
            assert_eq!(sql.matches('$').count(), count, "bind mismatch for {kind}");
        }
        assert!(LOCK_SOURCES_SQL.contains("IN SHARE ROW EXCLUSIVE MODE"));
        assert!(LOCK_SOURCES_SQL.contains("manufacturing_orders"));
        assert!(LOCK_SOURCES_SQL.contains("inventory_active_reservations"));
    }

    #[test]
    fn command_key_shape_matches_retained_commit() {
        assert!(valid_command_key("order-key-1"));
        assert!(valid_command_key("a:b_c-d.e1"));
        assert!(valid_command_key(&"k".repeat(8)));
        assert!(valid_command_key(&"k".repeat(180)));
        assert!(!valid_command_key(&"k".repeat(7)));
        assert!(!valid_command_key(&"k".repeat(181)));
        assert!(!valid_command_key("bad key with spaces"));
        assert!(!valid_command_key("bad/key/value1"));
        assert!(!valid_command_key(""));
    }

    #[test]
    fn order_id_comes_from_raw_input_only() {
        assert_eq!(order_id_from_input(&json!({"id": "order-1"})).unwrap(), "order-1");
        for invalid in [
            json!({}),
            json!({"id": ""}),
            json!({"id": 42}),
            json!({"id": "x".repeat(201)}),
        ] {
            assert_eq!(
                order_id_from_input(&invalid).unwrap_err().code,
                "MANUFACTURING_ORDER_REQUEST_INVALID",
                "{invalid}"
            );
        }
        assert!(order_id_from_input(&json!({"id": "x".repeat(200)})).is_ok());
    }

    struct AllowGate;

    impl ProductionOrderPurchaseGate for AllowGate {
        fn verify<'a>(
            &'a self,
            _: &'a mut PgConnection,
            _: &'a ProductionOrderActor,
            _: &'a OrderCommand,
            _: ProductionOrderDisposition,
        ) -> ProductionOrderGateFuture<'a> {
            Box::pin(async move { Ok(()) })
        }
    }

    fn resolved() -> ResolvedActor {
        ResolvedActor {
            production: ProductionOrderActor {
                user_id: "actor-1".into(),
                company_id: CompanyId::new("company-1").unwrap(),
                branch_id: Some("branch-1".into()),
                modules: vec!["manufacturing".into()],
                permissions: vec!["records.write".into()],
                expires_at: 1_900_000_000_000,
            },
            assignment_id: "asg-1".into(),
            role: "manager".into(),
            branch: Field::Value("branch-1".into()),
            department: Field::Omitted,
            authority: Field::Value(WorkAuthorityFacts {
                session_id: "s-1".into(),
                revision: 3,
                assignment_version: 2,
            }),
            scope_kind: "branch".into(),
            scope_node_id: Some("branch-1".into()),
        }
    }

    fn authority() -> ProductionOrderAuthority {
        let command = parse_order_command(&json!({
            "action": "reserve", "expectedVersion": 2, "expiresAt": 1_900_000_000_000_i64,
            "reason": "reserve materials for the run"
        }))
        .unwrap();
        ProductionOrderAuthority::new(
            resolved(),
            command,
            "order-key-1",
            "order-1",
            Arc::new(AllowGate),
        )
    }

    #[test]
    fn authority_requires_exact_request_identity() {
        let authority = authority();
        let wire = authority.wire.clone();
        assert!(authority.authorize("order-key-1", &authority.operation, "order-1", &wire).is_ok());
        for (key, operation, record_id, wire) in [
            ("other-key-1".to_owned(), authority.operation.clone(), "order-1".to_owned(), wire.clone()),
            ("order-key-1".to_owned(), "manufacturing.order.rework".to_owned(), "order-1".to_owned(), wire.clone()),
            ("order-key-1".to_owned(), authority.operation.clone(), "order-2".to_owned(), wire.clone()),
            ("order-key-1".to_owned(), authority.operation.clone(), "order-1".to_owned(), "{}".to_owned()),
        ] {
            match authority.authorize(&key, &operation, &record_id, &wire) {
                Err(PgTransactionError::Business(error)) => {
                    assert_eq!(error.code, "MANUFACTURING_ORDER_CONTEXT_CHANGED");
                    assert_eq!(error.kind, FailureKind::Conflict);
                }
                other => panic!("expected context-changed conflict, got {other:?}"),
            }
        }
        assert_eq!(authority.actor().user_id, "actor-1");
    }

    #[test]
    fn fingerprint_preimage_pins_ledger_shape() {
        // Shape pin only (packet S2): field order mirrors the workflow
        // ledger fingerprint; live parity with retained TS receipts is
        // not claimed here and is proven by the S4 golden later.
        let command = parse_order_command(&json!({
            "action": "reserve", "expectedVersion": 2, "expiresAt": 1_900_000_000_000_i64,
            "reason": "reserve materials for the run"
        }))
        .unwrap();
        let wire = command.canonical_wire();
        assert_eq!(
            fingerprint_preimage(&resolved(), "manufacturing.order.reserve", "order-1", &wire),
            "{\"actor\":\"actor-1\",\"assignment\":\"asg-1\",\"role\":\"manager\",\"authority\":{\"sessionId\":\"s-1\",\"revision\":3,\"assignmentVersion\":2},\"company\":\"company-1\",\"branch\":\"branch-1\",\"operation\":\"manufacturing.order.reserve\",\"recordId\":\"order-1\",\"input\":{\"action\":\"reserve\",\"expectedVersion\":2,\"expiresAt\":1900000000000,\"reason\":\"reserve materials for the run\",\"attachmentSetIds\":[]}}"
        );
        assert_eq!(
            receipt_authority_json(&resolved()),
            "{\"role\":\"manager\",\"assignmentId\":\"asg-1\",\"sessionId\":\"s-1\",\"revision\":3,\"assignmentVersion\":2,\"companyId\":\"company-1\",\"branchId\":\"branch-1\",\"scopeKind\":\"branch\",\"scopeNodeId\":\"branch-1\"}"
        );
        assert_eq!(
            outbox_payload_json(&resolved(), "order-1", 3, "reserved"),
            "{\"authority\":{\"role\":\"manager\",\"assignmentId\":\"asg-1\",\"sessionId\":\"s-1\",\"revision\":3,\"assignmentVersion\":2},\"id\":\"order-1\",\"state\":\"reserved\",\"companyId\":\"company-1\",\"branchId\":\"branch-1\",\"version\":3}"
        );
        assert!(validate_resolved(&resolved()).is_ok());
    }

    #[tokio::test]
    async fn pg_lock_sources_runs_on_serializable_connection() {
        // Gated: no disposable Holding database configured, nothing runs.
        let Ok(url) = std::env::var("ERPX_MANUFACTURING_TEST_DATABASE_URL") else {
            return;
        };
        let pool = sqlx::PgPool::connect(&url).await.unwrap();
        let mut connection = pool.acquire().await.unwrap();
        let mut tx = connection
            .begin_with("BEGIN ISOLATION LEVEL SERIALIZABLE")
            .await
            .unwrap();
        lock_sources(&mut tx).await.unwrap();
        tx.rollback().await.unwrap();
    }
}

