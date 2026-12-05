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

pub const PP_LOCK_LIFECYCLE_WORKER_TRY: &str = "pp_lock_lifecycle_worker_try";
pub const PP_LOCK_LIFECYCLE_SCHEDULED_CLAIM: &str = "pp_lock_lifecycle_scheduled_claim";
pub const PP_LOCK_LIFECYCLE_PERSON_ROW: &str = "pp_lock_lifecycle_person_row";
pub const PP_LOCK_LIFECYCLE_ENGAGEMENT_ROW: &str = "pp_lock_lifecycle_engagement_row";
pub const PP_LOCK_LIFECYCLE_CASE_CLAIM: &str = "pp_lock_lifecycle_case_claim";
pub const PP_LOCK_PAY_GROUP_IMAGE_SCHEDULE: &str = "pp_lock_pay_group_image_schedule";
pub const PP_LOCK_PAY_GROUP_IMAGE_RUN: &str = "pp_lock_pay_group_image_run";
pub const PP_LOCK_PAYROLL_PREVIEW_RUN: &str = "pp_lock_payroll_preview_run";
pub const PP_LOCK_RECOVERY_ROW: &str = "pp_lock_recovery_row";
pub const PP_LOCK_LIFECYCLE_PACKAGE_ROW: &str = "pp_lock_lifecycle_package_row";
pub const PP_LOCK_LIFECYCLE_CASE_ROW: &str = "pp_lock_lifecycle_case_row";
pub const PP_LOCK_LIFECYCLE_CASE_PENDING_REVIEW: &str = "pp_lock_lifecycle_case_pending_review";
pub const PP_LOCK_LIFECYCLE_GRANT_ROW: &str = "pp_lock_lifecycle_grant_row";
pub const PP_LOCK_HOLDING_TEMPLATE_ROW: &str = "pp_lock_holding_template_row";
pub const PP_LOCK_LIFECYCLE_SETTINGS_ROW: &str = "pp_lock_lifecycle_settings_row";

pub const PP_LOCK_TECH_GRANT: &str = "pp_lock_tech_grant";
pub const PP_LOCK_TECH_OPERATION: &str = "pp_lock_tech_operation";
pub const PP_LOCK_TECH_PLACEMENT: &str = "pp_lock_tech_placement";
pub const PP_LOCK_TECH_RETRY_OPERATION: &str = "pp_lock_tech_retry_operation";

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
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_WORKER_TRY,
        sql: "SELECT pg_try_advisory_xact_lock(821039320) AS available",
        bind_count: 0,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_SCHEDULED_CLAIM,
        sql: "SELECT * FROM people_lifecycle_cases WHERE status='scheduled' AND effective_at<=? AND next_attempt_at<=? ORDER BY effective_at,id FOR UPDATE SKIP LOCKED LIMIT 1",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_PERSON_ROW,
        sql: "SELECT * FROM hr_people WHERE id=? AND company_id=? FOR UPDATE",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_ENGAGEMENT_ROW,
        sql: "SELECT * FROM hr_engagements WHERE id=? AND person_id=? AND company_id=? FOR UPDATE",
        bind_count: 3,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_CASE_CLAIM,
        sql: "SELECT c.* FROM people_lifecycle_cases c WHERE c.id=? AND c.company_id=? AND c.status='scheduled' AND c.effective_at<=? AND c.next_attempt_at<=? FOR UPDATE OF c SKIP LOCKED",
        bind_count: 4,
    },
    NativeLockStatement {
        kind: PP_LOCK_PAY_GROUP_IMAGE_SCHEDULE,
        sql: "SELECT to_jsonb(g)::text image FROM hr_pay_groups g WHERE g.id=? AND g.company_id=? AND g.status='active' AND g.schedule_enabled AND g.schedule_version=? FOR SHARE",
        bind_count: 3,
    },
    NativeLockStatement {
        kind: PP_LOCK_PAY_GROUP_IMAGE_RUN,
        sql: "SELECT to_jsonb(g)::text image FROM hr_pay_groups g WHERE g.id=? AND g.company_id=? AND g.status='active' AND g.schedule_enabled AND g.timezone=? AND g.overtime_multiplier_bps=? AND g.proration_method=? FOR SHARE",
        bind_count: 5,
    },
    NativeLockStatement {
        kind: PP_LOCK_PAYROLL_PREVIEW_RUN,
        sql: "SELECT r.id,r.company_id,r.pay_group_id,r.period_start,r.period_end,r.pay_date,r.currency,r.status,r.version,r.revision,g.timezone,\n          g.overtime_multiplier_bps,g.proration_method FROM hr_payroll_runs r JOIN hr_pay_groups g ON g.id=r.pay_group_id\n          WHERE r.id=? AND r.mode='preview' AND r.created_by='system:payroll-schedule' AND r.status IN ('draft','failed')\n            AND g.status='active' AND g.schedule_enabled=TRUE FOR UPDATE OF r SKIP LOCKED",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_RECOVERY_ROW,
        sql: "SELECT id FROM hr_payroll_recoveries WHERE id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_PACKAGE_ROW,
        sql: "SELECT * FROM people_access_packages WHERE company_id=? AND id=? FOR UPDATE",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_CASE_ROW,
        sql: "SELECT * FROM people_lifecycle_cases WHERE company_id=? AND id=? FOR UPDATE",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_CASE_PENDING_REVIEW,
        sql: "SELECT * FROM people_lifecycle_cases WHERE company_id=? AND id=? AND status='pending_review' FOR UPDATE",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_GRANT_ROW,
        sql: "SELECT * FROM people_lifecycle_grants WHERE id=? AND company_id=? AND case_id=? FOR UPDATE",
        bind_count: 3,
    },
    NativeLockStatement {
        kind: PP_LOCK_HOLDING_TEMPLATE_ROW,
        sql: "SELECT * FROM people_holding_templates WHERE id=? AND holding_id=? FOR UPDATE",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_LIFECYCLE_SETTINGS_ROW,
        sql: "SELECT * FROM people_lifecycle_settings WHERE company_id=? FOR UPDATE",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_TECH_GRANT,
        sql: "SELECT g.*,ap.person_id,ap.company_id,ap.ended_at,op.status FROM people_provision_grants g JOIN people_applied_packages ap ON ap.id=g.application_id JOIN people_provision_operations op ON op.id=g.operation_id WHERE g.id=? AND ap.company_id=? FOR UPDATE OF g",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_TECH_OPERATION,
        sql: "SELECT * FROM people_provision_operations WHERE id=? AND status IN ('queued','running','retry') FOR UPDATE SKIP LOCKED",
        bind_count: 1,
    },
    NativeLockStatement {
        kind: PP_LOCK_TECH_PLACEMENT,
        sql: "SELECT e.version,e.status,p.status person_status FROM hr_engagements e JOIN hr_people p ON p.id=e.person_id AND p.company_id=e.company_id WHERE e.id=? AND e.company_id=? FOR UPDATE OF e",
        bind_count: 2,
    },
    NativeLockStatement {
        kind: PP_LOCK_TECH_RETRY_OPERATION,
        sql: "SELECT * FROM people_provision_operations WHERE id=? AND company_id=? FOR UPDATE",
        bind_count: 2,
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
        assert_eq!(LOCKS.len(), 31);
        for lock in LOCKS {
            let upper = lock.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT "));
            assert!(upper.contains("FOR UPDATE") || upper.contains("FOR SHARE") || upper.contains("PG_ADVISORY_XACT_LOCK") || upper.contains("PG_TRY_ADVISORY_XACT_LOCK"));
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("DELETE"));
            assert_eq!(lock.sql.matches('?').count(), lock.bind_count);
            assert_eq!(lock_statement(lock.kind).map(|item| item.kind), Some(lock.kind));
        }
        assert!(lock_statement("not_a_lock").is_none());
    }
}
