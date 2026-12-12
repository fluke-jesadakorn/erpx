//! Owner-owned caller-unit lock plans for CRM. The axum `lock-plan` route
//! returns the fixed statement; the caller executes it on its already-open
//! unit, so the lock and every scoped lease stay in the caller's transaction.
//! No SQL is accepted from the wire.

/// A fixed lock statement and its exact positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeLockStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

/// Native successor of the CRM purchase source lock.
pub const CRM_LOCK_PURCHASE_SOURCES: &str = "crm_lock_purchase_sources";
/// Native successor of the Marketing CRM package-obligation source lock.
pub const CRM_LOCK_MARKETING_PACKAGE_OBLIGATIONS: &str =
    "crm_lock_marketing_package_obligations";
/// Native successor of the Sales CRM package-obligation source lock.
pub const CRM_LOCK_SALES_PACKAGE_OBLIGATIONS: &str = "crm_lock_sales_package_obligations";

const LOCKS: &[NativeLockStatement] = &[
    NativeLockStatement {
        kind: CRM_LOCK_PURCHASE_SOURCES,
        sql: "LOCK TABLE crm_accounts,crm_contacts,crm_guest_links,crm_guest_sharing_events,crm_leads,crm_opportunities,crm_case_events,crm_lead_activities,crm_lead_activity_events IN SHARE ROW EXCLUSIVE MODE",
        bind_count: 0,
    },
    NativeLockStatement {
        kind: CRM_LOCK_MARKETING_PACKAGE_OBLIGATIONS,
        sql: "LOCK TABLE crm_accounts,crm_contacts,crm_guest_links,crm_leads,crm_opportunities,crm_case_events IN SHARE MODE",
        bind_count: 0,
    },
    NativeLockStatement {
        kind: CRM_LOCK_SALES_PACKAGE_OBLIGATIONS,
        sql: "LOCK TABLE crm_accounts,crm_contacts,crm_guest_links,crm_guest_sharing_events,crm_leads,crm_opportunities,crm_case_events,crm_lead_activities,crm_lead_activity_events IN SHARE MODE",
        bind_count: 0,
    },
];

/// Resolve an owner lock kind. `None` for every unregistered discriminator.
pub fn lock_statement(kind: &str) -> Option<&'static NativeLockStatement> {
    LOCKS.iter().find(|lock| lock.kind == kind)
}

/// Whether a discriminator is an owner lock kind.
pub fn is_lock(kind: &str) -> bool {
    lock_statement(kind).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_plans_are_fixed_bounded_statements() {
        let mut kinds = std::collections::BTreeSet::new();
        for lock in LOCKS {
            assert!(kinds.insert(lock.kind), "{}", lock.kind);
            assert!(lock.sql.starts_with("LOCK TABLE "), "{}", lock.kind);
            assert_eq!(lock.sql.matches('?').count(), lock.bind_count, "{}", lock.kind);
            assert_eq!(lock_statement(lock.kind).map(|item| item.kind), Some(lock.kind));
            assert!(is_lock(lock.kind));
        }
        assert!(lock_statement("crm_lock_unknown").is_none());
    }
}
