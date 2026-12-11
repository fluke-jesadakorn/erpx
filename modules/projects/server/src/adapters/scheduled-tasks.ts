import "server-only";
import {randomUUID} from "node:crypto";
import type {TaskAlertRow} from "@erpx/operations-server/public/staff-task-alerts-contract";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {isTransactionalSqlDatabase,type SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {projectsPackageEnforcementMode,readPurchasedAccesses,companyPurchaseReadLocks,purchaseCommandBoundary,purchaseCommandFailure,runPurchaseBoundary} from "@erpx/commercial-server/public/purchase-command-boundary";

import {nativeProjectLock,nativeProjectReadAll,nativeProjectReadFirst,PROJECTS_LOCK_ALERT_SOURCE,PROJECTS_LOCK_ASSIGNMENT_SHARE,PROJECTS_LOCK_PROJECT_SHARE,PROJECTS_RD_ALERT_RECIPIENT_ASSIGNMENTS,PROJECTS_RD_TASK_ALERT_AUTHORITY,PROJECTS_RD_TASK_ALERT_IMAGE} from './native-projects-read';
import {flushFinanceDeferredEffects} from "@erpx/finance-server/public/finance-transactions";
import {clearWorkflowCommandAssertions} from "@erpx/workflow-server/public/command-assertion-effects";
/** r19 retained lock-bearing remainder: withProjectTaskAlert below is
 * lock-gated (native alert-source exclusive row pin, project/assignment
 * share locks, purchase boundaries, image/authority recheck). The former
 * projectTaskAlertReadScope r53 fragment producer retired to the native
 * Operations alert-recipient kinds and the Rust composition alert scopes;
 * do not reintroduce it here. */
const capabilities=['projects.wbs','projects.tasks'];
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
