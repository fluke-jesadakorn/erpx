/** G4 / retire.finance.read-tail-r44 safe NEW read-tail SQL families.
 *
 * Every export renders byte-identical text to the literal it replaces. Callers
 * keep their own binds, result types and transaction; nothing here is cached or
 * executed. Row-lock, tax, assertion, native and r15-r43 helpers are untouched.
 */
export const FINANCE_SCOPE_BIND_SQL = 'SELECT ?::text company_id,?::text branch_id,?::text department_id';

