//! Native-owned Workflow fixed-read and source-lock SQL contract.
//!
//! The retired Workflow TypeScript statement generators for the approval-step
//! point reads, the command-receipt point reads and the Work settlement source
//! locks were fixed owner SQL, never caller-supplied statements. Their exact
//! bytes live in this owner's JSON contract, are bound into Rust with
//! `include_str!`, and are read by every TypeScript consumer through the
//! native-plan transport. Every statement still prepares, binds and executes in
//! its original caller unit; no owner TypeScript SQL literal remains for these
//! sources.
#![allow(dead_code)]

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Native-owned Workflow fixed-read and source-lock SQL contract.
pub const WORKFLOW_READ_SOURCES_JSON: &str = include_str!("native-workflow-read-sources.json");

/// Every fixed statement, keyed exactly as the TypeScript contract import reads it.
pub fn read_sources() -> &'static BTreeMap<String, String> {
    static SOURCES: OnceLock<BTreeMap<String, String>> = OnceLock::new();
    SOURCES.get_or_init(|| {
        serde_json::from_str(WORKFLOW_READ_SOURCES_JSON)
            .expect("workflow native read-source SQL contract must be valid JSON")
    })
}

/// One fixed statement, or `None` for an unknown key. The key is a closed
/// discriminator, never caller-supplied SQL.
pub fn read_source(key: &str) -> Option<&'static str> {
    read_sources().get(key).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn digest(value: &str) -> String {
        format!("{:x}", Sha256::digest(value.as_bytes()))
    }

    /// Byte oracles captured from the retired TypeScript literals before the
    /// native read-source contract moved them into this owner file.
    #[test]
    fn contract_is_byte_exact_to_the_retired_typescript_tokens() {
        let expected = [
            (
                "approvalStepsByInstance",
                "0f8d3ba9d9decb60d659b143be773bb571cb370ce8d70528e00cef770c8228ec",
                65,
                1,
            ),
            (
                "approvalStepByOrdinal",
                "486aaec0293b28eb016fb3a8901ba98c001005bfb64ad76d8e195aa3b4297d1c",
                62,
                2,
            ),
            (
                "approvalStepApproverByOrdinal",
                "79304a2a36a5065f6ddcc8776269d468a556948fe1043efe16e69d62ee112204",
                77,
                2,
            ),
            (
                "commandReceiptRecordId",
                "0e7e6c5065d1d28e17c03cd1e9edab76092d289055070b2b33c77486b551d9ae",
                57,
                1,
            ),
            (
                "commandReceiptResultByOperation",
                "0e4a5b48edecbf8f4932f9830118a103e45a0df526395008decdb1077a45fb99",
                75,
                2,
            ),
            (
                "commandReceiptOperation",
                "d437f3aff79884037e61a7577ae952cbe4a77a33feea70fa7fc8fdb1b8e7f031",
                57,
                1,
            ),
            (
                "workSettlementReadLock",
                "6d3a2eb345ce16fa591bca9805f8ac59228efb4be4dc3ecd9a9b3cadbcedbd72",
                91,
                0,
            ),
            (
                "workTaskSourceLock",
                "e36f685f5b439adcdcd6e6568ff5aa809ef2e6585a3b8544337bf23d9eea3855",
                91,
                0,
            ),
        ];
        assert_eq!(read_sources().len(), expected.len());
        for (key, hash, len, binds) in expected {
            let sql = read_source(key).unwrap_or_else(|| panic!("missing source {key}"));
            assert_eq!(sql.len(), len, "{key} length");
            assert_eq!(digest(sql), hash, "{key} digest");
            assert_eq!(sql.matches('?').count(), binds, "{key} binds");
        }
        assert!(read_source("unknown").is_none());
    }

    /// Reads stay SELECT-only; locks stay LOCK TABLE; no statement carries a
    /// separator, a write verb or a row-locking clause.
    #[test]
    fn contract_is_read_or_lock_shape() {
        for (key, sql) in read_sources() {
            let upper = sql.to_ascii_uppercase();
            for forbidden in [
                "INSERT INTO",
                "DELETE FROM",
                "UPDATE ",
                "RETURNING",
                "FOR UPDATE",
                "FOR SHARE",
                "PG_ADVISORY",
                ";",
            ] {
                assert!(!upper.contains(forbidden), "{key} contains {forbidden}");
            }
            if sql.starts_with("LOCK TABLE ") {
                continue;
            }
            assert!(sql.starts_with("SELECT "), "{key} is not a SELECT read");
        }
        assert_eq!(
            read_source("workSettlementReadLock"),
            Some(
                "LOCK TABLE approval_instances,approval_steps,approval_decisions,outbox_events IN SHARE MODE"
            ),
        );
        assert_eq!(
            read_source("workTaskSourceLock"),
            Some(
                "LOCK TABLE approval_instances,approval_steps,approval_decisions IN SHARE ROW EXCLUSIVE MODE"
            ),
        );
    }
}
