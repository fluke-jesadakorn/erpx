//! Owner-owned command-assertion conditions for People Payroll.
//!
//! A guard is a boolean SELECT condition, never a business write. The axum
//! route wraps the fixed condition in the transaction-local
//! `command_assertions` INSERT and returns it for the caller to execute on its
//! already-open unit. No SQL is accepted from the wire.

/// A fixed assertion condition and its exact positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeGuardStatement {
    pub kind: &'static str,
    pub condition: &'static str,
    pub bind_count: usize,
}

pub const PP_GUARD_CONTRACTOR_BATCH_UNIQUE: &str = "pp_guard_contractor_batch_unique";
pub const PP_GUARD_BATCH_RETRY_VERSION: &str = "pp_guard_batch_retry_version";
pub const PP_GUARD_BATCH_RETRY_ITEMS: &str = "pp_guard_batch_retry_items";
pub const PP_GUARD_BATCH_EXPORT_ITEM: &str = "pp_guard_batch_export_item";
pub const PP_GUARD_BATCH_EXPORT_VERSION: &str = "pp_guard_batch_export_version";
pub const PP_GUARD_BATCH_EXPORT_ITEMS: &str = "pp_guard_batch_export_items";
pub const PP_GUARD_POSTED_PAYROLL_SOURCE: &str = "pp_guard_posted_payroll_source";
pub const PP_GUARD_BATCH_PAYMENT_VERSION: &str = "pp_guard_batch_payment_version";

const GUARDS: &[NativeGuardStatement] = &[
    NativeGuardStatement {
        kind: PP_GUARD_CONTRACTOR_BATCH_UNIQUE,
        condition: "NOT EXISTS(SELECT 1 FROM hr_payment_batches WHERE company_id=? AND source_type='contractor' AND source_id=? AND status<>'cancelled' AND id<>?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_RETRY_VERSION,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batches WHERE id=? AND company_id=? AND source_type='payroll' AND status='partially_settled' AND version=?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_RETRY_ITEMS,
        condition: "NOT EXISTS(SELECT 1 FROM hr_payment_batch_items WHERE batch_id=? AND status='failed')",
        bind_count: 1,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_EXPORT_ITEM,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batch_items b JOIN hr_payroll_items p ON p.run_id=? AND p.id=? WHERE b.id=? AND b.batch_id=? AND b.status=? AND b.reference=? AND b.person_id=? AND b.payee_name=? AND b.amount_minor=? AND b.currency=? AND p.status='posted' AND p.net_minor=? AND p.currency=? AND p.input_snapshot_json=?)",
        bind_count: 13,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_EXPORT_VERSION,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batches WHERE id=? AND company_id=? AND status='approved' AND version=?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_EXPORT_ITEMS,
        condition: "(SELECT COUNT(*) FROM hr_payment_batch_items WHERE batch_id=? AND status=?)=?",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_POSTED_PAYROLL_SOURCE,
        condition: "EXISTS(SELECT 1 FROM hr_payroll_runs WHERE id=? AND company_id=? AND status='posted')",
        bind_count: 2,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_PAYMENT_VERSION,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batches WHERE id=? AND company_id=? AND version=? AND status=?)",
        bind_count: 4,
    },
];

pub fn guard_statement(kind: &str) -> Option<&'static NativeGuardStatement> {
    GUARDS.iter().find(|guard| guard.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_are_bounded_select_conditions_only() {
        assert_eq!(GUARDS.len(), 8);
        for guard in GUARDS {
            let upper = guard.condition.to_ascii_uppercase();
            assert!(upper.starts_with("EXISTS(") || upper.starts_with("NOT EXISTS(") || upper.starts_with("(SELECT"));
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("UPDATE"));
            assert!(!upper.contains("DELETE"));
            assert!(!upper.contains("FOR UPDATE"));
            assert!(!upper.contains("FOR SHARE"));
            assert_eq!(guard.condition.matches('?').count(), guard.bind_count);
            assert_eq!(guard_statement(guard.kind).map(|item| item.kind), Some(guard.kind));
        }
        assert!(guard_statement("not_a_guard").is_none());
    }
}
