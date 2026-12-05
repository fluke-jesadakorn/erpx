//! Finance-owned SQL for the guided-intake `assistant-quota` guard. The dated
//! `finance_ai_usage` projection is byte-identical to `agentFinanceDatedUsage`;
//! this crate owns the token and the caller owns binds and the command unit.

/// Retained Finance dated-usage arm of the assistant-quota turn union.
pub const AGENT_FINANCE_DATED_USAGE_SQL: &str =
    "SELECT company_id,created_at FROM finance_ai_usage";

#[cfg(test)]
mod tests {
    use super::*;

    const RETAINED: &str = include_str!("agent-ai-usage-projection.ts");

    #[test]
    fn dated_usage_matches_the_retained_owner_fragment() {
        assert_eq!(AGENT_FINANCE_DATED_USAGE_SQL, "SELECT company_id,created_at FROM finance_ai_usage");
        assert!(RETAINED.contains("SELECT company_id,created_at FROM finance_ai_usage"));
    }
}
