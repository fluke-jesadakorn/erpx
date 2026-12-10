//! People-owned `expense_claim` / `expense_payment` attachment-read
//! authorization facade for the Files content authority.
//!
//! `authorize_expense_claim_attachment_read` proves, on the caller's
//! connection, the retained `expenseOwner` read outcome (native expense
//! visibility plus `canEdit` facts); `authorize_expense_payment_attachment_read`
//! proves the retained `paymentDraft` read outcome (draft plus visible
//! parent expense). Both `require_*_current` guards revalidate the exact
//! proven tuple after deferred effects. Fresh assignment authority,
//! purchased-capability gates and the Treasury payer roster remain
//! composition duties (see the adapter).
pub use crate::adapters::expense_attachment_read::{
    CLAIM_PURPOSES, CLAIM_TARGET_TYPE, CONTRACT_VERSION, ExpenseClaimAttachmentReadFacts,
    ExpensePaymentAttachmentReadFacts, PAYMENT_PURPOSES, PAYMENT_TARGET_TYPE,
    authorize_expense_claim_attachment_purpose, authorize_expense_claim_attachment_read,
    authorize_expense_payment_attachment_purpose, authorize_expense_payment_attachment_read,
    expense_claim_attachment_eligible, expense_claim_can_edit, expense_payment_treasury_candidate,
    is_registered_claim_purpose, is_registered_payment_purpose, registered_claim_component_kind,
    registered_payment_component_kind, require_expense_claim_attachment_read_current,
    require_expense_payment_attachment_read_current,
};
