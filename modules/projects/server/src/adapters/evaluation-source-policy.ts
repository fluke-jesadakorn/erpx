import "server-only";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";

import {projectsPackageEnforcementMode,readPurchasedAccess} from "@erpx/commercial-server/public/purchase-command-boundary";
import {purchasedCapabilityPredicate} from "@erpx/commercial-server/public/purchased-capability-sql";
import {projectTaskRecordPolicy} from "@erpx/operations-server/public/project-task-record-policy";
import {projectOwnerOrMemberColumnSql} from "@erpx/projects-server/adapters/project-read-projections";
import {scopeBindProjection} from './read-tail-r39';
import contract from './evaluation-read-sources.json' with {type:'json'};
import heads from './canonical-read-heads.json' with {type:'json'};
const fill = (template: string, slot: string, value: string) => template.split(slot).join(value);

/** Native-owned source identity UNION. The exact bytes live in the Rust-owned
 * `evaluation-read-sources.json` contract; callers still use the rendered text
 * as a read-only source projection with no binds. */
export const nativeSources=contract.nativeSources;
export function visibleSource(actor:WorkContext,id:string,company:string,kind?:'project'|'task'){
 const viewer='project_source_viewer',taskPolicy=projectTaskRecordPolicy('native.id','native.company_id',viewer);
 const current=fill(heads.evaluationCurrent,'{viewer}',viewer);
 const member=projectOwnerOrMemberColumnSql('p',`${viewer}.user_id`,'m');
 const purchase=['projects.wbs','projects.tasks','projects.time','projects.costs','projects.handover'].map(code=>`(native.capability='${code}' AND ${purchasedCapabilityPredicate('native.company_id',code,'history',`${viewer}.now_ms`)})`).join(' OR ');
 return {sql:`EXISTS(WITH ${viewer} AS MATERIALIZED ${scopeBindProjection('viewer-clock')}
 ${fill(fill(heads.evaluationVisibleHead,'{sources}',nativeSources),'{viewer}',viewer)}
 WHERE ${kind?`native.kind='${kind}' AND `:''}native.id=${id} AND native.company_id=${company} AND ${hasPermission(actor,'records.read')?'TRUE':'FALSE'} AND ${current} AND (${purchase})
 AND CASE WHEN native.kind='task' THEN ${taskPolicy} ELSE ${member}
 AND (native.kind<>'work_log' OR iam_same_person(p.owner_user_id,${viewer}.user_id,p.company_id) OR iam_same_person(native.source_user_id,${viewer}.user_id,p.company_id))
 AND (native.kind<>'allocation' OR ${hasPermission(actor,'finance.read')?'TRUE':'FALSE'} AND iam_role_allows(${viewer}.role,p.company_id,'finance.read') AND (${viewer}.branch_id IS NULL OR p.branch_id=${viewer}.branch_id) AND (${viewer}.department_id IS NULL OR p.department_id=${viewer}.department_id)) END)`,args:[actor.userId,actor.assignmentId,actor.role,actor.branchId,actor.departmentId]};
}
export async function evaluationProjectReadScope(database:SqlDatabase,actor:WorkContext,kind:'project'|'task'){
 const mode=await projectsPackageEnforcementMode();if(mode!=='enforced'){if(mode==='shadow')await readPurchasedAccess(database,mode,{companyId:actor.companyId,capability:kind==='project'?'projects.wbs':'projects.tasks'});return {where:'TRUE',args:[] as unknown[]};}
 const alias=kind==='project'?'evaluation_project':'evaluation_task',scope=visibleSource(actor,`${alias}.id`,`${alias}.company_id`,kind);return {where:scope.sql,args:scope.args};
}
