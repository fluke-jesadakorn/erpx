import 'server-only';

import { createHash } from 'node:crypto';
import type {SqlDatabase,SqlValue} from '@erpx/platform-runtime-server/public/runtime/types';

import {ApiError} from '@erpx/platform-runtime-server/public/http';
import type {StaffActor} from '@erpx/operations-server/public/staff-policy';
import {nativeOperationsReadSql,OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_HISTORY,OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_NEW_WORK,OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_SETTLE_EXISTING,OPERATIONS_RD_PROJECT_SOCIAL_PURCHASE_SOURCES,OPERATIONS_RD_PROJECT_SOCIAL_SOURCE_READ_POLICY} from '@erpx/operations-server/adapters/native-operations-read';
import { socialProjectAudienceReadPredicate } from '@erpx/projects-server/public/collaboration-home-sources';
import { socialPmsSourceFacts } from '@erpx/pms-server/public/social-source-facts';
import { pmsSocialSourcePurchasePredicate } from '@erpx/pms-server/public/social-source-purchases';

import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {currentAssignmentReadScope} from '@erpx/identity-access-server/public/record-source-authority';

import { appsPackageEnforcementMode, projectsPackageEnforcementMode, pmsPackageEnforcementMode, readPurchasedAccesses } from '@erpx/commercial-server/public/purchase-command-boundary';
import type {CapabilityPurpose} from '@erpx/commercial-server/public/rules/packages';
import {purchasedCapabilityPredicate,packageClockSql} from '@erpx/commercial-server/public/purchased-capability-sql';
import {workSocialNativePostPredicate,workSocialUnresolvedPostPredicate,operationalHandoverReceiptPredicate,operationalHandoverBindings} from '@erpx/collaboration-server/adapters/work-social-source';

import{units}from '@erpx/collaboration-server/adapters/work-social-unit-state';
import {nativeOwnerReadAll,nativeOwnerReadFirst} from './native-owner-read';
import {workforceActorScopeExists,socialPurchaseActorFeature,socialPurchaseActorExists,projectPurchaseSourceAbsent,socialPurchaseActorCte} from './read-tail-sql';
type Reader=Pick<StaffActor,'companyId'|'userId'>&Partial<StaffActor>;
type ReadScope={prefix:string;where:string;args:SqlValue[]};
export const actorKey=(actor:StaffActor)=>JSON.stringify([actor.companyId,actor.branchId,actor.departmentId,actor.userId,actor.assignmentId,actor.role,actor.authority??null,actor.iam??null]);
export const clock=packageClockSql;
export function selected(actor:Reader):actor is StaffActor{return typeof actor.assignmentId==='string'&&typeof actor.role==='string'&&'branchId' in actor&&'departmentId' in actor;}
export function actorScope(actor:Reader){
 if(selected(actor)){const current=currentAssignmentReadScope(actor,'workforce_actor_scope');return {prefix:socialPurchaseActorCte(`?::text user_id,?::text assignment_id,?::text role,?::text company_id,${clock} now_ms WHERE ${workforceActorScopeExists(current.where)}`),args:[actor.userId,actor.assignmentId,actor.role,actor.companyId,actor.companyId,actor.branchId,actor.departmentId,...current.args] as SqlValue[]};}
 // Recipient visibility probes keep their original existential current account
 // policy. No replacement acting role or queued authority is selected here.
 return {prefix:socialPurchaseActorCte(`g.user_id,g.id assignment_id,g.role,g.company_id,${clock} now_ms FROM assignments g WHERE g.user_id=? AND g.company_id=? AND (?::text IS NULL OR g.id=?) AND iam_assignment_active(g.id,${clock}) AND iam_principal_active(g.user_id,g.company_id,${clock})`),args:[actor.userId,actor.companyId,actor.assignmentId??null,actor.assignmentId??null] as SqlValue[]};
}
export const sourceRows=`SELECT ps.source_kind kind,ps.source_id id FROM social_post_sources ps WHERE ps.post_id=p.id`;
/** Byte-identical source-rows absence guard for the PMS
 * read-policy call site in this adapter. Only the trailing JOIN/WHERE tail
 * varies; the source-rows head, bind order and lock semantics stay unchanged.
 * The project-purchase source-absence sites keep their own helper untouched. */
export const sourceRowsAbsentGuard=(tail:string)=>`NOT EXISTS(SELECT 1 FROM (${sourceRows}) source ${tail})`;
export async function projectRead(purpose:CapabilityPurpose,enforced:boolean){const sources=(await nativeOperationsReadSql(OPERATIONS_RD_PROJECT_SOCIAL_PURCHASE_SOURCES)).sql,policy=(await nativeOperationsReadSql(OPERATIONS_RD_PROJECT_SOCIAL_SOURCE_READ_POLICY)).sql;return `NOT EXISTS(${projectPurchaseSourceAbsent(sourceRows,sources,`${policy} AND ${enforced?`${scheduledFeaturePredicate('p.company_id','projects')} AND (source.kind<>'staff_task' OR ${scheduledFeaturePredicate('p.company_id','operations')}) AND iam_role_allows(social_purchase_actor.role,p.company_id,'records.read') AND ${purchasedCapabilityPredicate('p.company_id','projects.wbs',purpose,'social_purchase_actor.now_ms')} AND (source.kind<>'staff_task' OR ${purchasedCapabilityPredicate('p.company_id','projects.tasks',purpose,'social_purchase_actor.now_ms')})`:'TRUE'}`)}) AND ${enforced?socialProjectAudienceReadPredicate():'TRUE'}`;}
export async function operationalRead(purpose:CapabilityPurpose){
 const kind=purpose==='history'?OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_HISTORY:purpose==='new-work'?OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_NEW_WORK:OPERATIONS_RD_WORK_SOCIAL_OPERATIONAL_READ_SETTLE_EXISTING;
 return (await nativeOperationsReadSql(kind)).sql;
}
export async function purchasedReadWhere(project:boolean,stories:boolean,typed=operationalHandoverReceiptPredicate('p'),purpose:CapabilityPurpose='history'){
 const purchased=purchasedCapabilityPredicate(stories?'social_stories.company_id':'p.company_id','work.social',purpose,'social_purchase_actor.now_ms');
 return socialPurchaseActorExists(`${scheduledFeaturePredicate('social_purchase_actor.company_id','collaboration')} AND ${stories?purchased:`CASE WHEN ${typed} THEN ${await operationalRead(purpose)} AND ${await projectRead(purpose,project)} ELSE (${purchased} OR NOT (${await workSocialNativePostPredicate('p')}) AND NOT (${await workSocialUnresolvedPostPredicate()}) AND ${await projectRead(purpose,project)}) END`}`);
}
export const projectOnlyReadWhere=async(purpose:CapabilityPurpose='history')=>socialPurchaseActorExists(await projectRead(purpose,true));
export function pmsRead(purpose:CapabilityPurpose){return socialPurchaseActorExists(sourceRowsAbsentGuard(`WHERE source.kind='pms_record' AND NOT EXISTS(SELECT 1 FROM (${socialPmsSourceFacts}) social_pms_source WHERE social_pms_source.id=source.id AND social_pms_source.company_id=p.company_id AND ${pmsSocialSourcePurchasePredicate(purpose)})`));}
export async function socialOwnerModes(){const [work,project,pms]=await Promise.all([appsPackageEnforcementMode(),projectsPackageEnforcementMode(),pmsPackageEnforcementMode()]);return {work,project,pms,disabled:work==='disabled'&&project==='disabled'&&pms==='disabled'};}
export function workSocialReadScope(database:SqlDatabase,actor:Reader,stories=false):Promise<ReadScope>{return socialReadScope(database,actor,stories);}
export function workSocialProductReadScope(database:SqlDatabase,actor:Reader):Promise<ReadScope>{return socialReadScope(database,actor,false,true);}
export async function socialReadScope(database:SqlDatabase,actor:Reader,stories=false,strict=false):Promise<ReadScope>{
 const {work:mode,project,pms}=strict?{work:'enforced' as const,project:'enforced' as const,pms:'enforced' as const}:await socialOwnerModes();if(mode==='shadow')await readPurchasedAccesses(database,mode,actor.companyId,['work.social']);if(mode!=='enforced'){if(stories||project!=='enforced'&&pms!=='enforced')return {prefix:'',where:'TRUE',args:[]};const scope=actorScope(actor);return {...scope,where:[project==='enforced'?await projectOnlyReadWhere():'TRUE',pms==='enforced'?pmsRead('history'):'TRUE'].join(' AND ')};}
 const scope=actorScope(actor),handover=units.get(database)?.handover;
 let typed=operationalHandoverReceiptPredicate('p');if(handover){scope.prefix=scope.prefix.trimEnd()+`,social_operational_handover AS MATERIALIZED(SELECT ?::text post_id,?::jsonb sources) `;scope.args.push(handover.id,JSON.stringify(handover.sources));typed=`(${typed} OR EXISTS(SELECT 1 FROM social_operational_handover temporary WHERE p.id=temporary.post_id AND ${operationalHandoverBindings('p')}=temporary.sources))`;}
 // Paid Social keeps the original audience/linked-preview policy. Included
 // Project/PMS text additionally needs its actual source owner; it cannot
 // become free general Social merely by naming a business record.
 return {...scope,where:`(${await purchasedReadWhere(project==='enforced',stories,typed)}) AND ${!stories&&project==='enforced'?await projectOnlyReadWhere():'TRUE'} AND ${!stories&&pms==='enforced'?pmsRead('history'):'TRUE'}`};
}
export async function workSocialPresentation(database:SqlDatabase,actor:StaffActor,ids:readonly string[]=[]){
 const {work:mode,project,pms}=await socialOwnerModes();
 const context=createHash('sha256').update(actorKey(actor)).digest('hex');
 if(mode!=='enforced'&&project!=='enforced'&&pms!=='enforced')return {context,purchase:undefined,posts:undefined};
 const accesses=await readPurchasedAccesses(database,mode,actor.companyId,['work.social','work.actions']);
 const actualRevision=mode==='disabled'?(await readPurchasedAccesses(database,'enforced',actor.companyId,['pms.front-desk']))['pms.front-desk'].revision:accesses['work.social'].revision;
 const scope=actorScope(actor),revision=createHash('sha256').update(JSON.stringify([actualRevision,context])).digest('hex');
 const base=mode==='enforced'?`EXISTS(${socialPurchaseActorFeature(scheduledFeaturePredicate('social_purchase_actor.company_id','collaboration'))})`:'TRUE';
 const taskReady=Boolean(await nativeOwnerReadFirst(database,actor.companyId,'work_social_presentation_task_ready',[...scope.args],undefined,{ctePrefix:scope.prefix,runtimePredicate:scheduledFeaturePredicate('social_purchase_actor.company_id','operations')}));
 const active=Boolean(await nativeOwnerReadFirst(database,actor.companyId,'work_social_presentation_active',[...scope.args],undefined,{ctePrefix:scope.prefix,runtimePredicate:base}));
 const minimal=(value:typeof accesses[string])=>({newWork:active&&value.newWork,settleExisting:active&&value.settleExisting,history:active&&value.history,revision});
 const purchase=mode==='enforced'?minimal(accesses['work.social']):undefined;
 if(!ids.length)return {context,purchase,posts:undefined};
 const enforcedProjectRead=async(purpose:CapabilityPurpose)=>project==='enforced'?await projectOnlyReadWhere(purpose):'TRUE';
 const ownerDecision=async(purpose:CapabilityPurpose)=>mode==='enforced'?`(${await purchasedReadWhere(project==='enforced',false,operationalHandoverReceiptPredicate('p'),purpose)}) AND ${socialPurchaseActorExists(`NOT (${operationalHandoverReceiptPredicate('p')}) OR ${project!=='enforced'?'TRUE':`NOT EXISTS(${projectPurchaseSourceAbsent(sourceRows,await (await nativeOperationsReadSql(OPERATIONS_RD_PROJECT_SOCIAL_PURCHASE_SOURCES)).sql,purchasedCapabilityPredicate('p.company_id','projects.handover',purpose,'social_purchase_actor.now_ms'))})`}`)}`:await enforcedProjectRead(purpose);
 const decision=async(purpose:CapabilityPurpose)=>`(${await ownerDecision(purpose)}) AND ${await enforcedProjectRead(purpose)} AND ${pms==='enforced'?pmsRead(purpose):'TRUE'}`;
 // One read per purpose: the composite runtimePredicate (three decision
 // expansions) exceeds the native notification-statement body bound
 // (32KB, measured ~76KB for the predicate alone). Each split read carries
 // the identical scope args/ids/now binds inside the same caller tx, and
 // rows merge by post id — the Rust template and fence are unchanged.
 const decisionNow=Date.now();
 const decisionValues=[...scope.args,JSON.stringify(ids),actor.companyId,actor.userId,decisionNow,decisionNow,actor.assignmentId];
 const readPurpose=async(purpose:CapabilityPurpose,alias:'new_work'|'settle_existing'|'history')=>{
  const rows=(await nativeOwnerReadAll<{id:string;[alias:string]:unknown}>(database,actor.companyId,'work_social_presentation_decisions',decisionValues,{ctePrefix:scope.prefix,runtimePredicate:`(${await decision(purpose)}) ${alias}`})).results;
  return new Map(rows.map(row=>[row.id,row[alias]===true]));
 };
 const newWorkById=await readPurpose('new-work','new_work'),settleExistingById=await readPurpose('settle-existing','settle_existing'),historyById=await readPurpose('history','history');
 const rows=[...new Set([...newWorkById.keys(),...settleExistingById.keys(),...historyById.keys()])].map(id=>({id,new_work:newWorkById.get(id)??false,settle_existing:settleExistingById.get(id)??false,history:historyById.get(id)??false}));
 return {context,purchase,posts:Object.fromEntries(rows.map(row=>[row.id,{newWork:row.new_work,settleExisting:row.settle_existing,history:row.history,revision,createTask:row.new_work&&taskReady&&accesses['work.actions'].newWork}]))};
}
export async function requireWorkSocialRead(database:SqlDatabase,actor:Reader,id:string){
 const scope=await workSocialReadScope(database,actor);if(!scope.prefix)return;
 if(!await nativeOwnerReadFirst(database,actor.companyId,'work_social_require_read',[...scope.args,id,actor.companyId],undefined,{ctePrefix:scope.prefix,runtimePredicate:scope.where}))throw new ApiError(404,'POST_NOT_FOUND','This post is unavailable.');
}
