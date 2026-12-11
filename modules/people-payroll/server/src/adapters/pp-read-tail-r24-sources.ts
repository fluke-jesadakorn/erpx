import 'server-only';
/** Canonical byte-identical SELECT-only owner read fragments shared across People Payroll
 * adapters (G4 read-tail r24). Each constant owns one parameterized or byte-identical literal
 * copied verbatim from its former inline copies; consumers import it and keep no local copy.
 * All are pure reads: no INSERT, UPDATE, DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock.
 * Families here are not covered by the r19-r23 canonical modules; prior constants untouched. */
export const PP_RD24_TARGET_ID_SQL = 'SELECT s.id target_id';
