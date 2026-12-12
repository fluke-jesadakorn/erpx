import 'server-only';
import { fill, fragments } from './read-fragments';
/** Native-owned bare head shared by the closed projection renderers; callers keep their exact column, separator and tail fragments. */
export const selectHeadSql = fragments.selectHead;
/** Native-owned table-scoped EXISTS head shared by the approval and flow version guards; callers keep their exact WHERE tail and bind order. */
export const tableExistsGuardSql = (table: string, tail: string): string =>
  fill(fragments.tableExistsGuard, { table, tail });
