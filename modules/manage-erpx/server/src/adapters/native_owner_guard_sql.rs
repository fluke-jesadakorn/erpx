//! Owner-owned caller-unit guard predicates for Manage ERPX. The mounted
//! `/manage/guard-plan` route resolves an allow-listed kind here and returns
//! the exact boolean predicate; the caller folds it into the unchanged
//! transaction-local Workflow `command_assertions` insert. Guards acquire no
//! transaction and carry no evidence of their own.

use crate::adapters::native_owner_read_sql::NativeManageReadStatement;

/// Native successor of the TypeScript `beta-team` open-invitation guard.
/// The caller binds `[id, email, now]`.
pub const ME_GD_INVITATION_OPEN: &str = "manage_guard_invitation_open";
const SQL_GUARD_INVITATION_OPEN: &str = "EXISTS(SELECT 1 FROM beta_team_invitations WHERE id=? AND email=? AND accepted_user_id IS NULL AND revoked_at IS NULL AND expires_at>?)";
const GUARD_INVITATION_OPEN: NativeManageReadStatement = NativeManageReadStatement {
    kind: ME_GD_INVITATION_OPEN,
    sql: SQL_GUARD_INVITATION_OPEN,
    bind_count: 3,
};

const STATEMENTS: &[NativeManageReadStatement] = &[GUARD_INVITATION_OPEN];

/// Resolve an allow-listed owner guard kind. Any unregistered kind fails closed.
pub fn guard_statement(kind: &str) -> Option<&'static NativeManageReadStatement> {
    STATEMENTS.iter().find(|statement| statement.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invitation_guard_renders_the_retired_predicate_byte_for_byte() {
        let statement = guard_statement(ME_GD_INVITATION_OPEN).expect("registered guard");
        assert_eq!(statement.kind, ME_GD_INVITATION_OPEN);
        assert_eq!(statement.sql, SQL_GUARD_INVITATION_OPEN);
        assert_eq!(statement.bind_count, 3);
        assert_eq!(statement.sql.matches('?').count(), 3);
        assert!(statement.sql.starts_with("EXISTS(SELECT 1 "));
        assert!(statement.sql.ends_with("expires_at>?)"));
    }

    #[test]
    fn unadmitted_guard_kinds_fail_closed() {
        for kind in [
            "manage_guard_invitation",
            "manage_guard_invitation_open_extra",
            "manage_guard_company_provisioning_version",
        ] {
            assert!(guard_statement(kind).is_none(), "{kind} must stay unregistered");
        }
    }

    #[test]
    fn guards_are_predicates_without_locks_or_writes() {
        for statement in STATEMENTS {
            let sql = statement.sql.to_ascii_lowercase();
            assert!(sql.starts_with("exists(select "));
            assert!(!sql.contains(';'));
            assert!(!sql.contains("lock table "));
            assert!(!sql.contains("for update"));
            assert!(!sql.contains("insert "));
            assert!(!sql.contains("update "));
            assert!(!sql.contains("delete "));
        }
    }
}
