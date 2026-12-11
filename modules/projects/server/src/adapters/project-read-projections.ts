import {staffProjectByRefHead} from './read-tail-r34';
import {notExistsRow} from './read-tail-r37';
import {memberExistsSql} from './read-tail-r38';
import {projectPointReadSql} from './read-tail-r39';
import contract from './project-read-projections.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);
/** Native joined facts preserve the caller's transaction and original SQL snapshot. The
 * allocation-sum, task-member and owner-or-member fragments are the Rust-owned
 * read-projection contract (r19); only closed alias/user slots are filled here. */
const allocationSumSql = contract.allocationSum;
export const projectReadProjection = {
    "taskBinding": "LEFT JOIN staff_project_task_packages b ON b.task_id=t.id",
    "expenseProject": "JOIN staff_projects p ON p.id=? AND p.company_id=?",
    "allocatedExpense": `${allocationSumSql}),0)`,
    "otherAllocation": `${allocationSumSql} AND a.id!=?),0)`,
    "taskProject": "LEFT JOIN staff_projects p ON p.id=t.project_id AND p.company_id=t.company_id",
    "taskMember": memberExistsSql('', 'pm', 't', 'project_id', '?'),
    "hasTaskBinding": notExistsRow('staff_project_task_packages','b','b.task_id=t.id')
} as const;
/** Owner facts used inside existing joined task and handover snapshots. */
export function projectTaskOwnerSql(task:string,user:string){return `EXISTS(${staffProjectByRefHead('1','hp',`${task}.project_id`,`${task}.company_id`,' ','\n      ')} AND iam_same_person(hp.owner_user_id,${user},${task}.company_id))`;}
export function projectTaskMemberSql(task:string,user:string){return fill(fill(contract.taskMember,'{task}',task),'{user}',user);}
/** Owner-or-member scope shared by structure handoff reads and executive milestone cohorts. */
export function projectOwnerOrMemberSql(alias:string){return fill(contract.ownerOrMember,'{alias}',alias);}
/** Byte-identical owner-or-member scope shared by the Projects collaboration-home,
 * staff and executive metric reads; one definition keeps every source relation and
 * bind order identical. */
export const projectMemberScopeSql = `(p.owner_user_id=? OR ${memberExistsSql('', 'm', 'p', 'id', '?')})`;
/** Member-scope assertion guard shared by the Projects Social audience guard
 * and the Operations staff-task guard. The closed point-read tail now lives in
 * read-tail-r39; the scope fragment and bind order stay exactly as before. */
export const projectMemberScopeGuard = (scope: string) => projectPointReadSql('existence','member-guard',scope);
/** Byte-identical owner-or-member scope with column-ref viewer aliases shared by
 * the Projects social audience, social purchase, evaluation source and audience
 * statement reads. Only the aliases, id column and EXISTS gap vary; the source
 * relation and bind order stay exactly as in the former inline copies. */
export const projectOwnerOrMemberColumnSql = (project: string, user: string, member: string, id = 'id', gap = '') =>
    `(${project}.owner_user_id=${user} OR ${memberExistsSql(gap, member, project, id, user)})`;
export function projectHandoverSourceSql(post:string,user:string){return `${staffProjectByRefHead('1','hp','hs.source_id',`${post}.company_id`)}
          AND (iam_same_person(hp.owner_user_id,${user},hp.company_id)
            OR ${memberExistsSql('', 'hm', 'hp', 'id', user)})`;}

export function socialProjectAudienceSql(alias:string){return `${staffProjectByRefHead('1','pr',`${alias}.audience_id`,`${alias}.company_id`)}
      AND ${projectOwnerOrMemberColumnSql('pr','a.user_id','pm','id','\n        ')}`;}
