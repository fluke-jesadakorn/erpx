/** G4 / retire.finance.read-tail-r43 safe NEW read-tail SQL families.
 *
 * Every export renders byte-identical text to the literal it replaces. Callers
 * keep their own binds, result types and transaction; nothing here is cached or
 * executed. Row-lock, tax, assertion, native and r15-r42 helpers are untouched.
 */

export const journalLineCountSql = (journalRef: string) => `SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=${journalRef}`;

