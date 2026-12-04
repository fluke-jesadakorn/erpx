//! Owner-owned caller-unit lock statements for People Payroll.
//!
//! A lock kind is a fixed `SELECT ... FOR UPDATE/SHARE` statement. The axum
//! route returns it for the caller to execute on its already-open unit; no SQL
//! is accepted from the wire and no lock is opened on a server transaction.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeLockStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
}

pub const PP_LOCK_ENGAGEMENT: &str = "pp_lock_engagement";
pub const PP_LOCK_DEFINITION: &str = "pp_lock_definition";
pub const PP_LOCK_ASSESSMENT: &str = "pp_lock_assessment";
pub const PP_LOCK_COMPENSATION_ENGAGEMENT: &str = "pp_lock_compensation_engagement";
pub const PP_LOCK_COMPENSATION_DRAFT: &str = "pp_lock_compensation_draft";

pub const PP_LOCK_ROSTER_ASSIGNMENTS: &str = "pp_lock_roster_assignments";
pub const PP_LOCK_ROSTER_PERSON: &str = "pp_lock_roster_person";
pub const PP_LOCK_ROSTER_SHIFTS: &str = "pp_lock_roster_shifts";

pub const PP_LOCK_ADJUSTMENT_BY_RUN: &str = "pp_lock_adjustment_by_run";
pub const PP_LOCK_PAYROLL_RUN_ROW: &str = "pp_lock_payroll_run_row";
pub const PP_LOCK_TIME_ENTRY_SHARE: &str = "pp_lock_time_entry_share";
pub const PP_LOCK_ADVISORY: &str = "pp_lock_advisory";

const LOCKS: &[NativeLockStatement] = &[
    NativeLockStatement {
        kind: PP_LOCK_ENGAGEMENT,
        sql: "SELECT id FROM hr_engagements WHERE id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_DEFINITION,
        sql: "SELECT id FROM hr_evaluation_definitions WHERE id=? FOR SHARE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_ASSESSMENT,
        sql: "SELECT id FROM hr_evaluation_assessments WHERE id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_COMPENSATION_ENGAGEMENT,
        sql: "SELECT id FROM hr_compensation_revisions WHERE engagement_id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_ADJUSTMENT_BY_RUN,
        sql: "SELECT run_id FROM hr_payroll_adjustments WHERE run_id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_PAYROLL_RUN_ROW,
        sql: "SELECT id FROM hr_payroll_runs WHERE id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_ADVISORY,
        sql: "SELECT pg_advisory_xact_lock(hashtextextended(?,0))",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_TIME_ENTRY_SHARE,
        sql: "SELECT id FROM hr_time_entries WHERE id=? FOR SHARE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_ROSTER_SHIFTS,
        sql: "SELECT id FROM people_roster_shifts WHERE id=ANY(?::text[]) ORDER BY id FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_ROSTER_ASSIGNMENTS,
        sql: "SELECT * FROM people_roster_assignments WHERE shift_id=? AND state='assigned' FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_ROSTER_PERSON,
        sql: "SELECT id FROM hr_people WHERE id=? AND company_id=? FOR UPDATE",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_COMPENSATION_DRAFT,
        sql: "SELECT id FROM hr_evaluation_compensation_drafts WHERE id=? FOR UPDATE",
        bind_count: 1,
    },
];

pub fn lock_statement(kind: &str) -> Option<&'static NativeLockStatement> {
    LOCKS.iter().find(|lock| lock.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_are_bounded_caller_unit_selects() {
        assert_eq!(LOCKS.len(), 12);
        for lock in LOCKS {
            let upper = lock.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT "));
            assert!(upper.ends_with("FOR UPDATE") || upper.ends_with("FOR SHARE") || upper.contains("PG_ADVISORY_XACT_LOCK"));
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("DELETE"));
            assert_eq!(lock.sql.matches('?').count(), lock.bind_count);
            assert_eq!(lock_statement(lock.kind).map(|item| item.kind), Some(lock.kind));
        }
        assert!(lock_statement("not_a_lock").is_none());
    }
}
