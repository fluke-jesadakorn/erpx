//! Native-owned Workflow fixed assertion-condition SQL contract.
//!
//! The retired Workflow TypeScript guard built its `override-independent`
//! assertion condition from a fixed template; the condition is owner SQL, not
//! caller input. Its exact bytes live in this owner's JSON contract, are bound
//! into Rust with `include_str!`, and are consumed by the guard through the
//! native assertion-plan transport, where the wave3 planner embeds the
//! condition into its `CASE WHEN` template. No TypeScript SQL template remains
//! for this condition.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Native-owned Workflow fixed assertion-condition SQL contract.
pub const WORKFLOW_ASSERTION_CONDITIONS_JSON: &str =
    include_str!("native-workflow-assertion-conditions.json");

/// Every fixed condition, keyed exactly as the TypeScript contract import
/// reads it. Each key is a closed discriminator, never caller-supplied SQL.
pub fn assertion_conditions() -> &'static BTreeMap<String, String> {
    static CONDITIONS: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    CONDITIONS.get_or_init(|| {
        serde_json::from_str(WORKFLOW_ASSERTION_CONDITIONS_JSON)
            .expect("workflow native assertion-condition SQL contract must be valid JSON")
    })
}

/// One fixed condition, or `None` for an unknown key.
pub fn assertion_condition(key: &str) -> Option<&'static str> {
    assertion_conditions().get(key).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn digest(value: &str) -> String {
        format!("{:x}", Sha256::digest(value.as_bytes()))
    }

    /// Byte oracle captured from the retired TypeScript guard template before
    /// the native assertion-condition contract moved it into this owner file.
    #[test]
    fn contract_is_byte_exact_to_the_retired_typescript_tokens() {
        let expected = [(
            "overrideIndependent",
            "fff7b1f0a451b59c51edf63cac7f2aaab30b05d7536d803aa455f7146828a3d0",
            234,
            11,
        )];
        assert_eq!(assertion_conditions().len(), expected.len());
        for (key, hash, len, binds) in expected {
            let sql = assertion_condition(key).unwrap_or_else(|| panic!("missing condition {key}"));
            assert_eq!(sql.len(), len, "{key} length");
            assert_eq!(digest(sql), hash, "{key} digest");
            assert_eq!(sql.matches('?').count(), binds, "{key} binds");
        }
        assert!(assertion_condition("unknown").is_none());
    }

    /// Conditions stay embeddable in the wave3 `CASE WHEN` template: no
    /// separator or comment tokens, no statement verbs, and the closed
    /// same-person/approved-step predicates the guard was retired with.
    #[test]
    fn contract_is_embeddable_and_carries_no_statement_shape() {
        for (key, sql) in assertion_conditions() {
            for forbidden in [
                ";",
                "--",
                "/*",
                "*/",
                "INSERT INTO",
                "DELETE FROM",
                "UPDATE ",
                "LOCK TABLE",
            ] {
                assert!(!sql.contains(forbidden), "{key} contains {forbidden}");
            }
            assert!(sql.len() <= 32768, "{key} exceeds the planner bound");
        }
        let condition =
            assertion_condition("overrideIndependent").expect("override-independent condition");
        assert!(condition.starts_with("NOT iam_same_person(?, ?, ?) AND "));
        assert!(condition.contains("(?::text IS NULL OR NOT iam_same_person(?, ?, ?))"));
        assert!(condition.contains(
            "NOT EXISTS(SELECT 1 FROM approval_steps s WHERE s.instance_id=? AND s.ordinal<?"
        ));
        assert!(condition.ends_with("AND iam_same_person(s.approver_user_id,?,?))"));
    }
}
