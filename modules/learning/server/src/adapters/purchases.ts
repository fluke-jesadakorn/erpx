import "server-only";
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {lockQueuedCommandAuthority} from "@erpx/identity-access-server/public/queued-command-authority";
import {learningWorkerReferenceSourceReadLocks,learningWorkerReferenceWitness} from "@erpx/people-payroll-server/public/learning-worker-references";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {isTransactionalSqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {workContextGuards,financialConstraintError} from '@erpx/workflow-server/public/command-guards';
import {flushFinanceDeferredEffects} from "@erpx/finance-server/public/finance-transactions";
import {learningPackageEnforcementMode,readPurchasedAccesses,checkPurchasedCapability,companyPurchaseReadLocks,purchaseCommandBoundary,purchaseCommandFailure} from "@erpx/commercial-server/public/purchase-command-boundary";
import type {CapabilityPurpose} from "@erpx/commercial-server/public/rules/packages";

import type {LearningCapability,LearningPurchaseControls} from "@erpx/learning-server/domain/purchase-controls";
export type {LearningCapability,LearningPurchaseControls} from "@erpx/learning-server/domain/purchase-controls";
import {currentAssignmentScopeHead,moduleGrantAssignmentProbe} from "./learning-read-sql";
import {LEARNING_LOCK_PURCHASE_SOURCES,LEARNING_RD_COMMAND_RECEIPT_OPERATION,LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_READ,LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_REVIEW,LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_WRITE,LEARNING_RD_PURCHASE_READ_WITNESS,LEARNING_RD_PURCHASE_TARGET_ASSIGNMENT,LEARNING_RD_PURCHASE_TARGET_CERTIFICATE,LEARNING_RD_PURCHASE_TARGET_COURSE,nativeLearningLock,nativeLearningReadFirst} from "./native-learning-plan";
type Target={kind:"course"|"assignment"|"certificate";id:string};
const commands=new WeakMap<SqlDatabase,{actorId:string;assignmentId:string;target:Target;operation:string}>();
/** Private owner marker, never a public transaction registration port. */
export function learningOwnsAttachmentAction(database:SqlDatabase,actor:WorkContext,id:string){const command=commands.get(database);return command?.actorId===actor.userId&&command.assignmentId===actor.assignmentId&&command.target.kind==="assignment"&&command.target.id===id&&command.operation==="learning.assignment.complete";}
const capabilities:LearningCapability[]=["learn.courses","learn.assignments","learn.results","learn.certificates","people.learner-reference"];
async function current(database:SqlDatabase,actor:WorkContext,key:string,permission:string){
 const grant=`\n AND ${moduleGrantAssignmentProbe('learning_module',`learning_module.id=? AND learning_module.company_id=learning_scope.company_id\n AND learning_module.user_id=? AND learning_module.role=?`)}`;
 const binds=[actor.assignmentId,actor.userId,actor.role,actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId];
 // Misc12 census: the closed permission set at every caller is
 // records.read/records.write/records.review; any other permission keeps
 // the retained render verbatim (exact gate, no shape change).
 const kind=permission==='records.read'?LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_READ:permission==='records.write'?LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_WRITE:permission==='records.review'?LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_REVIEW:null;
 const row=kind?await nativeLearningReadFirst<{allowed:boolean}>(kind,binds,database):await database.prepare(currentAssignmentScopeHead('learning_scope',permission,grant,'\n ')).bind(...binds).first<{allowed:boolean}>();
 if(!row?.allowed)throw new ApiError(403,"LEARNING_ACCESS_CHANGED","Choose a current Learning assignment.");
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),await nativeClearCommandAssertions(database, actor.companyId, key)]);
}
export async function learningPurchaseControls(database:SqlDatabase,actor:WorkContext):Promise<LearningPurchaseControls|undefined>{
 const mode=await learningPackageEnforcementMode();if(mode==="disabled")return undefined;
 await current(database,actor,`learning-read:${randomUUID()}`,"records.read");
 const access=await readPurchasedAccesses(database,mode,actor.companyId,capabilities);
 return Object.fromEntries(capabilities.map(code=>[code,{newWork:access[code].newWork,settleExisting:access[code].settleExisting,history:access[code].history,revision:access[code].revision}]));
}
export async function requireLearningPurchasedRead(database:SqlDatabase,actor:WorkContext,capability:LearningCapability="learn.assignments"){
 const access=await learningPurchaseControls(database,actor);
 if(access&&!access[capability]?.history)throw new ApiError(403,"PACKAGE_REQUIRED","This Learning work requires its purchased capability or retained history.");
 return access;
}
async function image(database:SqlDatabase,actor:WorkContext,target:Target){
 const kind=target.kind==="course"?LEARNING_RD_PURCHASE_TARGET_COURSE:target.kind==="assignment"?LEARNING_RD_PURCHASE_TARGET_ASSIGNMENT:LEARNING_RD_PURCHASE_TARGET_CERTIFICATE;
 const row=await nativeLearningReadFirst<{image:Record<string,unknown>}>(kind,[target.id,actor.companyId],database);
 return row?.image??null;
}
function identity(row:Record<string,unknown>|null,kind:Target["kind"]){
 if(!row)return null;
 const keys=kind==="course"?["id","company_id","created_by","title","description","provider","duration_minutes","required_for"]:
 kind==="assignment"?["id","company_id","branch_id","department_id","course_id","course_version","learner_id","created_by"]:
 ["id","company_id","handoff_id","person_id","assignment_id","source_assignment_version","eligibility_code","issued_by"];
 return JSON.stringify(keys.map(key=>[key,row[key]]));
}
async function sourceLeases(database:SqlDatabase,actor:WorkContext){
 const purchase=companyPurchaseReadLocks(database,actor.companyId);
 await database.batch([purchase[0],nativeLearningLock(LEARNING_LOCK_PURCHASE_SOURCES,[],database),...learningWorkerReferenceSourceReadLocks(database)]);
 await lockQueuedCommandAuthority(database);await database.batch(purchase.slice(1));
}
/** The actual workspace owns its read snapshot. Reference choices and original
 * Learning rows remain stable through final effects; no private witness is
 * returned in the workspace or browser props. */
export async function withLearningPurchasedRead<Result>(owner:SqlDatabase,actor:WorkContext,run:(database:SqlDatabase)=>Promise<Result>){
 if(await learningPackageEnforcementMode()==='disabled')return run(owner);
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'LEARNING_READ_TRANSACTION_REQUIRED','Learning references require their complete owned read transaction.');
 const context=JSON.stringify(actor);
 return owner.transaction(async database=>{
  await sourceLeases(database,actor);const key=`learning-reference-read:${randomUUID()}`;
  await current(database,actor,key,'records.read');
  const witness=async()=>JSON.stringify({people:await learningWorkerReferenceWitness(database,actor.companyId),learning:await nativeLearningReadFirst<string>(LEARNING_RD_PURCHASE_READ_WITNESS,[actor.companyId,actor.companyId],database)});
  const before=await witness(),result=await run(database);await flushFinanceDeferredEffects(database);
  if(JSON.stringify(actor)!==context||await witness()!==before)throw new ApiError(409,'LEARNING_SOURCE_CHANGED','The original learner references changed during the read.');
  await current(database,actor,key,'records.read');return result;
 });
}
/** Owns the complete Learning unit. A supplied/foreign transaction cannot be
 * attached after taking its first snapshot or flushing only an inner receipt. */
export async function withLearningPurchasedCommand<Result>(owner:SqlDatabase,actor:WorkContext,command:{key:string;operation:string;target:Target;purpose:CapabilityPurpose;capabilities:readonly LearningCapability[];additionalCapabilities?:(database:SqlDatabase)=>Promise<LearningCapability[]>;sourceWitness?:(database:SqlDatabase)=>Promise<string>;readOnlySourceWitness?:(database:SqlDatabase)=>Promise<string>;permission?:string;existing?:boolean},run:(database:SqlDatabase)=>Promise<Result>){
 const mode=await learningPackageEnforcementMode();if(mode==="disabled")return run(owner);
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,"LEARNING_TRANSACTION_REQUIRED","Learning requires its complete owned Holding transaction.");
 try{return await owner.transaction(async database=>{
  await sourceLeases(database,actor);
  const prior=await nativeLearningReadFirst<{operation:string}>(LEARNING_RD_COMMAND_RECEIPT_OPERATION,[command.key,actor.userId,actor.companyId],database);
  const replay=prior?.operation===command.operation,purpose=replay?"history" as const:command.purpose;
  const before=await image(database,actor,command.target);
  if((command.existing||replay)&&!before)throw new ApiError(404,"LEARNING_SOURCE_NOT_FOUND","Learning source not found in this Company.");
  const key=`learning-purchase:${randomUUID()}`,permission=command.permission??"records.write";
  const scopes=[...new Set([...command.capabilities,...(await command.additionalCapabilities?.(database)??[])])].map(capability=>({companyId:actor.companyId,capability,purpose}));
  const boundaries=scopes.map((scope,index)=>({key:`${key}:${index}`,boundary:purchaseCommandBoundary(database,mode,`${key}:${index}`,scope)!}));
  for(const scope of scopes)await checkPurchasedCapability(database,mode,scope);
  await current(database,actor,key,"records.write");if(permission!=="records.write")await current(database,actor,key,permission);
  await database.batch(boundaries.flatMap(item=>item.boundary.before));
  const context=JSON.stringify(actor),readOnlyWitness=await command.readOnlySourceWitness?.(database);
  commands.set(database,{actorId:actor.userId,assignmentId:actor.assignmentId,target:command.target,operation:command.operation});
  try{
  const result=await run(database),expected=await image(database,actor,command.target),witness=await command.sourceWitness?.(database);
  if(!expected||before&&identity(before,command.target.kind)!==identity(expected,command.target.kind))throw new ApiError(409,"LEARNING_SOURCE_CHANGED","The Learning source changed during the command.");
  await flushFinanceDeferredEffects(database);
  const final=await image(database,actor,command.target);
  if(JSON.stringify(actor)!==context||JSON.stringify(expected)!==JSON.stringify(final)||command.sourceWitness&&witness!==await command.sourceWitness(database)||command.readOnlySourceWitness&&readOnlyWitness!==await command.readOnlySourceWitness(database))throw new ApiError(409,"LEARNING_SOURCE_CHANGED","The Learning source changed after its owner effects.");
  await current(database,actor,key,"records.write");if(permission!=="records.write")await current(database,actor,key,permission);
  const observations=await database.batch((await Promise.all(boundaries.map(async item=>[...item.boundary.after, await nativeClearCommandAssertions(database, actor.companyId, item.key)]))).flat());
  boundaries[0]?.boundary.observe?.(observations);return result;
  }finally{commands.delete(database);}
 });}catch(error){throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
