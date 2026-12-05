import 'server-only';
import { OPERATIONS_PROJECTION_FROM_SOURCE } from './read-tail-r58-sources';
/** Alias-qualified select-all head, rendered from the canonical owner
 *  projection helper. The retired inline alias-qualified literal is gone;
 *  every rendering stays byte-identical to the pre-r63 owner statements. */
export const operationsAliasSelectAll = (alias: string, table: string, tail: string) =>
  OPERATIONS_PROJECTION_FROM_SOURCE(`${alias}.*`, `${table} ${alias}`, `WHERE ${tail}`, false);
