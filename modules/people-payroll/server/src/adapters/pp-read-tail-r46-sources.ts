import 'server-only';
/** Canonical parameterized SELECT-only owner read builders shared across People Payroll
 * adapters (G4 read-tail r46). Each builder owns one read-only literal pattern copied
 * verbatim from its former inline copies; consumers import it and keep no local copy.
 * Every family here is a pure read (no INSERT/UPDATE/DELETE, LOCK TABLE, FOR UPDATE/SHARE
 * or advisory lock) and is not covered by the r1-r45 canonical modules. Lock-bearing
 * reads, native kinds, cross-owner projections and r1-r45 modules stay untouched. */

/** Named JOIN source fragment. The columns, table and alias are fixed owner source
 * fragments; the fragment carries no SQL binds. */
export const ppRd46NamedJoinSource = (cols: string, table: string, alias: string) =>
  `JOIN (SELECT ${cols} FROM ${table}) ${alias}`;
