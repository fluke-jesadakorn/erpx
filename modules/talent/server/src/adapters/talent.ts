import {withTalentPurchasedCommand,withTalentPurchasedRead,talentPurchaseControls} from "@erpx/talent-server/adapters/purchases";
import {nativeTalentReadAll} from "./native-talent-read";
import {talentActionSchema} from "@erpx/talent-server/domain/talent";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type {Row} from '@erpx/commerce-server/public/commerce';
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import { hasModuleAccess } from "@erpx/platform-catalogue/module-access";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { createTalentWorkspace, type createTalentDetail, createTalentWork } from "@erpx/talent-server/application/talent";
import type { TalentKind } from "@erpx/talent-server/domain/talent";
function access(a: WorkContext, write = false) {
  requirePermission(a, write ? "records.write" : "records.read");
  if (!hasModuleAccess(a.modules, "talent"))
    throw new ApiError(
      403,
      "MODULE_FORBIDDEN",
      "Your current role cannot access Talent.",
    );
  if (!hasPermission(a, "records.review"))
    throw new ApiError(
      403,
      "TALENT_PRIVACY_FORBIDDEN",
      "Candidate data requires Talent reviewer access.",
    );
}
type DatabaseSource=SqlDatabase|(()=>Promise<SqlDatabase>);
const databaseSource=(source:DatabaseSource)=>typeof source==="function"?source:async()=>source;
function lazyDatabase(a:WorkContext){let resource:Promise<SqlDatabase>|null=null;return()=>resource??=holdingResources(a.holdingId).then(resources=>resources.write);}
function recordSource(kind:TalentKind){const table=kind === "requisition"
        ? "talent_requisitions"
        : kind === "application"
          ? "talent_applications"
          : kind === "proposal"
            ? "talent_proposals"
            : "talent_offers",join=kind==="requisition"?"":kind==="application"?"JOIN talent_requisitions r ON r.id=t.requisition_id":"JOIN talent_applications ap ON ap.id=t.application_id JOIN talent_requisitions r ON r.id=ap.requisition_id",companyRef=kind==="proposal"?"ap":"t",placementRef=kind==="requisition"?"t":"r";return {table,join,companyRef,placementRef};}
async function recruiterReferences(write:SqlDatabase,a:WorkContext){return nativeTalentReadAll<Row>("talent_rd_recruiter_references",[a.companyId,Date.now(),Date.now()],write);}
export function nativeTalentWorkspace(source:DatabaseSource){const database=databaseSource(source);return createTalentWorkspace({authorize:access,
async requisitions(a){return nativeTalentReadAll<Row>('talent_rd_workspace_requisitions',[a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId],await database());},
async candidates(a){return nativeTalentReadAll<Row>('talent_rd_workspace_candidates',[a.companyId],await database());},
async applications(a){const write=await database();return nativeTalentReadAll<Row>("talent_rd_workspace_applications",[a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId],write);},
async people(a){return recruiterReferences(await database(),a);}
});}
export async function talentWorkspace(a:WorkContext){return withTalentPurchasedRead(a,["recruit.positions","recruit.candidates","recruit.applications","recruit.offers"],async db=>({...await nativeTalentWorkspace(db??lazyDatabase(a))(a),canWrite:hasPermission(a,"records.write"),purchases:await talentPurchaseControls(a,db)}));}
// Wave 3: offer writes execute only in the native axum Talent lifecycle route
// (talent_lifecycle). No TypeScript SQL writer remains for this capability;
// callers must use the native command client and fail closed when unavailable.
type NativeTalentWriteResult={id:string;[key:string]:unknown;};
export function nativeTalentOffer(_source:DatabaseSource){
  return (_a:WorkContext,_raw:unknown,_key:string):Promise<NativeTalentWriteResult>=>Promise.reject(new ApiError(503,'NATIVE_TALENT_UNAVAILABLE','The native Talent offer command is unavailable.'));
}
export async function createTalentOffer(a:WorkContext,raw:unknown,key:string){return withTalentPurchasedCommand(a,{key,operation:"talent.offer.create",capability:"recruit.offers",purpose:"new-work",target:{kind:"offer",id:`talent-offer-${key}`},creating:true,permissions:["records.write","records.review"]},db=>nativeTalentOffer(db??lazyDatabase(a))(a,raw,key));}
// Wave 3: record changes execute only in the native axum Talent lifecycle
// route. No TypeScript SQL writer remains for this capability.
export function nativeTalentChanges(_source:DatabaseSource){
  return (_a:WorkContext,_kind:TalentKind,_id:string,_raw:unknown,_key:string):Promise<NativeTalentWriteResult>=>Promise.reject(new ApiError(503,'NATIVE_TALENT_UNAVAILABLE','The native Talent record command is unavailable.'));
}
export async function changeTalentRecord(a:WorkContext,kind:TalentKind,id:string,raw:unknown,key:string){access(a,true);const input=talentActionSchema.parse(raw);return withTalentPurchasedCommand(a,{key,operation:`talent.${kind}.${input.action}`,capability:kind==="requisition"?"recruit.positions":kind==="offer"?"recruit.offers":"recruit.applications",purpose:["withdraw","decline","reject","reject-proposal","close","cancel","reassign","accept-offer"].includes(input.action)?"settle-existing":"new-work",target:{kind,id},permissions:["records.write","records.review"]},db=>nativeTalentChanges(db??lazyDatabase(a))(a,kind,id,raw,key));}
// Wave 3: application detail reads execute only in the mounted native axum
// Talent route (/api/v1/holdings/{holding}/talent/applications/{id}/detail).
// No TypeScript SQL reader remains for this capability; the compatibility
// export keeps its shape for typed consumers but fails closed, never preparing
// or executing a statement and never projecting a partial owner payload.
type TalentDetailView=Awaited<ReturnType<ReturnType<typeof createTalentDetail>>> & {
 offerDocumentsEditable:boolean;
 owners:Awaited<ReturnType<typeof recruiterReferences>>;
 canWrite:boolean;
 purchases:Awaited<ReturnType<typeof talentPurchaseControls>>;
};
export function talentDetail(_a:WorkContext,_id:string):Promise<TalentDetailView>{
 return Promise.reject(new ApiError(503,'NATIVE_TALENT_DETAIL_UNAVAILABLE','The native Talent application detail read is unavailable.'));
}
async function talentWorkOwned(a:WorkContext,provided?:SqlDatabase):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{const database=provided?async()=>provided:lazyDatabase(a);return createTalentWork({authorize:access,async rows(a){const write=await database();return nativeTalentReadAll<Row>("talent_rd_work_applications",[a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId],write);}})(a);}

export async function talentWork(a:WorkContext):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{try{access(a);const purchase=(await talentPurchaseControls(a))?.["recruit.applications"];if(purchase&&!purchase.history)return [];const items=await withTalentPurchasedRead(a,["recruit.applications","recruit.candidates"],db=>talentWorkOwned(a,db));return purchase?items.map(item=>({...item,canAct:item.canAct&&(item.status==="offered"?purchase.settleExisting:purchase.newWork),queue:!purchase.newWork&&item.status!=="offered"?"waiting" as const:item.queue})):items;}catch(error){if(error instanceof ApiError&&[403,404].includes(error.status))return [];throw error;}}
