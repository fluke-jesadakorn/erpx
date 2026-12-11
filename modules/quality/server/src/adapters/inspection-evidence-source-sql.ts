/** Single full-head template for the Executive Quality evidence/metric reads.
 * Callers own the projection, FROM relation and tail; spacing is emitted
 * byte-identically to the former inline copies. No read here acquires a lock. */
export const evidenceHead = (projection: string, from: string, tail: string) => `SELECT ${projection}${from}${tail}`;
