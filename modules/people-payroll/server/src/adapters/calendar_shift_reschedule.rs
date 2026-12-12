//! Calendar roster-shift reschedule seam (OC613, packet OC604 §1.5).
//!
//! FAIL-CLOSED phase-2b placeholder: the roster engine is not ported
//! yet, so this entry never writes and always returns
//! `ROSTER_RESCHEDULE_UNAVAILABLE`. The remaining engine port (lead
//! phase-2b, packet §1.5) ports TS `rescheduleRosterShift`
//! (`application/people-roster.ts:163-205` plus its helpers) over the
//! registry statements `people_roster_stmt_2..6`
//! (`native_command_sql.rs`), `pp_lock_roster_assignments`
//! (`native_lock_sql.rs`), the identity `pc_role_allows_query` plan
//! and the operations roster-staff read. Those last two owners are
//! not importable from this crate today (identity-access depends on
//! people-payroll; operations and collaboration are not production
//! dependencies here), so the engine lands with verbatim registry
//! SQL copies or a composition-owned notice/role step — never by
//! inventing actor facts. Composition maps this error unchanged;
//! the calendar service then writes no history or receipt.
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use sqlx::PgConnection;

/// Actor mirror for the roster reschedule gate (packet §1.5).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RosterRescheduleActor {
    pub company_id: String,
    pub user_id: String,
    pub role: Option<String>,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    pub beta: bool,
    pub permissions: Vec<String>,
}

/// One validated shift reschedule input.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct RosterShiftRescheduleInput {
    pub id: String,
    pub expected_version: i64,
    pub date: String,
    pub start_time: String,
    pub end_time: String,
    pub reason: String,
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ROSTER_RESCHEDULE_UNAVAILABLE",
        "Roster shift reschedule is not available yet.",
    )
}

/// Fail-closed delegate target for composition (see module doc).
/// Takes the caller's connection for shape parity with the future
/// engine; it is never touched and nothing is written.
pub async fn reschedule_roster_shift_on(
    _connection: &mut PgConnection,
    _actor: &RosterRescheduleActor,
    _input: &RosterShiftRescheduleInput,
    _now: i64,
) -> Result<(), BusinessError> {
    Err(unavailable())
}

#[cfg(test)]
mod tests {
    use super::*;

    // The stub body is exactly `Err(unavailable())` and never touches
    // its connection, so pinning the error pins the stub's behavior
    // without needing a live (or lazy) PgConnection.
    #[test]
    fn unavailable_pins_code_kind_and_message() {
        let error = unavailable();
        assert_eq!(error.code, "ROSTER_RESCHEDULE_UNAVAILABLE");
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.message, "Roster shift reschedule is not available yet.");
    }

    #[test]
    fn mirror_defaults_are_empty() {
        let actor = RosterRescheduleActor::default();
        assert!(actor.company_id.is_empty() && !actor.beta && actor.permissions.is_empty());
        let input = RosterShiftRescheduleInput::default();
        assert!(input.id.is_empty() && input.expected_version == 0);
    }
}
