//! Native Quality read registry for the owner read family.
//!
//! One statement registry serves two execution units:
//!
//! * A **plan** kind is transaction-bound. The caller must execute the
//!   statement on its own already-open unit so the read observes the
//!   caller's uncommitted writes and stays inside the caller's locks. The
//!   mounted `/quality/read-plan` route returns the statement text and the
//!   caller-unit path runs it.
//! * A **data** kind is a committed read. The owner executes the statement on
//!   the registered Holding pool and returns the typed rows through the
//!   mounted `/quality/native-read` route; no SQL crosses back to TypeScript.
//!
//! The registry is an allow-list of fixed statements: no projection, relation
//! or predicate fragment is accepted from a caller, and no TypeScript SQL
//! mirror remains.

/// Allow-listed native Quality read kind: alert id to owning hold id.
pub const RD_ALERT_HOLD_ID: &str = "quality_rd_alert_hold_id";

/// Allow-listed native Quality read kind: unscoped hold id existence probe.
pub const RD_HOLD_EXISTS: &str = "quality_rd_hold_exists";

/// Allow-listed native Quality read kind: unscoped spec id existence probe.
pub const RD_SPEC_EXISTS: &str = "quality_rd_spec_exists";

/// Allow-listed native Quality read kind: hold attachment version CAS guard.
pub const RD_ATTACH_HOLD_CAS: &str = "quality_rd_attach_hold_cas";

/// Allow-listed native Quality read kind: spec attachment version CAS guard.
pub const RD_ATTACH_SPEC_CAS: &str = "quality_rd_attach_spec_cas";

/// Allow-listed native Quality read kind: Company-scoped hold descriptor.
pub const RD_ATTACHMENT_DESCRIPTOR: &str = "quality_rd_attachment_descriptor";

/// Allow-listed native Quality read kind: legacy unscoped hold owner scope.
pub const RD_LEGACY_ATTACHMENT_SCOPE: &str = "quality_rd_legacy_attachment_scope";

/// Allow-listed native Quality read kind: Company-scoped spec owner scope.
pub const RD_ATTACHMENT_SPEC_SCOPE: &str = "quality_rd_attachment_spec_scope";

/// Allow-listed native Quality read kind: command-receipt replay probe.
pub const RD_RECEIPT_REPLAY: &str = "quality_rd_receipt_replay";

/// Exact statement retired from `purchases.ts`. Byte parity is pinned by the
/// owner Rust test and the TypeScript read-tail r28 witness.
const SQL_ALERT_HOLD_ID: &str = "SELECT hold_id FROM inventory_quality_alerts WHERE id=?";

/// Exact unaliased hold probe retired from the shared TypeScript id-exists helper.
const SQL_HOLD_EXISTS: &str = "SELECT 1 FROM inventory_quality_holds WHERE id=?";

/// Exact unaliased spec probe retired from the shared TypeScript id-exists helper.
const SQL_SPEC_EXISTS: &str = "SELECT 1 FROM inventory_quality_specs WHERE id=?";

/// Exact three-bind CAS wrapper retired from the service attachment facts.
const SQL_ATTACH_HOLD_CAS: &str =
    "EXISTS(SELECT 1 FROM inventory_quality_holds WHERE id=? AND company_id=? AND version=?)";

/// Exact three-bind CAS wrapper retired from the operational attachment facts.
const SQL_ATTACH_SPEC_CAS: &str =
    "EXISTS(SELECT 1 FROM inventory_quality_specs WHERE id=? AND company_id=? AND version=?)";

/// Exact two-bind descriptor statement retired from `policyQualityFacts`. It is
/// the fenced owner port's capture statement with `$1/$2` rewritten to `?`;
/// a Rust test pins that byte identity against `DESCRIPTOR_CAPTURE_SQL`.
const SQL_ATTACHMENT_DESCRIPTOR: &str = "SELECT CASE WHEN octet_length(company_id)+coalesce(octet_length(branch_id),0)<=2097152 THEN company_id END company_id,CASE WHEN octet_length(company_id)+coalesce(octet_length(branch_id),0)<=2097152 THEN branch_id END branch_id,NULL::text department_id,version::bigint version FROM inventory_quality_holds WHERE id=? AND company_id=?";

/// Exact one-bind legacy owner scope retired from `attachment-migration-owner`.
const SQL_LEGACY_ATTACHMENT_SCOPE: &str = "SELECT company_id,branch_id branch_id,NULL department_id,version FROM inventory_quality_holds WHERE id=?";

/// Exact two-bind spec owner scope retired from `attachments-operational-facts`.
const SQL_ATTACHMENT_SPEC_SCOPE: &str = "SELECT company_id,NULL::text branch_id,NULL::text department_id,version FROM inventory_quality_specs WHERE id=? AND company_id=?";

/// Exact five-bind replay probe retired from `purchases.ts`. The caller keeps
/// the same command/actor values and executes the statement on its own unit.
const SQL_RECEIPT_REPLAY: &str = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";

pub struct QualityReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

const READ_ALERT_HOLD_ID: QualityReadStatement = QualityReadStatement {
    kind: RD_ALERT_HOLD_ID,
    sql: SQL_ALERT_HOLD_ID,
    bind_count: 1,
};

const READ_HOLD_EXISTS: QualityReadStatement = QualityReadStatement {
    kind: RD_HOLD_EXISTS,
    sql: SQL_HOLD_EXISTS,
    bind_count: 1,
};

const READ_SPEC_EXISTS: QualityReadStatement = QualityReadStatement {
    kind: RD_SPEC_EXISTS,
    sql: SQL_SPEC_EXISTS,
    bind_count: 1,
};

const READ_ATTACH_HOLD_CAS: QualityReadStatement = QualityReadStatement {
    kind: RD_ATTACH_HOLD_CAS,
    sql: SQL_ATTACH_HOLD_CAS,
    bind_count: 3,
};

const READ_ATTACH_SPEC_CAS: QualityReadStatement = QualityReadStatement {
    kind: RD_ATTACH_SPEC_CAS,
    sql: SQL_ATTACH_SPEC_CAS,
    bind_count: 3,
};

const READ_ATTACHMENT_DESCRIPTOR: QualityReadStatement = QualityReadStatement {
    kind: RD_ATTACHMENT_DESCRIPTOR,
    sql: SQL_ATTACHMENT_DESCRIPTOR,
    bind_count: 2,
};

const READ_LEGACY_ATTACHMENT_SCOPE: QualityReadStatement = QualityReadStatement {
    kind: RD_LEGACY_ATTACHMENT_SCOPE,
    sql: SQL_LEGACY_ATTACHMENT_SCOPE,
    bind_count: 1,
};

const READ_ATTACHMENT_SPEC_SCOPE: QualityReadStatement = QualityReadStatement {
    kind: RD_ATTACHMENT_SPEC_SCOPE,
    sql: SQL_ATTACHMENT_SPEC_SCOPE,
    bind_count: 2,
};

const READ_RECEIPT_REPLAY: QualityReadStatement = QualityReadStatement {
    kind: RD_RECEIPT_REPLAY,
    sql: SQL_RECEIPT_REPLAY,
    bind_count: 5,
};

/// Resolve one transaction-bound plan kind. The caller executes the returned
/// statement on its own already-open unit, so the caller's uncommitted state
/// and locks stay visible. No SQL is accepted from the wire.
pub fn plan_statement(kind: &str) -> Option<&'static QualityReadStatement> {
    match kind {
        RD_ALERT_HOLD_ID => Some(&READ_ALERT_HOLD_ID),
        RD_ATTACH_HOLD_CAS => Some(&READ_ATTACH_HOLD_CAS),
        RD_ATTACH_SPEC_CAS => Some(&READ_ATTACH_SPEC_CAS),
        RD_ATTACHMENT_DESCRIPTOR => Some(&READ_ATTACHMENT_DESCRIPTOR),
        RD_LEGACY_ATTACHMENT_SCOPE => Some(&READ_LEGACY_ATTACHMENT_SCOPE),
        RD_ATTACHMENT_SPEC_SCOPE => Some(&READ_ATTACHMENT_SPEC_SCOPE),
        RD_RECEIPT_REPLAY => Some(&READ_RECEIPT_REPLAY),
        _ => None,
    }
}

/// Resolve one committed data kind. The owner executes the returned statement
/// on the registered Holding pool and returns the typed rows; the statement
/// text never reaches a TypeScript caller.
pub fn data_statement(kind: &str) -> Option<&'static QualityReadStatement> {
    match kind {
        RD_ALERT_HOLD_ID => Some(&READ_ALERT_HOLD_ID),
        RD_HOLD_EXISTS => Some(&READ_HOLD_EXISTS),
        RD_SPEC_EXISTS => Some(&READ_SPEC_EXISTS),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planned(kind: &str, sql: &str, binds: usize) {
        let plan = plan_statement(kind).expect("registered plan read kind");
        assert_eq!(plan.kind, kind);
        assert_eq!(plan.sql, sql);
        assert_eq!(plan.bind_count, binds);
        assert_eq!(plan.sql.matches('?').count(), plan.bind_count);
        assert!(
            plan.sql.contains("FROM inventory_quality_")
                || plan.sql.contains("FROM command_receipts")
        );
        assert!(!plan.sql.contains("FOR UPDATE"));
        assert!(!plan.sql.contains("LOCK "));
    }

    fn committed(kind: &str, sql: &str, binds: usize) {
        let read = data_statement(kind).expect("registered data read kind");
        assert_eq!(read.kind, kind);
        assert_eq!(read.sql, sql);
        assert_eq!(read.bind_count, binds);
        assert_eq!(read.sql.matches('?').count(), read.bind_count);
        assert!(read.sql.contains("FROM inventory_quality_"));
        assert!(!read.sql.contains("FOR UPDATE"));
        assert!(!read.sql.contains("LOCK "));
    }

    #[test]
    fn alert_hold_id_read_plan_is_exact() {
        planned(RD_ALERT_HOLD_ID, SQL_ALERT_HOLD_ID, 1);
        committed(RD_ALERT_HOLD_ID, SQL_ALERT_HOLD_ID, 1);
        assert!(SQL_ALERT_HOLD_ID.starts_with("SELECT "));
        assert!(!SQL_ALERT_HOLD_ID.contains("company_id"));
        assert!(!SQL_ALERT_HOLD_ID.contains("branch_id"));
    }

    #[test]
    fn hold_and_spec_existence_read_plans_are_exact() {
        committed(RD_HOLD_EXISTS, SQL_HOLD_EXISTS, 1);
        committed(RD_SPEC_EXISTS, SQL_SPEC_EXISTS, 1);
        for sql in [SQL_HOLD_EXISTS, SQL_SPEC_EXISTS] {
            assert!(sql.starts_with("SELECT 1 FROM "));
            assert!(!sql.contains("company_id"));
            assert!(!sql.contains("branch_id"));
            assert!(!sql.contains(" IN ("));
        }
    }

    #[test]
    fn attachment_cas_guard_read_plans_are_exact() {
        planned(RD_ATTACH_HOLD_CAS, SQL_ATTACH_HOLD_CAS, 3);
        planned(RD_ATTACH_SPEC_CAS, SQL_ATTACH_SPEC_CAS, 3);
        for sql in [SQL_ATTACH_HOLD_CAS, SQL_ATTACH_SPEC_CAS] {
            assert!(sql.starts_with("EXISTS(SELECT 1 FROM "));
            assert!(sql.ends_with(')'));
            assert!(sql.contains(" WHERE id=? AND company_id=? AND version=?)"));
        }
    }

    #[test]
    fn attachment_descriptor_read_plan_is_exact() {
        planned(RD_ATTACHMENT_DESCRIPTOR, SQL_ATTACHMENT_DESCRIPTOR, 2);
        assert!(SQL_ATTACHMENT_DESCRIPTOR.starts_with("SELECT CASE WHEN octet_length(company_id)"));
        assert!(
            SQL_ATTACHMENT_DESCRIPTOR.contains("NULL::text department_id,version::bigint version")
        );
        assert!(SQL_ATTACHMENT_DESCRIPTOR
            .ends_with("FROM inventory_quality_holds WHERE id=? AND company_id=?"));
        assert_eq!(
            SQL_ATTACHMENT_DESCRIPTOR,
            crate::adapters::attachment_descriptor::DESCRIPTOR_CAPTURE_SQL
                .replace("$1", "?")
                .replace("$2", "?")
        );
    }

    #[test]
    fn attachment_owner_scope_read_plans_are_exact() {
        planned(RD_LEGACY_ATTACHMENT_SCOPE, SQL_LEGACY_ATTACHMENT_SCOPE, 1);
        planned(RD_ATTACHMENT_SPEC_SCOPE, SQL_ATTACHMENT_SPEC_SCOPE, 2);
        assert_eq!(
            SQL_LEGACY_ATTACHMENT_SCOPE,
            "SELECT company_id,branch_id branch_id,NULL department_id,version FROM inventory_quality_holds WHERE id=?"
        );
        assert_eq!(
            SQL_ATTACHMENT_SPEC_SCOPE,
            "SELECT company_id,NULL::text branch_id,NULL::text department_id,version FROM inventory_quality_specs WHERE id=? AND company_id=?"
        );
    }

    #[test]
    fn receipt_replay_read_plan_is_exact() {
        planned(RD_RECEIPT_REPLAY, SQL_RECEIPT_REPLAY, 5);
        assert_eq!(
            SQL_RECEIPT_REPLAY,
            "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?"
        );
        assert!(SQL_RECEIPT_REPLAY.contains("authority_json::jsonb->>'companyId'=?"));
        assert!(!SQL_RECEIPT_REPLAY.contains("UPDATE "));
        assert!(!SQL_RECEIPT_REPLAY.contains("DELETE "));
    }

    #[test]
    fn committed_kinds_never_expose_a_statement_to_the_plan_route() {
        for kind in [RD_HOLD_EXISTS, RD_SPEC_EXISTS] {
            assert!(plan_statement(kind).is_none());
            assert!(data_statement(kind).is_some());
        }
        for kind in [
            RD_ATTACH_HOLD_CAS,
            RD_ATTACH_SPEC_CAS,
            RD_ATTACHMENT_DESCRIPTOR,
            RD_ATTACHMENT_SPEC_SCOPE,
            RD_RECEIPT_REPLAY,
            RD_LEGACY_ATTACHMENT_SCOPE,
        ] {
            assert!(plan_statement(kind).is_some());
            assert!(data_statement(kind).is_none());
        }
    }

    #[test]
    fn unknown_kinds_fail_closed() {
        for kind in [
            "unknown_quality_read",
            "quality_rd_hold_exists ",
            "QUALITY_RD_SPEC_EXISTS",
            "",
        ] {
            assert!(plan_statement(kind).is_none());
            assert!(data_statement(kind).is_none());
        }
    }
}
