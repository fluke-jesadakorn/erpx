/** G4 / retire.finance.read-tail-r50 safe NEW read-tail SQL families.
 *
 * Every export renders byte-identical text to the literal it replaces. Callers
 * keep their own binds, outer EXISTS, row locks, materialized clock CTEs,
 * advisory/native/write guards and prior r15-r49 helpers are untouched.
 */

/** Scalar clock probe: one predicate evaluated against one materialized clock. */
export const clockProbeSql = (predicate: string, clock: string) => `(SELECT ${predicate} FROM ${clock})`;

