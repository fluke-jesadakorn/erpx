/** Frozen Projects read-projection fragments owned by the native contract
 * (`project_read_projections.rs`, r19; member-exists head r38). Inlined so
 * executive collection never reaches across packages for the Projects JSON
 * contract. Only closed aliases and binds vary; nothing is executed here. */
export const projectDependencyRowsHead = 'SELECT 1 FROM staff_project_milestone_dependencies ';
export const projectOwnerOrMemberSql = (alias: string) =>
  `(iam_same_person(${alias}.owner_user_id,?,${alias}.company_id) OR EXISTS(SELECT 1 FROM staff_project_members member WHERE member.project_id=${alias}.id AND iam_same_person(member.user_id,?,${alias}.company_id)))`;
export const projectOwnerOrMemberColumnSql = (project: string, user: string, member: string, id = 'id') =>
  `(${project}.owner_user_id=${user} OR EXISTS(SELECT 1 FROM staff_project_members ${member} WHERE ${member}.project_id=${project}.${id} AND ${member}.user_id=${user}))`;
