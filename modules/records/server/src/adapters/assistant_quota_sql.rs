//! Records-owned SQL for the guided-intake `assistant-quota` guard. The
//! company/month count is byte-identical to `agentRequestMonthlyCount`, with
//! the retained `count` alias and int cast; binds stay with the caller.

/// Retained request-AI monthly count, company then month.
pub const REQUEST_MONTHLY_USAGE_COUNT_SQL: &str =
    "SELECT count(*)::int count FROM request_ai_usage WHERE company_id=$1 AND month=$2";

#[cfg(test)]
mod tests {
    use super::*;

    const RETAINED: &str = include_str!("ai-usage-projection.ts");

    #[test]
    fn request_count_matches_the_retained_owner_fragment() {
        assert_eq!(
            REQUEST_MONTHLY_USAGE_COUNT_SQL,
            "SELECT count(*)::int count FROM request_ai_usage WHERE company_id=$1 AND month=$2"
        );
        assert!(RETAINED.contains("'count(*)::int count'"));
        assert!(RETAINED.contains("'request_ai_usage'"));
        assert!(RETAINED.contains("' WHERE company_id=? AND month=?'"));
    }
}
