import "server-only";
import {randomUUID} from "node:crypto";
import type {TaskAlertRow} from "@erpx/operations-server/public/staff-task-alerts-contract";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {isTransactionalSqlDatabase,type SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {projectsPackageEnforcementMode,readPurchasedAccesses,companyPurchaseReadLocks,purchaseCommandBoundary,purchaseCommandFailure,runPurchaseBoundary} from "@erpx/commercial-server/public/purchase-command-boundary";
import {purchasedCapabilityPredicate} from "@erpx/commercial-server/public/purchased-capability-sql";
import {projectPurchaseSourceHead} from './read-tail-r32';
import {assignmentViewerSelect} from './read-tail-r28';
import {nativeProjectLock,nativeProjectReadAll,nativeProjectReadFirst,PROJECTS_LOCK_ALERT_SOURCE,PROJECTS_LOCK_ASSIGNMENT_SHARE,PROJECTS_LOCK_PROJECT_SHARE,PROJECTS_RD_ALERT_RECIPIENT_ASSIGNMENTS,PROJECTS_RD_TASK_ALERT_AUTHORITY,PROJECTS_RD_TASK_ALERT_IMAGE} from './native-projects-read';
import {flushFinanceDeferredEffects} from "@erpx/finance-server/public/finance-transactions";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {clearWorkflowCommandAssertions} from "@erpx/workflow-server/public/command-assertion-effects";
/** r19 retained lock-bearing remainder: the two read fragments in
 * projectTaskAlertReadScope (pending-approval recipient witness and
 * assignment-viewer witness) are alert-scope predicates, textually
 * lock-free but semantically lock-gated. They are only evaluated inside
 * withProjectTaskAlert's owned transaction, after the native alert-source
 * exclusive row pin on the queued task and the project/assignment share
 * locks, purchase boundaries and deferred effects, with the image and
 * authority rechecked before commit. Do not move these fragments into the
 * lock-free read-head contract or relax the pin/recheck sequence without
 * explicit instruction. */
const capabilities=['projects.wbs','projects.tasks'];
export async function projectTaskAlertReadScope(now:number){
 if(await projectsPackageEnforcementMode()!=='enforced')return 'TRUE';
 const {projectTaskRecordPolicy}=await import('@erpx/operations-server/public/project-task-record-policy');
 if(!Number.isSafeInteger(now))throw new ApiError(422,'PROJECT_ALERT_CLOCK_REQUIRED','A current scheduled task clock is required.');
 const recipient=`(project_alert_viewer.user_id=t.assignee_user_id OR project_alert_viewer.user_id=d.delegate_user_id OR (t.due_at<${now} AND project_alert_viewer.user_id IN (t.creator_user_id,project_alert_source.owner_user_id)) OR EXISTS(SELECT 1 FROM approval_instances pending_instance JOIN approval_steps pending_step ON pending_step.instance_id=pending_instance.id AND pending_step.state='pending' WHERE pending_instance.company_id=t.company_id AND pending_instance.record_type='task' AND pending_instance.record_id=t.id AND pending_instance.state='pending' AND pending_step.approver_user_id=project_alert_viewer.user_id))`;
 return `(t.project_id IS NULL OR EXISTS(${projectPurchaseSourceHead('project_alert_clock','project_alert_source','1')}project_alert_source.id=t.project_id AND project_alert_source.company_id=t.company_id AND ${capabilities.map(capability=>purchasedCapabilityPredicate('project_alert_source.company_id',capability,'settle-existing','project_alert_clock.now_ms')).join(' AND ')} AND ${scheduledFeaturePredicate('project_alert_source.company_id','projects')} AND EXISTS(SELECT 1 FROM assignments g CROSS JOIN LATERAL (${assignmentViewerSelect}project_alert_clock.now_ms) project_alert_viewer WHERE g.company_id=t.company_id AND iam_assignment_active(g.id,project_alert_viewer.now_ms) AND iam_principal_active(g.user_id,g.company_id,project_alert_viewer.now_ms) AND iam_role_allows(g.role,g.company_id,'records.read') AND ${recipient} AND ${projectTaskRecordPolicy('t.id','t.company_id','project_alert_viewer')})))`;
}
/** Scheduled delivery has no caller Company role to upgrade. Pin one actual
 * current recipient assignment and the queued native task/source/version, then
 * repeat both after the original notice and every deferred owner effect. */
export async function withProjectTaskAlert<Result>(owner:SqlDatabase,selected:TaskAlertRow|undefined,target:{id:string;companyId:string;userId:string;version:number},run:(database:SqlDatabase)=>Promise<Result>):Promise<Result|undefined>{
 const mode=await projectsPackageEnforcementMode();if(mode!=='enforced'){if(mode==='shadow'&&selected?.project_id)await readPurchasedAccesses(owner,mode,target.companyId,capabilities);return run(owner);}
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'PROJECT_TRANSACTION_REQUIRED','Project task alerts require their owned Holding transaction.');
 try{return await owner.transaction(async database=>{
  await database.batch(companyPurchaseReadLocks(database,target.companyId));
  const source=await (await nativeProjectLock(PROJECTS_LOCK_ALERT_SOURCE,[target.id,target.companyId],database)).first<{project_id:string|null;version:number;title:string;due_at:number|null;assignee_user_id:string;creator_user_id:string;state:string;project_owner_id:string|null}>();
  if(!source||source.version!==target.version||['completed','cancelled'].includes(source.state)||selected&&(['project_id','project_owner_id','title','due_at','assignee_user_id','creator_user_id'] as const).some(field=>(selected[field]??null)!==(source[field]??null)))return undefined;
  const before=(await nativeProjectReadFirst<{image:string}>(PROJECTS_RD_TASK_ALERT_IMAGE,[target.id,target.companyId],database))?.image??null;
  const boundaries:{key:string;boundary:NonNullable<ReturnType<typeof purchaseCommandBoundary>>}[]=[];
  let assignment:{id:string;version:number}|null=null;
  if(source.project_id){
   if(!await (await nativeProjectLock(PROJECTS_LOCK_PROJECT_SHARE,[source.project_id,target.companyId],database)).first())return undefined;
   const access=await readPurchasedAccesses(database,mode,target.companyId,capabilities);if(capabilities.some(capability=>!access[capability].settleExisting))return undefined;
   const candidates=(await nativeProjectReadAll<{id:string;version:number}>(PROJECTS_RD_ALERT_RECIPIENT_ASSIGNMENTS,[target.userId,target.companyId],database)).results;
   for(const candidate of candidates){if(await nativeProjectReadFirst<{allowed:unknown}>(PROJECTS_RD_TASK_ALERT_AUTHORITY,[candidate.id,target.userId,target.companyId,candidate.version,target.id,target.companyId],database)){assignment=candidate;break;}}
   if(!assignment)return undefined;await (await nativeProjectLock(PROJECTS_LOCK_ASSIGNMENT_SHARE,[assignment.id],database)).all();
   for(const capability of capabilities){const key=`project-alert:${randomUUID()}`,boundary=purchaseCommandBoundary(database,mode,key,{companyId:target.companyId,capability,purpose:'settle-existing'})!;await runPurchaseBoundary(database,boundary.before);boundaries.push({key,boundary});}
  }
  const result=await run(database);await flushFinanceDeferredEffects(database);
  if(!before||before!==((await nativeProjectReadFirst<{image:string}>(PROJECTS_RD_TASK_ALERT_IMAGE,[target.id,target.companyId],database))?.image??null))throw new ApiError(409,'PROJECT_ALERT_SOURCE_CHANGED','The queued Project task source changed before alert commit.');
  if(assignment&&!await nativeProjectReadFirst<{allowed:unknown}>(PROJECTS_RD_TASK_ALERT_AUTHORITY,[assignment.id,target.userId,target.companyId,assignment.version,target.id,target.companyId],database))throw new ApiError(403,'PROJECT_ALERT_AUTHORITY_CHANGED','The current Project alert recipient authority changed.');
  const observations=await runPurchaseBoundary(database,boundaries.flatMap(({key,boundary})=>[...boundary.after,clearWorkflowCommandAssertions(database, key)]));boundaries[0]?.boundary.observe?.(observations);return result;
 });}catch(error){throw purchaseCommandFailure(error)??error;}
}
