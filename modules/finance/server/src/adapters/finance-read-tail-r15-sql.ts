/** Byte-identical Finance read-tail SQL shared across point reads and owner projections.
 * Text only: every call site still prepares and executes with its own binds and order. */
export const FINANCE_JOURNALS_JOIN_SQL = "JOIN (SELECT \"id\",\"company_id\",\"chart_id\",\"period_id\",\"journal_number\",\"entry_date\",\"currency\",\"fx_rate_micros\",\"source_type\",\"source_id\",\"memo\",\"status\",\"is_opening\",\"version\",\"created_by\",\"posted_by\",\"posted_at\",\"reversed_by\",\"reversed_at\",\"created_at\",\"updated_at\" FROM finance_journals) j";
