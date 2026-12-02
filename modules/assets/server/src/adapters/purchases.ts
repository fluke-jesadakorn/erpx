import "server-only";
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {assetPermissionProbeSql} from "./asset-scope-probe";
import {assetPhysicalAggSql,assetSourceImageSql} from "./financial-workflow-sources";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {workContextGuards} from '@erpx/workflow-server/public/command-guards';
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {assetsPackageEnforcementMode,checkPurchasedCapability,readPurchasedAccesses,companyPurchaseReadLocks} from "@erpx/commercial-server/public/purchase-command-boundary";

import {maintenancePurchaseSourceQuery,maintenancePurchaseSourceReadLocks} from "@erpx/maintenance-server/public/purchase-sources";

type Capability="assets.register"|"assets.custody"|"assets.maintenance"|"assets.downtime"|"assets.preventive"|"assets.parts-costs";
export type Target={kind:"asset"|"work"|"plan";id:string};
const scope="r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?)";
function sourceQuery(target:Target,file=false){
 if(target.kind==="asset")return assetSourceImageSql(`jsonb_build_object('asset',${file?"to_jsonb(r)-'version'-'updated_at'":"to_jsonb(r)"},'finance',to_jsonb(f),'links',${assetPhysicalAggSql("link","operational_asset_finance_links link WHERE link.asset_id=r.id")})`,` FROM operational_assets r LEFT JOIN finance_assets f ON f.id=r.finance_asset_id AND f.company_id=r.company_id WHERE r.id=? AND ${scope}`);
 return maintenancePurchaseSourceQuery(target.kind,file);
}
const sourceArgs=(actor:WorkContext,target:Target)=>[target.id,actor.companyId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId];
export async function assetOwnerSourceImage(database:SqlDatabase,actor:WorkContext,target:Target,file=false){return database.prepare(sourceQuery(target,file)).bind(...sourceArgs(actor,target)).first<string>("image");}
export async function assetOwnerSourceGuards(database:SqlDatabase,actor:WorkContext,target:Target,key:string,witness:string,file=false){return [assertion(database,key,file?"asset-file-owner":"assets-owner-source",`(${sourceQuery(target,file)})=?`,[...sourceArgs(actor,target),witness]), await nativeClearCommandAssertions(database, actor.companyId, key)];}
/** Writer leases serialize before the source snapshot; SHARE followed by the
 * original Asset update can deadlock between unrelated Companies. */
export function assetOwnerSourceReadLocks(database:SqlDatabase,companyId:string){const locks=companyPurchaseReadLocks(database,companyId);return [locks[0],database.prepare("LOCK TABLE operational_assets,operational_asset_finance_links IN SHARE ROW EXCLUSIVE MODE"),database.prepare("LOCK TABLE finance_assets IN SHARE MODE"),...maintenancePurchaseSourceReadLocks(database),...locks.slice(1)];}
export async function assetCurrentAuthority(database:SqlDatabase,actor:WorkContext,permissions:readonly string[],key:string){
 for(const permission of permissions){const allowed=await database.prepare(assetPermissionProbeSql("assets_scope",permission)).bind(actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId).first<{allowed:boolean}>();if(!allowed?.allowed)throw new ApiError(403,"ASSETS_ACCESS_CHANGED","Choose a current authorized Assets or Maintenance work role.");}
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),await nativeClearCommandAssertions(database, actor.companyId, key)]);
}
const authority=assetCurrentAuthority;
export async function assetPurchaseControls(actor:WorkContext,capabilities:readonly Capability[]=["assets.register","assets.custody","assets.maintenance","assets.downtime","assets.preventive","assets.parts-costs"]){
 const mode=await assetsPackageEnforcementMode();if(mode==="disabled")return undefined;const database=(await holdingResources(actor.holdingId)).write;await authority(database,actor,["records.read"],`asset-controls:${randomUUID()}`);const access=await readPurchasedAccesses(database,mode,actor.companyId,capabilities);
 return Object.fromEntries(Object.entries(access).map(([capability,purchase])=>[capability,{newWork:purchase.newWork,settleExisting:purchase.settleExisting,history:purchase.history,revision:purchase.revision}]));
}
export async function withAssetPurchasedRead<Result>(actor:WorkContext,capability:Capability,run:(database?:SqlDatabase)=>Promise<Result>,provided?:SqlDatabase){
 const mode=await assetsPackageEnforcementMode();if(mode==="disabled")return run(provided);const database=provided??(await holdingResources(actor.holdingId)).write;await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability,purpose:"history"});await authority(database,actor,["records.read"],`asset-read:${randomUUID()}`);return run(database);
}
