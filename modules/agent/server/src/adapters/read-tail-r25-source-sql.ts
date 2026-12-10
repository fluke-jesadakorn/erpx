import { agentMonthlyUnionCountHeadSql } from './read-tail-r19-source-sql';

/** Byte-identical Agent monthly-union count head shared by collaboration-ai-sources
 * (five-branch records quota union) and executive-generation-quota (two-branch
 * request/finance union). Both call sites author the same count-from-union prefix
 * and the same company/month predicate tail; only the union body and the optional
 * `calls` alias vary. Each call site keeps its own binds; the native quota owner
 * remains the authority. The single authored head now lives in
 * read-tail-r19-source-sql and is shared with recordsQuotaCountSql. */
export const agentMonthlyUnionCountSql = (union: string, alias: '' | 'calls' = ''): string =>
  agentMonthlyUnionCountHeadSql('count', union, alias);
