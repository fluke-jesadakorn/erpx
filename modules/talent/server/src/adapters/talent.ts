import {withTalentPurchasedRead,talentPurchaseControls} from "@erpx/talent-server/adapters/purchases";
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
import { createTalentWorkspace, createTalentWork } from "@erpx/talent-server/application/talent";
import type { TalentKind, TalentRow } from "@erpx/talent-server/domain/talent";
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
async function recruiterReferences(write:SqlDatabase,a:WorkContext){return nativeTalentReadAll<Row>("talent_rd_recruiter_references",[a.companyId,Date.now(),Date.now()],write);}
function nativeTalentWorkspace(source:DatabaseSource){const database=databaseSource(source);return createTalentWorkspace({authorize:access,
async requisitions(a){return nativeTalentReadAll<Row>('talent_rd_workspace_requisitions',[a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId],await database());},
async candidates(a){return nativeTalentReadAll<Row>('talent_rd_workspace_candidates',[a.companyId],await database());},
async applications(a){const write=await database();return nativeTalentReadAll<Row>("talent_rd_workspace_applications",[a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId],write);},
async people(a){return recruiterReferences(await database(),a);}
});}
export async function talentWorkspace(a:WorkContext){return withTalentPurchasedRead(a,["recruit.positions","recruit.candidates","recruit.applications","recruit.offers"],async db=>({...await nativeTalentWorkspace(db??lazyDatabase(a))(a),canWrite:hasPermission(a,"records.write"),purchases:await talentPurchaseControls(a,db)}));}
// Wave 3: offer writes execute only in the native axum Talent lifecycle route
// (talent_lifecycle). No TypeScript SQL writer remains for this capability;
// callers must use the native command client and fail closed when unavailable.
// The compatibility exports reject before opening a purchase transaction:
// admission is enforced by the native lifecycle client preflight and backend.
export async function createTalentOffer(a:WorkContext,raw:unknown,key:string){access(a,true);return Promise.reject(new ApiError(503,'NATIVE_TALENT_UNAVAILABLE','The native Talent offer command is unavailable.'));}
// Wave 3: record changes execute only in the native axum Talent lifecycle
// route. No TypeScript SQL writer remains for this capability.
export async function changeTalentRecord(a:WorkContext,kind:TalentKind,id:string,raw:unknown,key:string){access(a,true);talentActionSchema.parse(raw);return Promise.reject(new ApiError(503,'NATIVE_TALENT_UNAVAILABLE','The native Talent record command is unavailable.'));}
// Wave 3: application detail reads execute only in the mounted native axum
// Talent route (/api/v1/holdings/{holding}/talent/applications/{id}/detail).
// No TypeScript SQL reader remains for this capability; the compatibility
// export keeps its shape for typed consumers but fails closed, never preparing
// or executing a statement and never projecting a partial owner payload.
type TalentDetailView={application:TalentRow;history:TalentRow[];proposal:TalentRow|null;offer:TalentRow|null;handoff:TalentRow|null;actorId:string;canReview:true;canManageDocuments:boolean;offerDocumentsEditable:boolean;owners:Awaited<ReturnType<typeof recruiterReferences>>;canWrite:boolean;purchases:Awaited<ReturnType<typeof talentPurchaseControls>>;};
export function talentDetail(_a:WorkContext,_id:string):Promise<TalentDetailView>{
 return Promise.reject(new ApiError(503,'NATIVE_TALENT_DETAIL_UNAVAILABLE','The native Talent application detail read is unavailable.'));
}
async function talentWorkOwned(a:WorkContext,provided?:SqlDatabase):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{const database=provided?async()=>provided:lazyDatabase(a);return createTalentWork({authorize:access,async rows(a){const write=await database();return nativeTalentReadAll<Row>("talent_rd_work_applications",[a.companyId,a.branchId,a.branchId,a.departmentId,a.departmentId],write);}})(a);}

export async function talentWork(a:WorkContext):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{try{access(a);const purchase=(await talentPurchaseControls(a))?.["recruit.applications"];if(purchase&&!purchase.history)return [];const items=await withTalentPurchasedRead(a,["recruit.applications","recruit.candidates"],db=>talentWorkOwned(a,db));return purchase?items.map(item=>({...item,canAct:item.canAct&&(item.status==="offered"?purchase.settleExisting:purchase.newWork),queue:!purchase.newWork&&item.status!=="offered"?"waiting" as const:item.queue})):items;}catch(error){if(error instanceof ApiError&&[403,404].includes(error.status))return [];throw error;}}
