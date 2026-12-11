import "server-only";
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {workContextGuards,financialConstraintError} from '@erpx/workflow-server/public/command-guards';
import {commercePackageEnforcementMode,readPurchasedAccesses,checkPurchasedCapability,companyPurchaseReadLocks,purchaseCommandBoundary,runPurchaseBoundary,purchaseCommandFailure} from "@erpx/commercial-server/public/purchase-command-boundary";
import type {CapabilityPurpose} from "@erpx/commercial-server/public/rules/packages";
import {flushFinanceDeferredEffects} from "@erpx/finance-server/public/finance-transactions";
import {marketingExpenseSourceReadLocks} from "@erpx/finance-server/public/marketing-expenses";
import {isTransactionalSqlDatabase,type SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {crmMarketingSourceReadLocks} from "@erpx/marketing-server/adapters/crm-purchase-sources";
import type {PublicMarketingForm} from "@erpx/marketing-server/application/public-form";
import {marketingPurchaseRowsSql} from "./marketing-purchase-rows-sql";
import {marketingSourceRowGuardSql} from "./attachment-owner-version-guard";
import {MARKETING_LK_PURCHASE,MARKETING_RD_COMMAND_RECEIPT_PRIOR,MARKETING_RD_FORM_ASSET_ROW,MARKETING_RD_MODULE_MEMBER_ALLOWED,MARKETING_RD_PUBLIC_SUBMISSION_RECEIPT_WITNESS,MARKETING_RD_PURCHASE_SOURCE_ASSET,MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN,MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN_COST,MARKETING_RD_PURCHASE_SOURCE_CANDIDATE,MARKETING_RD_SCOPE_FINANCE_READ,MARKETING_RD_SCOPE_HANDOFF_COMMERCE_READ,MARKETING_RD_SCOPE_HANDOFF_COMMERCE_SALES,MARKETING_RD_SCOPE_RECORDS_READ,MARKETING_RD_SCOPE_RECORDS_WRITE,nativeMarketingLock,nativeMarketingReadFirst} from "./native-marketing-read";
export type MarketingPurchaseControls={newWork:boolean;settleExisting:boolean;history:boolean;revision:string};
export type MarketingPurchaseTarget={kind:"asset"|"candidate"|"campaign"|"campaign-cost";id:string};
export const marketingPurchaseAssetRows=marketingPurchaseRowsSql('asset');
export const marketingPurchaseCandidateRows=marketingPurchaseRowsSql('candidate');
const sourceKinds:Record<MarketingPurchaseTarget['kind'],string>={asset:MARKETING_RD_PURCHASE_SOURCE_ASSET,candidate:MARKETING_RD_PURCHASE_SOURCE_CANDIDATE,campaign:MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN,"campaign-cost":MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN_COST};
const scopeKinds:Record<string,string>={"records.read":MARKETING_RD_SCOPE_RECORDS_READ,"records.write":MARKETING_RD_SCOPE_RECORDS_WRITE,"finance.read":MARKETING_RD_SCOPE_FINANCE_READ};
const handoffKinds:Record<string,string>={"commerce.read":MARKETING_RD_SCOPE_HANDOFF_COMMERCE_READ,"commerce.sales":MARKETING_RD_SCOPE_HANDOFF_COMMERCE_SALES};
type FormAssetRow={id:string;company_id:string;version:number;status:string;configuration_json:string};
/** Owner-local fixed form-asset snapshot shared by the retained public-submission
 * before/after check. Both reads plan the same registered owner statement and
 * execute it inside the caller's Holding transaction; one source keeps the
 * fresh-approval witness from drifting. */
export async function marketingCandidateReadFilter(alias:'c'|'marketing_lead_candidates'){return await commercePackageEnforcementMode()==='disabled'?'true':`${marketingSourceRowGuardSql('('+marketingPurchaseCandidateRows+') native_candidate','native_candidate.id='+alias+'.id AND native_candidate.company_id='+alias+'.company_id')}`;}
type Source={id:string;company_id:string;branch_id:string|null;department_id:string|null;witness:string};
export async function marketingPurchaseSourceReadLocks(database:SqlDatabase){return [...marketingExpenseSourceReadLocks(database),...await crmMarketingSourceReadLocks(database),await nativeMarketingLock(MARKETING_LK_PURCHASE,{},database)];}
async function assignmentAllowed(database:SqlDatabase,actor:WorkContext,kind:string|undefined){if(!kind)throw new ApiError(403,'MARKETING_ACCESS_CHANGED','The original Marketing assignment is no longer current.');const row=await nativeMarketingReadFirst<{allowed:boolean}>(kind,{assignmentId:actor.assignmentId,userId:actor.userId,role:actor.role,companyId:actor.companyId,branchId:actor.branchId,departmentId:actor.departmentId},database);return !!row?.allowed;}
async function source(database:SqlDatabase,actor:WorkContext,target:MarketingPurchaseTarget){const result=await nativeMarketingReadFirst<Source>(sourceKinds[target.kind],{recordId:target.id,companyId:actor.companyId,branchId:actor.branchId,departmentId:actor.departmentId},database);if(!result)throw new ApiError(404,"MARKETING_SOURCE_NOT_FOUND","The original Marketing source is unavailable in this workspace.");return result;}
export async function requireMarketingCurrentAuthority(database:SqlDatabase,actor:WorkContext,permissions:readonly string[],key:string){
 if(!actor.modules.includes('marketing'))throw new ApiError(403,'MODULE_FORBIDDEN','Your current role cannot access Marketing.');
 for(const permission of new Set(permissions)){
  if(!hasPermission(actor,permission))throw new ApiError(403,'MARKETING_ACCESS_CHANGED','Choose a current Marketing work role.');
  if(!await assignmentAllowed(database,actor,scopeKinds[permission]))throw new ApiError(403,'MARKETING_ACCESS_CHANGED','The original Marketing assignment is no longer current.');
 }
 const selected=await nativeMarketingReadFirst<{allowed:boolean}>(MARKETING_RD_MODULE_MEMBER_ALLOWED,{assignmentId:actor.assignmentId},database);if(!selected?.allowed)throw new ApiError(403,'MARKETING_ACCESS_CHANGED','The original Marketing module is no longer selected.');
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),await nativeClearCommandAssertions(database, actor.companyId, key)]);
}
export async function marketingSourceAccess(database:SqlDatabase,actor:WorkContext,target?:MarketingPurchaseTarget):Promise<MarketingPurchaseControls|undefined>{const mode=await commercePackageEnforcementMode();if(mode==='disabled')return undefined;await requireMarketingCurrentAuthority(database,actor,['records.read'],`marketing-read:${randomUUID()}`);if(target)await source(database,actor,target);const access=(await readPurchasedAccesses(database,mode,actor.companyId,['sales.marketing']))['sales.marketing'];return {newWork:access.newWork,settleExisting:access.settleExisting,history:access.history,revision:access.revision};}
export async function requireMarketingPurchasedRead(database:SqlDatabase,actor:WorkContext,target?:MarketingPurchaseTarget){const access=await marketingSourceAccess(database,actor,target);if(access&&!access.history)throw new ApiError(403,'PACKAGE_REQUIRED','The Marketing addon or retained history is required.');return access;}
export async function marketingFinanceHistory(database:SqlDatabase,actor:WorkContext){const mode=await commercePackageEnforcementMode();if(mode==='disabled')return true;if(!hasPermission(actor,'finance.read'))return false;await requireMarketingCurrentAuthority(database,actor,['records.read','finance.read'],`marketing-finance-read:${randomUUID()}`);return (await readPurchasedAccesses(database,mode,actor.companyId,['finance.accounting']))['finance.accounting'].history;}
export async function marketingHandoffControls(database:SqlDatabase,actor:WorkContext){const mode=await commercePackageEnforcementMode();if(mode==='disabled')return undefined;const access=await readPurchasedAccesses(database,mode,actor.companyId,['sales.crm','sales.marketing']),sales=(await Promise.all(['commerce.read','commerce.sales'].map(async permission=>hasPermission(actor,permission)&&await assignmentAllowed(database,actor,handoffKinds[permission])))).every(Boolean);return {sales,purchase:{newWork:access['sales.crm'].newWork&&access['sales.marketing'].newWork,settleExisting:access['sales.crm'].settleExisting&&access['sales.marketing'].settleExisting,history:access['sales.crm'].history&&access['sales.marketing'].history,revision:access['sales.crm'].revision}};}
export async function withMarketingPurchasedCommand<Result>(actor:WorkContext,command:{key:string;operation:string;target:MarketingPurchaseTarget;existing?:boolean;purpose:CapabilityPurpose;sources?:readonly MarketingPurchaseTarget[];finance?:boolean},run:(database:SqlDatabase)=>Promise<Result>){
 const mode=await commercePackageEnforcementMode(),owner=(await holdingResources(actor.holdingId)).write;if(mode==='disabled')return run(owner);if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'MARKETING_TRANSACTION_REQUIRED','Marketing requires its original owned Holding transaction.');
 try{return await owner.transaction(async database=>{
  const locks=companyPurchaseReadLocks(database,actor.companyId);await database.batch([locks[0],...await marketingPurchaseSourceReadLocks(database),...locks.slice(1)]);
  const key=`marketing-purchase:${randomUUID()}`,prior=await nativeMarketingReadFirst<Record<string,unknown>>(MARKETING_RD_COMMAND_RECEIPT_PRIOR,{commandId:command.key,operation:command.operation,recordId:command.target.id,actorId:actor.userId,companyId:actor.companyId},database),purpose=prior?'history' as const:command.purpose;
  await requireMarketingCurrentAuthority(database,actor,['records.read','records.write',...(command.finance?['finance.read']:[])],key);
  const before=command.existing||prior?await source(database,actor,command.target):undefined,sources=await Promise.all((command.sources??[]).map(async target=>({target,source:await source(database,actor,target)}))),scopes=[{companyId:actor.companyId,capability:'sales.marketing',purpose},...(command.finance?[{companyId:actor.companyId,capability:'finance.accounting',purpose:'history' as const}]:[])],boundaries=scopes.map((scope,index)=>({key:`${key}:${index}`,boundary:purchaseCommandBoundary(database,mode,`${key}:${index}`,scope)!}));
  for(const scope of scopes)await checkPurchasedCapability(database,mode,scope);await runPurchaseBoundary(database,boundaries.flatMap(item=>item.boundary.before));const result=await run(database);await flushFinanceDeferredEffects(database);const after=await source(database,actor,command.target);
  if(before&&before.witness!==after.witness)throw new ApiError(409,'MARKETING_SOURCE_CHANGED','The original Marketing source changed before commit.');for(const item of sources)if((await source(database,actor,item.target)).witness!==item.source.witness)throw new ApiError(409,'MARKETING_SOURCE_CHANGED','The captured Marketing source changed before commit.');
  await requireMarketingCurrentAuthority(database,actor,['records.read','records.write',...(command.finance?['finance.read']:[])],key);const observed=await runPurchaseBoundary(database,[...(await Promise.all(boundaries.map(async item=>[...item.boundary.after, await nativeClearCommandAssertions(database, actor.companyId, item.key)]))).flat()]);boundaries[0]?.boundary.observe?.(observed);return result;
 });}catch(error){throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
/** Public visitors retain the original tenant, version, consent, publication,
 * rate-limit and request-hash rules; purchase is an additional owner boundary. */
export async function withMarketingPublicSubmission<Result>(owner:SqlDatabase,form:PublicMarketingForm,key:string,run:(database:SqlDatabase,replay:boolean)=>Promise<Result>){
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'MARKETING_TRANSACTION_REQUIRED','Form storage requires its original Holding transaction.');const mode=await commercePackageEnforcementMode();if(mode==='disabled')return owner.transaction(database=>run(database,true));
 try{return await owner.transaction(async database=>{
  const locks=companyPurchaseReadLocks(database,form.company_id);await database.batch([locks[0],...await marketingPurchaseSourceReadLocks(database),...locks.slice(1)]);
  const actual=await nativeMarketingReadFirst<FormAssetRow>(MARKETING_RD_FORM_ASSET_ROW,{assetId:form.id,companyId:form.company_id},database);if(!actual)throw new ApiError(404,'FORM_NOT_FOUND','Form not found.');
  const receipt=await nativeMarketingReadFirst<unknown>(MARKETING_RD_PUBLIC_SUBMISSION_RECEIPT_WITNESS,{submissionKey:key,companyId:actual.company_id,assetId:actual.id,version:form.version},database),purpose=receipt?'history' as const:'new-work' as const,scope={companyId:actual.company_id,capability:'sales.marketing',purpose},boundaryKey=`marketing-public:${randomUUID()}`,boundary=purchaseCommandBoundary(database,mode,boundaryKey,scope)!;
  await checkPurchasedCapability(database,mode,scope);await runPurchaseBoundary(database,boundary.before);const result=await run(database,!!receipt);
  const after=await nativeMarketingReadFirst<FormAssetRow>(MARKETING_RD_FORM_ASSET_ROW,{assetId:actual.id,companyId:actual.company_id},database);if(!after||!receipt&&(after.status!=='active'||Number(after.version)!==Number(form.version)||after.configuration_json!==form.configuration_json))throw new ApiError(409,'FORM_CHANGED','The original approved form changed before submission completed.');
  const committed=await nativeMarketingReadFirst<unknown>(MARKETING_RD_PUBLIC_SUBMISSION_RECEIPT_WITNESS,{submissionKey:key,companyId:actual.company_id,assetId:actual.id,version:form.version},database);if(!committed)throw new ApiError(409,'FORM_CHANGED','The exact original consented submission receipt is required.');
  const observed=await runPurchaseBoundary(database,[...boundary.after,await nativeClearCommandAssertions(database, form.company_id, boundaryKey)]);boundary.observe?.(observed);return result;
 });}catch(error){throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
