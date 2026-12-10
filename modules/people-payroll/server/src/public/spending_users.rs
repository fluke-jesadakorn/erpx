//! Owner-local `spendingUsers` read for Workflow spending routes.
//!
//! Composition binds `spending_users` against the invoice/expense
//! definitions branches that call the retained `spendingUsers`
//! (strict spending-policy snapshots).
pub use crate::adapters::spending_users::{
    RosterPerson, RosterPosition, SpendingScope, SpendingUserFact, filter_spending_users,
    reporting_issues, roster_facts, spending_users, today_of,
};
