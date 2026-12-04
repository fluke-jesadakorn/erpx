import 'server-only';
/** Canonical byte-identical SELECT-only owner read fragment shared across People Payroll
 * adapters (G4 read-tail r23). Every other fixed fragment in this module moved to a native
 * People Payroll read or guard kind; only the expense AI usage-months fragment remains
 * because out-of-scope owner modules splice it into dynamic UNION ALL queries. */
export const PP_RD23_EXPENSE_AI_USAGE_MONTHS_SQL = 'SELECT company_id,month FROM expense_ai_usage';
