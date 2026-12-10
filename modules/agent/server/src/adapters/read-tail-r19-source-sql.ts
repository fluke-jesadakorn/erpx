/** The one monthly-union count head shared by `recordsQuotaCountSql`
 * (records-ai-quota) and `agentMonthlyUnionCountSql` (read-tail-r25). Both
 * author the same count-from-union prefix and company/month predicate tail;
 * only the union body, the count casing (`count` vs `COUNT`) and the optional
 * `calls` alias vary. Each wrapper keeps its own binds and signature; the
 * native quota owner remains the authority. */
export const agentMonthlyUnionCountHeadSql = (
  count: 'count' | 'COUNT',
  union: string,
  alias: '' | 'calls' = '',
): string =>
  `(SELECT ${count}(*) FROM (${union})${alias ? ` ${alias}` : ''} WHERE company_id=? AND month=?)`;
