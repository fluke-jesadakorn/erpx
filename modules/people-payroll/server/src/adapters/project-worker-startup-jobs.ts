import 'server-only';
import { ppRdRound6ProjectionByTwoPred } from './pp-read-tail-round6-sources';
import {nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_PROJECT_WORKER_ENGAGEMENT} from './native-people-payroll-read';
import { ppRd33FourColByIdCompany } from './pp-read-tail-r33-sources';
import {projectWorkerCommandEvidenceImage} from '@erpx/workflow-server/public/project-worker-startup-evidence';
import {randomUUID} from 'node:crypto';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {projectWorkerStartupJobAuthority,projectWorkerStartupSubject,projectWorkerAppliedEvidenceImage} from '@erpx/identity-access-server/public/project-worker-startup-subject';
import {projectWorkerOrganizationSource} from '@erpx/organization-server/public/project-worker-startup-sources';
import {checkPurchasedCapability,purchaseCommandBoundary} from '@erpx/commercial-server/public/purchase-command-boundary';
import { assertProductionModuleEnabled } from "@erpx/pms-server/public/feature-availability";
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import {workerStartupSourcePolicy,workerPlacementSourceRows,workerPlacementMarkedRows,learningWorkerPlacementMarkedRows,projectWorkerPlacementTerminalRows,type WorkerStartupConsumer} from '@erpx/people-payroll-server/adapters/project-worker-startup-source-sql';
import {projectWorkerSourceChanged,projectWorkerSourceLocks} from '@erpx/people-payroll-server/adapters/project-worker-startup-unit';
import {projectWorkerPersonImage,parseJson,projectWorkerPersonUser} from '@erpx/people-payroll-server/adapters/project-worker-startup-state';
import {clearWorkflowCommandAssertions} from "@erpx/workflow-server/public/command-assertion-effects";
/** Fixed raw marker detection, existing tables only and safe before1063. */
export const projectWorkerJobMarkedPredicate=`EXISTS(SELECT 1 FROM (${workerPlacementMarkedRows}) project_worker_marked WHERE project_worker_marked.id=c.id)`;
/** Preflight selects a unit, never authorizes it. The exact case and native
 * proof are repeated under all leases; a unit never switches into fallback. */
export function projectWorkerJobPreflight(database:SqlDatabase,now:number){return database.prepare(`SELECT c.id,c.company_id,CASE WHEN EXISTS(SELECT 1 FROM (${learningWorkerPlacementMarkedRows}) learning_source WHERE learning_source.id=c.id) THEN 'learn' ELSE 'projects' END consumer FROM people_lifecycle_cases c WHERE c.status='scheduled' AND c.effective_at<=? AND c.next_attempt_at<=? AND ${projectWorkerJobMarkedPredicate} ORDER BY c.effective_at,c.id LIMIT 1`).bind(now,now).first<{id:string;company_id:string;consumer:WorkerStartupConsumer}>();}
export function projectWorkerJobSourceLocks(database:SqlDatabase){return projectWorkerSourceLocks(database,true);}
export async function prepareProjectWorkerJob(database:SqlDatabase,target:{id:string;company_id:string;consumer:WorkerStartupConsumer}){
 const policy=workerStartupSourcePolicy(target.consumer),projectWorkerCapabilities=policy.capabilities,changed=()=>projectWorkerSourceChanged(target.consumer);
 const source=await database.prepare(`SELECT source.*,c.version,c.created_by,c.authorizing_assignment_id,c.definition,c.review_snapshot,c.status,c.effective_at,r.actor_id,r.authority_json FROM (${workerPlacementSourceRows}) source JOIN people_lifecycle_cases c ON c.id=source.id AND c.company_id=source.company_id JOIN command_receipts r ON r.command_id=source.command_id WHERE source.id=? AND source.company_id=? AND source.consumer=?`).bind(target.id,target.company_id,target.consumer).first<{id:string;company_id:string;person_id:string;engagement_id:string;account_id:string;version:number;status:string;created_by:string;actor_id:string;authorizing_assignment_id:string;authority_json:string;definition:unknown;review_snapshot:unknown;effective_at:number;proof:unknown}>();
 if(!source||source.status!=='scheduled')throw changed();
 const saved=parseJson<Record<string,unknown>>(source.authority_json),definition=parseJson<Record<string,unknown>>(source.definition),beforeAccount=await projectWorkerStartupSubject(database,source.company_id,source.account_id),beforeAuthority=await projectWorkerStartupJobAuthority(database,source.company_id,source.actor_id,saved),beforeOrg=await projectWorkerOrganizationSource(database,source.company_id),beforeEngagement=(await nativePeoplePayrollReadAll<Record<string,unknown>>(PEOPLE_PAYROLL_RD_PROJECT_WORKER_ENGAGEMENT,[source.engagement_id,source.person_id,source.company_id],database)).results[0]??null;
 if(!beforeAccount||!beforeAuthority||!beforeEngagement||saved.assignmentId!==source.authorizing_assignment_id||source.created_by!==source.actor_id)throw changed();
 const managerImage=typeof definition.managerPersonId==='string'?await projectWorkerPersonImage(database,source.company_id,definition.managerPersonId):null;
 const person=await projectWorkerPersonUser(database,source.person_id,source.company_id);if(person?.user_id!==source.account_id)throw changed();
 for(const feature of policy.releases)await assertProductionModuleEnabled(database,source.company_id,feature);
 for(const capability of projectWorkerCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:source.company_id,capability,purpose:'settle-existing'});
 const key=`project-worker-job:${randomUUID()}`,boundaries=projectWorkerCapabilities.map((capability,index)=>({key:`${key}:${index}`,boundary:purchaseCommandBoundary(database,'enforced',`${key}:${index}`,{companyId:source.company_id,capability,purpose:'settle-existing'})!}));await database.batch(boundaries.flatMap(item=>item.boundary.before));
 return {async finish(){
  const after=await database.prepare(ppRd33FourColByIdCompany('status,version,definition,review_snapshot', 'people_lifecycle_cases')).bind(source.id,source.company_id).first<{status:string;version:number;definition:unknown;review_snapshot:unknown}>(),engagement=(await nativePeoplePayrollReadAll<Record<string,unknown>>(PEOPLE_PAYROLL_RD_PROJECT_WORKER_ENGAGEMENT,[source.engagement_id,source.person_id,source.company_id],database)).results[0]??null,position=beforeOrg.positions.find(row=>row.id===definition.positionId);
  if(!after||after.status!=='completed'||Number(after.version)!==Number(source.version)+1||!engagement||engagement.status!=='active'||Number(engagement.version)!==Number(beforeEngagement.version)+1||!position||engagement.position_id!==position.id||engagement.level_id!==position.level_id||engagement.manager_person_id!==(definition.managerPersonId??null))throw changed();
  const expected=await projectWorkerPersonImage(database,source.company_id,source.person_id),expectedEvidence=await projectWorkerCommandEvidenceImage(database,source.company_id,source.id),expectedApplied=await projectWorkerAppliedEvidenceImage(database,source.company_id,source.id);
  await database.batch(boundaries.flatMap(item=>[...item.boundary.after,clearWorkflowCommandAssertions(database, item.key)]));await flushFinanceDeferredEffects(database);
  const [account,authority,organization,image,retained]=await Promise.all([projectWorkerStartupSubject(database,source.company_id,source.account_id),projectWorkerStartupJobAuthority(database,source.company_id,source.actor_id,saved),projectWorkerOrganizationSource(database,source.company_id),projectWorkerPersonImage(database,source.company_id,source.person_id),database.prepare(`SELECT 1 FROM (${policy.placementRows}) source WHERE source.id=? AND source.company_id=? AND source.command_id=?`).bind(source.id,source.company_id,(parseJson<{commandId:string}>(source.proof)).commandId).first()]);
  const managerAfter=typeof definition.managerPersonId==='string'?await projectWorkerPersonImage(database,source.company_id,definition.managerPersonId):null;
  const terminal=await database.prepare(ppRdRound6ProjectionByTwoPred('1', projectWorkerPlacementTerminalRows, 'terminal', 'id', 'company_id')).bind(source.id,source.company_id).first();
  if(!terminal||expectedEvidence!==await projectWorkerCommandEvidenceImage(database,source.company_id,source.id)||expectedApplied!==await projectWorkerAppliedEvidenceImage(database,source.company_id,source.id)||managerImage!==managerAfter||beforeAccount.image!==account?.image||beforeAuthority!==authority||beforeOrg.image!==organization.image||expected!==image||!retained)throw changed();
  for(const feature of policy.releases)await assertProductionModuleEnabled(database,source.company_id,feature);
  for(const capability of projectWorkerCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:source.company_id,capability,purpose:'settle-existing'});
 }};
}
