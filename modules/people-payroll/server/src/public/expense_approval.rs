//! Full-parity owner-local expense approval port (see the adapter
//! module docs for provenance and the precise remaining flow
//! narrowing).
//!
//! Binding: composition constructs [`PgExpenseApprovalFull`] with
//! an [`ExpenseFlowPort`] adapter over the workflow
//! `PgExpenseFlowResolver` (its `ExpenseFlowFactsPort` surface is
//! implemented from the landed people-payroll route/pool fns) and
//! the files attachment-feature verdict, then passes it to
//! `read_expense_work_rows`. [`NarrowExpenseFlow`] retains the
//! previous narrow step read for fallback/tests.

pub use crate::adapters::expense_approval::{
    CONTRACT_VERSION, ExpenseFlowPort, NarrowExpenseFlow, PgExpenseApprovalFull,
    has_workflow_permission, policy_step, workflow_role_for_step,
};
