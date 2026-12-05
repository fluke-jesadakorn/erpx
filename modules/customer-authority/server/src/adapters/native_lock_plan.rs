//! Native-owned lock-plan registry for Customer Authority's caller-unit source
//! leases.
//!
//! The exact `LOCK TABLE` statements formerly embedded in TypeScript adapters
//! live in this owner's JSON contract. Rust binds the contract with
//! `include_str!`; the TypeScript bridge imports the same file and prepares the
//! selected statement for the caller's already-open unit, so the lock still
//! covers the caller's transaction. Unknown kinds fail closed and no
//! caller-supplied SQL is accepted.
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Native-owned lock-plan SQL contract.
pub const CA_LOCK_PLAN_SOURCES_JSON: &str =
    include_str!("customer-authority-lock-plan-sources.json");

/// Company package-grant source lease.
pub const CA_LOCK_COMPANY_PACKAGE_GRANTS: &str =
    "customer_authority_lock_company_package_grants";
/// Customer access binding/event/identity/read source lease.
pub const CA_LOCK_PORTAL_SOURCES: &str = "customer_authority_lock_portal_sources";
/// Customer portal support response/acknowledgement/closure source lease.
pub const CA_LOCK_PORTAL_SUPPORT_SOURCES: &str =
    "customer_authority_lock_portal_support_sources";
/// Command receipt/audit/outbox source lease for package obligations.
pub const CA_LOCK_COMMAND_LEDGER: &str = "customer_authority_lock_command_ledger";

/// Every registry kind in contract order.
pub const CA_LOCK_KINDS: [&str; 4] = [
    CA_LOCK_COMPANY_PACKAGE_GRANTS,
    CA_LOCK_PORTAL_SOURCES,
    CA_LOCK_PORTAL_SUPPORT_SOURCES,
    CA_LOCK_COMMAND_LEDGER,
];

static LOCKS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn locks() -> &'static BTreeMap<String, String> {
    LOCKS.get_or_init(|| {
        serde_json::from_str(CA_LOCK_PLAN_SOURCES_JSON)
            .expect("customer authority lock-plan SQL contract must be valid JSON")
    })
}

/// Resolve one allow-listed lock kind to its exact owner statement.
pub fn lock_plan_sql(kind: &str) -> Option<&'static str> {
    locks().get(kind).map(String::as_str)
}

/// Positional bind count of one allow-listed lock kind.
pub fn lock_plan_bind_count(kind: &str) -> Option<usize> {
    lock_plan_sql(kind).map(|sql| sql.matches('?').count())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn digest(value: &str) -> String {
        format!("{:x}", Sha256::digest(value.as_bytes()))
    }

    #[test]
    fn lock_contract_is_exact_bounded_and_lock_only() {
        assert_eq!(
            digest(CA_LOCK_PLAN_SOURCES_JSON),
            "7418752d78015a4e330e13fc6fa2919d176545288fd7b095b2fb33675f5cd4d2"
        );
        let locks = locks();
        assert_eq!(locks.len(), CA_LOCK_KINDS.len());
        for kind in CA_LOCK_KINDS {
            let sql = lock_plan_sql(kind).unwrap_or_else(|| panic!("{kind}"));
            assert!(sql.starts_with("LOCK TABLE "), "{kind}:{sql}");
            assert!(!sql.contains("INSERT INTO"), "{kind}");
            assert!(!sql.contains("DELETE FROM"), "{kind}");
            assert!(!sql.contains("UPDATE "), "{kind}");
            assert!(!sql.contains("FOR UPDATE"), "{kind}");
            assert_eq!(lock_plan_bind_count(kind), Some(0), "{kind}");
        }
        assert_eq!(
            lock_plan_sql(CA_LOCK_COMPANY_PACKAGE_GRANTS),
            Some("LOCK TABLE company_package_grants IN SHARE ROW EXCLUSIVE MODE")
        );
        assert_eq!(
            lock_plan_sql(CA_LOCK_PORTAL_SOURCES),
            Some("LOCK TABLE customer_access_bindings,customer_access_events,customer_access_identities,customer_access_reads IN SHARE ROW EXCLUSIVE MODE")
        );
        assert_eq!(
            lock_plan_sql(CA_LOCK_PORTAL_SUPPORT_SOURCES),
            Some("LOCK TABLE customer_portal_support_responses,customer_portal_support_acknowledgements,customer_portal_support_closures IN SHARE ROW EXCLUSIVE MODE")
        );
        assert_eq!(
            lock_plan_sql(CA_LOCK_COMMAND_LEDGER),
            Some("LOCK TABLE command_receipts,audit_events,outbox_events IN SHARE MODE")
        );
        assert!(lock_plan_sql("customer_authority_lock_unknown").is_none());
    }

    #[test]
    fn typescript_bridge_uses_registry_kinds_without_lock_sql() {
        let bridge = include_str!("native-lock-plan.ts");
        for kind in CA_LOCK_KINDS {
            assert!(bridge.contains(kind), "{kind}");
        }
        assert!(!bridge.contains("LOCK TABLE"));
        assert!(!bridge.contains("database.prepare"));
    }
}
