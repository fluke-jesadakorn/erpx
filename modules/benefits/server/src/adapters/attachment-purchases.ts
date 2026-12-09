import "server-only";
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {currentAssignmentReadScope} from "@erpx/identity-access-server/public/record-source-authority";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {AttachmentOperation,AttachmentPolicy} from "@erpx/files-server/public/attachments/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {workContextGuards} from '@erpx/workflow-server/public/command-guards';
import {financeDeferredEffectStatements} from "@erpx/finance-server/public/finance-transactions";
import {peoplePackageEnforcementMode,checkPurchasedCapability,companyPurchaseReadLocks,purchaseCommandBoundary,observePurchaseResults} from "@erpx/commercial-server/public/purchase-command-boundary";
import {requirePeopleCurrentAuthority} from "@erpx/people-payroll-server/public/people-purchases";
import {benefitAttachmentPeopleSources as people} from "@erpx/people-payroll-server/public/benefits-owner-facts";
import {benefitSourceReadLocks} from "@erpx/benefits-server/adapters/purchases";
import {benefitAttachmentSourceSelect,benefitSourceProbe,workforceActorScopeProbe} from "@erpx/benefits-server/adapters/benefits-read-sql";
import {nativeBenefitReadFirst,nativeBenefitGuard,BENEFIT_ATTACHMENT_POLICY_KINDS,GUARD_FILE_SOURCE_PLAN_MANAGE_KINDS,GUARD_FILE_SOURCE_DEPENDENT_MANAGE_KINDS,GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_KINDS,type BenefitAttachmentPolicyVariant,RD_ATTACHMENT_DEPENDENT_SOURCE,RD_ATTACHMENT_ELECTION_SOURCE,RD_ATTACHMENT_PLAN_SOURCE} from "@erpx/benefits-server/adapters/native-benefit-read";
const tables={benefit_plan:"benefit_plans",benefit_dependent:"benefit_dependents",benefit_election:"benefit_elections"} as const;
type Target=keyof typeof tables;
const scopeReads={benefit_plan:RD_ATTACHMENT_PLAN_SOURCE,benefit_dependent:RD_ATTACHMENT_DEPENDENT_SOURCE,benefit_election:RD_ATTACHMENT_ELECTION_SOURCE} as const;
export type BenefitAttachmentPurchase={companyId:string;capability:"people.benefits";purpose:"new-work"|"settle-existing";actor:WorkContext;targetType:Target;targetId:string;purposeKey:string;witness:string};
const target=(type:string):type is Target=>Object.hasOwn(tables,type);
function source(type:Target){
 if(type==="benefit_plan")return benefitAttachmentSourceSelect('NULL::text branch_id','NULL::text department_id','NULL::text person_user_id',"(to_jsonb(r)-'version'-'updated_at')::text",'benefit_plans r');
 const engagement=type==="benefit_election"?`JOIN (${people.engagements}) e ON e.id=r.engagement_id AND e.company_id=r.company_id`:`LEFT JOIN LATERAL(SELECT x.* FROM (${people.engagements}) x WHERE x.person_id=p.id AND x.company_id=p.company_id ORDER BY CASE WHEN x.status='active' THEN 0 ELSE 1 END,x.start_date DESC,x.id LIMIT 1) e ON TRUE`;
 return benefitAttachmentSourceSelect('e.branch_id','e.department_id','p.user_id person_user_id',"jsonb_build_object('record',to_jsonb(r)-'version'-'updated_at','person',to_jsonb(p),'engagement',to_jsonb(e))::text",`${tables[type]} r JOIN (${people.people}) p ON p.id=r.person_id AND p.company_id=r.company_id ${engagement}`);
}
/** Byte-identical owner-local source probe shared by the purchase-scope read
 * and the command-boundary source assertion; generated SQL is unchanged. */
const benefitFileSourceProbe = (type: Target) => `${benefitSourceProbe(source(type),'benefit_file_source')} WHERE`;
function accessVariant(type:Target,purposeKey:string,read:boolean):BenefitAttachmentPolicyVariant{
 if(type==="benefit_plan")return read?"plan_read":"plan_manage";
 if(type==="benefit_dependent")return read?"dependent_read":"dependent_manage";
 return read?(purposeKey==="election_document"?"election_read_document":"election_read_other"):(purposeKey==="election_document"?"election_manage_document":"election_manage_other");
}
function access(actor:WorkContext,type:Target,purposeKey:string,read=false){
 const variant=accessVariant(type,purposeKey,read),permission=read?"benefits.documents.read":"benefits.documents.manage",manager=hasPermission(actor,permission),managerSql=manager?`iam_role_allows(?,?,'${permission}')`:"FALSE",args:(string|number|null)[]=manager?[actor.role,actor.companyId]:[];
 let self="FALSE";
 if(variant==="plan_read")self=`(benefit_file_source.status IN ('published','retired') AND EXISTS(${benefitSourceProbe(people.people,'p')} JOIN (${people.engagements}) e ON e.person_id=p.id AND e.company_id=p.company_id WHERE p.company_id=benefit_file_source.company_id AND p.user_id=? AND p.status='active' AND p.merged_into_id IS NULL AND e.status='active'))`;
 if(variant==="dependent_read"||variant==="election_read_document")self=`(iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND TRUE)`;
 if(variant==="dependent_manage")self=`(iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status='pending')`;
 if(variant==="election_read_other")self=`(iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('acknowledged','released'))`;
 if(variant==="election_manage_document")self=`(iam_same_person(benefit_file_source.person_user_id,?,benefit_file_source.company_id) AND benefit_file_source.status IN ('elected','submitted'))`;
 if(variant!=="plan_manage")args.push(actor.userId);
 return {where:`(${managerSql} OR ${self})`,args,kind:BENEFIT_ATTACHMENT_POLICY_KINDS[variant][manager?"manager":"self"],manager};
}
export async function benefitAttachmentPurchaseScope(database:SqlDatabase,actor:WorkContext,policy:Pick<AttachmentPolicy,"targetType"|"purposeKey">,targetId:string):Promise<BenefitAttachmentPurchase|null>{
 if(!target(policy.targetType)||await peoplePackageEnforcementMode()==="disabled")return null;
 const row=await nativeBenefitReadFirst<{image:string}>(scopeReads[policy.targetType],[targetId,actor.companyId],database);
 if(!row)throw new ApiError(404,"BENEFIT_ATTACHMENT_CHANGED","The actual Benefits evidence source is unavailable in this Company.");
 return {companyId:actor.companyId,capability:"people.benefits",purpose:policy.targetType==="benefit_plan"?"new-work":"settle-existing",actor,targetType:policy.targetType,targetId,purposeKey:policy.purposeKey,witness:row.image};
}
export async function authorizeBenefitAttachmentPurchase(database:SqlDatabase,actor:WorkContext,policy:AttachmentPolicy,targetId:string,operation:AttachmentOperation){
 const scope=await benefitAttachmentPurchaseScope(database,actor,policy,targetId);if(!scope)return;
 await requirePeopleCurrentAuthority(database,actor,`benefit-file-read:${randomUUID()}`);
 const allowed=access(actor,scope.targetType,scope.purposeKey,operation==="read"),placement=scope.targetType==="benefit_plan"?{where:"TRUE",args:[]}:{where:"(?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)",args:[actor.branchId,actor.branchId,actor.departmentId,actor.departmentId]};
 if(!await nativeBenefitReadFirst(allowed.kind,[scope.targetId,scope.companyId,...allowed.args,...placement.args],database))throw new ApiError(404,"BENEFIT_ATTACHMENT_CHANGED","The current Benefits evidence policy no longer permits this source.");
 await checkPurchasedCapability(database,await peoplePackageEnforcementMode(),{companyId:scope.companyId,capability:scope.capability,purpose:operation==="read"?"history":scope.purpose});
}
/** Standalone binding advances the actual owner version. Writer leases are
 * acquired at Files atomic entry before the first Company/IAM snapshot. */
export async function benefitAttachmentSourceReadLocks(database:SqlDatabase,scopes:readonly BenefitAttachmentPurchase[]){
 if(!scopes.length||await peoplePackageEnforcementMode()==="disabled")return [];
 const locks=[...new Set(scopes.map(scope=>scope.companyId))].sort().map(company=>companyPurchaseReadLocks(database,company));
 return [...locks.map(items=>items[0]),...benefitSourceReadLocks(database),...locks.flatMap(items=>items.slice(1))];
}
/** Exact dispatch for the native plan-manage file-source guard kinds: only
 * the plan target (placement TRUE, no self bind) with the manager-args length
 * and a census current-assignment length (16/20/22/26) selects a kind.
 * Dependent/election guard shapes keep the retained assertion builder. */
function planFileSourceGuardKind(targetType:Target,manager:boolean,allowedArgsLength:number,currentArgsLength:number){
 if(targetType!=="benefit_plan"||allowedArgsLength!==(manager?2:0))return "";
 const current=currentArgsLength===16?"noauth_nohr":currentArgsLength===20?"noauth_hr":currentArgsLength===22?"auth_nohr":currentArgsLength===26?"auth_hr":"";
 return current?GUARD_FILE_SOURCE_PLAN_MANAGE_KINDS[`${manager?"manager":"self"}_${current}`]:"";
}
/** Exact dispatch for the native dependent-manage and
 * election-manage-document file-source guard kinds: only those target
 * variants (placement binds present, self bind present) with the
 * manager/self allowed-args length and a census current-assignment
 * length (16/20/22/26) selects a kind. Election-manage-other shapes keep
 * the retained assertion builder below: their self branch renders FALSE
 * with no placeholder while `access` still pushes the user bind, so the
 * retained condition is placeholder-inexact (binds = placeholders + 1)
 * and no native kind is registered for them in this slice. */
function manageFileSourceGuardKind(targetType:Target,purposeKey:string,manager:boolean,allowedArgsLength:number,currentArgsLength:number){
 const kinds=targetType==="benefit_dependent"?GUARD_FILE_SOURCE_DEPENDENT_MANAGE_KINDS:targetType==="benefit_election"&&purposeKey==="election_document"?GUARD_FILE_SOURCE_ELECTION_MANAGE_DOCUMENT_KINDS:null;
 if(!kinds||allowedArgsLength!==(manager?3:1))return "";
 const current=currentArgsLength===16?"noauth_nohr":currentArgsLength===20?"noauth_hr":currentArgsLength===22?"auth_nohr":currentArgsLength===26?"auth_hr":"";
 return current?kinds[`${manager?"manager":"self"}_${current}`]:"";
}
export async function benefitAttachmentCommandBoundary(database:SqlDatabase,scopes:readonly BenefitAttachmentPurchase[]){
 const mode=await peoplePackageEnforcementMode();if(!scopes.length||mode==="disabled")return;
 const unique=[...new Map(scopes.map(scope=>[`${scope.companyId}:${scope.targetType}:${scope.targetId}:${scope.purposeKey}`,scope])).values()],boundaries=unique.map(scope=>{const key=`benefit-file-purchase:${randomUUID()}`;return {key,companyId:scope.companyId,boundary:purchaseCommandBoundary(database,mode,key,scope)!};});
 const guards=async (phase:string)=>(await Promise.all(unique.map(async scope=>{const actor=scope.actor,key=`benefit-file-${phase}:${randomUUID()}`,allowed=access(actor,scope.targetType,scope.purposeKey),current=currentAssignmentReadScope(actor,"workforce_actor_scope"),placement=scope.targetType==="benefit_plan"?{where:"TRUE",args:[]}:{where:"(?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?)",args:[actor.branchId,actor.branchId,actor.departmentId,actor.departmentId]},guardKind=planFileSourceGuardKind(scope.targetType,allowed.manager,allowed.args.length,current.args.length)||manageFileSourceGuardKind(scope.targetType,scope.purposeKey,allowed.manager,allowed.args.length,current.args.length),guardBinds=[scope.targetId,scope.companyId,scope.witness,...allowed.args,...placement.args,actor.companyId,actor.branchId,actor.departmentId,...current.args];
 return [...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),guardKind?nativeBenefitGuard(database,guardKind,key,"benefit-file-source",guardBinds):assertion(database,key,"benefit-file-source",`EXISTS(${benefitFileSourceProbe(scope.targetType)} image=? AND ${allowed.where} AND ${placement.where} AND EXISTS(${workforceActorScopeProbe}) workforce_actor_scope WHERE ${current.where}))`,guardBinds),await nativeClearCommandAssertions(database, actor.companyId, key)];}))).flat();
 return {before:[...boundaries.flatMap(item=>item.boundary.before),...await guards("before")],after:[...financeDeferredEffectStatements(database),...await guards("after"),...boundaries.flatMap(item=>item.boundary.after),...await Promise.all(boundaries.map(item=>nativeClearCommandAssertions(database, item.companyId, item.key)))],observe:mode==="shadow"?observePurchaseResults:undefined};
}
export function benefitAttachmentFailure(error:unknown){let current=error;for(let depth=0;depth<5&&current&&typeof current==="object";depth++){const failure=current as {code?:string;detail?:string;cause?:unknown};if(failure.code==="23514"&&failure.detail?.includes("benefit-file-")){const mapped=new ApiError(409,"BENEFIT_ATTACHMENT_CHANGED","The actual Benefits evidence source or selected role changed. Refresh before retrying.");mapped.cause=current;return mapped;}current=failure.cause;}return null;}
