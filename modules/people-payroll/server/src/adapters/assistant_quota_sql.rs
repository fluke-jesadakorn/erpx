//! People Payroll-owned SQL for the guided-intake `assistant-quota` guard. The
//! company/month count is byte-identical to `agentExpenseMonthlyCount`; binds
//! and the caller's command unit stay outside this owner.

/// Retained expense-AI monthly count, company then month.
pub const EXPENSE_MONTHLY_USAGE_COUNT_SQL: &str =
    "SELECT count(*) FROM expense_ai_usage WHERE company_id=$1 AND month=$2";

#[cfg(test)]
mod tests {
    use super::*;

    const RETAINED: &str = include_str!("agent-ai-usage-projection.ts");

    #[test]
    fn expense_count_matches_the_retained_owner_fragment() {
        assert_eq!(
            EXPENSE_MONTHLY_USAGE_COUNT_SQL,
            "SELECT count(*) FROM expense_ai_usage WHERE company_id=$1 AND month=$2"
        );
        assert!(RETAINED.contains("ppRd32TwoColProjection(\"count(*)\",\"expense_ai_usage\",\"company_id\",\"month\")"));
        assert!(include_str!("pp-read-tail-r32-sources.ts")
            .contains("SELECT ${cols} FROM ${table} WHERE ${c1}=? AND ${c2}=?"));
    }
}
