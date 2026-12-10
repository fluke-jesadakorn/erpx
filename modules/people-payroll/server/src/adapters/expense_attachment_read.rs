//! People-owned `expense_claim` / `expense_payment` attachment-read
//! authorization for the Files content authority, on the caller's
//! already-open connection.
//!
//! This is the Rust facade for the TypeScript oracle in
//! `modules/files/.../attachments/policy.ts`:
//! `expense_claim` -> `expenseOwner` (`getExpense` visibility plus
//! `canEditExpense`) and `expense_payment` ->
//! `expensePayment(actor, id, editable)` (`paymentDraft`: the draft, then
//! its expense through the same visibility, with the independent-Treasury
//! payer gate only for non-read operations).
//!
//! Visibility itself is the existing owner read plan
//! (`PgExpenseReader::expense_row` / `payment_draft` in
//! `adapters/expense.rs`); no SQL is duplicated here. Its predicate is the
//! retained native equivalent of the TS visibility rule: same-company
//! claimant/creator/preparer/approver, a reader-permission holder
//! (`is_reader`), or a shared selected branch/department scope. The TS
//! `iam_same_person` alias resolution, workflow-participant/audit-reader
//! recheck and assignment `expense.review.read` scope predicate are
//! landed owner-side in `expense_attachment_authority` (registered
//! visible-row/audit/participant plans verbatim plus the pure
//! same-person comparison) for composition to bind 1:1 alongside this
//! facade; they remain composition-orchestrated, as does
//! current-assignment
//! freshness (the composition `SelectedAssignment` authorizer) and the
//! purchased-capability gates (the `people.expenses` purchased-read
//! wrapper around the whole `paymentDraft` read; the purchased
//! new-work outcome behind `canEditExpense`, which the claim owner fn
//! now takes as the explicit `new_work` input composition derives from
//! that gate — mirroring the decorated
//! `row.expense_purchase_new_work !== 0` term of the oracle, without
//! this facade reading purchase state itself).
//!
//! The claim owner fn (`authorize_expense_claim_attachment_read`) now
//! follows the retained `expenseOwner`/`getExpense` order exactly:
//! visibility read first (missing/invisible/no-longer-readable ->
//! 404 `EXPENSE_NOT_FOUND`, "Expense claim not found in your
//! workspace."), then the `canEditExpense` derivation
//! (`may_edit` AND the explicit `new_work` input). No purpose or
//! reader-permission pre-gate exists in the oracle — the Files caller
//! validates the registered purpose before calling, so an invisible
//! expense surfaces the 404 even for a reason-less actor or an
//! unregistered purpose. This replaces the former signature
//! `(actor, id, purpose, now)`, which pre-gated purpose/reader and
//! carried the domain-generic "Expense not found." message; there
//! were no production callers (composition wiring had not landed), so
//! the signature change is documented here rather than shimmed. The
//! facade-local exact message is used for both claim and payment
//! parent-expense denials (both are the retained `getExpense`
//! outcome); the domain `expense_not_found()` helper keeps its
//! generic message for its other consumers.
//!
//! The payment owner fn (`authorize_expense_payment_attachment`) now
//! follows the retained `paymentDraft` order exactly: draft read
//! first (no purpose/reader pre-gate — the Files caller validates the
//! registered purpose before calling, and a missing draft surfaces as
//! `PAYMENT_DRAFT_NOT_FOUND` even for a reason-less actor), then the
//! parent expense through visibility, then — for non-read
//! operations only — the Treasury gate verbatim
//! (`draft.status !== "draft" || expense.workflow_stage !== "payment"
//! || actor ∉ expensePayers(expense)`), with the payer roster itself
//! read owner-side from the landed plans
//! (`RD_EXPENSE_WORKFLOW_APPROVED_PEOPLE` approval history plus the
//! scoped `treasury` role-users read, minus the retained independence
//! set). This replaces the earlier read-only facade, which pre-gated
//! purpose/reader before the draft read, carried a divergent
//! draft-not-found message, and approximated the gate with a stricter
//! pure candidate; there were no production callers of the old
//! `authorize_expense_payment_attachment_read` signature (composition
//! wiring had not landed), so the signature change is documented here
//! rather than shimmed.
//!
//! The caller connection must be in a transaction, as for the other
//! People owner reads; no transaction is opened or committed here.
use crate::adapters::expense::PgExpenseReader;
use crate::adapters::expense_route::role_user_ids;
use crate::adapters::native_read_sql::{RD_EXPENSE_WORKFLOW_APPROVED_PEOPLE, read_statement};
use crate::adapters::spending_users::SpendingScope;
use crate::domain::expense::{ExpensePaymentDraft, ExpenseRow, is_reader, may_edit, require_read};
use crate::domain::workforce::WorkforceCommandActor;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind, TimestampMillis};
use sqlx::{PgConnection, Row};
use std::collections::HashSet;

type Error = PgTransactionError<BusinessError>;

/// Contract version of this attachment-read facade.
pub const CONTRACT_VERSION: &str = "people-payroll.expense-attachment-read.v1";

/// Files target type for expense claim evidence.
pub const CLAIM_TARGET_TYPE: &str = "expense_claim";
/// Files target type for expense payment evidence.
pub const PAYMENT_TARGET_TYPE: &str = "expense_payment";

/// Purposes registered for `expense_claim` attachments (Files policy
/// registry, `record` component kind).
pub const CLAIM_PURPOSES: &[&str] = &["receipt", "merchant_receipt", "supporting_document"];
/// Purposes registered for `expense_payment` attachments (Files policy
/// registry, `action` component kind).
pub const PAYMENT_PURPOSES: &[&str] = &["payment_slip"];

/// Exact `finance_expenses` facts proven by the visibility read for one
/// claim content read. `version` is the claim version the Files scope
/// must carry; `can_edit` is the full retained `canEditExpense`
/// outcome (`may_edit` AND the explicit `new_work` input — see the
/// module header), subject only to the composition-owned same-person
/// alias resolution inside `may_editExpense`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpenseClaimAttachmentReadFacts {
    pub id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub status: String,
    pub workflow_version: i64,
    pub workflow_stage: String,
    pub version: i64,
    pub claimant_user_id: Option<String>,
    pub created_by: String,
    pub prepared_by: Option<String>,
    pub approved_by: Option<String>,
    pub can_edit: bool,
}

/// Exact `expense_payment_drafts` + parent expense facts proven for one
/// payment owner read. Branch/department come from the parent expense
/// (the draft carries none); `version` is the *draft* version the Files
/// scope must carry, mirroring the TS scope. `treasury_candidate` is the
/// pure status/stage/independence part of the retained `paymentDraft`
/// gate (`expense_payment_treasury_candidate`); the full gate
/// additionally requires live roster membership, proven by
/// `authorize_expense_payment_attachment` for non-read operations.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExpensePaymentAttachmentReadFacts {
    pub id: String,
    pub expense_id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub expense_status: String,
    pub expense_workflow_stage: String,
    pub expense_version: i64,
    pub draft_status: String,
    pub version: i64,
    pub payment_id: Option<String>,
    pub treasury_candidate: bool,
}

fn changed() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "ATTACHMENT_FILE_READ_CHANGED",
        "The private file routing, evidence or current authority changed while it was being read.",
    )
}

fn claim_not_found() -> BusinessError {
    // Exact retained `getExpense` denial (TS
    // `application/expense-reads.ts`): used for every missing,
    // invisible or no-longer-readable expense on both the claim and
    // payment paths. The domain `expense_not_found()` helper keeps
    // its generic "Expense not found." message for other consumers.
    BusinessError::new(
        FailureKind::NotFound,
        "EXPENSE_NOT_FOUND",
        "Expense claim not found in your workspace.",
    )
}

fn draft_not_found() -> BusinessError {
    // Exact retained `paymentDraft` denial (TS
    // `application/expense-projections.ts`).
    BusinessError::new(
        FailureKind::NotFound,
        "PAYMENT_DRAFT_NOT_FOUND",
        "Payment evidence not found in this company.",
    )
}

fn treasury_required() -> BusinessError {
    // Exact retained `paymentDraft` Treasury-gate denial.
    BusinessError::new(
        FailureKind::Forbidden,
        "TREASURY_REQUIRED",
        "An independent Treasury operator must prepare this payment.",
    )
}

/// Whether `purpose` is a registered `expense_claim` attachment purpose.
pub fn is_registered_claim_purpose(purpose: &str) -> bool {
    CLAIM_PURPOSES.contains(&purpose)
}

/// Whether `purpose` is a registered `expense_payment` attachment purpose.
pub fn is_registered_payment_purpose(purpose: &str) -> bool {
    PAYMENT_PURPOSES.contains(&purpose)
}

/// Registered Files component kind for a claim purpose, if any:
/// every claim purpose is a `record`.
pub fn registered_claim_component_kind(purpose: &str) -> Option<&'static str> {
    is_registered_claim_purpose(purpose).then_some("record")
}

/// Registered Files component kind for a payment purpose, if any:
/// every payment purpose is an `action`.
pub fn registered_payment_component_kind(purpose: &str) -> Option<&'static str> {
    is_registered_payment_purpose(purpose).then_some("action")
}

fn authorize_purpose(
    actor: &WorkforceCommandActor,
    registered: bool,
    now: TimestampMillis,
) -> Result<(), BusinessError> {
    if !registered {
        return Err(BusinessError::invalid(
            "ATTACHMENT_POLICY_UNKNOWN",
            "This file purpose is not registered for the selected record and context.",
        ));
    }
    require_read(actor, now)
}

/// Pure purpose/permission decision for a claim read, mirroring the
/// retained oracle order: the Files policy resolution rejects an
/// unregistered purpose first (422 `ATTACHMENT_POLICY_UNKNOWN`), then
/// the native expense read gate requires a reader permission and a
/// current work context (`PERMISSION_REQUIRED` / `WORK_CONTEXT_CHANGED`).
/// Row visibility is decided by the executed owner read plan. Retained
/// as a standalone helper for callers that validate the registered
/// Files purpose themselves; the claim owner fn deliberately does
/// *not* call it — in the retained order the visibility read comes
/// first and no reader-permission pre-gate exists.
pub fn authorize_expense_claim_attachment_purpose(
    actor: &WorkforceCommandActor,
    purpose: &str,
    now: TimestampMillis,
) -> Result<(), BusinessError> {
    authorize_purpose(actor, is_registered_claim_purpose(purpose), now)
}

/// Pure purpose/permission decision for a payment read; same order and
/// failure contract as the claim decision. Retained as a standalone
/// helper for callers that validate the registered Files purpose
/// themselves; the payment owner fn
/// (`authorize_expense_payment_attachment`) deliberately does *not*
/// call it — in the retained order the draft read comes first and no
/// reader-permission pre-gate exists.
pub fn authorize_expense_payment_attachment_purpose(
    actor: &WorkforceCommandActor,
    purpose: &str,
    now: TimestampMillis,
) -> Result<(), BusinessError> {
    authorize_purpose(actor, is_registered_payment_purpose(purpose), now)
}

/// Pure mirror of the `PgExpenseReader::expense_row` visibility predicate:
/// claimant, creator, preparer or recorded approver; a reader-permission
/// holder; or a shared selected branch/department scope. The SQL plan
/// already enforces it; this re-derives it from the proven row so a
/// caller-supplied (or fake) row is never trusted on its own.
pub fn expense_claim_attachment_eligible(actor: &WorkforceCommandActor, row: &ExpenseRow) -> bool {
    row.claimant_user_id.as_deref() == Some(actor.user_id.as_str())
        || row.created_by == actor.user_id
        || row.prepared_by.as_deref() == Some(actor.user_id.as_str())
        || row.approved_by.as_deref() == Some(actor.user_id.as_str())
        || is_reader(actor)
        || actor
            .branch_id
            .as_ref()
            .is_some_and(|branch| row.branch_id.as_deref() == Some(branch.as_str()))
        || actor
            .department_id
            .as_ref()
            .is_some_and(|department| row.department_id.as_deref() == Some(department.as_str()))
}

/// Retained `mayEditExpense` part of claim editability: claimant or
/// creator (`samePerson` in the oracle; plain identity here — alias
/// resolution stays composition-side) on a non-cancelled
/// draft/rejected claim. The full TS `canEditExpense` outcome ANDs
/// this with purchased new work; `authorize_expense_claim_attachment_read`
/// applies that second term from its explicit `new_work` input.
pub fn expense_claim_can_edit(actor: &WorkforceCommandActor, row: &ExpenseRow) -> bool {
    may_edit(actor, row)
}

/// Pure status/stage/independence part of the retained `paymentDraft`
/// payer gate: the draft is still in `draft` status, the expense is in
/// its `payment` stage, and the actor is outside the
/// claimant/creator/preparer independence set (including the recorded
/// accounting preparer). Deliberately mirrors the TypeScript
/// condition verbatim: a bound `payment_id` does *not* disqualify —
/// the retained gate checks `draft.status` only, unlike the domain
/// `ExpensePaymentDraft::editable` helper. Roster membership (the
/// live Treasury role users minus the independence/approval history)
/// is proven separately by [`expense_payment_treasury_gate`] over
/// [`expense_payment_payers`].
pub fn expense_payment_treasury_candidate(
    actor: &WorkforceCommandActor,
    expense: &ExpenseRow,
    draft: &ExpensePaymentDraft,
) -> bool {
    draft.status == "draft"
        && expense.workflow_stage == "payment"
        && !expense.is_participant(&actor.user_id)
        && expense.accounting().prepared_by.as_deref() != Some(actor.user_id.as_str())
}

/// Pure retained `createExpensePayers` logic: the scoped Treasury role
/// users minus the independence set — claimant, creator, preparer,
/// the recorded accounting preparer (`accounting_json.preparedBy`) —
/// and minus everyone recorded as having approved the expense.
/// Order follows the treasury roster read, as in TypeScript.
pub fn expense_payment_payers(
    expense: &ExpenseRow,
    approved_people: &[String],
    treasury_users: &[String],
) -> Vec<String> {
    let mut forbidden: HashSet<&str> = HashSet::new();
    if let Some(claimant) = expense.claimant_user_id.as_deref() {
        forbidden.insert(claimant);
    }
    forbidden.insert(expense.created_by.as_str());
    if let Some(prepared) = expense.prepared_by.as_deref() {
        forbidden.insert(prepared);
    }
    let accounting = expense.accounting();
    let accounting_preparer = accounting.prepared_by.as_deref();
    treasury_users
        .iter()
        .filter(|user| {
            !forbidden.contains(user.as_str())
                && accounting_preparer != Some(user.as_str())
                && !approved_people.iter().any(|id| id == *user)
        })
        .cloned()
        .collect()
}

/// The retained `paymentDraft` Treasury gate, verbatim: the draft is
/// in `draft` status, the expense is in its `payment` stage, and the
/// actor is in the live payer roster ([`expense_payment_payers`] over
/// the executed owner reads). A bound `payment_id` alone never fails
/// this gate.
pub fn expense_payment_treasury_gate(
    draft: &ExpensePaymentDraft,
    expense: &ExpenseRow,
    payers: &[String],
    user_id: &str,
) -> bool {
    draft.status == "draft"
        && expense.workflow_stage == "payment"
        && payers.iter().any(|payer| payer == user_id)
}

fn claim_facts(
    actor: &WorkforceCommandActor,
    row: &ExpenseRow,
    new_work: bool,
) -> ExpenseClaimAttachmentReadFacts {
    ExpenseClaimAttachmentReadFacts {
        id: row.id.clone(),
        company_id: row.company_id.clone(),
        branch_id: row.branch_id.clone(),
        department_id: row.department_id.clone(),
        status: row.status.clone(),
        workflow_version: row.workflow_version,
        workflow_stage: row.workflow_stage.clone(),
        version: row.version,
        claimant_user_id: row.claimant_user_id.clone(),
        created_by: row.created_by.clone(),
        prepared_by: row.prepared_by.clone(),
        approved_by: row.approved_by.clone(),
        // Retained `canEditExpense`: `row.expense_purchase_new_work !== 0
        // && mayEditExpense(actor, row)` — the purchased term is the
        // caller's explicit `new_work` input (see module header).
        can_edit: new_work && expense_claim_can_edit(actor, row),
    }
}

fn payment_facts(
    actor: &WorkforceCommandActor,
    expense: &ExpenseRow,
    draft: &ExpensePaymentDraft,
) -> ExpensePaymentAttachmentReadFacts {
    ExpensePaymentAttachmentReadFacts {
        id: draft.id.clone(),
        expense_id: draft.expense_id.clone(),
        company_id: expense.company_id.clone(),
        branch_id: expense.branch_id.clone(),
        department_id: expense.department_id.clone(),
        expense_status: expense.status.clone(),
        expense_workflow_stage: expense.workflow_stage.clone(),
        expense_version: expense.version,
        draft_status: draft.status.clone(),
        version: draft.version,
        payment_id: draft.payment_id.clone(),
        treasury_candidate: expense_payment_treasury_candidate(actor, expense, draft),
    }
}

/// Visibility read only: the existing owner plan, whose predicate is the
/// retained native expense visibility rule. `None` means missing,
/// foreign-company, or invisible to this actor.
async fn read_visible_claim(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    id: &str,
) -> Result<Option<ExpenseRow>, Error> {
    PgExpenseReader::new(connection)
        .expense_row(
            &actor.company_id,
            id,
            &actor.user_id,
            is_reader(actor),
            actor.branch_id.as_ref().map(|value| value.as_str()),
            actor.department_id.as_ref().map(|value| value.as_str()),
        )
        .await
}

/// The retained `expenseOwner` outcome read, in exact TypeScript
/// order on the caller's connection: the `getExpense` visibility
/// read first — a missing, foreign-company, invisible or
/// no-longer-readable claim is NotFound `EXPENSE_NOT_FOUND`
/// ("Expense claim not found in your workspace."), ahead of every
/// other denial (no purpose or reader-permission pre-gate exists in
/// the oracle; the Files caller validates the registered purpose
/// before calling) — then the `canEditExpense` derivation
/// (`expense_claim_can_edit` AND the explicit `new_work` input).
/// A caller connection outside a transaction is a Persistence error
/// from the owner reader (`PEOPLE_EXPENSE_TRANSACTION_REQUIRED`).
/// Replaces the former `(purpose, now)` pre-gated signature; see the
/// module header for the breaking-change note.
pub async fn authorize_expense_claim_attachment_read(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    id: &str,
    new_work: bool,
) -> Result<ExpenseClaimAttachmentReadFacts, Error> {
    let row = read_visible_claim(connection, actor, id)
        .await?
        .ok_or_else(|| Error::Business(claim_not_found()))?;
    if !expense_claim_attachment_eligible(actor, &row) {
        return Err(Error::Business(claim_not_found()));
    }
    Ok(claim_facts(actor, &row, new_work))
}

/// Retained `?` -> `$n` bind renumbering for the registered native
/// read plans, mirroring `expense_work::numbered` (the plans are
/// stored with `?` binds; sqlx wants numbered binds).
fn numbered(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut index = 0_usize;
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

/// Live payer roster for one expense (retained `expensePayers`):
/// recorded approvers from the landed
/// `RD_EXPENSE_WORKFLOW_APPROVED_PEOPLE` plan (binds
/// `[expense_id, company_id, expense_id]`), Treasury role users from
/// the landed scoped role-users read over the expense's own
/// Company/Branch/Department scope, filtered through
/// [`expense_payment_payers`]. No SQL is duplicated here — both reads
/// are the registered owner plans.
async fn read_expense_payment_payers(
    connection: &mut PgConnection,
    expense: &ExpenseRow,
    now: TimestampMillis,
) -> Result<Vec<String>, Error> {
    let statement = read_statement(RD_EXPENSE_WORKFLOW_APPROVED_PEOPLE)
        .expect("expense workflow approved-people plan must be registered");
    let rows = sqlx::query(sqlx::AssertSqlSafe(numbered(statement.sql)))
        .bind(&expense.id)
        .bind(&expense.company_id)
        .bind(&expense.id)
        .fetch_all(&mut *connection)
        .await?;
    let mut approved = Vec::with_capacity(rows.len());
    for row in &rows {
        approved.push(row.try_get::<String, _>("approver_user_id")?);
    }
    let scope = SpendingScope {
        company_id: expense.company_id.clone(),
        branch_id: expense.branch_id.clone(),
        department_id: expense.department_id.clone(),
    };
    let treasury = role_user_ids(connection, &scope, Some("treasury"), now).await?;
    Ok(expense_payment_payers(expense, &approved, &treasury))
}

/// The retained `paymentDraft` owner read, in exact TypeScript order
/// on the caller's connection:
///
/// 1. the draft by id/Company — missing or foreign draft is NotFound
///    `PAYMENT_DRAFT_NOT_FOUND` ("Payment evidence not found in this
///    company."), ahead of every other denial (no purpose or
///    reader-permission pre-gate exists in the oracle; the Files
///    caller validates the registered purpose before calling);
/// 2. the parent expense through the same visibility plan as a claim
///    read — missing/invisible expense is NotFound `EXPENSE_NOT_FOUND`;
/// 3. only for non-read operations (`editable`), the Treasury gate
///    verbatim ([`expense_payment_treasury_gate`] over the live
///    roster from [`read_expense_payment_payers`]) — failure is
///    Forbidden `TREASURY_REQUIRED`. As in TypeScript, the roster is
///    only read when the draft status and expense stage already pass.
///
/// Reads (`editable == false`) carry no payer gate. The surrounding
/// `people.expenses` purchased-read wrapper, same-person alias
/// resolution and the workflow-participant/audit-reader recheck
/// remain composition duties (see the module header). This replaces
/// the former `authorize_expense_payment_attachment_read`, whose
/// purpose/reader pre-gate ran before the draft read; it had no
/// production callers (composition wiring had not landed), so the
/// signature change is the documented breaking change.
pub async fn authorize_expense_payment_attachment(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    id: &str,
    editable: bool,
    now: TimestampMillis,
) -> Result<ExpensePaymentAttachmentReadFacts, Error> {
    let draft = PgExpenseReader::new(&mut *connection)
        .payment_draft(&actor.company_id, id)
        .await?
        .ok_or_else(|| Error::Business(draft_not_found()))?;
    let expense = read_visible_claim(connection, actor, &draft.expense_id)
        .await?
        .ok_or_else(|| Error::Business(claim_not_found()))?;
    if !expense_claim_attachment_eligible(actor, &expense) {
        return Err(Error::Business(claim_not_found()));
    }
    if editable {
        // TypeScript short-circuits: the roster is only consulted
        // when the draft status and expense stage already pass.
        let stage_ok = draft.status == "draft" && expense.workflow_stage == "payment";
        let payer_ok = stage_ok && {
            let payers = read_expense_payment_payers(connection, &expense, now).await?;
            expense_payment_treasury_gate(&draft, &expense, &payers, &actor.user_id)
        };
        if !payer_ok {
            return Err(Error::Business(treasury_required()));
        }
    }
    Ok(payment_facts(actor, &expense, &draft))
}

/// Revalidate claim `facts` on the caller's connection after deferred
/// effects, before commit: the visible row must still be exactly the
/// proven tuple (including recomputed `can_edit` under the same
/// explicit `new_work` input). Any drift, including the row leaving
/// visibility, fails with Conflict `ATTACHMENT_FILE_READ_CHANGED`.
/// Like the owner read itself, this revalidation follows the retained
/// order (visibility first) with no purpose/reader pre-gate; the
/// former `now` expiry parameter is gone with that pre-gate, and
/// `new_work` replaces it as the purchased-gate input the tuple was
/// proven under.
pub async fn require_expense_claim_attachment_read_current(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    facts: &ExpenseClaimAttachmentReadFacts,
    new_work: bool,
) -> Result<(), Error> {
    let row = read_visible_claim(connection, actor, &facts.id)
        .await?
        .ok_or_else(|| Error::Business(changed()))?;
    if claim_facts(actor, &row, new_work) != *facts {
        return Err(Error::Business(changed()));
    }
    Ok(())
}

/// Revalidate payment `facts` on the caller's connection after deferred
/// effects, before commit: the draft and its parent expense must still
/// be exactly the proven tuple (including recomputed
/// `treasury_candidate`). Any drift fails with Conflict
/// `ATTACHMENT_FILE_READ_CHANGED`. Like the owner read itself, this
/// revalidation follows the retained order (draft, then parent
/// expense) with no reader-permission pre-gate; the former `now`
/// expiry parameter is gone with that pre-gate.
pub async fn require_expense_payment_attachment_read_current(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    facts: &ExpensePaymentAttachmentReadFacts,
) -> Result<(), Error> {
    let draft = PgExpenseReader::new(&mut *connection)
        .payment_draft(&actor.company_id, &facts.id)
        .await?
        .ok_or_else(|| Error::Business(changed()))?;
    let expense = match read_visible_claim(connection, actor, &draft.expense_id).await? {
        Some(expense) => expense,
        None => return Err(Error::Business(changed())),
    };
    if payment_facts(actor, &expense, &draft) != *facts {
        return Err(Error::Business(changed()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../tests/support/rust-postgres.rs"]
mod fixture;

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_shared_server::public::{CompanyId, HoldingId, RecordId};
    use serde_json::json;

    const NOW: TimestampMillis = TimestampMillis::new(1_800_000_000_000);

    fn actor(user: &str, permissions: &[&str]) -> WorkforceCommandActor {
        WorkforceCommandActor {
            user_id: user.into(),
            holding_id: HoldingId::new("holding").unwrap(),
            company_id: CompanyId::new("company").unwrap(),
            branch_id: None,
            department_id: None,
            assignment_id: "assignment".into(),
            role: "employee".into(),
            permissions: permissions.iter().map(|value| value.to_string()).collect(),
            work_context: "a".repeat(64),
            expires_at: NOW.get() + 100_000,
            beta: true,
        }
    }

    fn owner() -> WorkforceCommandActor {
        actor("owner", &["expense.prepare", "expense.read"])
    }

    fn reviewer() -> WorkforceCommandActor {
        actor("reviewer", &["expense.approve", "expense.read"])
    }

    fn row() -> ExpenseRow {
        ExpenseRow {
            id: "expense-1".into(),
            company_id: "company".into(),
            request_kind: "expense".into(),
            payee_party_id: None,
            employee_id: Some("person".into()),
            engagement_id: Some("engagement".into()),
            branch_id: Some("branch".into()),
            department_id: Some("department".into()),
            claimant_user_id: Some("owner".into()),
            claimant_name: Some("Somchai Jaidee".into()),
            legal_name: Some("Somchai Jaidee".into()),
            expense_date: Some("2026-02-01".into()),
            merchant: Some("Bookshop".into()),
            currency: Some("THB".into()),
            amount_minor: Some(120_000),
            tax_minor: 0,
            category_account_id: Some("account".into()),
            receipt_reference: Some("RCPT-1".into()),
            business_purpose: "Team reference books".into(),
            prepared_by: Some("preparer".into()),
            approved_by: None,
            status: "draft".into(),
            workflow_version: 2,
            workflow_stage: "draft".into(),
            accounting_json: json!({}),
            invoice_id: None,
            journal_id: None,
            rejection_reason: None,
            reversal_journal_id: None,
            cancelled_at: None,
            submitted_at: None,
            posted_at: None,
            reimbursed_at: None,
            version: 3,
            created_by: "owner".into(),
            created_at: NOW.get(),
            updated_at: NOW.get(),
        }
    }

    fn draft() -> ExpensePaymentDraft {
        ExpensePaymentDraft {
            id: "draft-1".into(),
            expense_id: "expense-1".into(),
            company_id: "company".into(),
            created_by: "payer".into(),
            payment_date: None,
            amount_minor: None,
            reference: None,
            status: "draft".into(),
            payment_id: None,
            version: 2,
            created_at: NOW.get(),
            updated_at: NOW.get(),
        }
    }

    #[test]
    fn claim_purposes_are_exactly_the_registered_set() {
        for purpose in CLAIM_PURPOSES {
            assert!(is_registered_claim_purpose(purpose), "{purpose}");
            assert_eq!(registered_claim_component_kind(purpose), Some("record"));
            assert!(
                authorize_expense_claim_attachment_purpose(&owner(), purpose, NOW).is_ok(),
                "{purpose}"
            );
        }
        assert!(!is_registered_claim_purpose("payment_slip"));
        let error =
            authorize_expense_claim_attachment_purpose(&owner(), "payment_slip", NOW).unwrap_err();
        assert_eq!(error.code, "ATTACHMENT_POLICY_UNKNOWN");
        assert_eq!(error.kind, FailureKind::InvalidInput);
    }

    #[test]
    fn payment_purposes_are_exactly_the_registered_set() {
        assert!(is_registered_payment_purpose("payment_slip"));
        assert_eq!(
            registered_payment_component_kind("payment_slip"),
            Some("action")
        );
        assert!(
            authorize_expense_payment_attachment_purpose(&reviewer(), "payment_slip", NOW).is_ok()
        );
        for purpose in ["receipt", "merchant_receipt", "supporting_document"] {
            let error = authorize_expense_payment_attachment_purpose(&reviewer(), purpose, NOW)
                .unwrap_err();
            assert_eq!(error.code, "ATTACHMENT_POLICY_UNKNOWN", "{purpose}");
        }
    }

    #[test]
    fn purpose_is_rejected_before_permission_and_expiry() {
        let mut expired = actor("outsider", &[]);
        expired.expires_at = NOW.get();
        let error =
            authorize_expense_claim_attachment_purpose(&expired, "payment_slip", NOW).unwrap_err();
        assert_eq!(error.code, "ATTACHMENT_POLICY_UNKNOWN");
    }

    #[test]
    fn reader_permission_and_current_context_are_required() {
        let outsider = actor("outsider", &["expense.prepare"]);
        let error =
            authorize_expense_claim_attachment_purpose(&outsider, "receipt", NOW).unwrap_err();
        assert_eq!(error.code, "PERMISSION_REQUIRED");
        assert_eq!(error.kind, FailureKind::Forbidden);

        let mut expired = owner();
        expired.expires_at = NOW.get();
        let error =
            authorize_expense_claim_attachment_purpose(&expired, "receipt", NOW).unwrap_err();
        assert_eq!(error.code, "WORK_CONTEXT_CHANGED");
        assert_eq!(error.kind, FailureKind::Conflict);
    }

    #[test]
    fn visible_owner_preparer_and_approver_are_eligible() {
        let record = row();
        assert!(expense_claim_attachment_eligible(&owner(), &record));
        assert!(expense_claim_attachment_eligible(
            &actor("preparer", &["expense.prepare"]),
            &record
        ));
        let mut approved = row();
        approved.approved_by = Some("approver".into());
        assert!(expense_claim_attachment_eligible(
            &actor("approver", &["expense.prepare"]),
            &approved
        ));
    }

    #[test]
    fn finance_reviewer_and_same_scope_reader_are_eligible() {
        let record = row();
        // Any reader-permission holder (finance reviewer) sees the claim.
        assert!(expense_claim_attachment_eligible(&reviewer(), &record));
        assert!(expense_claim_attachment_eligible(
            &actor("payer", &["expense.pay"]),
            &record
        ));
        // A prepare-only colleague in the same selected branch or
        // department scope remains eligible, mirroring the read plan.
        let mut branch_colleague = actor("colleague", &["expense.prepare"]);
        branch_colleague.branch_id = Some(RecordId::new("branch").unwrap());
        assert!(expense_claim_attachment_eligible(
            &branch_colleague,
            &record
        ));
        let mut department_colleague = actor("colleague", &["expense.prepare"]);
        department_colleague.department_id = Some(RecordId::new("department").unwrap());
        assert!(expense_claim_attachment_eligible(
            &department_colleague,
            &record
        ));
    }

    #[test]
    fn outsider_and_wrong_scope_are_denied() {
        let record = row();
        assert!(!expense_claim_attachment_eligible(
            &actor("outsider", &["expense.prepare"]),
            &record
        ));
        let mut wrong_branch = actor("outsider", &["expense.prepare"]);
        wrong_branch.branch_id = Some(RecordId::new("other-branch").unwrap());
        assert!(!expense_claim_attachment_eligible(&wrong_branch, &record));
        let mut unscoped = row();
        unscoped.branch_id = None;
        unscoped.department_id = None;
        let mut scoped = actor("outsider", &["expense.prepare"]);
        scoped.branch_id = Some(RecordId::new("branch").unwrap());
        assert!(!expense_claim_attachment_eligible(&scoped, &unscoped));
    }

    #[test]
    fn can_edit_matches_retained_may_edit() {
        let record = row();
        assert!(expense_claim_can_edit(&owner(), &record));
        assert!(!expense_claim_can_edit(&reviewer(), &record));
        assert!(!expense_claim_can_edit(
            &actor("preparer", &["expense.prepare"]),
            &record
        ));
        let mut in_review = row();
        in_review.status = "in_review".into();
        in_review.workflow_stage = "department_approval".into();
        assert!(!expense_claim_can_edit(&owner(), &in_review));
        let mut cancelled = row();
        cancelled.cancelled_at = Some(NOW.get());
        assert!(!expense_claim_can_edit(&owner(), &cancelled));
    }

    #[test]
    fn claim_facts_carry_exact_proven_tuple() {
        let facts = claim_facts(&owner(), &row(), true);
        assert_eq!(facts.id, "expense-1");
        assert_eq!(facts.company_id, "company");
        assert_eq!(facts.branch_id.as_deref(), Some("branch"));
        assert_eq!(facts.department_id.as_deref(), Some("department"));
        assert_eq!(facts.status, "draft");
        assert_eq!(facts.workflow_version, 2);
        assert_eq!(facts.workflow_stage, "draft");
        assert_eq!(facts.version, 3);
        assert_eq!(facts.claimant_user_id.as_deref(), Some("owner"));
        assert_eq!(facts.created_by, "owner");
        assert_eq!(facts.prepared_by.as_deref(), Some("preparer"));
        assert!(facts.can_edit);
        assert!(!claim_facts(&reviewer(), &row(), true).can_edit);
    }

    #[test]
    fn claim_can_edit_matrix_new_work_and_may_edit() {
        // Retained `canEditExpense` = purchased new-work input AND
        // mayEditExpense (claimant/creator on non-cancelled
        // draft/rejected). `may_edit` itself never consults new_work.
        let record = row();
        assert!(claim_facts(&owner(), &record, true).can_edit);
        assert!(!claim_facts(&owner(), &record, false).can_edit);
        assert!(!claim_facts(&reviewer(), &record, true).can_edit);
        assert!(!claim_facts(&reviewer(), &record, false).can_edit);
        // Preparer sees the claim but may_edit excludes them.
        let preparer = actor("preparer", &["expense.prepare"]);
        assert!(!claim_facts(&preparer, &record, true).can_edit);
        // Rejected claims stay editable by their requester; in-review
        // and cancelled claims never are (any new_work value).
        let mut rejected = row();
        rejected.status = "rejected".into();
        assert!(claim_facts(&owner(), &rejected, true).can_edit);
        let mut in_review = row();
        in_review.status = "in_review".into();
        in_review.workflow_stage = "department_approval".into();
        assert!(!claim_facts(&owner(), &in_review, true).can_edit);
        let mut cancelled = row();
        cancelled.cancelled_at = Some(NOW.get());
        assert!(!claim_facts(&owner(), &cancelled, true).can_edit);
    }

    #[test]
    fn treasury_candidate_requires_independent_payer_at_payment_stage() {
        let mut expense = row();
        expense.status = "posted".into();
        expense.workflow_stage = "payment".into();
        let payer = actor("payer", &["expense.pay", "expense.read"]);
        assert!(expense_payment_treasury_candidate(
            &payer,
            &expense,
            &draft()
        ));
        // Claimant/creator/preparer are never their own payer.
        assert!(!expense_payment_treasury_candidate(
            &owner(),
            &expense,
            &draft()
        ));
        assert!(!expense_payment_treasury_candidate(
            &actor("preparer", &["expense.pay"]),
            &expense,
            &draft()
        ));
        // Wrong stage or a confirmed draft: not a candidate.
        let mut gl_posting = expense.clone();
        gl_posting.workflow_stage = "gl_posting".into();
        assert!(!expense_payment_treasury_candidate(
            &payer,
            &gl_posting,
            &draft()
        ));
        let mut confirmed = draft();
        confirmed.status = "confirmed".into();
        confirmed.payment_id = Some("payment-1".into());
        assert!(!expense_payment_treasury_candidate(
            &payer, &expense, &confirmed
        ));
        // TS-verbatim: a bound payment_id alone does not disqualify —
        // the retained gate checks draft.status only. (The former
        // facade used draft.editable(), which also required
        // payment_id IS NULL; that divergence is fixed.)
        let mut bound = draft();
        bound.payment_id = Some("payment-1".into());
        assert!(expense_payment_treasury_candidate(&payer, &expense, &bound));
    }

    #[test]
    fn treasury_gate_matches_typescript_condition_verbatim() {
        let mut expense = row();
        expense.status = "posted".into();
        expense.workflow_stage = "payment".into();
        let payers = vec!["payer".to_string()];
        // Draft status + payment stage + roster membership passes —
        // including a draft that already carries a payment_id.
        let mut bound = draft();
        bound.payment_id = Some("payment-1".into());
        assert!(expense_payment_treasury_gate(
            &bound, &expense, &payers, "payer"
        ));
        // Confirmed draft fails.
        let mut confirmed = draft();
        confirmed.status = "confirmed".into();
        assert!(!expense_payment_treasury_gate(
            &confirmed, &expense, &payers, "payer"
        ));
        // Wrong stage fails.
        let mut gl_posting = expense.clone();
        gl_posting.workflow_stage = "gl_posting".into();
        assert!(!expense_payment_treasury_gate(
            &draft(),
            &gl_posting,
            &payers,
            "payer"
        ));
        // Actor outside the roster fails.
        assert!(!expense_payment_treasury_gate(
            &draft(),
            &expense,
            &payers,
            "outsider"
        ));
        assert!(!expense_payment_treasury_gate(
            &draft(),
            &expense,
            &[],
            "payer"
        ));
    }

    #[test]
    fn payers_filter_excludes_independence_set_and_approvers() {
        let mut expense = row();
        expense.accounting_json = json!({"preparedBy": "accounting-preparer"});
        let treasury = vec![
            "owner".to_string(),               // claimant + creator
            "preparer".to_string(),            // prepared_by
            "accounting-preparer".to_string(), // accounting_json.preparedBy
            "approver".to_string(),            // recorded approver
            "payer".to_string(),
            "payer-2".to_string(),
        ];
        let approved = vec!["approver".to_string()];
        assert_eq!(
            expense_payment_payers(&expense, &approved, &treasury),
            vec!["payer".to_string(), "payer-2".to_string()]
        );
        // Without approval history the approver is roster-eligible;
        // the independence set still applies.
        assert_eq!(
            expense_payment_payers(&expense, &[], &treasury),
            vec![
                "approver".to_string(),
                "payer".to_string(),
                "payer-2".to_string()
            ]
        );
    }

    #[test]
    fn claim_not_found_message_matches_typescript_oracle() {
        let error = claim_not_found();
        assert_eq!(error.code, "EXPENSE_NOT_FOUND");
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.message, "Expense claim not found in your workspace.");
    }

    #[test]
    fn draft_not_found_message_matches_typescript_oracle() {
        let error = draft_not_found();
        assert_eq!(error.code, "PAYMENT_DRAFT_NOT_FOUND");
        assert_eq!(error.kind, FailureKind::NotFound);
        assert_eq!(error.message, "Payment evidence not found in this company.");
        let error = treasury_required();
        assert_eq!(error.code, "TREASURY_REQUIRED");
        assert_eq!(error.kind, FailureKind::Forbidden);
        assert_eq!(
            error.message,
            "An independent Treasury operator must prepare this payment."
        );
    }

    #[test]
    fn payment_facts_use_draft_version_and_expense_scope() {
        let mut expense = row();
        expense.status = "posted".into();
        expense.workflow_stage = "payment".into();
        expense.version = 9;
        let payer = actor("payer", &["expense.pay", "expense.read"]);
        let facts = payment_facts(&payer, &expense, &draft());
        assert_eq!(facts.id, "draft-1");
        assert_eq!(facts.expense_id, "expense-1");
        assert_eq!(facts.company_id, "company");
        assert_eq!(facts.branch_id.as_deref(), Some("branch"));
        assert_eq!(facts.department_id.as_deref(), Some("department"));
        assert_eq!(facts.expense_status, "posted");
        assert_eq!(facts.expense_workflow_stage, "payment");
        assert_eq!(facts.expense_version, 9);
        assert_eq!(facts.draft_status, "draft");
        assert_eq!(facts.version, 2);
        assert!(facts.treasury_candidate);
    }

    // -- DB-gated owner-order proofs -------------------------------------
    // Seeds mirror the landed spending-users/leave-flow fixtures:
    // a Treasury payer rostered by assignment role, two expenses
    // (payment stage / gl_posting stage) and drafts exercising the
    // exact TS `paymentDraft` order.

    async fn payment_setup(pool: &erpx_platform_runtime_server::public::postgres::DatabasePool) {
        use erpx_platform_runtime_server::public::postgres::{
            MigrationTrack, load_migrations, migrate_database,
        };
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(&root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO hr_people(id,user_id,company_id,legal_name,country_code,status,version,created_by,created_at,updated_at) VALUES \
             ('p-payer','payer-user','company','Payer User','TH','active',1,'system',0,0);\
             INSERT INTO hr_engagements(id,person_id,company_id,branch_id,department_id,worker_type,employment_type,status,start_date,end_date,manager_person_id,job_title,currency,version,created_by,created_at,updated_at,level_id,position_id) VALUES \
             ('e-payer','p-payer','company',NULL,NULL,'employee','salaried','active','2020-01-01',NULL,NULL,'Treasury','THB',1,'system',0,0,NULL,NULL);\
             INSERT INTO assignments(id,user_id,role,modules_json,company_id,branch_id,valid_from,valid_until,revoked_at,version,scope_kind,scope_node_id,parent_id,source,source_id) VALUES \
             ('a-payer','payer-user','treasury','[]','company',NULL,0,9000000000000,NULL,1,'holding',NULL,NULL,'manual',NULL);\
             INSERT INTO finance_expenses(id,company_id,created_by,status,version,created_at,updated_at,claimant_user_id,workflow_version,workflow_stage,accounting_json) VALUES \
             ('expense-1','company','owner-user','posted',9,1,1,'owner-user',1,'payment','{}'),\
             ('expense-2','company','owner-user','posted',9,1,1,'owner-user',1,'gl_posting','{}');\
             INSERT INTO finance_payments(id,company_id,kind,payment_number,payment_date,currency,amount_minor,outstanding_minor,created_by,created_at,updated_at) VALUES \
             ('payment-1','company','payment','PAY-1','2026-02-01','THB',100,100,'owner-user',1,1);\
             INSERT INTO expense_payment_drafts(id,expense_id,company_id,created_by,status,payment_id,version,created_at,updated_at) VALUES \
             ('draft-1','expense-1','company','owner-user','draft',NULL,2,1,1),\
             ('draft-2','expense-1','company','owner-user','draft','payment-1',2,1,1),\
             ('draft-3','expense-1','company','owner-user','confirmed','payment-1',2,1,1),\
             ('draft-4','expense-1','other-company','owner-user','draft',NULL,2,1,1),\
             ('draft-5','expense-2','company','owner-user','draft',NULL,2,1,1);",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    fn business_code(error: &Error) -> (&str, &str, FailureKind) {
        match error {
            Error::Business(error) => (error.code, error.message, error.kind),
            Error::Persistence(_) => panic!("persistence error must stay persistence"),
        }
    }

    #[tokio::test]
    async fn payment_owner_order_draft_then_expense_then_treasury_gate() {
        use sqlx::Connection as _;
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        let payer = actor("payer-user", &["expense.read", "expense.pay"]);
        let claimant = actor("owner-user", &["expense.read"]);
        let outsider_no_reader = actor("outsider", &[]);
        let outsider_prepare_only = actor("outsider", &["expense.prepare"]);
        super::fixture::with_database(2, |pool| async move {
            payment_setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();

            // (1) Draft-missing beats every reader/Treasury denial:
            // a reason-less actor sees PAYMENT_DRAFT_NOT_FOUND with
            // the exact TS message, for reads and writes alike. (The
            // former facade pre-gate answered PERMISSION_REQUIRED.)
            for editable in [false, true] {
                let error = authorize_expense_payment_attachment(
                    &mut transaction,
                    &outsider_no_reader,
                    "draft-missing",
                    editable,
                    NOW,
                )
                .await
                .unwrap_err();
                let (code, message, kind) = business_code(&error);
                assert_eq!(code, "PAYMENT_DRAFT_NOT_FOUND", "editable={editable}");
                assert_eq!(
                    message, "Payment evidence not found in this company.",
                    "editable={editable}"
                );
                assert_eq!(kind, FailureKind::NotFound);
            }

            // (2) Foreign-company draft is not found in this company;
            // a found draft whose parent expense is invisible to the
            // actor surfaces EXPENSE_NOT_FOUND (draft order first,
            // then visibility).
            let error = authorize_expense_payment_attachment(
                &mut transaction,
                &payer,
                "draft-4",
                false,
                NOW,
            )
            .await
            .unwrap_err();
            assert_eq!(business_code(&error).0, "PAYMENT_DRAFT_NOT_FOUND");
            let error = authorize_expense_payment_attachment(
                &mut transaction,
                &outsider_prepare_only,
                "draft-1",
                false,
                NOW,
            )
            .await
            .unwrap_err();
            assert_eq!(business_code(&error).0, "EXPENSE_NOT_FOUND");

            // (3) Happy non-read path: Treasury payer at payment
            // stage with a draft-status draft passes; facts carry
            // the draft version and expense scope.
            let facts = authorize_expense_payment_attachment(
                &mut transaction,
                &payer,
                "draft-1",
                true,
                NOW,
            )
            .await
            .unwrap();
            assert_eq!(facts.id, "draft-1");
            assert_eq!(facts.expense_id, "expense-1");
            assert_eq!(facts.version, 2);
            assert_eq!(facts.expense_version, 9);
            assert!(facts.treasury_candidate);

            // (4) TS-verbatim: a bound payment_id does not fail the
            // gate while status is still draft.
            let facts = authorize_expense_payment_attachment(
                &mut transaction,
                &payer,
                "draft-2",
                true,
                NOW,
            )
            .await
            .unwrap();
            assert_eq!(facts.payment_id.as_deref(), Some("payment-1"));
            assert!(facts.treasury_candidate);

            // (5) Confirmed draft: non-read is TREASURY_REQUIRED with
            // the exact oracle message; a plain read still passes.
            let error = authorize_expense_payment_attachment(
                &mut transaction,
                &payer,
                "draft-3",
                true,
                NOW,
            )
            .await
            .unwrap_err();
            let (code, message, kind) = business_code(&error);
            assert_eq!(code, "TREASURY_REQUIRED");
            assert_eq!(
                message,
                "An independent Treasury operator must prepare this payment."
            );
            assert_eq!(kind, FailureKind::Forbidden);
            let facts = authorize_expense_payment_attachment(
                &mut transaction,
                &payer,
                "draft-3",
                false,
                NOW,
            )
            .await
            .unwrap();
            assert_eq!(facts.draft_status, "confirmed");

            // (6) Wrong stage (gl_posting): TREASURY_REQUIRED.
            let error = authorize_expense_payment_attachment(
                &mut transaction,
                &payer,
                "draft-5",
                true,
                NOW,
            )
            .await
            .unwrap_err();
            assert_eq!(business_code(&error).0, "TREASURY_REQUIRED");

            // (7) The claimant is never their own payer.
            let error = authorize_expense_payment_attachment(
                &mut transaction,
                &claimant,
                "draft-1",
                true,
                NOW,
            )
            .await
            .unwrap_err();
            assert_eq!(business_code(&error).0, "TREASURY_REQUIRED");

            transaction.rollback().await.unwrap();
        })
        .await;
    }

    // -- DB-gated claim owner-order proofs --------------------------------
    // Visibility-first order: invisible/missing expenses surface the
    // exact TS 404 ahead of any purpose/reader denial (the former
    // facade pre-gated purpose+reader and answered 422/403 first),
    // and can_edit is may_edit AND the explicit new_work input.

    async fn claim_setup(pool: &erpx_platform_runtime_server::public::postgres::DatabasePool) {
        use erpx_platform_runtime_server::public::postgres::{
            MigrationTrack, load_migrations, migrate_database,
        };
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../migrations/postgres");
        let files = load_migrations(&root, MigrationTrack::HoldingWrite)
            .await
            .unwrap();
        migrate_database(pool, MigrationTrack::HoldingWrite, &files)
            .await
            .unwrap();
        sqlx::raw_sql(
            "INSERT INTO organization_nodes(id,kind,slug,display_name,company_id,branch_id) VALUES \
             ('company','company','main-company','Company','company',NULL),\
             ('branch-1','branch','main','Main branch','company','branch-1');\
             INSERT INTO finance_expenses(id,company_id,created_by,prepared_by,status,version,created_at,updated_at,claimant_user_id,branch_id,workflow_version,workflow_stage,accounting_json) VALUES \
             ('expense-1','company','owner-user','preparer-user','draft',3,1,1,'owner-user','branch-1',1,'draft','{}'),\
             ('expense-2','company','owner-user','preparer-user','in_review',5,1,1,'owner-user',NULL,1,'department_approval','{}');",
        )
        .execute(pool.raw())
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn claim_owner_order_visibility_first_then_can_edit() {
        use sqlx::Connection as _;
        if std::env::var("ERPX_TEST_ADMIN_URL").is_err() {
            return;
        }
        let owner_claimant = actor("owner-user", &["expense.read"]);
        let outsider_no_reader = actor("outsider", &[]);
        let preparer = actor("preparer-user", &["expense.prepare"]);
        let reviewer = actor("reviewer-x", &["expense.read"]);
        let mut branch_colleague = actor("colleague", &["expense.prepare"]);
        branch_colleague.branch_id = Some(RecordId::new("branch-1").unwrap());
        super::fixture::with_database(2, |pool| async move {
            claim_setup(&pool).await;
            let mut connection = pool.raw().acquire().await.unwrap();
            let mut transaction = connection.begin().await.unwrap();

            // (1) Invisible/missing beats every purpose/reader
            // denial: a reason-less actor sees the exact TS 404.
            // (The former facade answered ATTACHMENT_POLICY_UNKNOWN /
            // PERMISSION_REQUIRED first.)
            for id in ["expense-missing", "expense-1"] {
                let error = authorize_expense_claim_attachment_read(
                    &mut transaction,
                    &outsider_no_reader,
                    id,
                    true,
                )
                .await
                .unwrap_err();
                let (code, message, kind) = business_code(&error);
                assert_eq!(code, "EXPENSE_NOT_FOUND", "id={id}");
                assert_eq!(
                    message, "Expense claim not found in your workspace.",
                    "id={id}"
                );
                assert_eq!(kind, FailureKind::NotFound);
            }

            // (2) Claimant + purchased new-work input: can_edit.
            let facts = authorize_expense_claim_attachment_read(
                &mut transaction,
                &owner_claimant,
                "expense-1",
                true,
            )
            .await
            .unwrap();
            assert_eq!(facts.id, "expense-1");
            assert_eq!(facts.company_id, "company");
            assert_eq!(facts.branch_id.as_deref(), Some("branch-1"));
            assert_eq!(facts.department_id, None);
            assert_eq!(facts.status, "draft");
            assert_eq!(facts.version, 3);
            assert!(facts.can_edit);

            // (3) Same claimant without purchased new-work: the read
            // still proves (facade never denies reads), can_edit off.
            let facts = authorize_expense_claim_attachment_read(
                &mut transaction,
                &owner_claimant,
                "expense-1",
                false,
            )
            .await
            .unwrap();
            assert!(!facts.can_edit);

            // (4) Visible non-requesters: preparer (prepared_by
            // bind), reviewer (reader permission) and same-branch
            // colleague (shared scope bind) all read; none can edit.
            for visible_actor in [&preparer, &reviewer, &branch_colleague] {
                let facts = authorize_expense_claim_attachment_read(
                    &mut transaction,
                    visible_actor,
                    "expense-1",
                    true,
                )
                .await
                .unwrap();
                assert!(!facts.can_edit, "actor={}", visible_actor.user_id);
            }

            // (5) In-review claim: claimant still reads, never edits.
            let facts = authorize_expense_claim_attachment_read(
                &mut transaction,
                &owner_claimant,
                "expense-2",
                true,
            )
            .await
            .unwrap();
            assert_eq!(facts.status, "in_review");
            assert_eq!(facts.version, 5);
            assert!(!facts.can_edit);

            // (6) Revalidation recomputes under the same new_work
            // input; flipping it is tuple drift.
            let facts = authorize_expense_claim_attachment_read(
                &mut transaction,
                &owner_claimant,
                "expense-1",
                true,
            )
            .await
            .unwrap();
            require_expense_claim_attachment_read_current(
                &mut transaction,
                &owner_claimant,
                &facts,
                true,
            )
            .await
            .unwrap();
            let error = require_expense_claim_attachment_read_current(
                &mut transaction,
                &owner_claimant,
                &facts,
                false,
            )
            .await
            .unwrap_err();
            assert_eq!(business_code(&error).0, "ATTACHMENT_FILE_READ_CHANGED");

            transaction.rollback().await.unwrap();
        })
        .await;
    }
}
