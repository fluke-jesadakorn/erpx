import {withTalentPurchasedRead,talentPurchaseControls} from "@erpx/talent-server/adapters/purchases";
import {nativeTalentReadAll} from "./native-talent-read";
import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type {Row} from '@erpx/commerce-server/public/commerce';
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import { hasModuleAccess } from "@erpx/platform-catalogue/module-access";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { createTalentWorkspace } from "@erpx/talent-server/application/talent";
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
export async function talentWorkspace(a:WorkContext):Promise<{requisitions:Row[];candidates:Row[];applications:Row[];people:Row[];actorId:string;canReview:boolean;canWrite:boolean;purchases:Awaited<ReturnType<typeof talentPurchaseControls>>}>{void a;throw new ApiError(503,"NATIVE_TALENT_WORK_REQUIRED","The TypeScript talentWorkspace path is retired; Talent workspace rows are served by the native talent_workspace port.");}
export async function talentWork(a:WorkContext):Promise<import("@erpx/work-projection-ui/lib/work-item").WorkItem[]>{void a;throw new ApiError(503,"NATIVE_TALENT_WORK_REQUIRED","The TypeScript talentWork path is retired; Talent work rows are served by the native talent_work port.");}
