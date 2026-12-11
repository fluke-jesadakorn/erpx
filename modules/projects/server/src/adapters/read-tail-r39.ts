import contract from './canonical-read-heads.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);

/** Byte-identical aliased staff_projects point-read tail shared by the Projects
 * member-scope guard, purchase source and attachment owner reads. Closed head and
 * shape keys own the projection columns, wrapper and whitespace gaps; the scope
 * was already caller-owned at every former site and its bind order is preserved.
 * No lock, join or native source text is emitted here. */
type PointReadKind = 'existence' | 'purchase-source' | 'attachment-owner';
type PointReadShape = 'member-guard' | 'purchase' | 'attachment';
type PointReadShapeSpec = {prefix: string;headGap: string;whereGap: string;beforeAnd: string;afterAnd: string;suffix: string};
const pointReadHeads: Record<PointReadKind, string> = {
  existence: '1',
  'purchase-source': 'p.id,p.company_id,p.branch_id,p.department_id,p.owner_user_id',
  'attachment-owner': 'p.company_id,p.branch_id,p.department_id,p.version,p.lifecycle_status,\n      CASE WHEN iam_same_person(p.owner_user_id,?,p.company_id) THEN 1 ELSE 0 END is_owner',
};
const pointReadShapes: Record<PointReadShape, PointReadShapeSpec> = {
  'member-guard': {prefix: 'EXISTS(', headGap: ' ', whereGap: ' ', beforeAnd: ' ', afterAnd: ' ', suffix: ')'},
  purchase: {prefix: '', headGap: ' ', whereGap: '\n ', beforeAnd: '\n ', afterAnd: ' ', suffix: ''},
  attachment: {prefix: '', headGap: '\n      ', whereGap: ' ', beforeAnd: ' ', afterAnd: '\n      ', suffix: ''},
};
export const projectPointReadSql = (kind: PointReadKind, shape: PointReadShape, scope: string) => {
  const head = pointReadHeads[kind], spec = pointReadShapes[shape];
  if (!head || !spec) throw new Error(`Unknown Projects point read: ${kind}/${shape}`);
  return fill(fill(fill(fill(fill(fill(fill(fill(contract.pointRead,'{prefix}',spec.prefix),'{head}',head),'{headGap}',spec.headGap),'{whereGap}',spec.whereGap),'{beforeAnd}',spec.beforeAnd),'{afterAnd}',spec.afterAnd),'{scope}',scope),'{suffix}',spec.suffix);
};
