import 'server-only';
/** Canonical active-delegation clock window shared by Operations task readers.
 *  Select/alias/source/clock/tail parameterized so each caller renders byte-identical SQL;
 *  `pad` varies the clause separator for the multi-line handover rendering. */
export const operationsActiveDelegationSql = (
  select: string,
  alias: string,
  task: string,
  company: string,
  clock: string,
  tail = '',
  sep = ' ',
  pad = ' AND ',
) => `SELECT ${select} FROM staff_task_delegations ${alias} WHERE ${alias}.task_id=${task}${pad}${alias}.company_id=${company}${sep}AND ${alias}.status='active'${pad}${alias}.starts_at<=${clock}${pad}${alias}.expires_at>${clock}${tail}`;
