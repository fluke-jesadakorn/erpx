//! Owner-local purchased-read wrapper prep for expense reads
//! (`withExpensePurchasedRead` port): pure gate/presentation/legacy
//! trigger cores plus the PG read composition helper in retained
//! TS order (history purchase check → authority capture → caller
//! read → deferred flush → authority recheck → history recheck).
//! The flush and the workflow legacy-approval initialization write
//! stay composition-bound through [`ExpensePurchasedReadPorts`]
//! (fail-loud defaults); transaction ownership and unit nesting
//! stay composition-side.
pub use crate::adapters::expense_purchased_read::{
    EXPENSE_PURCHASE_CAPABILITY, ExpensePresentationFlags, ExpensePurchasedReadPorts,
    expense_is_legacy, expense_legacy_ids, expense_purchased_history_gate,
    expense_presentation_flags, initialize_legacy_approval_for_get,
    ExpensePurchasedReadRun, initialize_legacy_approvals_for_list, legacy_init_ids_for_list,
    legacy_init_needed_for_get,
    with_expense_purchased_read_pg,
};

/// Contract version of this owner-local port.
pub const CONTRACT_VERSION: &str = "people-payroll.expense-purchased-read.v1";
