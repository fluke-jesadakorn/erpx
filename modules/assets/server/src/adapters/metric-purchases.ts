import "server-only";
import {hasModuleAccess} from "@erpx/platform-catalogue/module-access";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {assignmentReadSql} from "@erpx/identity-access-server/adapters/record-source-authority";
import {assetAllRowsSql} from "./asset-all-rows-sql";
import {assetProjectionFromSql} from "./asset-scope-tuple";
import {ASSETS_RD_METRIC_PERMISSION,nativeAssetsClockScalar,nativeAssetsReadFirst} from "./native-assets-read";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {assetsPackageEnforcementMode,readPurchasedAccesses} from "@erpx/commercial-server/public/purchase-command-boundary";
import {purchasedCapabilityPredicate} from "@erpx/commercial-server/public/purchased-capability-sql";
const metrics={"active-assets":{module:"assets",table:"operational_assets",capability:"assets.register"},"asset-condition-location":{module:"assets",table:"operational_assets",capability:"assets.register"},"asset-retirements":{module:"assets",table:"operational_assets",capability:"assets.register"},"open-work-orders":{module:"maintenance",table:"maintenance_work_orders",capability:"assets.maintenance"},"blocked-maintenance":{module:"maintenance",table:"maintenance_work_orders",capability:"assets.maintenance"},"asset-downtime":{module:"maintenance",table:"maintenance_work_orders",capability:"assets.downtime"}} as const;
type AssetMetricId=keyof typeof metrics;
export async function assetMetricHistoryAccess(database:SqlDatabase,actor:WorkContext){
 const mode=await assetsPackageEnforcementMode(),access=await readPurchasedAccesses(database,mode,actor.companyId,["assets.register","assets.maintenance","assets.downtime"]);if(mode!=="enforced")return Object.fromEntries(Object.keys(metrics).map(id=>[id,true]));
 const probe=await nativeAssetsReadFirst<{allowed:boolean}>(ASSETS_RD_METRIC_PERMISSION,{assignmentId:actor.assignmentId,userId:actor.userId,role:actor.role,companyId:actor.companyId,branchId:actor.branchId,departmentId:actor.departmentId},database),current=hasPermission(actor,"records.read")&&!!probe?.allowed;
 return Object.fromEntries(Object.entries(metrics).map(([id,definition])=>[id,current&&hasModuleAccess(actor.modules,definition.module)&&access[definition.capability].history]));
}
/** Aggregate values and paginated source facts use the same owner rows and
 * current purchase. Source callbacks recheck before reusing their SQL snapshot. */
export async function assetMetricSource(database:SqlDatabase,actor:WorkContext,id:string){
 const definition=metrics[id as AssetMetricId];if(!definition)throw new ApiError(422,"METRIC_UNSUPPORTED","This Assets metric has no owner source.");
 if(!(await assetMetricHistoryAccess(database,actor))[id])throw new ApiError(403,"METRIC_SOURCE_UNAVAILABLE","This metric requires purchased Assets history and current source authority.");
 if(await assetsPackageEnforcementMode()!=="enforced")return {sql:assetAllRowsSql(definition.table),args:[] as (string|number|null)[]};
 const clock=await nativeAssetsClockScalar();
 return {sql:`WITH asset_metric_clock AS MATERIALIZED (${clock}) ${assetProjectionFromSql("asset_metric_owned.*",` ${definition.table} asset_metric_owned CROSS JOIN asset_metric_clock`,` WHERE ${assignmentReadSql("asset_metric_owned","records.read")} AND ${purchasedCapabilityPredicate("asset_metric_owned.company_id",definition.capability,"history","asset_metric_clock.now_ms")}`)}`,args:[actor.assignmentId,actor.userId,actor.role]};
}
