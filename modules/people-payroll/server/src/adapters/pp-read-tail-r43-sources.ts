import 'server-only';
/** Canonical parameterized SELECT-only owner read builders shared across People Payroll
 * adapters (G4 read-tail r43). Each builder owns one read-only literal copied verbatim from
 * its former inline copies; consumers import it and keep no local copy. Every family here
 * is a pure read (no INSERT/UPDATE/DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock)
 * and is not covered by the r1-r42 canonical modules. Lock-bearing reads, native kinds,
 * cross-owner projections and r1-r42 modules stay untouched. */

/** Policy-versioned AI reservation source head; no binds. */
export const ppRd43AiReservationProjection = (cols: string) =>
  `SELECT ${cols} FROM expense_ai_proposals WHERE finance_policy_version IS NOT NULL`;
