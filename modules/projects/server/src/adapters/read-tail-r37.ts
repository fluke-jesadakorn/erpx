import contract from './canonical-read-heads.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);
/** Byte-identical SQL frames for the Projects read tail (r37).
 * Only closed relations, aliases, predicates and source names vary; every
 * caller keeps its own binds, locks, result types and trailing clauses.
 * The frozen frames are the Rust-owned canonical-heads contract. */
export const notExistsRow = (relation: string, alias: string, predicate: string) =>
  fill(fill(fill(contract.notExistsRow,'{relation}',relation),'{alias}',alias),'{predicate}',predicate);

type FactUnionArm = {kind: string; head: string; tail: string};
type FactUnionSources = {readonly tasks: string; readonly templates: string; readonly schedules: string};
/** Closed milestone/task/routine-template/routine-schedule UNION group. The
 * call site supplies the leading newline and space; every later gap, CASE
 * WHEN, NOT IN list, IS DISTINCT FROM and LEFT JOIN stays byte-identical. */
export const projectFactUnionArms = (s: FactUnionSources) => {
  const arms: FactUnionArm[] = [
    {
      kind: 'milestone',
      head: 'm.id,m.version,m.state,',
      tail: contract.factUnionMilestoneTail,
    },
    {
      kind: 'task',
      head: `t.id,t.version,t.state,p.id IS NULL OR t.state NOT IN ('completed','cancelled')`,
      tail: fill(contract.factUnionTaskTail,'{tasks}',s.tasks),
    },
    {
      kind: 'routine-template',
      head: `t.id,t.version,CASE WHEN t.published=1 THEN 'published' ELSE 'draft' END,p.id IS NULL OR t.published=1`,
      tail: `FROM (${s.templates}) t CROSS JOIN scope LEFT JOIN projects p ON p.id=t.project_id WHERE scope.is_base AND t.company_id=scope.company_id AND t.project_id IS NOT NULL`,
    },
    {
      kind: 'routine-schedule',
      head: `s.id,s.version,s.state,p.id IS NULL OR s.state='active' OR s.company_id IS DISTINCT FROM t.company_id`,
      tail: `FROM (${s.schedules}) s JOIN (${s.templates}) t ON t.id=s.template_id CROSS JOIN scope LEFT JOIN projects p ON p.id=t.project_id
 WHERE scope.is_base AND s.company_id=scope.company_id AND t.project_id IS NOT NULL`,
    },
  ];
  return arms.map(a => fill(fill(fill(contract.factUnionArm,'{kind}',a.kind),'{head}',a.head),'{tail}',a.tail)).join('\n ');
};
