//! Owner-owned caller-unit command-assertion conditions for Records.
//!
//! A guard is a fixed boolean SELECT condition, never a business write. The
//! axum `command-plan` route returns the condition for the caller to hand to
//! the unchanged Workflow assertion path on its already-open unit. No SQL is
//! accepted from the wire.

/// A fixed assertion condition and its exact positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeGuardStatement {
    pub kind: &'static str,
    pub condition: &'static str,
    pub bind_count: usize,
}

/// Native successor of `requestVersionGuard` in `employee-requests.ts`.
pub const GUARD_EMPLOYEE_REQUEST_VERSION: &str = "records_guard_employee_request_version";
/// Native successor of the attachment owner-version guard in
/// `attachments-service-facts.ts`. Both keep the retired EXISTS literal.
pub const GUARD_EMPLOYEE_REQUEST_OWNER_VERSION: &str =
    "records_guard_employee_request_owner_version";

const SQL_GUARD_EMPLOYEE_REQUEST_VERSION: &str = "EXISTS(SELECT 1 FROM employee_requests WHERE id=? AND company_id=? AND version=? AND state=? AND evidence_version=?)";
const SQL_GUARD_EMPLOYEE_REQUEST_OWNER_VERSION: &str =
    "EXISTS(SELECT 1 FROM employee_requests WHERE id=? AND company_id=? AND version=?)";

const GUARDS: &[NativeGuardStatement] = &[
    NativeGuardStatement {
        kind: GUARD_EMPLOYEE_REQUEST_VERSION,
        condition: SQL_GUARD_EMPLOYEE_REQUEST_VERSION,
        bind_count: 5,
    },
    NativeGuardStatement {
        kind: GUARD_EMPLOYEE_REQUEST_OWNER_VERSION,
        condition: SQL_GUARD_EMPLOYEE_REQUEST_OWNER_VERSION,
        bind_count: 3,
    },
];

/// Resolve an owner guard condition. `None` for every unregistered
/// discriminator; guards are never reported as reads.
pub fn guard_statement(kind: &str) -> Option<&'static NativeGuardStatement> {
    GUARDS.iter().find(|guard| guard.kind == kind)
}

/// Whether a discriminator is an owner guard kind (never a read or write kind).
pub fn is_guard(kind: &str) -> bool {
    guard_statement(kind).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_are_bounded_select_conditions_only() {
        assert_eq!(GUARDS.len(), 2);
        for guard in GUARDS {
            let upper = guard.condition.to_ascii_uppercase();
            assert!(upper.contains("SELECT"), "{}", guard.kind);
            assert!(!upper.contains("INSERT"), "{}", guard.kind);
            assert!(!upper.contains(" UPDATE "), "{}", guard.kind);
            assert!(!upper.contains("DELETE"), "{}", guard.kind);
            assert!(!upper.contains("FOR UPDATE"), "{}", guard.kind);
            assert!(!upper.contains("FOR SHARE"), "{}", guard.kind);
            assert!(!upper.contains("LOCK TABLE"), "{}", guard.kind);
            assert!(!guard.condition.contains(';'), "{}", guard.kind);
            assert_eq!(
                guard.condition.matches('?').count(),
                guard.bind_count,
                "{}",
                guard.kind
            );
            assert_eq!(
                guard_statement(guard.kind).map(|item| item.kind),
                Some(guard.kind)
            );
        }
        assert!(is_guard(GUARD_EMPLOYEE_REQUEST_VERSION));
        assert!(!is_guard("records_rd_employee_request_row"));
        assert!(guard_statement("records_guard_unknown").is_none());
    }

    #[test]
    fn retired_guard_conditions_match_the_retired_literals() {
        assert_eq!(
            guard_statement(GUARD_EMPLOYEE_REQUEST_VERSION)
                .expect("version guard")
                .condition,
            "EXISTS(SELECT 1 FROM employee_requests WHERE id=? AND company_id=? AND version=? AND state=? AND evidence_version=?)"
        );
        assert_eq!(
            guard_statement(GUARD_EMPLOYEE_REQUEST_OWNER_VERSION)
                .expect("owner version guard")
                .condition,
            "EXISTS(SELECT 1 FROM employee_requests WHERE id=? AND company_id=? AND version=?)"
        );
    }
}
