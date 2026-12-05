import "server-only";
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {workContextGuards} from '@erpx/workflow-server/public/command-guards';
import {learningPackageEnforcementMode,checkPurchasedCapability,purchaseCommandBoundary,observePurchaseResults,companyPurchaseReadLocks} from "@erpx/commercial-server/public/purchase-command-boundary";
import type {CapabilityPurpose} from "@erpx/commercial-server/public/rules/packages";
import {financeDeferredEffectStatements} from "@erpx/finance-server/public/finance-transactions";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {AttachmentOperation} from "@erpx/files-server/public/attachments/types";
import {learningOwnsAttachmentAction} from "@erpx/learning-server/adapters/purchases";
import {LEARNING_GUARD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE,LEARNING_GUARD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE_OWNED,LEARNING_GUARD_ATTACHMENT_PURCHASE_COURSE_SOURCE,LEARNING_LOCK_ATTACHMENT_PURCHASE_SOURCES,LEARNING_RD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE,LEARNING_RD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE_OWNED,LEARNING_RD_ATTACHMENT_PURCHASE_COURSE_SOURCE,nativeLearningGuard,nativeLearningLock,nativeLearningReadFirst} from "./native-learning-plan";

type Target="learning_course"|"learning_assignment";
export type LearningAttachmentPurchase={companyId:string;capability:"learn.courses"|"learn.certificates";purpose:CapabilityPurpose;actor:WorkContext;targetType:Target;targetId:string;witness:string;ownedCompletion:boolean};
function sourceKind(type:Target,ownedCompletion=false){
 if(type==="learning_course")return LEARNING_RD_ATTACHMENT_PURCHASE_COURSE_SOURCE;
 return ownedCompletion?LEARNING_RD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE_OWNED:LEARNING_RD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE;
}
export async function learningAttachmentPurchaseScope(database:SqlDatabase,actor:WorkContext,type:string,id:string):Promise<LearningAttachmentPurchase|null>{
 if(!["learning_course","learning_assignment"].includes(type)||await learningPackageEnforcementMode()==="disabled")return null;
 const targetType=type as Target,ownedCompletion=targetType==="learning_assignment"&&learningOwnsAttachmentAction(database,actor,id);
 const row=await nativeLearningReadFirst<{image:string}>(sourceKind(targetType,ownedCompletion),[id,actor.companyId],database);
 if(!row)throw new ApiError(404,"ATTACHMENT_TARGET_NOT_FOUND","The original Learning file source is unavailable.");
 return {companyId:actor.companyId,capability:targetType==="learning_course"?"learn.courses":"learn.certificates",purpose:targetType==="learning_course"?"new-work":"settle-existing",actor,targetType,targetId:id,witness:row.image,ownedCompletion};
}
/** Original sensitive Files policy decides read/manage/self first. Purchasing
 * never replaces that policy or imposes a full People management dependency. */
export async function authorizeLearningAttachmentPurchase(database:SqlDatabase,actor:WorkContext,type:string,id:string,operation:AttachmentOperation){
 const scope=await learningAttachmentPurchaseScope(database,actor,type,id);if(!scope)return;
 const key=`learning-file-read:${randomUUID()}`;
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),await nativeClearCommandAssertions(database, actor.companyId, key)]);
 await checkPurchasedCapability(database,await learningPackageEnforcementMode(),{companyId:scope.companyId,capability:scope.capability,purpose:operation==="read"?"history":scope.purpose});
}
export async function learningAttachmentSourceReadLocks(database:SqlDatabase,scopes:readonly LearningAttachmentPurchase[]){
 if(!scopes.length||await learningPackageEnforcementMode()==="disabled")return [];
 const locks=[...new Set(scopes.map(scope=>scope.companyId))].sort().map(companyId=>companyPurchaseReadLocks(database,companyId));
 // File binding advances the original course/assignment version. Acquire
 // the writer lease before any snapshot instead of upgrading two concurrent
 // Company SHARE leases after both have reached their owner effects.
 return [...locks.map(items=>items[0]),nativeLearningLock(LEARNING_LOCK_ATTACHMENT_PURCHASE_SOURCES,[],database),...locks.flatMap(items=>items.slice(1))];
}
export async function learningAttachmentCommandBoundary(database:SqlDatabase,scopes:readonly LearningAttachmentPurchase[]){
 const mode=await learningPackageEnforcementMode();if(!scopes.length||mode==="disabled")return;
 const unique=[...new Map(scopes.map(scope=>[`${scope.companyId}:${scope.targetType}:${scope.targetId}:${scope.purpose}`,scope])).values()];
 const boundaries=unique.map(scope=>{const key=`learning-file-purchase:${randomUUID()}`;return {key,companyId:scope.companyId,boundary:purchaseCommandBoundary(database,mode,key,scope)!};});
 const guards=async (phase:string)=>(await Promise.all(unique.map(async scope=>{
  const actor=scope.actor,key=`learning-file-${phase}:${randomUUID()}`;
  // These are the original sensitive Files writers. Completion may change
  // its own phase fields only inside the private complete-command marker;
  // the outer owner unit compares the full final assignment and certificate.
  const writerArgs=scope.targetType==="learning_course"?[actor.role,actor.companyId]:[actor.role,actor.companyId,actor.userId];
  const scopeArgs=scope.targetType==="learning_course"?[]:[actor.branchId,actor.branchId,actor.departmentId,actor.departmentId];
  const guardKind=scope.targetType==="learning_course"?LEARNING_GUARD_ATTACHMENT_PURCHASE_COURSE_SOURCE:scope.ownedCompletion?LEARNING_GUARD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE_OWNED:LEARNING_GUARD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE;
  return [...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),nativeLearningGuard(guardKind,key,"learning-file-source",[scope.targetId,scope.companyId,scope.witness,...scopeArgs,...writerArgs],database),await nativeClearCommandAssertions(database, actor.companyId, key)];
 }))).flat();
 return {before:[...boundaries.flatMap(item=>item.boundary.before),...await guards("before")],after:[...financeDeferredEffectStatements(database),...await guards("after"),...boundaries.flatMap(item=>item.boundary.after),...await Promise.all(boundaries.map(item=>nativeClearCommandAssertions(database, item.companyId, item.key)))],observe:mode==="shadow"?observePurchaseResults:undefined};
}
export function learningAttachmentFailure(error:unknown){let current=error;for(let depth=0;depth<5&&current&&typeof current==="object";depth++){const item=current as {code?:string;detail?:string;cause?:unknown};if(item.code==="23514"&&item.detail?.includes("learning-file-"))return new ApiError(409,"LEARNING_ATTACHMENT_CHANGED","The Learning file source or current authority changed.");current=item.cause;}return null;}
