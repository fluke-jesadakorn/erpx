import "server-only";
import {hasModuleAccess} from "@erpx/platform-catalogue/module-access";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeTalentReadFirst} from "./native-talent-read";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {talentPackageEnforcementMode,readPurchasedAccesses} from "@erpx/commercial-server/public/purchase-command-boundary";
const metrics={"open-requisitions":"recruit.positions","application-stage-counts":"recruit.applications"} as const;
export async function talentMetricHistoryAccess(database:SqlDatabase,actor:WorkContext){
 const mode=await talentPackageEnforcementMode(),access=await readPurchasedAccesses(database,mode,actor.companyId,["recruit.positions","recruit.applications"]);if(mode!=="enforced")return {"open-requisitions":true,"application-stage-counts":true};
 const current=hasModuleAccess(actor.modules,"talent")&&hasPermission(actor,"records.read")&&hasPermission(actor,"records.review")&&!!(await nativeTalentReadFirst<{allowed:boolean}>("talent_rd_metric_authority",[actor.assignmentId,actor.userId,actor.role,actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId],database))?.allowed;
 return {"open-requisitions":current&&access["recruit.positions"].history,"application-stage-counts":current&&access["recruit.applications"].history};
}
/** The exec metric/evidence statements are planned by the native
 * RD_EXEC_* registry kinds (native_talent_read_sql.rs owns the same source
 * rows, clock, assignment reads and purchase predicate); this gate keeps
 * only the access check and the enforced-mode assignment binds. */
export async function talentMetricSource(database:SqlDatabase,actor:WorkContext,id:string){
 const capability=metrics[id as keyof typeof metrics];if(!capability)throw new ApiError(422,"METRIC_UNSUPPORTED","This Recruitment metric has no owner source.");
 if(!(await talentMetricHistoryAccess(database,actor))[id as keyof typeof metrics])throw new ApiError(403,"METRIC_SOURCE_UNAVAILABLE","Recruitment history and current reviewer authority are required.");
 return {args:(await talentPackageEnforcementMode())==="enforced"?[actor.assignmentId,actor.userId,actor.role,actor.assignmentId,actor.userId,actor.role]:[] as string[]};
}
