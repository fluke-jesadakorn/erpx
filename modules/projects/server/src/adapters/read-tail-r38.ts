import contract from './canonical-read-heads.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);
/** Byte-identical SQL witnesses for the Projects read tail (r38).
 * Only closed gaps, aliases, id columns and binds vary. The relation, equality
 * order, projection columns and bind order stay byte-identical to the former
 * inline literals; no caller-supplied SQL or free column list enters either
 * helper. Callers keep their own locks, binds, result types and trailing SQL.
 * The frozen frames are the Rust-owned canonical-heads contract. */

/** Closed member-EXISTS witness. `staff_project_members` is fixed; only the
 * leading gap, member/project aliases, id column and user bind vary. */
export const memberExistsSql = (gap: string, member: string, project: string, id: string, user: string) =>
  fill(fill(fill(fill(fill(contract.memberExists,'{gap}',gap),'{member}',member),'{project}',project),'{id}',id),'{user}',user);


