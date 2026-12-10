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
//! recheck and assignment `expense.review.read` scope predicate remain
//! composition duties on this same connection, as do current-assignment
//! freshness (the composition `SelectedAssignment` authorizer; this
//! facade only rechecks the supplied actor's reader permission and
//! expiry), the purchased-capability gate behind `canEditExpense`
//! (`expense_purchase_new_work`), and the Treasury payer roster behind
//! `paymentDraft`'s write gate. This facade authorizes *reads* only: for
//! `expense_payment` a read carries no payer gate in the oracle.
//!
//! The caller connection must be in a transaction, as for the other
//! People owner reads; no transaction is opened or committed here.
use crate::adapters::expense::PgExpenseReader;
use crate::domain::expense::{
    ExpensePaymentDraft, ExpenseRow, expense_not_found, is_reader, may_edit, require_read,
};
use crate::domain::workforce::WorkforceCommandActor;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind, TimestampMillis};
use sqlx::PgConnection;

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
/// must carry; `can_edit` is the retained `may_edit` outcome (claimant or
/// creator on a non-cancelled draft/rejected claim), before the
/// composition-owned purchased-new-work gate.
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
/// payment content read. Branch/department come from the parent expense
/// (the draft carries none); `version` is the *draft* version the Files
/// scope must carry, mirroring the TS scope. `treasury_candidate` is the
/// pure independence/stage part of the `paymentDraft` write gate; the
/// payer roster itself remains a composition duty.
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

fn draft_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "PAYMENT_DRAFT_NOT_FOUND",
        "Expense payment not found in this company.",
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
/// Row visibility is decided by the executed owner read plan.
pub fn authorize_expense_claim_attachment_purpose(
    actor: &WorkforceCommandActor,
    purpose: &str,
    now: TimestampMillis,
) -> Result<(), BusinessError> {
    authorize_purpose(actor, is_registered_claim_purpose(purpose), now)
}

/// Pure purpose/permission decision for a payment read; same order and
/// failure contract as the claim decision.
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

/// Retained editability for claim attachments: the existing `may_edit`
/// rule (claimant or creator, non-cancelled draft/rejected). The TS
/// `canEditExpense` additionally requires purchased new work; that gate
/// stays with composition.
pub fn expense_claim_can_edit(actor: &WorkforceCommandActor, row: &ExpenseRow) -> bool {
    may_edit(actor, row)
}

/// Pure independence/stage part of the retained `paymentDraft` payer
/// gate: an editable draft, the expense in its `payment` stage, and an
/// actor outside the claimant/creator/preparer independence set
/// (including the recorded accounting preparer). The live Treasury
/// roster and approval history remain composition duties.
pub fn expense_payment_treasury_candidate(
    actor: &WorkforceCommandActor,
    expense: &ExpenseRow,
    draft: &ExpensePaymentDraft,
) -> bool {
    draft.editable()
        && expense.workflow_stage == "payment"
        && !expense.is_participant(&actor.user_id)
        && expense.accounting().prepared_by.as_deref() != Some(actor.user_id.as_str())
}

fn claim_facts(actor: &WorkforceCommandActor, row: &ExpenseRow) -> ExpenseClaimAttachmentReadFacts {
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
        can_edit: expense_claim_can_edit(actor, row),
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

/// Authorize one `expense_claim` attachment *read* on the caller's
/// connection and return the exact proven target facts.
///
/// Failures: unregistered purpose is InvalidInput
/// `ATTACHMENT_POLICY_UNKNOWN`; a selected actor without an expense
/// reader permission is Forbidden `PERMISSION_REQUIRED` (an expired
/// actor is Conflict `WORK_CONTEXT_CHANGED`); a missing or invisible
/// claim is NotFound `EXPENSE_NOT_FOUND` (the retained `getExpense`
/// outcome). A caller connection outside a transaction is a Persistence
/// error from the owner reader (`PEOPLE_EXPENSE_TRANSACTION_REQUIRED`).
pub async fn authorize_expense_claim_attachment_read(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    id: &str,
    purpose: &str,
    now: TimestampMillis,
) -> Result<ExpenseClaimAttachmentReadFacts, Error> {
    authorize_expense_claim_attachment_purpose(actor, purpose, now)?;
    let row = read_visible_claim(connection, actor, id)
        .await?
        .ok_or_else(|| Error::Business(expense_not_found()))?;
    if !expense_claim_attachment_eligible(actor, &row) {
        return Err(Error::Business(expense_not_found()));
    }
    Ok(claim_facts(actor, &row))
}

/// Authorize one `expense_payment` attachment *read* on the caller's
/// connection and return the exact proven target facts. The draft is
/// read by id/company, then its parent expense through the same
/// visibility plan as a claim read; a read carries no payer gate in the
/// oracle (the payer gate applies only to non-read operations).
///
/// Failures: as for a claim read, plus a missing/foreign draft is
/// NotFound `PAYMENT_DRAFT_NOT_FOUND` (the retained `paymentDraft`
/// outcome) and an invisible parent expense is NotFound
/// `EXPENSE_NOT_FOUND`.
pub async fn authorize_expense_payment_attachment_read(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    id: &str,
    purpose: &str,
    now: TimestampMillis,
) -> Result<ExpensePaymentAttachmentReadFacts, Error> {
    authorize_expense_payment_attachment_purpose(actor, purpose, now)?;
    let draft = PgExpenseReader::new(&mut *connection)
        .payment_draft(&actor.company_id, id)
        .await?
        .ok_or_else(|| Error::Business(draft_not_found()))?;
    let expense = read_visible_claim(connection, actor, &draft.expense_id)
        .await?
        .ok_or_else(|| Error::Business(expense_not_found()))?;
    if !expense_claim_attachment_eligible(actor, &expense) {
        return Err(Error::Business(expense_not_found()));
    }
    Ok(payment_facts(actor, &expense, &draft))
}

/// Revalidate claim `facts` on the caller's connection after deferred
/// effects, before commit: the visible row must still be exactly the
/// proven tuple (including recomputed `can_edit`). Any drift, including
/// the row leaving visibility, fails with Conflict
/// `ATTACHMENT_FILE_READ_CHANGED`.
pub async fn require_expense_claim_attachment_read_current(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    facts: &ExpenseClaimAttachmentReadFacts,
    now: TimestampMillis,
) -> Result<(), Error> {
    require_read(actor, now)?;
    let row = read_visible_claim(connection, actor, &facts.id)
        .await?
        .ok_or_else(|| Error::Business(changed()))?;
    if claim_facts(actor, &row) != *facts {
        return Err(Error::Business(changed()));
    }
    Ok(())
}

/// Revalidate payment `facts` on the caller's connection after deferred
/// effects, before commit: the draft and its parent expense must still
/// be exactly the proven tuple (including recomputed
/// `treasury_candidate`). Any drift fails with Conflict
/// `ATTACHMENT_FILE_READ_CHANGED`.
pub async fn require_expense_payment_attachment_read_current(
    connection: &mut PgConnection,
    actor: &WorkforceCommandActor,
    facts: &ExpensePaymentAttachmentReadFacts,
    now: TimestampMillis,
) -> Result<(), Error> {
    require_read(actor, now)?;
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
            let error =
                authorize_expense_payment_attachment_purpose(&reviewer(), purpose, NOW)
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
        assert!(expense_claim_attachment_eligible(&branch_colleague, &record));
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
        let facts = claim_facts(&owner(), &row());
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
        assert!(!claim_facts(&reviewer(), &row()).can_edit);
    }

    #[test]
    fn treasury_candidate_requires_independent_payer_at_payment_stage() {
        let mut expense = row();
        expense.status = "posted".into();
        expense.workflow_stage = "payment".into();
        let payer = actor("payer", &["expense.pay", "expense.read"]);
        assert!(expense_payment_treasury_candidate(&payer, &expense, &draft()));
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
        // Wrong stage, confirmed draft, or bound payment: not a candidate.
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
            &payer,
            &expense,
            &confirmed
        ));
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
}
