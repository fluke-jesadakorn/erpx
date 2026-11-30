import 'server-only';
import contract from './read-head-sources.json' with { type: 'json' };

/** Rank 2 universal projection head shared by the Customer Authority r24-r36
 *  projection helpers (G4 read-tail r40, retired into the native head contract
 *  at r48). The statement template lives in `read-head-sources.json`, bound into
 *  the native owner with `include_str!`; this renderer substitutes only closed
 *  projection/tail fragments and carries no SQL literal. Callers keep their own
 *  source, predicate, prepared statement and binds, so every rendered statement
 *  stays byte-identical to the pre-dedupe literal. Text only: no execution, no
 *  writes, no locks. The r21-r39 helpers, named wrappers, native kinds and
 *  eligibility helpers stay untouched. */
const heads = contract as { readonly selectHead: string };

export const selectProjection = (projection: string, tail = '') =>
  heads.selectHead.replace('{projection}', () => projection).replace('{tail}', () => tail);
