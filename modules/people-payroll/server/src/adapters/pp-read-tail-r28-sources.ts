import 'server-only';
/** Canonical parameterized SELECT-only owner read fragments shared across People Payroll
 * adapters (G4 read-tail r28). Each builder owns one read-only literal copied verbatim from
 * its former inline copies; consumers import it and keep no local copy. Every family here
 * is a pure read (no INSERT, UPDATE, DELETE, LOCK TABLE, FOR UPDATE/SHARE or advisory lock)
 * and is not covered by the r19-r27 canonical modules. Lock-bearing reads stay untouched. */

/** Payroll source-owner existence witness; `idSql` is a raw id expression, `extra` a predicate. */
export const ppRd28SourceExistsByIdSql = (table: string, idSql: string, extra: string) =>
  `EXISTS(SELECT 1 FROM ${table} s WHERE s.id=${idSql}${extra})`;
