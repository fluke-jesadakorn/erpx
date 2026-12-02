import "server-only";
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {assignmentReadSql} from "@erpx/identity-access-server/public/record-source-authority";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {workContextGuards} from '@erpx/workflow-server/public/command-guards';
import {commercePackageEnforcementMode,readPurchasedAccesses} from "@erpx/commercial-server/public/purchase-command-boundary";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {qualityHoldPurchaseSource} from "@erpx/quality-server/adapters/purchase-sources";
import {qualityWorkScopeTuple} from "@erpx/quality-server/adapters/quality-work-scope-sql";
import {evidenceHead} from "./inspection-evidence-source-sql";
import {clearWorkflowCommandAssertions} from "@erpx/workflow-server/public/command-assertion-effects";
type Actor=Pick<WorkContext,"userId"|"assignmentId"|"role"|"companyId"|"branchId"|"departmentId"|"authority"|"iam">;
export type QualityPurchaseControls={newWork:boolean;settleExisting:boolean;history:boolean;revision:string};
const capabilities=["supply.quality","supply.receiving","supply.stock","sales.orders","inventory.stock-core"] as const;
async function current(database:SqlDatabase,actor:Actor,key:string){
 if(actor.departmentId)throw new ApiError(403,"QUALITY_ACCESS_CHANGED","Choose a current Company or Branch Quality assignment.");
 const permission="quality.read";
 if(!hasPermission(actor,permission))throw new ApiError(403,"QUALITY_ACCESS_CHANGED","Choose a current authorized Quality assignment.");
 const row=await database.prepare(evidenceHead(`${assignmentReadSql("quality_scope",permission)} allowed`,` FROM ${qualityWorkScopeTuple("?::text company_id,?::text branch_id,NULL::text department_id","quality_scope")}`,'')).bind(actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId).first<{allowed:boolean}>();
 if(!row?.allowed)throw new ApiError(403,"QUALITY_ACCESS_CHANGED","The original Quality assignment is no longer current.");
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),clearWorkflowCommandAssertions(database, key)]);
}
export async function qualitySourceAccess(database:SqlDatabase,actor:Actor,id?:string):Promise<QualityPurchaseControls|undefined>{
 const mode=await commercePackageEnforcementMode();if(mode==="disabled")return undefined;
 await current(database,actor,`quality-read:${randomUUID()}`);const source=id?await qualityHoldPurchaseSource(database,actor,id):null,access=await readPurchasedAccesses(database,mode,actor.companyId,capabilities),required=source?.capabilities??["supply.quality"];
 return {newWork:(!source||source.kind==="advanced")&&required.every(capability=>access[capability].newWork),settleExisting:required.every(capability=>access[capability].settleExisting),history:required.every(capability=>access[capability].history),revision:access["supply.quality"].revision};
}
export async function qualityPurchaseControls(actor:WorkContext,id?:string){return qualitySourceAccess((await holdingResources(actor.holdingId)).write,actor,id);}
export async function requireQualityPurchasedRead(database:SqlDatabase,actor:Actor,id?:string){
 const access=await qualitySourceAccess(database,actor,id);if(access&&!access.history)throw new ApiError(403,"PACKAGE_REQUIRED","This Quality source requires its original purchase or retained history.");return access;
}
export async function qualityVisibleHolds<Row extends Record<string,unknown>>(database:SqlDatabase,actor:Actor,rows:Row[]):Promise<Row[]>{
 if(await commercePackageEnforcementMode()==="disabled")return rows;
 const visible:Row[]=[];for(const row of rows){const access=await qualitySourceAccess(database,actor,String(row.id));if(access?.history)visible.push(row);}return visible;
}
