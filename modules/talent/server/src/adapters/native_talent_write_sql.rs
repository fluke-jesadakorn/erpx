//! Owner-owned caller-unit write plans for Talent sensitive attachments.
//!
//! Separate from the read registry in `native_talent_read_sql.rs`: these are
//! the two retired `sensitiveAttachmentRecordVersionStep` UPDATE literals,
//! planned by the mounted `talent/command-plan` route's write branch and
//! executed by the caller on its own already-open serializable unit at batch
//! time (the Files command batch ignores row counts, preserving the retired
//! semantics exactly). No SQL is ever accepted from the wire; an unknown kind
//! or a bind-count mismatch fails closed. Both statements are holding-scoped
//! (the route target is the holding; the binds carry no company predicate,
//! byte-identical to the retired literals).

/// A planned owner write. `kind` is the allow-listed discriminator, `sql` the
/// exact statement the retired owner literal bound, `bind_count` the number
/// of positional arguments the caller must send (`[now, target_id,
/// expected_version]`) and `scope` the route holding scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeTalentWriteStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
    pub scope: &'static str,
}

/// Native successor of the TypeScript `sensitiveAttachmentRecordVersionStep`
/// candidate version step.
pub const WR_ATTACHMENT_VERSION_CANDIDATE: &str = "talent_write_attachment_version_candidate";
const SQL_WR_ATTACHMENT_VERSION_CANDIDATE: &str =
    "UPDATE talent_candidates SET version=version+1,updated_at=? WHERE id=? AND version=?";
const WRITE_ATTACHMENT_VERSION_CANDIDATE: NativeTalentWriteStatement = NativeTalentWriteStatement {
    kind: WR_ATTACHMENT_VERSION_CANDIDATE,
    sql: SQL_WR_ATTACHMENT_VERSION_CANDIDATE,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `sensitiveAttachmentRecordVersionStep`
/// offer version step.
pub const WR_ATTACHMENT_VERSION_OFFER: &str = "talent_write_attachment_version_offer";
const SQL_WR_ATTACHMENT_VERSION_OFFER: &str =
    "UPDATE talent_offers SET version=version+1,updated_at=? WHERE id=? AND version=?";
const WRITE_ATTACHMENT_VERSION_OFFER: NativeTalentWriteStatement = NativeTalentWriteStatement {
    kind: WR_ATTACHMENT_VERSION_OFFER,
    sql: SQL_WR_ATTACHMENT_VERSION_OFFER,
    bind_count: 3,
    scope: "holding",
};

const WRITE_STATEMENTS: &[NativeTalentWriteStatement] = &[
    WRITE_ATTACHMENT_VERSION_CANDIDATE,
    WRITE_ATTACHMENT_VERSION_OFFER,
];

/// Resolve an allow-listed owner write kind. Any unregistered kind —
/// including every read/guard kind — fails closed.
pub fn write_statement(kind: &str) -> Option<&'static NativeTalentWriteStatement> {
    WRITE_STATEMENTS.iter().find(|statement| statement.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attachment_version_writes_are_allowlisted_and_byte_exact() {
        let expected = [
            (
                WR_ATTACHMENT_VERSION_CANDIDATE,
                "UPDATE talent_candidates SET version=version+1,updated_at=? WHERE id=? AND version=?",
            ),
            (
                WR_ATTACHMENT_VERSION_OFFER,
                "UPDATE talent_offers SET version=version+1,updated_at=? WHERE id=? AND version=?",
            ),
        ];
        assert_eq!(WRITE_STATEMENTS.len(), 2);
        for (kind, sql) in expected {
            let statement = write_statement(kind).expect("registered owner write kind");
            assert_eq!(statement.kind, kind);
            assert_eq!(statement.sql, sql);
            assert_eq!(statement.bind_count, 3);
            assert_eq!(statement.scope, "holding");
            assert_eq!(sql.matches('?').count(), 3);
            assert!(sql.starts_with("UPDATE talent_"), "write must stay on its owner table: {sql}");
            assert!(sql.contains("SET version=version+1,updated_at=? WHERE id=? AND version=?"));
            for forbidden in [
                "INSERT",
                "DELETE",
                "RETURNING",
                ";",
                "FOR UPDATE",
                "FOR SHARE",
                "LOCK TABLE",
                "company_id",
            ] {
                assert!(
                    !sql.contains(forbidden),
                    "write must keep the retired shape (no company predicate): {forbidden}"
                );
            }
            assert_eq!(
                WRITE_STATEMENTS.iter().filter(|entry| entry.kind == kind).count(),
                1,
                "write kind must resolve once: {kind}"
            );
            // The write kinds never resolve through the read registry, and the
            // read/guard kinds never resolve here: the registries stay disjoint.
            assert!(crate::adapters::native_talent_read_sql::read_statement(kind).is_none());
        }
        for forged in [
            "talent_write_attachment_version_missing",
            "talent_rd_sensitive_offer",
            "talent_gd_sensitive_offer_version",
            "UPDATE talent_offers SET version=version+1,updated_at=? WHERE id=? AND version=?",
            "",
        ] {
            assert!(write_statement(forged).is_none(), "forged write kind must fail closed: {forged}");
        }
    }
}
