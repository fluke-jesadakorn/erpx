import {assignmentReadSql} from "@erpx/identity-access-server/public/record-source-authority";
import {projectAssignmentScopeSql} from "@erpx/projects-server/adapters/package-obligations";
import contract from './canonical-read-heads.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);
/** Byte-identical current-assignment authority read shared by the Project
 * purchase and metric gates. Alias, permission and the closed `multiline`
 * separator are the only degrees of freedom; each emitted statement stays
 * exactly as its former inline literal. The frozen head is the Rust-owned
 * canonical-heads contract; no SQL comes from a caller. */
export const projectAssignmentAuthorityReadSql = (alias: string, permission: string, multiline = false) =>
  fill(fill(fill(contract.assignmentAuthorityRead,'{assignment}',assignmentReadSql(alias,permission)),'{gap}',multiline ? "\n " : " "),'{scope}',projectAssignmentScopeSql(alias));
