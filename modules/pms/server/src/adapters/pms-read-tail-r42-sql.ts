/** Byte-identical PMS read-tail r42 query heads shared across owner-local sources.
 * Text only: every consumer keeps its own suffix, binds, result type and
 * transaction; nothing is cached or executed here. Variants come from closed
 * unions owned by this module, never caller SQL. Locking reads, the r17-r41
 * fragments and the native read registry stay untouched. */

/** Rank 2: pending correction fact head. The scoping tail stays at sites. */
export const PMS_CORRECTION_FACT_HEAD_SQL = "SELECT 'correction',c.id,c.version,c.status FROM pms_charge_corrections c";


