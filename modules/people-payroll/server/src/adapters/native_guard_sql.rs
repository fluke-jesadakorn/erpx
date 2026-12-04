//! Owner-owned command-assertion conditions for People Payroll.
//!
//! A guard is a boolean SELECT condition, never a business write. The axum
//! route wraps the fixed condition in the transaction-local
//! `command_assertions` INSERT and returns it for the caller to execute on its
//! already-open unit. No SQL is accepted from the wire.

/// A fixed assertion condition and its exact positional bind count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeGuardStatement {
    pub kind: &'static str,
    pub condition: &'static str,
    pub bind_count: usize,
}

pub const PP_GUARD_CONTRACTOR_BATCH_UNIQUE: &str = "pp_guard_contractor_batch_unique";
pub const PP_GUARD_BATCH_RETRY_VERSION: &str = "pp_guard_batch_retry_version";
pub const PP_GUARD_BATCH_RETRY_ITEMS: &str = "pp_guard_batch_retry_items";
pub const PP_GUARD_BATCH_EXPORT_ITEM: &str = "pp_guard_batch_export_item";
pub const PP_GUARD_BATCH_EXPORT_VERSION: &str = "pp_guard_batch_export_version";
pub const PP_GUARD_BATCH_EXPORT_ITEMS: &str = "pp_guard_batch_export_items";
pub const PP_GUARD_POSTED_PAYROLL_SOURCE: &str = "pp_guard_posted_payroll_source";
pub const PP_GUARD_BATCH_PAYMENT_VERSION: &str = "pp_guard_batch_payment_version";

pub const PP_GUARD_EVAL_UNIQUE_CYCLE: &str = "pp_guard_eval_unique_cycle";
pub const PP_GUARD_EVAL_PERIOD_OVERLAP: &str = "pp_guard_eval_period_overlap";
pub const PP_GUARD_EVAL_PERIOD_OVERLAP_UPDATE: &str = "pp_guard_eval_period_overlap_update";
pub const PP_GUARD_EVAL_BASIS_VERSION: &str = "pp_guard_eval_basis_version";
pub const PP_GUARD_EVAL_BASIS_EFFECTIVE: &str = "pp_guard_eval_basis_effective";
pub const PP_GUARD_EVAL_POLICY_CONFIRMED: &str = "pp_guard_eval_policy_confirmed";
pub const PP_GUARD_EVAL_PREVIOUS_WAGE: &str = "pp_guard_eval_previous_wage";
pub const PP_GUARD_EVAL_PROPOSED_SNAPSHOT: &str = "pp_guard_eval_proposed_snapshot";
pub const PP_GUARD_EVAL_NO_PUBLISHED_PAYROLL: &str = "pp_guard_eval_no_published_payroll";
pub const PP_GUARD_EVAL_NO_OTHER_WAGE: &str = "pp_guard_eval_no_other_wage";

pub const PP_GUARD_READINESS_EMPLOYEE_COUNT: &str = "pp_guard_readiness_employee_count";
pub const PP_GUARD_READINESS_PEOPLE_ROW: &str = "pp_guard_readiness_people_row";
pub const PP_GUARD_READINESS_WAGE_ROW: &str = "pp_guard_readiness_wage_row";
pub const PP_GUARD_READINESS_TIME_COUNT: &str = "pp_guard_readiness_time_count";
pub const PP_GUARD_READINESS_COST_COUNT: &str = "pp_guard_readiness_cost_count";
pub const PP_GUARD_READINESS_COST_ROW: &str = "pp_guard_readiness_cost_row";
pub const PP_GUARD_READINESS_HANDOFF_COUNT: &str = "pp_guard_readiness_handoff_count";
pub const PP_GUARD_READINESS_HANDOFF_ROW: &str = "pp_guard_readiness_handoff_row";
pub const PP_GUARD_READINESS_ADVANCE_COUNT: &str = "pp_guard_readiness_advance_count";

const GUARDS: &[NativeGuardStatement] = &[
    NativeGuardStatement {
        kind: PP_GUARD_CONTRACTOR_BATCH_UNIQUE,
        condition: "NOT EXISTS(SELECT 1 FROM hr_payment_batches WHERE company_id=? AND source_type='contractor' AND source_id=? AND status<>'cancelled' AND id<>?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_RETRY_VERSION,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batches WHERE id=? AND company_id=? AND source_type='payroll' AND status='partially_settled' AND version=?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_RETRY_ITEMS,
        condition: "NOT EXISTS(SELECT 1 FROM hr_payment_batch_items WHERE batch_id=? AND status='failed')",
        bind_count: 1,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_EXPORT_ITEM,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batch_items b JOIN hr_payroll_items p ON p.run_id=? AND p.id=? WHERE b.id=? AND b.batch_id=? AND b.status=? AND b.reference=? AND b.person_id=? AND b.payee_name=? AND b.amount_minor=? AND b.currency=? AND p.status='posted' AND p.net_minor=? AND p.currency=? AND p.input_snapshot_json=?)",
        bind_count: 13,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_EXPORT_VERSION,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batches WHERE id=? AND company_id=? AND status='approved' AND version=?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_EXPORT_ITEMS,
        condition: "(SELECT COUNT(*) FROM hr_payment_batch_items WHERE batch_id=? AND status=?)=?",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_POSTED_PAYROLL_SOURCE,
        condition: "EXISTS(SELECT 1 FROM hr_payroll_runs WHERE id=? AND company_id=? AND status='posted')",
        bind_count: 2,
    },
    NativeGuardStatement {
        kind: PP_GUARD_BATCH_PAYMENT_VERSION,
        condition: "EXISTS(SELECT 1 FROM hr_payment_batches WHERE id=? AND company_id=? AND version=? AND status=?)",
        bind_count: 4,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_UNIQUE_CYCLE,
        condition: "NOT EXISTS(SELECT 1 FROM hr_evaluation_definitions WHERE company_id=? AND kind='cycle' AND id<>? AND (payload_json::jsonb->>'year')::integer=?)",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_PERIOD_OVERLAP,
        condition: "NOT EXISTS(SELECT 1 FROM hr_evaluation_assessments WHERE engagement_id=? AND cycle_id=? AND period_start<=? AND period_end>=?)",
        bind_count: 4,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_PERIOD_OVERLAP_UPDATE,
        condition: "NOT EXISTS(SELECT 1 FROM hr_evaluation_assessments WHERE engagement_id=? AND cycle_id=? AND id<>? AND period_start<=? AND period_end>=?)",
        bind_count: 5,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_BASIS_VERSION,
        condition: "COALESCE((SELECT max(version) FROM hr_evaluation_pay_basis WHERE engagement_id=?),0)=?",
        bind_count: 2,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_BASIS_EFFECTIVE,
        condition: "(SELECT version FROM hr_evaluation_pay_basis WHERE engagement_id=? AND effective_from<=? ORDER BY effective_from DESC LIMIT 1)=?",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_POLICY_CONFIRMED,
        condition: "EXISTS(SELECT 1 FROM hr_evaluation_definitions WHERE id=? AND company_id=? AND version=? AND payload_json::jsonb->>'confirmed'='true')",
        bind_count: 3,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_PREVIOUS_WAGE,
        condition: "EXISTS(SELECT 1 FROM hr_compensation_revisions WHERE id=? AND version=? AND status='approved' AND effective_from<? AND (effective_to IS NULL OR effective_to>=?))",
        bind_count: 4,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_PROPOSED_SNAPSHOT,
        condition: "EXISTS(SELECT 1 FROM hr_compensation_revisions c JOIN hr_evaluation_compensation_drafts d ON d.compensation_id=c.id WHERE d.id=? AND c.base_amount_minor=(d.proposed_json::jsonb->>'base_amount_minor')::bigint AND c.hourly_rate_minor=(d.proposed_json::jsonb->>'hourly_rate_minor')::bigint AND c.daily_rate_minor=(d.proposed_json::jsonb->>'daily_rate_minor')::bigint AND c.standard_daily_hours=(d.proposed_json::jsonb->>'standard_daily_hours')::numeric AND c.expected_hours=(d.proposed_json::jsonb->>'expected_hours')::numeric AND c.effective_to IS NOT DISTINCT FROM (d.proposed_json::jsonb->>'effective_to') AND c.components_json=d.proposed_json::jsonb->>'components_json' AND c.currency=d.proposed_json::jsonb->>'currency' AND c.pay_frequency=d.proposed_json::jsonb->>'pay_frequency' AND c.effective_from=d.proposed_json::jsonb->>'effective_from')",
        bind_count: 1,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_NO_PUBLISHED_PAYROLL,
        condition: "NOT EXISTS(SELECT 1 FROM hr_payroll_items i JOIN hr_payroll_runs r ON r.id=i.run_id WHERE i.engagement_id=? AND r.period_end>=? AND r.status IN ('approved','posted'))",
        bind_count: 2,
    },
    NativeGuardStatement {
        kind: PP_GUARD_EVAL_NO_OTHER_WAGE,
        condition: "NOT EXISTS(SELECT 1 FROM hr_compensation_revisions WHERE engagement_id=? AND id NOT IN (?,?) AND status='approved' AND (effective_to IS NULL OR effective_to>=?))",
        bind_count: 4,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_EMPLOYEE_COUNT,
        condition: "(SELECT COUNT(*) FROM hr_engagements e JOIN hr_people p ON p.id=e.person_id WHERE e.company_id=? AND e.pay_group_id=? AND e.currency=? AND e.worker_type='employee' AND e.status IN ('active','ended') AND p.status='active' AND p.merged_into_id IS NULL AND e.start_date<=? AND (e.end_date IS NULL OR e.end_date>=?) AND (?::text IS NULL OR e.id=?))=?",
        bind_count: 8,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_PEOPLE_ROW,
        condition: "EXISTS(SELECT 1 FROM hr_people p JOIN hr_engagements e ON e.person_id=p.id WHERE e.id=? AND p.id=? AND p.company_id=? AND p.status='active' AND p.merged_into_id IS NULL AND p.version=? AND p.legal_name=? AND p.preferred_name IS NOT DISTINCT FROM ?)",
        bind_count: 6,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_WAGE_ROW,
        condition: "EXISTS(SELECT 1 FROM hr_compensation_revisions WHERE id=? AND engagement_id=? AND version=? AND status IN ('active','approved') AND effective_from<=? AND (effective_to IS NULL OR effective_to>=?))",
        bind_count: 5,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_TIME_COUNT,
        condition: "(SELECT COUNT(*) FROM hr_time_entries WHERE engagement_id=? AND work_date BETWEEN ? AND ? AND status='approved')=?",
        bind_count: 4,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_COST_COUNT,
        condition: "(SELECT COUNT(*) FROM hr_payroll_cost_assignments WHERE engagement_id=? AND company_id=? AND status='active' AND effective_from<=? AND (effective_to IS NULL OR effective_to>=?))=?",
        bind_count: 5,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_COST_ROW,
        condition: "EXISTS(SELECT 1 FROM hr_payroll_cost_assignments WHERE id=? AND engagement_id=? AND company_id=? AND status='active' AND evidence_status='verified' AND version=? AND effective_from=? AND effective_to IS NOT DISTINCT FROM ? AND branch_id IS NOT DISTINCT FROM ? AND department_id IS NOT DISTINCT FROM ?)",
        bind_count: 8,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_HANDOFF_COUNT,
        condition: "(SELECT COUNT(*) FROM overtime_payroll_handoffs WHERE engagement_id=? AND work_date BETWEEN ? AND ?)=?",
        bind_count: 4,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_HANDOFF_ROW,
        condition: "EXISTS(SELECT 1 FROM overtime_payroll_handoffs WHERE id=? AND engagement_id=? AND request_version=? AND minutes=? AND work_date=?)",
        bind_count: 5,
    },
    NativeGuardStatement {
        kind: PP_GUARD_READINESS_ADVANCE_COUNT,
        condition: "(SELECT COUNT(*) FROM hr_payroll_advance_repayments r JOIN hr_payroll_advances a ON a.id=r.advance_id WHERE r.company_id=? AND a.engagement_id=? AND a.status='approved' AND r.status IN ('open','reserved') AND r.due_period_start<=? AND r.due_period_end>=? AND (r.payroll_run_id IS NULL OR r.payroll_run_id=?))=?",
        bind_count: 6,
    },
];

pub fn guard_statement(kind: &str) -> Option<&'static NativeGuardStatement> {
    GUARDS.iter().find(|guard| guard.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_are_bounded_select_conditions_only() {
        assert_eq!(GUARDS.len(), 27);
        for guard in GUARDS {
            let upper = guard.condition.to_ascii_uppercase();
            assert!(upper.contains("SELECT"));
            assert!(!upper.contains("INSERT"));
            assert!(!upper.contains("UPDATE"));
            assert!(!upper.contains("DELETE"));
            assert!(!upper.contains("FOR UPDATE"));
            assert!(!upper.contains("FOR SHARE"));
            assert_eq!(guard.condition.matches('?').count(), guard.bind_count);
            assert_eq!(guard_statement(guard.kind).map(|item| item.kind), Some(guard.kind));
        }
        assert!(guard_statement("not_a_guard").is_none());
    }
}
