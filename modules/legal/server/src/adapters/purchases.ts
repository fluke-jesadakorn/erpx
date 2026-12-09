import{units,requireLegalAttachmentReadPreparation,deferLegalAttachmentReadCheck}from '@erpx/legal-server/adapters/attachment-read-state';
export{requireLegalAttachmentReadPreparation,deferLegalAttachmentReadCheck};
import 'server-only';
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from 'node:crypto';
import {featureSpecs} from '@erpx/legal-ui/lib/legal/features';
import {hasPermission} from '@erpx/identity-access-ui/lib/permissions';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {assignmentReadSql} from '@erpx/identity-access-server/public/record-source-authority';
import {iamMutationGuards} from '@erpx/identity-access-server/public/iam-store';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {isTransactionalSqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {workContextGuards,financialConstraintError} from '@erpx/workflow-server/public/command-guards';
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import {legalPackageEnforcementMode,readPurchasedAccesses,checkPurchasedCapability,companyPurchaseReadLocks,purchaseCommandBoundary,purchaseCommandFailure} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {legalActorScopeProjectionSql} from './legal-read-tail-r18-sources';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import type {CapabilityPurpose} from '@erpx/commercial-server/public/rules/packages';
import type {LegalKind} from '@erpx/legal-server/domain/model';
import type {LegalEvidenceSource} from '@erpx/legal-server/adapters/evidence-attachment-read';
import {legalMembersAggSql} from './legal-read-tail-r9-sources';
import {legalPurchaseClockExistsSql} from './legal-read-tail-r29-sources';
import {legalJsonbAggByItemSql} from './legal-read-tail-r25-sources';
import {legalFactDataSql} from './legal-read-tail-r38-sources';
import {legalItemsByIdCompanyHead} from './legal-read-tail-r45-sources';
import contract from './legal-purchases-sources.json' with {type:'json'};
import {nativeLegalReadFirst,LEGAL_RD_COMMAND_RECEIPT,LEGAL_RD_CONFIGURATION_INTAKE_FORM,LEGAL_RD_CONFIGURATION_RETENTION_POLICY,LEGAL_RD_CONFIGURATION_SETTINGS,LEGAL_RD_ITEM_IMAGE,LEGAL_RD_PURCHASE_RELEASED_ITEM,LEGAL_RD_PURCHASE_RELEASED_ITEM_HOLDING_MANAGER,LEGAL_RD_PURCHASE_AUTHORITY_AI,LEGAL_RD_PURCHASE_AUTHORITY_APPROVE,LEGAL_RD_PURCHASE_AUTHORITY_CREATE,LEGAL_RD_PURCHASE_AUTHORITY_DESTROY,LEGAL_RD_PURCHASE_AUTHORITY_EDIT,LEGAL_RD_PURCHASE_AUTHORITY_HOLD,LEGAL_RD_PURCHASE_AUTHORITY_HOLD_RELEASE,LEGAL_RD_PURCHASE_AUTHORITY_MANAGE,LEGAL_RD_PURCHASE_AUTHORITY_READ,LEGAL_RD_PURCHASE_AUTHORITY_REVIEW,LEGAL_RD_PURCHASE_AUTHORITY_SHARE,LEGAL_RD_PURCHASE_SOURCE_WITNESS_REQUEST,LEGAL_RD_PURCHASE_SOURCE_WITNESS_MATTER,LEGAL_RD_PURCHASE_SOURCE_WITNESS_CONTRACT,LEGAL_RD_PURCHASE_SOURCE_WITNESS_OBLIGATION,LEGAL_RD_PURCHASE_SOURCE_WITNESS_COMPLIANCE,LEGAL_RD_PURCHASE_SOURCE_WITNESS_LICENSE,LEGAL_RD_PURCHASE_SOURCE_WITNESS_CORPORATE,LEGAL_RD_PURCHASE_SOURCE_WITNESS_IP,LEGAL_RD_PURCHASE_SOURCE_WITNESS_PRIVACY,LEGAL_RD_PURCHASE_SOURCE_WITNESS_COUNSEL,LEGAL_RD_PURCHASE_SOURCE_WITNESS_TEMPLATE,LEGAL_RD_PURCHASE_SOURCE_WITNESS_RULE} from './native-legal-read';
import {nativeLegalLock,LEGAL_LOCK_COMPANY_ADVISORY,LEGAL_LOCK_OWNER_SOURCES} from './native-legal-lock';
import {requireQueuedCommandAuthority,requireQueuedAccountAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import {legalKindCapability,type LegalPurchaseCapability,type LegalPurchaseControls} from '@erpx/legal-server/domain/purchases';
export type {LegalPurchaseCapability,LegalPurchaseControls} from '@erpx/legal-server/domain/purchases';
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEGAL_PURCHASES_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};
const capabilities:LegalPurchaseCapability[]=['legal.contracts','legal.documents','legal.matters','legal.obligations','legal.access'];
const kinds:Record<LegalPurchaseCapability,string[]>={'legal.contracts':['contract','template'],'legal.documents':[],'legal.matters':['request','matter','counsel','ip'],'legal.obligations':['obligation','compliance','license','corporate','privacy','rule'],'legal.access':[]};
export function legalItemPurchasePredicate(alias:string,purpose:CapabilityPurpose='history',clock?:string){const sampled=clock??'legal_purchase_clock.now_ms',predicate=`(${capabilities.filter(code=>kinds[code].length).map(code=>`(${alias}.kind IN (${kinds[code].map(kind=>`'${kind}'`).join(',')}) AND ${purchasedCapabilityPredicate(`${alias}.company_id`,code,purpose,sampled)})`).join(' OR ')})`;return clock?predicate:legalPurchaseClockExistsSql('legal_purchase_clock',predicate);}
const purchaseAuthorityKinds:Record<string,string>={'legal.ai':LEGAL_RD_PURCHASE_AUTHORITY_AI,'legal.approve':LEGAL_RD_PURCHASE_AUTHORITY_APPROVE,'legal.create':LEGAL_RD_PURCHASE_AUTHORITY_CREATE,'legal.destroy':LEGAL_RD_PURCHASE_AUTHORITY_DESTROY,'legal.edit':LEGAL_RD_PURCHASE_AUTHORITY_EDIT,'legal.hold':LEGAL_RD_PURCHASE_AUTHORITY_HOLD,'legal.hold.release':LEGAL_RD_PURCHASE_AUTHORITY_HOLD_RELEASE,'legal.manage':LEGAL_RD_PURCHASE_AUTHORITY_MANAGE,'legal.read':LEGAL_RD_PURCHASE_AUTHORITY_READ,'legal.review':LEGAL_RD_PURCHASE_AUTHORITY_REVIEW,'legal.share':LEGAL_RD_PURCHASE_AUTHORITY_SHARE};
export async function requireCurrentLegalCommandAuthority(database:SqlDatabase,actor:WorkContext,key:string,permission:string){
 const kind=purchaseAuthorityKinds[permission];let row:unknown;
 if(kind){const found=await nativeLegalReadFirst<{allowed?:unknown}>(kind,[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId],database);row=found?.allowed??null;}
 else{row=await database.prepare(fill(contract.authority,{assignment:assignmentReadSql('legal_current_scope',permission),actorScope:legalActorScopeProjectionSql})).bind(actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId).first('allowed');}
 if(!row)throw new ApiError(403,'LEGAL_ACCESS_CHANGED','Choose a current Legal assignment.');
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),await nativeClearCommandAssertions(database, actor.companyId, key)]);
}
export async function legalPurchaseControls(database:SqlDatabase,actor:WorkContext):Promise<LegalPurchaseControls|undefined>{const mode=await legalPackageEnforcementMode();if(mode==='disabled')return;await requireCurrentLegalCommandAuthority(database,actor,`legal-read:${randomUUID()}`,'legal.read');const access=await readPurchasedAccesses(database,mode,actor.companyId,capabilities);return Object.fromEntries(capabilities.map(code=>[code,{newWork:access[code].newWork,settleExisting:access[code].settleExisting,history:access[code].history,revision:access[code].revision}]));}
/** Preserve the original Company-manager preparation path for rules/templates;
 * this does not release operational Legal workflows or broaden rollout. */
export function legalReleasePredicate(actor:WorkContext,alias='i'){const scheduled=scheduledFeaturePredicate(`${alias}.company_id`,'legal');return !actor.branchId&&!actor.departmentId&&hasPermission(actor,'legal.manage')?`(${scheduled} OR ${alias}.kind IN ('rule','template'))`:scheduled;}
const legalReleasedItemKind=(actor:WorkContext)=>!actor.branchId&&!actor.departmentId&&hasPermission(actor,'legal.manage')?LEGAL_RD_PURCHASE_RELEASED_ITEM_HOLDING_MANAGER:LEGAL_RD_PURCHASE_RELEASED_ITEM;
export async function legalReadScope(database:SqlDatabase,actor:WorkContext,alias='i'){const access=await legalPurchaseControls(database,actor);return {where:access&&await legalPackageEnforcementMode()==='enforced'?`${legalItemPurchasePredicate(alias)} AND ${legalReleasePredicate(actor,alias)}`:'TRUE',purchases:access};}
export async function requireLegalItemPurchasedRead(database:SqlDatabase,actor:WorkContext,item:{id:string;kind:LegalKind},additional:LegalPurchaseCapability[]=[]){const access=await legalPurchaseControls(database,actor);if(access&&[legalKindCapability(item.kind),...additional].some(code=>!access[code]?.history))throw new ApiError(403,'PACKAGE_REQUIRED','This Legal source requires its purchased capability or retained history.');if(access&&await legalPackageEnforcementMode()==='enforced'&&!await nativeLegalReadFirst(legalReleasedItemKind(actor),[item.id,actor.companyId],database))throw new ApiError(403,'FEATURE_COMING_SOON','Legal is unavailable for this Company.');return access;}
const fileCommands=new WeakMap<SqlDatabase,{id:string;userId:string;purpose:CapabilityPurpose}>();
export function legalOwnedAttachmentPurpose(database:SqlDatabase,actor:WorkContext,id:string){const command=fileCommands.get(database);return command?.id===id&&command.userId===actor.userId?command.purpose:null;}
type ConfigurationSource={table:"legal_settings"|"legal_intake_forms"|"legal_retention_policies";id:string};
async function configurationSource(database:SqlDatabase,actor:WorkContext,target:ConfigurationSource){const kind=target.table==='legal_settings'?LEGAL_RD_CONFIGURATION_SETTINGS:target.table==='legal_intake_forms'?LEGAL_RD_CONFIGURATION_INTAKE_FORM:LEGAL_RD_CONFIGURATION_RETENTION_POLICY,row=await nativeLegalReadFirst<{image:string}>(kind,[target.id,actor.companyId],database);return row?.image??null;}

async function inLegalUnit<Result>(owner:SqlDatabase,companyId:string,run:(database:SqlDatabase)=>Promise<Result>,beforeSnapshot:((database:SqlDatabase)=>Promise<void>)|undefined,mapError:boolean){
 if(units.get(owner)?.companyId===companyId){if(beforeSnapshot)throw new ApiError(503,"LEGAL_FRESH_OWNER_UNIT_REQUIRED","This Legal operation requires its own fresh transaction.");return run(owner);}
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'LEGAL_TRANSACTION_REQUIRED','Legal requires its complete owned Holding transaction.');
 try{return await owner.transaction(async database=>{const unit={companyId,checks:[] as (()=>Promise<void>)[]};units.set(database,unit);try{const purchaseLocks=companyPurchaseReadLocks(database,companyId);await database.batch([purchaseLocks[0],nativeLegalLock(database, LEGAL_LOCK_OWNER_SOURCES)]);if(beforeSnapshot)await beforeSnapshot(database);await database.batch(purchaseLocks.slice(1));await nativeLegalLock(database, LEGAL_LOCK_COMPANY_ADVISORY, [`legal:${companyId}`]).run();const result=await run(database);await flushFinanceDeferredEffects(database);for(const check of unit.checks)await check();return result;}finally{units.delete(database);}});}catch(error){if(!mapError)throw error;throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
export function inLegalOwnerUnit<Result>(owner:SqlDatabase,companyId:string,run:(database:SqlDatabase)=>Promise<Result>,beforeSnapshot?:(database:SqlDatabase)=>Promise<void>){return inLegalUnit(owner,companyId,run,beforeSnapshot,true);}
/** Original mode-off writer operations own one outer unit and retain native
 * constraint errors. This never adopts an arbitrary caller SQL transaction. */
export function inLegacyLegalOperationsUnit<Result>(owner:SqlDatabase,companyId:string,run:(database:SqlDatabase)=>Promise<Result>,beforeSnapshot?:(database:SqlDatabase)=>Promise<void>){return inLegalUnit(owner,companyId,run,beforeSnapshot,false);}
const purchaseSourceWitnessKinds:Partial<Record<LegalKind,string>>={request:LEGAL_RD_PURCHASE_SOURCE_WITNESS_REQUEST,matter:LEGAL_RD_PURCHASE_SOURCE_WITNESS_MATTER,contract:LEGAL_RD_PURCHASE_SOURCE_WITNESS_CONTRACT,obligation:LEGAL_RD_PURCHASE_SOURCE_WITNESS_OBLIGATION,compliance:LEGAL_RD_PURCHASE_SOURCE_WITNESS_COMPLIANCE,license:LEGAL_RD_PURCHASE_SOURCE_WITNESS_LICENSE,corporate:LEGAL_RD_PURCHASE_SOURCE_WITNESS_CORPORATE,ip:LEGAL_RD_PURCHASE_SOURCE_WITNESS_IP,privacy:LEGAL_RD_PURCHASE_SOURCE_WITNESS_PRIVACY,counsel:LEGAL_RD_PURCHASE_SOURCE_WITNESS_COUNSEL,template:LEGAL_RD_PURCHASE_SOURCE_WITNESS_TEMPLATE,rule:LEGAL_RD_PURCHASE_SOURCE_WITNESS_RULE};
export async function legalSourceWitness(database:SqlDatabase,actor:Pick<WorkContext,"companyId">,id:string){const item=await source(database,actor,id);if(!item)return null;const table=({request:'legal_requests',matter:'legal_matters',contract:'legal_contracts',obligation:'legal_obligations',compliance:'legal_compliance',license:'legal_licenses',corporate:'legal_corporate',ip:'legal_ip_assets',privacy:'legal_privacy',counsel:'legal_counsel',template:'legal_templates',rule:'legal_rules'} as const)[item.kind as LegalKind];const nativeKind=purchaseSourceWitnessKinds[item.kind as LegalKind];if(nativeKind){const row=await nativeLegalReadFirst<{image:string}>(nativeKind,[id,actor.companyId],database);return row?.image??null;}return database.prepare(`${legalItemsByIdCompanyHead(fill(contract.sourceWitness,{factData:legalFactDataSql(table,'i.id'),members:legalMembersAggSql,documents:legalJsonbAggByItemSql("d","legal_documents"),shares:legalJsonbAggByItemSql("s","legal_shares"),executed:legalJsonbAggByItemSql("e","legal_executed_copies"),approvals:legalJsonbAggByItemSql("ap","legal_approvals","cycle"),authorities:legalJsonbAggByItemSql("au","legal_authorities"),destructions:legalJsonbAggByItemSql("dx","legal_destructions"),features:Object.values(featureSpecs).map(spec=>fill(contract.featureImage,{table:spec.table})).join(' UNION ALL ')}),'i.')}`).bind(id,actor.companyId).first<string>('image');}
async function source(database:SqlDatabase,actor:Pick<WorkContext,"companyId">,id:string){return nativeLegalReadFirst<{image:Record<string,unknown>}>(LEGAL_RD_ITEM_IMAGE,[id,actor.companyId],database).then(row=>row?typeof row.image==='string'?JSON.parse(row.image) as Record<string,unknown>:row.image:null);}
const identity=(row:Record<string,unknown>)=>JSON.stringify(['id','company_id','branch_id','department_id','kind','created_by','created_at'].map(key=>[key,row[key]]));
export async function withLegalPurchasedCommand<Result>(owner:SqlDatabase,actor:WorkContext,command:{key:string;operation:string;id?:string;createKind?:LegalKind;purpose:CapabilityPurpose;permission:string;additionalPermissions?:string[];additional?:LegalPurchaseCapability[];configuration?:boolean;ownerSource?:ConfigurationSource},run:(database:SqlDatabase)=>Promise<Result>){
 const mode=await legalPackageEnforcementMode();if(mode==='disabled')return run(owner);
 return inLegalOwnerUnit(owner,actor.companyId,async database=>{
  const prior=await nativeLegalReadFirst<{operation:string}>(LEGAL_RD_COMMAND_RECEIPT,[command.key,actor.userId,actor.companyId],database),replay=prior?.operation===command.operation,purpose=replay?'history':command.purpose,before=command.id?await source(database,actor,command.id):null;
  if(command.id&&!command.createKind&&!before)throw new ApiError(404,'LEGAL_NOT_FOUND','Legal source not found in this Company.');
  const kind=(before?.kind??command.createKind) as LegalKind|undefined,scopes=[...new Set<LegalPurchaseCapability>([...(kind?[legalKindCapability(kind)]:[]),...(command.configuration?['legal.access' as const]:[]),...(command.additional??[])])].map(capability=>({companyId:actor.companyId,capability,purpose}));
  const key=`legal-purchase:${randomUUID()}`,boundaries=scopes.map((scope,index)=>({key:`${key}:${index}`,boundary:purchaseCommandBoundary(database,mode,`${key}:${index}`,scope)!}));for(const scope of scopes)await checkPurchasedCapability(database,mode,scope);for(const permission of [command.permission,...(command.additionalPermissions??[])])await requireCurrentLegalCommandAuthority(database,actor,key,permission);await database.batch(boundaries.flatMap(item=>item.boundary.before));
  const previous=fileCommands.get(database);if(command.id)fileCommands.set(database,{id:command.id,userId:actor.userId,purpose});let result:Result;try{result=await run(database);}finally{if(previous)fileCommands.set(database,previous);else fileCommands.delete(database);}
  const expected=command.id?await source(database,actor,command.id):null,expectedWitness=command.id?await legalSourceWitness(database,actor,command.id):null;if(command.id&&(!expected||before&&identity(before)!==identity(expected)))throw new ApiError(409,'LEGAL_SOURCE_CHANGED','The original Legal source changed during its command.');
  const expectedConfiguration=command.ownerSource?await configurationSource(database,actor,command.ownerSource):null;if(command.ownerSource&&!expectedConfiguration)throw new ApiError(409,"LEGAL_CONFIGURATION_CHANGED","The original Legal configuration source changed.");
  units.get(database)!.checks.push(async()=>{if(command.ownerSource&&expectedConfiguration!==await configurationSource(database,actor,command.ownerSource))throw new ApiError(409,"LEGAL_CONFIGURATION_CHANGED","The completed Legal configuration changed during deferred effects.");if(command.id&&(JSON.stringify(expected)!==JSON.stringify(await source(database,actor,command.id))||expectedWitness!==await legalSourceWitness(database,actor,command.id)))throw new ApiError(409,'LEGAL_SOURCE_CHANGED','The completed Legal source changed during deferred effects.');if(command.id&&mode==='enforced'&&!await nativeLegalReadFirst(legalReleasedItemKind(actor),[command.id,actor.companyId],database))throw new ApiError(403,'FEATURE_COMING_SOON','Legal is unavailable for this Company.');for(const permission of [command.permission,...(command.additionalPermissions??[])])await requireCurrentLegalCommandAuthority(database,actor,key,permission);const observations=await database.batch([...(await Promise.all(boundaries.map(async item=>[...item.boundary.after, await nativeClearCommandAssertions(database, actor.companyId, item.key)]))).flat()]);boundaries[0]?.boundary.observe?.(observations);});return result;
 });
}

export function deferLegalOwnerCheck(database:SqlDatabase,companyId:string,check:()=>Promise<void>){const unit=units.get(database);if(!unit||unit.companyId!==companyId)throw new ApiError(503,'LEGAL_TRANSACTION_REQUIRED','The complete Legal owner transaction is required.');unit.checks.push(check);}

/** Closed preparation path: the original fresh Legal constructor invokes the
 * Task reader before its first data statement. A caller's arbitrary snapshot
 * or the general Legal callback cannot mint this preparation phase. */
export function inLegalAttachmentPreservationUnit<Result>(owner:SqlDatabase,actor:WorkContext,run:(database:SqlDatabase)=>Promise<Result>,source?:LegalEvidenceSource){
 return inLegalOwnerUnit(owner,actor.companyId,run,async database=>{
  const unit=units.get(database)!;unit.attachmentReadPreparing=true;
  try{const canonical=await import('@erpx/legal-server/adapters/canonical-attachment-read');await canonical.prepareLegalCanonicalAttachmentParentRead(database,actor);if(source){const evidence=await import('@erpx/legal-server/adapters/evidence-attachment-read');await evidence.prepareLegalEvidenceAttachmentParentRead(database,actor,source);}const reader=await import('@erpx/operations-server/public/task-attachment-read');await reader.prepareWorkTaskAttachmentParentRead(database,actor);await canonical.prepareLegalCanonicalAttachmentSharedSources(database);}
  finally{unit.attachmentReadPreparing=false;}
 });
}
/** Canonical document reads prepare their actual Legal sources before the
 * original owner constructor's first Company advisory/data statement. */
export function inLegalCanonicalDocumentReadUnit<Result>(owner:SqlDatabase,actor:WorkContext,permission:'legal.read'|'legal.export',run:(database:SqlDatabase)=>Promise<Result>){
 return inLegalOwnerUnit(owner,actor.companyId,async database=>{deferLegalAttachmentReadCheck(database,actor.companyId,async()=>{const canonical=await import('@erpx/legal-server/adapters/canonical-attachment-read');const denial=canonical.legalCanonicalDenialReadAuthority(database,actor);if(denial==='current')await requireQueuedAccountAuthority(database,actor);else if(!denial)await requireQueuedCommandAuthority(database,actor,permission);});return run(database);},async database=>{
  const unit=units.get(database)!;unit.attachmentReadPreparing=true;
  try{const canonical=await import('@erpx/legal-server/adapters/canonical-attachment-read');await canonical.prepareLegalCanonicalAttachmentParentRead(database,actor);await canonical.prepareLegalCanonicalAttachmentSharedSources(database);}
  finally{unit.attachmentReadPreparing=false;}
 });
}
