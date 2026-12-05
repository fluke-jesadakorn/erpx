//! Owner-owned caller-unit lock statements for Sales.
//!
//! A lock kind is a fixed `LOCK TABLE` statement planned by the owner and
//! executed by the caller on its already-open unit, so lock order, transaction
//! scope and result shape stay caller-owned. No SQL is accepted from the wire
//! and no lock is opened on a server transaction.

/// A fixed lock statement and its exact positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeLockStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

pub const SALES_LOCK_PACKAGE_OBLIGATIONS: &str = "sales_lock_package_obligations";
const SQL_SALES_LOCK_PACKAGE_OBLIGATIONS: &str = "LOCK TABLE sales_price_lists,sales_price_list_items,customer_followups,customer_followup_events,customer_contact_notes,customer_contact_note_history,commerce_customer_notifications,commerce_customer_notification_settings,sales_notification_execution_authorizations,sales_notification_execution_attempts,sales_notification_reconciliations,command_receipts,audit_events IN SHARE MODE";
const LOCK_SALES_LOCK_PACKAGE_OBLIGATIONS: NativeLockStatement = NativeLockStatement {
    kind: SALES_LOCK_PACKAGE_OBLIGATIONS,
    sql: SQL_SALES_LOCK_PACKAGE_OBLIGATIONS,
    bind_count: 0,
};

const LOCKS: &[NativeLockStatement] = &[LOCK_SALES_LOCK_PACKAGE_OBLIGATIONS];

/// Resolve an owner lock kind. `None` for every unregistered discriminator.
pub fn lock_statement(kind: &str) -> Option<&'static NativeLockStatement> {
    LOCKS.iter().find(|statement| statement.kind == kind)
}

/// Whether a discriminator is an owner lock kind (never a read or guard kind).
pub fn is_lock(kind: &str) -> bool {
    lock_statement(kind).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_lock_is_a_fixed_zero_bind_table_lock() {
        let lock = lock_statement(SALES_LOCK_PACKAGE_OBLIGATIONS).expect("lock kind");
        assert_eq!(lock.kind, "sales_lock_package_obligations");
        assert_eq!(lock.bind_count, 0);
        assert_eq!(lock.sql.matches('?').count(), 0);
        assert!(lock.sql.starts_with("LOCK TABLE "));
        assert!(lock.sql.ends_with(" IN SHARE MODE"));
        assert!(lock.sql.contains("sales_notification_reconciliations"));
        assert!(lock.sql.contains("audit_events"));
        assert!(!lock.sql.contains("INSERT"));
        assert!(!lock.sql.contains("DELETE"));
        assert!(is_lock(SALES_LOCK_PACKAGE_OBLIGATIONS));
        assert!(!is_lock("sales_rd_notification_settings"));
        assert!(lock_statement("sales_lock_unknown").is_none());
    }
}
