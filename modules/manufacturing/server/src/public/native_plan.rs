//! Native-owned caller-unit fixed-write plans for Manufacturing.
//!
//! The exact attachment record version-step statements formerly embedded in
//! Manufacturing TypeScript adapters live in one owner JSON contract. Rust
//! binds the contract with `include_str!`; the TypeScript bridge imports the
//! same file and prepares the selected statement on the caller's already-open
//! unit, so bind order and transaction scope are unchanged. Unknown kinds fail
//! closed and no caller SQL is accepted.

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Owner caller-unit plan contract shared byte-for-byte with
/// `manufacturing-caller-unit-plans.json`.
pub const MANUFACTURING_CALLER_UNIT_PLANS_JSON: &str =
    include_str!("../adapters/manufacturing-caller-unit-plans.json");

#[derive(serde::Deserialize)]
struct Plans {
    write: BTreeMap<String, String>,
}

static PLANS: OnceLock<Plans> = OnceLock::new();

fn plans() -> &'static Plans {
    PLANS.get_or_init(|| {
        serde_json::from_str(MANUFACTURING_CALLER_UNIT_PLANS_JSON)
            .expect("manufacturing caller-unit plan contract must be valid JSON")
    })
}

/// Resolve one allow-listed fixed-write kind to its exact owner statement.
pub fn write_plan(kind: &str) -> Option<&'static str> {
    plans().write.get(kind).map(String::as_str)
}

/// Positional bind count of one allow-listed fixed-write kind.
pub fn write_bind_count(kind: &str) -> Option<usize> {
    write_plan(kind).map(|sql| sql.matches('?').count())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract_is_closed_bounded_and_fixed_write_only() {
        let plans = plans();
        assert_eq!(plans.write.len(), 2);
        for (kind, sql) in &plans.write {
            assert!(kind.starts_with("manufacturing_write_"), "{kind}");
            assert!(sql.starts_with("UPDATE manufacturing_"), "{kind}:{sql}");
            assert!(sql.ends_with(" WHERE id=? AND version=?"), "{kind}:{sql}");
            assert!(!sql.contains(';'), "{kind}");
            assert_eq!(write_bind_count(kind), Some(3), "{kind}");
        }
        assert_eq!(
            write_plan("manufacturing_write_order_version_step"),
            Some(
                "UPDATE manufacturing_orders SET version=version+1,updated_at=? WHERE id=? AND version=?"
            )
        );
        assert_eq!(
            write_plan("manufacturing_write_specification_version_step"),
            Some(
                "UPDATE manufacturing_specifications SET version=version+1,updated_at=? WHERE id=? AND version=?"
            )
        );
        assert_eq!(write_plan("manufacturing_write_bogus"), None);
        assert_eq!(write_bind_count("manufacturing_write_bogus"), None);
    }
}
