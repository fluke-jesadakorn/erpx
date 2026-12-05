// Shared owner-local parameterized family for the Records projection-source
// single-row reads. Both members render their exact prior SQL byte-for-byte;
// only the admitted source, alias and predicate differ. Read only: no writer,
// lock or native composition token. The spaced read head is admitted once by
// the shared r32 renderer, so this guard carries no inline statement token.
import { projectionColumnHeadSql } from './read-tail-r32-sql';
export const projectionSourceGuardSql = (source: string, alias: string, predicate: string) =>
  projectionColumnHeadSql('1', `(${source}) ${alias}`, ` WHERE ${predicate}`);
