//! sqlx execution for the native R3 expenses reads. This is the only layer
//! in this slice that touches PostgreSQL. Every statement is the exact
//! People-owned registry literal (`native_read_sql`) the retired TypeScript
//! adapters planned, renumbered from `?` to `$n` and bound in the retired
//! order; cross-owner facts (approval views, payers, staff, purchase) arrive
//! through `ExpenseCrossPorts`.
//!
//! Census of the retired `GET /expenses/{...path}` handler:
//! - `[]` → `listExpenses` + `expenseOptions` (implemented below);
//! - `[{id}]` → `expenseDetail` bundle (implemented below);
//! - `[{id}, "ai"]` → `readExpenseAiStatus` (implemented below);
//! - anything else → 404 `NOT_FOUND` "Expense route not found." (domain).
//! `POST /expenses/preview` → `previewExpense` (native in application.rs).
//! Every `POST /expenses/{...path}` branch is a write and stays with the
//! retired TypeScript handlers behind `ExpenseCommandPort` / AI request.

use super::application::{
    AiStatusFacts, ExpenseAiPort, ExpenseCrossPorts, ExpenseOwnerRead, ExpensePeoplePort,
    ExpenseOptionsPort, OwnerFuture, assemble_ai_status, employment_facts,
};
use super::domain::{
    ExpenseActor, apply_legacy_fields, apply_purchase_presentation, apply_setup_fields,
    apply_workflow_fields, expense_not_found_claim, expense_not_found_workspace,
    filter_permitted_actions, invalid, missing_requirements, payment_changed,
    receipt_missing_message, ts_permitted_actions, unavailable, valid_id, vbool, vnum, vstr,
};
#[allow(unused_imports)]
use crate::adapters::native_read_sql as rd;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, Column as _, PgConnection, Row};

/// Renumber sequential registry placeholders (`?`, `?::text`, …) to the
/// `$1..$n` form sqlx prepares. Registry literals contain no string-literal
/// `?` (pinned by the registry bind-count tests).
pub fn renumber(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut next = 1usize;
    for ch in sql.chars() {
        if ch == '?' {
            out.push('$');
            out.push_str(&next.to_string());
            next += 1;
        } else {
            out.push(ch);
        }
    }
    out
}

#[derive(Clone, Debug)]
enum OwnedBind {
    Text(String),
    OptText(Option<String>),
    Int(i64),
}

fn text(value: &str) -> OwnedBind {
    OwnedBind::Text(value.to_owned())
}

fn opt_text(value: Option<&str>) -> OwnedBind {
    OwnedBind::OptText(value.map(str::to_owned))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0)
}

fn column_value(row: &sqlx::postgres::PgRow, index: usize) -> Result<Value, BusinessError> {
    let column = &row.columns()[index];
    let kind = column.type_info().to_string().to_ascii_uppercase();
    let null = |value: Option<Value>| value.unwrap_or(Value::Null);
    match kind.as_str() {
        "TEXT" | "VARCHAR" | "BPCHAR" | "CHAR" | "NAME" | "DATE" | "TIME" | "TIMESTAMP"
        | "TIMESTAMPTZ" => Ok(null(
            row.try_get::<Option<String>, _>(index).map_err(|_| unavailable())?.map(Value::String),
        )),
        "INT8" | "INT4" | "INT2" | "OID" => {
            let value = row
                .try_get::<Option<i64>, _>(index)
                .ok()
                .flatten()
                .or_else(|| row.try_get::<Option<i32>, _>(index).ok().flatten().map(i64::from));
            match value {
                Some(number) => Ok(json!(number)),
                None => {
                    row.try_get::<Option<i64>, _>(index).map_err(|_| unavailable())?;
                    Ok(Value::Null)
                }
            }
        }
        "FLOAT8" | "FLOAT4" => Ok(null(
            row.try_get::<Option<f64>, _>(index)
                .map_err(|_| unavailable())?
                .and_then(|number| serde_json::Number::from_f64(number).map(Value::Number)),
        )),
        "BOOL" => Ok(null(
            row.try_get::<Option<bool>, _>(index).map_err(|_| unavailable())?.map(Value::Bool),
        )),
        "JSON" | "JSONB" => {
            if let Ok(value) = row.try_get::<Option<Value>, _>(index) {
                return Ok(null(value));
            }
            Ok(null(
                row.try_get::<Option<String>, _>(index)
                    .map_err(|_| unavailable())?
                    .map(|raw| {
                        serde_json::from_str::<Value>(&raw)
                            .unwrap_or_else(|_| Value::String(raw))
                    }),
            ))
        }
        "NUMERIC" | "DECIMAL" => {
            if let Ok(Some(raw)) = row.try_get::<Option<String>, _>(index) {
                return Ok(raw
                    .parse::<f64>()
                    .ok()
                    .and_then(serde_json::Number::from_f64)
                    .map_or_else(|| json!(raw), Value::Number));
            }
            if let Ok(Some(number)) = row.try_get::<Option<f64>, _>(index) {
                return serde_json::Number::from_f64(number)
                    .map(Value::Number)
                    .ok_or_else(unavailable);
            }
            Ok(Value::Null)
        }
        _ => {
            if let Ok(value) = row.try_get::<Option<String>, _>(index) {
                return Ok(null(value.map(Value::String)));
            }
            if let Ok(value) = row.try_get::<Option<Value>, _>(index) {
                return Ok(null(value));
            }
            Err(unavailable())
        }
    }
}

/// Pack rows into JSON objects in column order; a later duplicate column
/// (the registry `COALESCE(... claimant_user_id)` alias) wins, matching the
/// retired driver row shape.
fn rows_to_values(rows: &[sqlx::postgres::PgRow]) -> Result<Vec<Value>, BusinessError> {
    let mut values = Vec::with_capacity(rows.len());
    for row in rows {
        let mut object = Map::new();
        for (index, column) in row.columns().iter().enumerate() {
            object.insert(column.name().to_owned(), column_value(row, index)?);
        }
        values.push(Value::Object(object));
    }
    Ok(values)
}

async fn fetch(
    connection: &mut PgConnection,
    kind: &str,
    binds: &[OwnedBind],
) -> Result<Vec<Value>, BusinessError> {
    let statement = rd::read_statement(kind).ok_or_else(unavailable)?;
    if statement.bind_count != binds.len() {
        return Err(unavailable());
    }
    let sql = renumber(statement.sql);
    let mut query = sqlx::query(AssertSqlSafe(sql.as_str()));
    for bind in binds {
        query = match bind {
            OwnedBind::Text(value) => query.bind(value.as_str()),
            OwnedBind::OptText(value) => query.bind(value.as_deref()),
            OwnedBind::Int(value) => query.bind(*value),
        };
    }
    let rows = query.fetch_all(&mut *connection).await.map_err(|_| unavailable())?;
    rows_to_values(&rows)
}

fn business<T>(result: Result<T, PgTransactionError<BusinessError>>) -> Result<T, BusinessError> {
    match result {
        Ok(value) => Ok(value),
        Err(PgTransactionError::Business(error)) => Err(error),
        Err(PgTransactionError::Persistence(_)) => Err(unavailable()),
    }
}

/// Exact retired `visibility(actor)` binds for the visible-list statement.
fn visibility_binds(actor: &ExpenseActor, now: i64) -> Vec<OwnedBind> {
    vec![
        text(&actor.company_id),
        text(&actor.user_id),
        text(&actor.user_id),
        text(&actor.user_id),
        text(&actor.user_id),
        text(&actor.assignment_id),
        opt_text(actor.branch_id.as_deref()),
        opt_text(actor.branch_id.as_deref()),
        opt_text(actor.department_id.as_deref()),
        opt_text(actor.department_id.as_deref()),
        OwnedBind::Int(i64::from(actor.account_read)),
        text(&actor.assignment_id),
        OwnedBind::Int(now),
        OwnedBind::Int(now),
        text(&actor.assignment_id),
        text(&actor.user_id),
    ]
}

fn check_actor(actor: &ExpenseActor) -> Result<(), BusinessError> {
    if !valid_id(&actor.company_id) || actor.user_id.is_empty() || actor.user_id.len() > 200 {
        return Err(invalid());
    }
    Ok(())
}

fn people_binds(actor: &ExpenseActor) -> Vec<OwnedBind> {
    vec![
        text(&actor.company_id),
        text(&actor.user_id),
        opt_text(actor.branch_id.as_deref()),
        opt_text(actor.branch_id.as_deref()),
        opt_text(actor.department_id.as_deref()),
        opt_text(actor.department_id.as_deref()),
        OwnedBind::Int(i64::from(actor.can_manage_people)),
    ]
}

async fn fetch_people(
    connection: &mut PgConnection,
    actor: &ExpenseActor,
) -> Result<Vec<Value>, BusinessError> {
    fetch(connection, rd::RD_EXPENSE_PEOPLE_OPTIONS, &people_binds(actor)).await
}

async fn visible_rows(
    connection: &mut PgConnection,
    actor: &ExpenseActor,
    now: i64,
) -> Result<Vec<Value>, BusinessError> {
    fetch(connection, rd::RD_EXPENSE_VISIBLE_LIST, &visibility_binds(actor, now)).await
}

async fn visible_row(
    connection: &mut PgConnection,
    actor: &ExpenseActor,
    id: &str,
    now: i64,
) -> Result<Option<Value>, BusinessError> {
    let mut binds = vec![text(id)];
    binds.extend(visibility_binds(actor, now));
    Ok(fetch(connection, rd::RD_EXPENSE_VISIBLE_ROW, &binds).await?.into_iter().next())
}

/// Retired `currentExpenseReader`: requesters and legacy rows always pass;
/// workflow-version-2 rows need audit assignment, participation, or a
/// current approval decision.
async fn can_read(
    connection: &mut PgConnection,
    actor: &ExpenseActor,
    row: &Value,
    cross: &ExpenseCrossPorts,
    now: i64,
) -> Result<bool, BusinessError> {
    if vnum(row, "workflow_version") != Some(2) {
        return Ok(true);
    }
    let user = actor.user_id.as_str();
    if [vstr(row, "claimant_user_id"), vstr(row, "created_by"), vstr(row, "approved_by")]
        .iter()
        .any(|value| *value == Some(user))
    {
        return Ok(true);
    }
    let audit = fetch(
        connection,
        rd::RD_EXPENSE_AUDIT_ASSIGNMENT,
        &[
            text(&actor.company_id),
            text(&actor.assignment_id),
            OwnedBind::Int(now),
            OwnedBind::Int(now),
            opt_text(vstr(row, "branch_id")),
            opt_text(vstr(row, "department_id")),
        ],
    )
    .await?;
    if !audit.is_empty() {
        return Ok(true);
    }
    let participant = fetch(
        connection,
        rd::RD_EXPENSE_PARTICIPANT,
        &[text(vstr(row, "id").unwrap_or_default()), text(&actor.company_id), text(user)],
    )
    .await?;
    if !participant.is_empty() {
        return Ok(true);
    }
    let id = vstr(row, "id").unwrap_or_default().to_owned();
    Ok(vbool(&cross.approval.view(actor, &id).await?, "canDecide"))
}

/// The receipt registry statements are bare `EXISTS(...)` fragments;
/// wrap them so sqlx can prepare them, keeping the exact predicate.
async fn fetch_exists(
    connection: &mut PgConnection,
    kind: &str,
    binds: &[OwnedBind],
) -> Result<bool, BusinessError> {
    let statement = rd::read_statement(kind).ok_or_else(unavailable)?;
    if statement.bind_count != binds.len() {
        return Err(unavailable());
    }
    let sql = format!("SELECT ({}) present", renumber(statement.sql));
    let mut query = sqlx::query(AssertSqlSafe(sql.as_str()));
    for bind in binds {
        query = match bind {
            OwnedBind::Text(value) => query.bind(value.as_str()),
            OwnedBind::OptText(value) => query.bind(value.as_deref()),
            OwnedBind::Int(value) => query.bind(*value),
        };
    }
    let rows = query.fetch_all(&mut *connection).await.map_err(|_| unavailable())?;
    let values = rows_to_values(&rows)?;
    Ok(values.first().is_some_and(|row| vbool(row, "present")))
}

async fn has_receipt(
    connection: &mut PgConnection,
    id: &str,
    readable_v2: bool,
) -> Result<bool, BusinessError> {
    let kind = if readable_v2 {
        rd::RD_EXPENSE_ATTACHMENTS_RECEIPT_CURRENT
    } else {
        rd::RD_EXPENSE_ATTACHMENTS_RECEIPT_LEGACY
    };
    fetch_exists(connection, kind, &[text(id)]).await
}

/// Retired `approvalFields` decoration for one visible row.
async fn decorate(
    connection: &mut PgConnection,
    actor: &ExpenseActor,
    row: Value,
    cross: &ExpenseCrossPorts,
) -> Result<Value, BusinessError> {
    let (readable_v2, _read_only_v2) = cross.attachments.flags(actor).await?;
    let cancelled = !row.get("cancelled_at").is_none_or(Value::is_null);
    let draft_like = matches!(vstr(&row, "status"), Some("draft" | "rejected")) && !cancelled;
    if vnum(&row, "workflow_version") == Some(2) && draft_like {
        let claimant = vstr(&row, "claimant_user_id").unwrap_or("null").to_owned();
        let staff = cross.staff.facts(actor, &claimant).await;
        let employment = employment_facts(match &staff {
            Ok(facts) => Ok(facts),
            Err(error) => Err(error),
        });
        let mut missing = missing_requirements(&row, &employment);
        let id = vstr(&row, "id").unwrap_or_default().to_owned();
        if !has_receipt(connection, &id, readable_v2).await? {
            missing.push(receipt_missing_message(&row));
        }
        return Ok(apply_setup_fields(row, &missing));
    }
    let id = vstr(&row, "id").unwrap_or_default().to_owned();
    if vnum(&row, "workflow_version") == Some(2) {
        let view = cross.approval.view(actor, &id).await?;
        let payers = if vstr(&row, "workflow_stage") == Some("payment") {
            cross.payers.payers(actor, &row).await?
        } else {
            Vec::new()
        };
        let flow = cross.approval.flow(actor, &id).await?;
        return Ok(apply_workflow_fields(row, &actor.user_id, &view, &payers, &flow));
    }
    let view = cross.approval.view(actor, &id).await?;
    let blocked = if draft_like {
        cross.department.blocked_reason(actor, &row).await?
    } else {
        vstr(&view, "blockedReason").map(str::to_owned)
    };
    Ok(apply_legacy_fields(row, &view, blocked))
}

async fn legacy_init(
    actor: &ExpenseActor,
    cross: &ExpenseCrossPorts,
    ids: &[Value],
) -> Result<(), BusinessError> {
    for row in ids {
        if let Some(id) = vstr(row, "id") {
            cross.approval.view(actor, id).await?;
        }
    }
    Ok(())
}

/// Clone the port bundle so transaction closures own their captures.
fn owned_cross(cross: &ExpenseCrossPorts) -> std::sync::Arc<ExpenseCrossPorts> {
    std::sync::Arc::new(ExpenseCrossPorts {
        approval: cross.approval.clone(),
        payers: cross.payers.clone(),
        purchase: cross.purchase.clone(),
        department: cross.department.clone(),
        staff: cross.staff.clone(),
        route: cross.route.clone(),
        provider: cross.provider.clone(),
        heartbeat: cross.heartbeat.clone(),
        ai_allowed: cross.ai_allowed.clone(),
        attachments: cross.attachments.clone(),
    })
}

pub struct PgExpenseOwnerRead {
    pool: DatabasePool,
}

impl PgExpenseOwnerRead {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

async fn decorated_row(
    connection: &mut PgConnection,
    actor: &ExpenseActor,
    id: &str,
    cross: &ExpenseCrossPorts,
    now: i64,
) -> Result<Value, BusinessError> {
    let legacy = fetch(
        connection,
        rd::RD_EXPENSE_LEGACY_VERSION_ROW,
        &[text(id), text(&actor.company_id)],
    )
    .await?;
    if !legacy.is_empty() {
        cross.approval.view(actor, id).await?;
    }
    let Some(row) = visible_row(connection, actor, id, now).await? else {
        return Err(expense_not_found_workspace());
    };
    if !can_read(connection, actor, &row, cross, now).await? {
        return Err(expense_not_found_workspace());
    }
    decorate(connection, actor, row, cross).await
}

impl ExpenseOwnerRead for PgExpenseOwnerRead {
    fn list<'a>(
        &'a self,
        actor: &'a ExpenseActor,
        cross: &'a ExpenseCrossPorts,
    ) -> OwnerFuture<'a, Vec<Value>> {
        let checked = check_actor(actor);
        let actor = actor.clone();
        let cross_owned = owned_cross(cross);
        Box::pin(async move {
            checked?;
            let now = now_ms();
            let unit = PgUnitOfWork::new(self.pool.clone());
            let unit_actor = actor.clone();
            let unit_cross = cross_owned.clone();
            let rows = business(
                unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = unit_actor.clone();
                    let cross = unit_cross.clone();
                    Box::pin(async move {
                        let legacy_ids = fetch(
                            connection,
                            rd::RD_EXPENSE_LEGACY_IDS,
                            &[text(&actor.company_id)],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        legacy_init(&actor, &cross, &legacy_ids).await.map_err(PgTransactionError::Business)?;
                        let visible = visible_rows(connection, &actor, now)
                            .await
                            .map_err(PgTransactionError::Business)?;
                        let mut decorated = Vec::new();
                        for row in visible {
                            if can_read(connection, &actor, &row, &cross, now)
                                .await
                                .map_err(PgTransactionError::Business)?
                            {
                                decorated.push(
                                    decorate(connection, &actor, row, &cross)
                                        .await
                                        .map_err(PgTransactionError::Business)?,
                                );
                            }
                        }
                        Ok(decorated)
                    })
                })
                .await,
            )?;
            let access = cross_owned.purchase.access(&actor).await?;
            Ok(apply_purchase_presentation(rows, access))
        })
    }

    fn detail<'a>(
        &'a self,
        actor: &'a ExpenseActor,
        id: &'a str,
        cross: &'a ExpenseCrossPorts,
    ) -> OwnerFuture<'a, Value> {
        let checked = check_actor(actor);
        let actor = actor.clone();
        let id = id.to_owned();
        let cross_owned = owned_cross(cross);
        Box::pin(async move {
            checked?;
            if !valid_id(&id) {
                return Err(invalid());
            }
            let now = now_ms();
            let unit = PgUnitOfWork::new(self.pool.clone());
            let unit_actor = actor.clone();
            let unit_id = id.clone();
            let unit_cross = cross_owned.clone();
            let row = business(
                unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = unit_actor.clone();
                    let id = unit_id.clone();
                    let cross = unit_cross.clone();
                    Box::pin(async move {
                        decorated_row(connection, &actor, &id, &cross, now)
                            .await
                            .map_err(PgTransactionError::Business)
                    })
                })
                .await,
            )?;
            let access = cross_owned.purchase.access(&actor).await?;
            Ok(apply_purchase_presentation(vec![row], access).remove(0))
        })
    }

    fn detail_bundle<'a>(
        &'a self,
        actor: &'a ExpenseActor,
        id: &'a str,
        cross: &'a ExpenseCrossPorts,
    ) -> OwnerFuture<'a, Value> {
        let checked = check_actor(actor);
        let actor = actor.clone();
        let id = id.to_owned();
        let cross_owned = owned_cross(cross);
        Box::pin(async move {
            checked?;
            if !valid_id(&id) {
                return Err(invalid());
            }
            let now = now_ms();
            let unit = PgUnitOfWork::new(self.pool.clone());
            let actor_inner = actor.clone();
            let id_inner = id.clone();
            let unit_cross = cross_owned.clone();
            let parts = business(
                unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor_inner.clone();
                    let id = id_inner.clone();
                    let cross = unit_cross.clone();
                    Box::pin(async move {
                        let expense = decorated_row(connection, &actor, &id, &cross, now)
                            .await
                            .map_err(PgTransactionError::Business)?;
                        let (readable_v2, read_only_v2) =
                            cross.attachments.flags(&actor).await.map_err(PgTransactionError::Business)?;
                        let claim_kind = if readable_v2 {
                            rd::RD_EXPENSE_ATTACHMENTS_CLAIM_CURRENT
                        } else {
                            rd::RD_EXPENSE_ATTACHMENTS_CLAIM_LEGACY
                        };
                        let attachments = fetch(connection, claim_kind, &[text(&id)])
                            .await
                            .map_err(PgTransactionError::Business)?;
                        let invoice_id = expense.get("invoice_id").filter(|v| !v.is_null()).cloned();
                        let history = fetch(
                            connection,
                            rd::RD_EXPENSE_HISTORY,
                            &[
                                text(&actor.company_id),
                                text(&id),
                                OwnedBind::OptText(
                                    invoice_id.as_ref().and_then(Value::as_str).map(str::to_owned),
                                ),
                            ],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let payments = fetch(
                            connection,
                            rd::RD_EXPENSE_PAYMENTS,
                            &[OwnedBind::OptText(
                                invoice_id.as_ref().and_then(Value::as_str).map(str::to_owned),
                            )],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let decisions = fetch(
                            connection,
                            rd::RD_EXPENSE_DECISIONS,
                            &[text(&actor.company_id), text(&id)],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let payment_drafts = fetch(
                            connection,
                            rd::RD_EXPENSE_PAYMENT_DRAFTS,
                            &[text(&id), text(&actor.company_id)],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let payment_kind = if !readable_v2 {
                            rd::RD_EXPENSE_ATTACHMENTS_PAYMENT_LEGACY
                        } else if read_only_v2 {
                            rd::RD_EXPENSE_ATTACHMENTS_PAYMENT_BOUND
                        } else {
                            rd::RD_EXPENSE_ATTACHMENTS_PAYMENT_DRAFT
                        };
                        let payment_attachments = fetch(
                            connection,
                            payment_kind,
                            &[text(&id), text(&actor.company_id)],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let treasury = fetch(
                            connection,
                            rd::RD_EXPENSE_TREASURY_AUTHORITY,
                            &[
                                text(&id),
                                text(&actor.company_id),
                                text(&actor.assignment_id),
                                text(&actor.user_id),
                            ],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        Ok((expense, attachments, history, payments, decisions, payment_drafts, payment_attachments, !treasury.is_empty()))
                    })
                })
                .await,
            )?;
            let (expense, attachments, history, payments, decisions, mut payment_drafts, payment_attachments, treasury_ok) = parts;
            let access = cross_owned.purchase.access(&actor).await?;
            let presented = apply_purchase_presentation(vec![expense.clone()], access).remove(0);
            let settle_existing = access.is_none_or(|(_, settle)| settle);
            let mut can_cancel = vnum(&expense, "workflow_version") == Some(2)
                && matches!(vstr(&expense, "status"), Some("posted" | "reimbursed" | "cancelled"))
                && !expense.get("invoice_id").is_none_or(Value::is_null)
                && !expense.get("journal_id").is_none_or(Value::is_null)
                && actor.can_pay
                && settle_existing;
            if can_cancel {
                let payers = cross_owned.payers.payers(&actor, &expense).await?;
                can_cancel = payers.iter().any(|payer| payer == &actor.user_id) && treasury_ok;
            }
            for draft in &mut payment_drafts {
                let flag = can_cancel
                    && vnum(draft, "native_preparation") == Some(1)
                    && vstr(draft, "status") == Some("draft")
                    && draft.get("payment_id").is_none_or(Value::is_null);
                if let Some(object) = draft.as_object_mut() {
                    object.insert("can_cancel_payment".to_owned(), json!(i64::from(flag)));
                }
            }
            let permitted = filter_permitted_actions(
                ts_permitted_actions(&actor.user_id, &presented),
                access,
            );
            let approval = cross_owned.approval.view(&actor, &id).await?;
            Ok(json!({
                "paymentDrafts": payment_drafts,
                "paymentAttachments": payment_attachments,
                "approval": approval,
                "permittedActions": permitted,
                "expense": presented,
                "attachments": attachments,
                "history": history,
                "payments": payments,
                "decisions": decisions,
            }))
        })
    }
}

pub struct PgExpensePeople {
    pool: DatabasePool,
}

impl PgExpensePeople {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl ExpensePeoplePort for PgExpensePeople {
    fn people<'a>(&'a self, actor: &'a ExpenseActor) -> OwnerFuture<'a, Vec<Value>> {
        let checked = check_actor(actor);
        let actor = actor.clone();
        Box::pin(async move {
            checked?;
            let unit = PgUnitOfWork::new(self.pool.clone());
            business(
                unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor.clone();
                    Box::pin(async move {
                        fetch_people(connection, &actor).await.map_err(PgTransactionError::Business)
                    })
                })
                .await,
            )
        })
    }
}

pub struct PgExpenseOptions {
    pool: DatabasePool,
}

impl PgExpenseOptions {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl ExpenseOptionsPort for PgExpenseOptions {
    fn options<'a>(&'a self, actor: &'a ExpenseActor) -> OwnerFuture<'a, Value> {
        let checked = check_actor(actor);
        let actor = actor.clone();
        Box::pin(async move {
            checked?;
            let now = now_ms();
            let unit = PgUnitOfWork::new(self.pool.clone());
            let unit_actor = actor.clone();
            let (people, accounts, periods, payees) = business(
                unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = unit_actor.clone();
                    Box::pin(async move {
                        let people = fetch_people(connection, &actor).await.map_err(PgTransactionError::Business)?;
                        let accounts = fetch(connection, rd::RD_EXPENSE_ACCOUNTS, &[text(&actor.company_id)])
                            .await
                            .map_err(PgTransactionError::Business)?;
                        let periods = fetch(
                            connection,
                            rd::RD_EXPENSE_OPEN_PERIODS,
                            &[
                                text(&actor.company_id),
                                text(&actor.company_id),
                                text(&actor.assignment_id),
                                OwnedBind::Int(now),
                                OwnedBind::Int(now),
                            ],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let payees = fetch(connection, rd::RD_EXPENSE_PAYEES, &[text(&actor.company_id)])
                            .await
                            .map_err(PgTransactionError::Business)?;
                        Ok((people, accounts, periods, payees))
                    })
                })
                .await,
            )?;
            Ok(json!({
                "people": people,
                "accounts": accounts,
                "periods": periods,
                "payees": payees,
                "selfUserId": actor.user_id,
                "companyId": actor.company_id,
                "assignmentId": actor.assignment_id,
            }))
        })
    }
}

pub struct PgExpenseAiStatus {
    pool: DatabasePool,
    cross: std::sync::Arc<ExpenseCrossPorts>,
}

impl PgExpenseAiStatus {
    pub fn new(pool: DatabasePool, cross: std::sync::Arc<ExpenseCrossPorts>) -> Self {
        Self { pool, cross }
    }
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

impl ExpenseAiPort for PgExpenseAiStatus {
    fn status<'a>(
        &'a self,
        actor: &'a ExpenseActor,
        id: &'a str,
        payment: Option<&'a str>,
    ) -> OwnerFuture<'a, Value> {
        let checked = check_actor(actor);
        let actor = actor.clone();
        let id = id.to_owned();
        let payment_owned = payment.map(str::to_owned);
        let cross = self.cross.clone();
        Box::pin(async move {
            checked?;
            if !valid_id(&id) {
                return Err(invalid());
            }
            let (readable_v2, read_only_v2) = cross.attachments.flags(&actor).await?;
            let now = now_ms();
            let unit = PgUnitOfWork::new(self.pool.clone());
            let actor_inner = actor.clone();
            let id_inner = id.clone();
            let payment_inner = payment_owned.clone();
            let facts = business(
                unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor_inner.clone();
                    let id = id_inner.clone();
                    let payment = payment_inner.clone();
                    Box::pin(async move {
                        if visible_row(connection, &actor, &id, now)
                            .await
                            .map_err(PgTransactionError::Business)?
                            .is_none()
                        {
                            return Err(PgTransactionError::Business(expense_not_found_workspace()));
                        }
                        let claim_rows = fetch(
                            connection,
                            rd::RD_EXPENSE_AI_CLAIM,
                            &[text(&id), text(&actor.company_id)],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let Some(claim) = claim_rows.into_iter().next() else {
                            return Err(PgTransactionError::Business(expense_not_found_claim()));
                        };
                        let payment_version = match &payment {
                            Some(payment_id) => {
                                let rows = fetch(
                                    connection,
                                    rd::RD_EXPENSE_AI_PAYMENT,
                                    &[
                                        text(payment_id),
                                        text(&id),
                                        text(&actor.company_id),
                                    ],
                                )
                                .await
                                .map_err(PgTransactionError::Business)?;
                                let Some(row) = rows.into_iter().next() else {
                                    return Err(PgTransactionError::Business(payment_changed()));
                                };
                                vnum(&row, "version")
                            }
                            None => None,
                        };
                        let (evidence_kind, evidence_binds): (&str, Vec<OwnedBind>) = if !readable_v2 {
                            (
                                rd::RD_EXPENSE_AI_EVIDENCE_V1,
                                vec![text(&id), opt_text(payment.as_deref())],
                            )
                        } else if read_only_v2 {
                            (
                                rd::RD_EXPENSE_AI_EVIDENCE_V2_BOUND,
                                vec![text(&id), opt_text(payment.as_deref()), text(&actor.company_id)],
                            )
                        } else {
                            (
                                rd::RD_EXPENSE_AI_EVIDENCE_V2_DRAFT,
                                vec![text(&id), opt_text(payment.as_deref()), text(&actor.company_id)],
                            )
                        };
                        let manifest_rows = fetch(connection, evidence_kind, &evidence_binds)
                            .await
                            .map_err(PgTransactionError::Business)?;
                        let raw = manifest_rows
                            .first()
                            .and_then(|row| vstr(row, "manifest"))
                            .ok_or_else(unavailable)
                            .map_err(PgTransactionError::Business)?;
                        let raw_owned = raw.to_owned();
                        let evidence: Vec<Value> = serde_json::from_str(&raw_owned)
                            .map_err(|_| unavailable())
                            .map_err(PgTransactionError::Business)?;
                        let claim_version = vnum(&claim, "version").unwrap_or(0);
                        let payment_json = payment_version
                            .map(|version| version.to_string())
                            .unwrap_or_else(|| "null".to_owned());
                        let raw_json =
                            serde_json::to_string(&raw_owned).map_err(|_| unavailable()).map_err(PgTransactionError::Business)?;
                        let digest_input =
                            format!("{{\"raw\":{raw_json},\"version\":{claim_version},\"paymentVersion\":{payment_json}}}");
                        let proposals = fetch(
                            connection,
                            rd::RD_EXPENSE_AI_PROPOSALS,
                            &[text(&id), text(&actor.company_id), opt_text(payment.as_deref())],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let policy_rows = fetch(
                            connection,
                            rd::RD_EXPENSE_AI_POLICY_VERSION,
                            &[text(&actor.company_id)],
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let finance_policy_version = policy_rows
                            .first()
                            .and_then(|row| vnum(row, "version"));
                        Ok(AiStatusFacts {
                            source_version: payment_version.unwrap_or(claim_version),
                            digest: sha256_hex(&digest_input),
                            claim,
                            evidence,
                            proposals,
                            finance_policy_version,
                        })
                    })
                })
                .await,
            )?;
            let allowed = cross
                .ai_allowed
                .allowed(&actor, &facts.claim, payment_owned.as_deref())
                .await?;
            let (snapshot, unavailable_message) = cross.provider.configuration(&actor).await?;
            let purchase = cross.purchase.access(&actor).await?;
            let worker_ready = cross.heartbeat.ready(&actor).await?;
            assemble_ai_status(
                &facts,
                allowed,
                snapshot.as_deref(),
                unavailable_message,
                purchase,
                payment_owned.as_deref(),
                worker_ready,
            )
        })
    }

    fn request<'a>(
        &'a self,
        _: &'a ExpenseActor,
        _: &'a str,
        _: &'a Value,
        _: &'a str,
    ) -> OwnerFuture<'a, Value> {
        // AI enqueue is a write; it stays with the retired TypeScript
        // handler behind the composition-supplied port.
        Box::pin(async { Err(unavailable()) })
    }
}

pub const MAX_ROWS: usize = 250;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renumber_is_sequential_and_cast_safe() {
        assert_eq!(renumber("a=? AND b=?::text AND c=?::integer"), "a=$1 AND b=$2::text AND c=$3::integer");
        assert_eq!(renumber("SELECT 1"), "SELECT 1");
    }

    #[test]
    fn registry_statements_are_pinned() {
        for (kind, binds) in [
            (rd::RD_EXPENSE_VISIBLE_LIST, 16usize),
            (rd::RD_EXPENSE_VISIBLE_ROW, 17),
            (rd::RD_EXPENSE_LEGACY_IDS, 1),
            (rd::RD_EXPENSE_LEGACY_VERSION_ROW, 2),
            (rd::RD_EXPENSE_AUDIT_ASSIGNMENT, 6),
            (rd::RD_EXPENSE_PARTICIPANT, 3),
            (rd::RD_EXPENSE_PEOPLE_OPTIONS, 7),
            (rd::RD_EXPENSE_ACCOUNTS, 1),
            (rd::RD_EXPENSE_OPEN_PERIODS, 5),
            (rd::RD_EXPENSE_PAYEES, 1),
            (rd::RD_EXPENSE_ATTACHMENTS_CLAIM_CURRENT, 1),
            (rd::RD_EXPENSE_ATTACHMENTS_CLAIM_LEGACY, 1),
            (rd::RD_EXPENSE_ATTACHMENTS_PAYMENT_DRAFT, 2),
            (rd::RD_EXPENSE_ATTACHMENTS_PAYMENT_BOUND, 2),
            (rd::RD_EXPENSE_ATTACHMENTS_PAYMENT_LEGACY, 2),
            (rd::RD_EXPENSE_ATTACHMENTS_RECEIPT_CURRENT, 1),
            (rd::RD_EXPENSE_ATTACHMENTS_RECEIPT_LEGACY, 1),
            (rd::RD_EXPENSE_HISTORY, 3),
            (rd::RD_EXPENSE_PAYMENTS, 1),
            (rd::RD_EXPENSE_DECISIONS, 2),
            (rd::RD_EXPENSE_PAYMENT_DRAFTS, 2),
            (rd::RD_EXPENSE_TREASURY_AUTHORITY, 4),
            (rd::RD_EXPENSE_AI_CLAIM, 2),
            (rd::RD_EXPENSE_AI_PAYMENT, 3),
            (rd::RD_EXPENSE_AI_PROPOSALS, 3),
            (rd::RD_EXPENSE_AI_POLICY_VERSION, 1),
            (rd::RD_EXPENSE_AI_EVIDENCE_V1, 2),
            (rd::RD_EXPENSE_AI_EVIDENCE_V2_BOUND, 3),
            (rd::RD_EXPENSE_AI_EVIDENCE_V2_DRAFT, 3),
        ] {
            let statement = rd::read_statement(kind).expect("registry kind");
            assert_eq!(statement.bind_count, binds, "{kind}");
            assert_eq!(statement.sql.matches('?').count(), binds, "{kind}");
            let upper = statement.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT") || upper.starts_with("EXISTS"), "{kind}");
            let numbered = renumber(statement.sql);
            assert_eq!(numbered.matches('$').count(), numbered.split('$').count() - 1, "{kind}");
            assert!(numbered.contains(&format!("${binds}")) || binds == 0, "{kind}");
        }
    }

    #[test]
    fn digest_input_matches_json_stringify_shape() {
        let raw = "{\"a\":1}";
        let input = format!(
            "{{\"raw\":{},\"version\":{},\"paymentVersion\":{}}}",
            serde_json::to_string(raw).unwrap(),
            2,
            "null"
        );
        assert_eq!(input, "{\"raw\":\"{\\\"a\\\":1}\",\"version\":2,\"paymentVersion\":null}");
        assert_eq!(sha256_hex(""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    }
}
