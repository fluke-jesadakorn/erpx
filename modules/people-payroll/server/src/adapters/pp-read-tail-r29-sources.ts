import 'server-only';
/** Canonical parameterized SELECT-only owner read fragments shared across People Payroll
 * adapters (G4 read-tail r29). Each builder/constant owns one read-only literal copied verbatim
 * from its former inline copies; consumers import it and keep no local copy. Every family here
 * is a pure read (no INSERT, UPDATE, DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock)
 * and is not covered by the r19-r28 canonical modules. Lock-bearing reads stay untouched. */

/** Active IAM role witness keyed by an assignment role and company. */
export const PP_RD29_IAM_ROLE_ACTIVE_SQL = `EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=a.role AND role.company_id IN ('*',a.company_id) AND role.status='active')`;

