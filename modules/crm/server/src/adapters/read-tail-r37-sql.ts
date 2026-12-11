import { crmProjectionFromSql } from './read-tail-r46-sql';

/** G4 / retire.crm.read-tail-r37 byte-identical read heads.
 *
 * Three owner-local read families share one renderer each: the two single
 * company-key source reads, the two executive metric breakdown projections and
 * the two qualified Sales opportunity reads. Callers pass their own projection,
 * source, aggregation and tail so rendered SQL and bind order stay byte-identical
 * to the retired inline literals. Locks, command-receipt reads, native command
 * kinds and the r8-r36 families are untouched. The r47 owned-source list
 * renderer owns the shared SELECT/FROM/WHERE head.
 */

/** Qualified Sales opportunity read head. Callers pass the projection, the
 * lead/opportunity join and the full predicate/tail; rendered SQL and bind order
 * stay byte-identical to the retired inline statements. */
export const crmSalesOpportunitySql = (projection: string, from: string, tail: string) =>
  crmProjectionFromSql(projection, `${from} WHERE ${tail}`);
