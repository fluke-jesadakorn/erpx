//! Native-owned Legal read contracts.
//!
//! The package-obligation statement and the fixed portal/service reads lived in
//! TypeScript. The SQL now lives in this owner's JSON contracts, bound into Rust
//! with `include_str!` and imported by the TypeScript adapter as its native
//! contract source. No statement token remains in TypeScript. The caller still
//! prepares the returned statement on its own open unit, so every read keeps
//! observing uncommitted effects under the same caller transaction and locks as
//! the retired literal.
use erpx_platform_shared_server::public::BusinessError;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Allow-listed package-obligation read kind.
pub const RD_PACKAGE_OBLIGATIONS: &str = "legal_package_obligations";

/// Native-owned SQL contract for the retained package-obligation read.
pub const PACKAGE_OBLIGATION_SOURCES_JSON: &str =
    include_str!("package-obligation-plan-sources.json");

/// Exact opening of the retired statement. The caller binds
/// `[companyId, now]` and rejects any other plan.
pub const PACKAGE_OBLIGATION_PREFIX: &str =
    "WITH scope AS(SELECT ?::text company_id,?::bigint now_ms)";

#[derive(serde::Deserialize)]
struct PackageObligationSources {
    sql: String,
}

static PACKAGE_OBLIGATIONS: OnceLock<PackageObligationSources> = OnceLock::new();

fn package_obligations() -> &'static PackageObligationSources {
    PACKAGE_OBLIGATIONS.get_or_init(|| {
        serde_json::from_str(PACKAGE_OBLIGATION_SOURCES_JSON)
            .expect("legal package-obligation SQL contract must be valid JSON")
    })
}

/// Exact owner statement for the package-obligation read.
pub fn package_obligation_plan_sql() -> &'static str {
    &package_obligations().sql
}

/// Native-owned fixed Legal read contract. Each kind is one complete read-only
/// statement; TypeScript selects the kind and executes the statement on the
/// caller's already-open unit.
pub const LEGAL_READ_PLAN_SOURCES_JSON: &str = include_str!("legal-read-plan-sources.json");

/// Allow-listed fixed Legal read kind ids.
pub const LEGAL_RD_PORTAL_DOCUMENT_SUMMARY: &str = "legal_rd_portal_document_summary";
pub const LEGAL_RD_PORTAL_COMMENTS: &str = "legal_rd_portal_comments";
pub const LEGAL_RD_PORTAL_ENVELOPES: &str = "legal_rd_portal_envelopes";
pub const LEGAL_RD_PORTAL_BILLING: &str = "legal_rd_portal_billing";
pub const LEGAL_RD_PORTAL_DOCUMENT: &str = "legal_rd_portal_document";
pub const LEGAL_RD_PORTAL_RECEIPT: &str = "legal_rd_portal_receipt";
pub const LEGAL_RD_PORTAL_ENABLED: &str = "legal_rd_portal_enabled";
pub const LEGAL_RD_PORTAL_ACTIONABLE_ENVELOPE: &str = "legal_rd_portal_actionable_envelope";
pub const LEGAL_RD_PORTAL_UPLOAD_RECEIPT: &str = "legal_rd_portal_upload_receipt";
pub const LEGAL_RD_PORTAL_ITEM: &str = "legal_rd_portal_item";
pub const LEGAL_RD_PORTAL_RETENTION_FROZEN: &str = "legal_rd_portal_retention_frozen";
pub const LEGAL_RD_SERVICE_DOCUMENTS: &str = "legal_rd_service_documents";
pub const LEGAL_RD_SERVICE_EVENTS: &str = "legal_rd_service_events";
pub const LEGAL_RD_SERVICE_MEMBERS: &str = "legal_rd_service_members";
pub const LEGAL_RD_SERVICE_COMMENTS: &str = "legal_rd_service_comments";
pub const LEGAL_RD_SERVICE_ENVELOPES: &str = "legal_rd_service_envelopes";
pub const LEGAL_RD_SERVICE_SIGNERS: &str = "legal_rd_service_signers";
pub const LEGAL_RD_SERVICE_SHARES: &str = "legal_rd_service_shares";
pub const LEGAL_RD_LAW_INSPECTION_OCR: &str = "legal_rd_law_inspection_ocr";
pub const LEGAL_RD_LAW_SOURCE_ACTIVE: &str = "legal_rd_law_source_active";
pub const LEGAL_RD_LAW_SOURCE_CHECK_PENDING: &str = "legal_rd_law_source_check_pending";
pub const LEGAL_RD_LAW_REVISION_APPROVED: &str = "legal_rd_law_revision_approved";
pub const LEGAL_RD_LAW_APPLICABILITY_POINT: &str = "legal_rd_law_applicability_point";
pub const LEGAL_RD_OPS_DOCUMENTS: &str = "legal_rd_ops_documents";
pub const LEGAL_RD_OPS_EVENTS: &str = "legal_rd_ops_events";
pub const LEGAL_RD_OPS_ACCESSES: &str = "legal_rd_ops_accesses";
pub const LEGAL_RD_OPS_RETENTION: &str = "legal_rd_ops_retention";
pub const LEGAL_RD_NEXT_DOCUMENT_VERSION: &str = "legal_rd_next_document_version";
pub const LEGAL_RD_APPROVED_VERSION: &str = "legal_rd_approved_version";
pub const LEGAL_RD_DOCUMENT: &str = "legal_rd_document";
pub const LEGAL_RD_DOCUMENT_DISPOSED: &str = "legal_rd_document_disposed";
pub const LEGAL_RD_DOCUMENT_DESTROYING: &str = "legal_rd_document_destroying";
pub const LEGAL_RD_ITEM_IMAGE: &str = "legal_rd_item_image";
pub const LEGAL_RD_SETTINGS_ENABLED: &str = "legal_rd_settings_enabled";
pub const LEGAL_RD_SERVICE_SUBMISSIONS: &str = "legal_rd_service_submissions";

/// Every fixed read kind in contract order.
pub const LEGAL_RD_KINDS: [&str; 35] = [
    LEGAL_RD_PORTAL_DOCUMENT_SUMMARY,
    LEGAL_RD_PORTAL_COMMENTS,
    LEGAL_RD_PORTAL_ENVELOPES,
    LEGAL_RD_PORTAL_BILLING,
    LEGAL_RD_PORTAL_DOCUMENT,
    LEGAL_RD_PORTAL_RECEIPT,
    LEGAL_RD_PORTAL_ENABLED,
    LEGAL_RD_PORTAL_ACTIONABLE_ENVELOPE,
    LEGAL_RD_PORTAL_UPLOAD_RECEIPT,
    LEGAL_RD_PORTAL_ITEM,
    LEGAL_RD_PORTAL_RETENTION_FROZEN,
    LEGAL_RD_SERVICE_DOCUMENTS,
    LEGAL_RD_SERVICE_EVENTS,
    LEGAL_RD_SERVICE_MEMBERS,
    LEGAL_RD_SERVICE_COMMENTS,
    LEGAL_RD_SERVICE_ENVELOPES,
    LEGAL_RD_SERVICE_SIGNERS,
    LEGAL_RD_SERVICE_SHARES,
    LEGAL_RD_LAW_INSPECTION_OCR,
    LEGAL_RD_LAW_SOURCE_ACTIVE,
    LEGAL_RD_LAW_SOURCE_CHECK_PENDING,
    LEGAL_RD_LAW_REVISION_APPROVED,
    LEGAL_RD_LAW_APPLICABILITY_POINT,
    LEGAL_RD_OPS_DOCUMENTS,
    LEGAL_RD_OPS_EVENTS,
    LEGAL_RD_OPS_ACCESSES,
    LEGAL_RD_OPS_RETENTION,
    LEGAL_RD_NEXT_DOCUMENT_VERSION,
    LEGAL_RD_APPROVED_VERSION,
    LEGAL_RD_DOCUMENT,
    LEGAL_RD_DOCUMENT_DISPOSED,
    LEGAL_RD_DOCUMENT_DESTROYING,
    LEGAL_RD_ITEM_IMAGE,
    LEGAL_RD_SETTINGS_ENABLED,
    LEGAL_RD_SERVICE_SUBMISSIONS,
];

static LEGAL_READS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn legal_reads() -> &'static BTreeMap<String, String> {
    LEGAL_READS.get_or_init(|| {
        serde_json::from_str(LEGAL_READ_PLAN_SOURCES_JSON)
            .expect("legal read-plan SQL contract must be valid JSON")
    })
}

/// Exact owner statement for one allow-listed fixed read kind.
pub fn legal_read_plan_sql(kind: &str) -> Option<&'static str> {
    legal_reads().get(kind).map(String::as_str)
}

/// Positional bind count of one allow-listed fixed read kind.
pub fn legal_read_plan_bind_count(kind: &str) -> Option<usize> {
    legal_read_plan_sql(kind).map(|sql| sql.matches('?').count())
}

/// Native-owned caller-unit guard condition contract. Each kind is one exact
/// assertion condition handed to the Workflow assertion writer, which records
/// the audit row and executes the condition on the caller's open unit.
pub const LEGAL_GUARD_PLAN_SOURCES_JSON: &str = include_str!("legal-guard-plan-sources.json");

pub const LEGAL_GUARD_LAW_SOURCE_CURRENT: &str = "legal_guard_law_source_current";
pub const LEGAL_GUARD_LAW_SOURCE_CHECK_CURRENT: &str = "legal_guard_law_source_check_current";

/// Every fixed guard kind in contract order.
pub const LEGAL_GUARD_KINDS: [&str; 2] = [
    LEGAL_GUARD_LAW_SOURCE_CURRENT,
    LEGAL_GUARD_LAW_SOURCE_CHECK_CURRENT,
];

static LEGAL_GUARDS: OnceLock<BTreeMap<String, String>> = OnceLock::new();

fn legal_guards() -> &'static BTreeMap<String, String> {
    LEGAL_GUARDS.get_or_init(|| {
        serde_json::from_str(LEGAL_GUARD_PLAN_SOURCES_JSON)
            .expect("legal guard-plan SQL contract must be valid JSON")
    })
}

/// Exact owner condition for one allow-listed caller-unit guard kind.
pub fn legal_guard_plan_sql(kind: &str) -> Option<&'static str> {
    legal_guards().get(kind).map(String::as_str)
}

fn valid_read_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(value) => !value.is_empty() && value.len() <= 200,
        Value::Number(value) => value.as_i64().is_some_and(|value| value >= 0),
        _ => false,
    }
}

/// One planned owner read. `sql` is the exact statement the retired TypeScript
/// literal bound and `values` is the positional payload in bind order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LegalReadStatement {
    pub sql: String,
    pub values: Vec<Value>,
}

fn invalid() -> BusinessError {
    BusinessError::invalid(
        "LEGAL_READ_PLAN_INVALID",
        "Use one bounded native Legal read plan.",
    )
}

/// Plan one registered Legal read. Only the allow-listed kind and its exact
/// positional payload are accepted; every statement is read-only.
pub fn plan_legal_read(kind: &str, values: &[Value]) -> Result<LegalReadStatement, BusinessError> {
    match kind {
        RD_PACKAGE_OBLIGATIONS => {
            if values.len() != 2 {
                return Err(invalid());
            }
            values[0]
                .as_str()
                .filter(|value| !value.is_empty() && value.len() <= 200)
                .ok_or_else(invalid)?;
            values[1]
                .as_i64()
                .filter(|value| *value >= 0)
                .ok_or_else(invalid)?;
            Ok(LegalReadStatement {
                sql: package_obligation_plan_sql().to_owned(),
                values: values.to_vec(),
            })
        }
        _ => {
            let sql = legal_read_plan_sql(kind).ok_or_else(invalid)?;
            if values.len() != sql.matches('?').count() || !values.iter().all(valid_read_value) {
                return Err(invalid());
            }
            Ok(LegalReadStatement {
                sql: sql.to_owned(),
                values: values.to_vec(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sha2::{Digest, Sha256};

    /// Feature tables in `featureSpecs` declaration order. Test oracle for the
    /// native-owned contract.
    const FEATURE_TABLES: [&str; 10] = [
        "legal_case_events",
        "legal_compliance_actions",
        "legal_privacy_cases",
        "legal_corporate_actions",
        "legal_ip_actions",
        "legal_counsel_entries",
        "legal_obligation_schedule",
        "legal_custody_events",
        "legal_policy_acknowledgements",
        "legal_intake_questions",
    ];

    fn values(value: Value) -> Vec<Value> {
        value.as_array().cloned().unwrap_or_default()
    }

    fn digest(sql: &str) -> String {
        format!("{:x}", Sha256::digest(sql.as_bytes()))
    }

    #[test]
    fn package_obligations_contract_is_bounded_read_only_and_complete() {
        let sql = package_obligation_plan_sql();
        assert_eq!(
            digest(sql),
            "3fdd9e28883538f8789b109976a8f6075cafc4e63e906cf9eb1e42c2fd787ed7"
        );
        assert_eq!(sql.len(), 6505);
        assert_eq!(sql.matches('?').count(), 2);
        assert!(sql.starts_with(PACKAGE_OBLIGATION_PREFIX));
        assert!(sql.ends_with(" ORDER BY kind,id,fact"));
        for table in FEATURE_TABLES {
            assert_eq!(
                sql.matches(&format!("FROM {table} f")).count(),
                1,
                "{table}"
            );
            assert_eq!(
                sql.matches(&format!("'{table}' kind")).count(),
                1,
                "{table}"
            );
        }
        for kind in [
            "'item'",
            "'hold'",
            "'share'",
            "'executed-review'",
            "'approval'",
            "'ai-job'",
            "'processing-job'",
            "'invitation-job'",
            "'destruction'",
            "'intake-form'",
            "'retention-policy'",
        ] {
            assert!(sql.contains(kind), "{kind}");
        }
        assert_eq!(sql.matches(" UNION ALL ").count(), 20);
        for write in [
            "INSERT INTO",
            "UPDATE ",
            "DELETE FROM",
            "LOCK TABLE",
            "FOR UPDATE",
            "FOR SHARE",
        ] {
            assert!(!sql.contains(write), "{write}");
        }
    }

    #[test]
    fn package_obligations_plan_returns_the_contract_and_binds() {
        let statement = plan_legal_read(
            RD_PACKAGE_OBLIGATIONS,
            &values(json!(["company", 1700000000000i64])),
        )
        .unwrap();
        assert_eq!(statement.sql, package_obligation_plan_sql());
        assert_eq!(
            statement.values,
            vec![json!("company"), json!(1700000000000i64)]
        );
    }

    #[test]
    fn package_obligations_plan_rejects_unknown_kinds_and_invalid_values() {
        assert!(plan_legal_read("legal_other", &values(json!(["company", 1]))).is_err());
        assert!(plan_legal_read(RD_PACKAGE_OBLIGATIONS, &[]).is_err());
        assert!(plan_legal_read(RD_PACKAGE_OBLIGATIONS, &values(json!(["company"]))).is_err());
        assert!(
            plan_legal_read(RD_PACKAGE_OBLIGATIONS, &values(json!(["company", 1, 2]))).is_err()
        );
        assert!(plan_legal_read(RD_PACKAGE_OBLIGATIONS, &values(json!([1, 1]))).is_err());
        assert!(plan_legal_read(RD_PACKAGE_OBLIGATIONS, &values(json!(["", 1]))).is_err());
        assert!(plan_legal_read(RD_PACKAGE_OBLIGATIONS, &values(json!(["company", -1]))).is_err());
        assert!(
            plan_legal_read(RD_PACKAGE_OBLIGATIONS, &values(json!(["x".repeat(201), 1]))).is_err()
        );
    }

    #[test]
    fn fixed_read_contract_is_complete_bounded_and_read_only() {
        assert_eq!(
            digest(LEGAL_READ_PLAN_SOURCES_JSON),
            "35bd4fd6cd2b742bc38297ba734bf9d9cf60df587d1d188aaf57326465c656f6"
        );
        let reads = legal_reads();
        assert_eq!(reads.len(), LEGAL_RD_KINDS.len());
        for kind in LEGAL_RD_KINDS {
            let sql = legal_read_plan_sql(kind).unwrap_or_else(|| panic!("{kind}"));
            assert!(sql.starts_with("SELECT "), "{kind}");
            assert!(!sql.ends_with(';'), "{kind}");
            let binds = legal_read_plan_bind_count(kind).unwrap();
            assert!((1..=5).contains(&binds), "{kind}:{binds}");
            for write in [
                "INSERT INTO",
                "UPDATE ",
                "DELETE FROM",
                "LOCK TABLE",
                "FOR UPDATE",
                "FOR SHARE",
                "pg_advisory",
            ] {
                assert!(!sql.contains(write), "{kind}:{write}");
            }
        }
        assert_eq!(
            legal_read_plan_sql(LEGAL_RD_PORTAL_COMMENTS),
            Some(
                "SELECT body,created_at,created_by FROM legal_comments WHERE item_id=? AND document_id=? AND visibility='external' ORDER BY created_at LIMIT 100"
            )
        );
        assert_eq!(
            legal_read_plan_sql(LEGAL_RD_SERVICE_EVENTS),
            Some(
                "SELECT * FROM legal_events WHERE item_id=? ORDER BY created_at DESC,id DESC LIMIT 100"
            )
        );
        assert!(legal_read_plan_sql("legal_rd_unknown").is_none());
        assert!(legal_read_plan_sql(LEGAL_GUARD_LAW_SOURCE_CURRENT).is_none());
    }

    #[test]
    fn guard_contract_is_exact_bounded_and_outside_the_read_registry() {
        assert_eq!(
            digest(LEGAL_GUARD_PLAN_SOURCES_JSON),
            "2d8bd7e44635c96c3c794b8f564e1b308cfe33ae625cbb529d90d8870085bda1"
        );
        let guards = legal_guards();
        assert_eq!(guards.len(), LEGAL_GUARD_KINDS.len());
        for kind in LEGAL_GUARD_KINDS {
            let sql = legal_guard_plan_sql(kind).unwrap_or_else(|| panic!("{kind}"));
            assert!(sql.starts_with("EXISTS(SELECT 1 FROM legal_"), "{kind}");
            assert!(!sql.ends_with(';'), "{kind}");
            let binds = sql.matches('?').count();
            assert!((1..=4).contains(&binds), "{kind}:{binds}");
            for write in [
                "INSERT INTO",
                "UPDATE ",
                "DELETE FROM",
                "LOCK TABLE",
                "FOR UPDATE",
                "FOR SHARE",
                "pg_advisory",
            ] {
                assert!(!sql.contains(write), "{kind}:{write}");
            }
        }
        assert_eq!(
            legal_guard_plan_sql(LEGAL_GUARD_LAW_SOURCE_CURRENT),
            Some(
                "EXISTS(SELECT 1 FROM legal_law_sources WHERE id=? AND company_id=? AND rule_id=? AND state='active')"
            )
        );
        assert!(plan_legal_read(
            LEGAL_GUARD_LAW_SOURCE_CURRENT,
            &values(json!(["x", "y", "z"]))
        )
        .is_err());
        assert!(legal_guard_plan_sql("legal_guard_unknown").is_none());
    }

    #[test]
    fn fixed_read_plan_accepts_exact_payloads_and_rejects_wrong_arity_or_values() {
        for kind in LEGAL_RD_KINDS {
            let count = legal_read_plan_bind_count(kind).unwrap();
            let planned = (0..count)
                .map(|index| if index == 0 { json!("scope") } else { json!(1) })
                .collect::<Vec<_>>();
            let statement = plan_legal_read(kind, &planned).unwrap();
            assert_eq!(statement.sql, legal_read_plan_sql(kind).unwrap(), "{kind}");
            assert_eq!(statement.values, planned, "{kind}");
            let mut missing = planned.clone();
            missing.pop();
            assert!(plan_legal_read(kind, &missing).is_err(), "{kind}");
            let mut extra = planned.clone();
            extra.push(json!(1));
            assert!(plan_legal_read(kind, &extra).is_err(), "{kind}");
            assert!(
                plan_legal_read(
                    kind,
                    &planned.iter().map(|_| json!(true)).collect::<Vec<_>>()
                )
                .is_err(),
                "{kind}"
            );
        }
        assert!(plan_legal_read("legal_rd_unknown", &values(json!(["x"]))).is_err());
        assert!(plan_legal_read(LEGAL_RD_PORTAL_ITEM, &values(json!([""]))).is_err());
        assert!(plan_legal_read(LEGAL_RD_PORTAL_ITEM, &values(json!([-1]))).is_err());
        assert!(plan_legal_read(LEGAL_RD_PORTAL_ITEM, &values(json!([{"x":1}]))).is_err());
    }
}
