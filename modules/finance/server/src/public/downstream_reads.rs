//! Owner-local signed reads for the nested Finance payments list and
//! financial statements. Composition mounts these on the caller's authorised
//! Holding transaction; the finance crate executes its existing read plans.
pub use crate::adapters::downstream_reads::{
    BalanceSheet, PaymentsListQuery, ProfitAndLoss, ReadFacts, ReportDates, Statements,
    StatementsQuery, lock_downstream_read_sources, payments_list_authorized, read_payments_list,
    read_statements, statements_authorized,
};
