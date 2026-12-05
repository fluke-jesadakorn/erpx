import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {assertAssetPackageObligationSources,assetPackageSettlementSources as assets} from "@erpx/assets-server/public/package-obligations";
import {maintenanceSettlementConsumptions,maintenanceSettlementInventoryReadLocks} from "@erpx/inventory-server/public/maintenance-settlement-sources";
import {settlementRefSource} from "./asset-settlement-refs";
import {aliasRowsSql} from "./read-tail-r30-alias-rows";
import {MAINTENANCE_LK_PACKAGE_SOURCES,MAINTENANCE_RD_PACKAGE_FACTS,nativeMaintenanceLock,nativeMaintenanceReadAll} from "./native-maintenance-plan";
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};const sources=new WeakMap<SqlDatabase,string>();
/** Canonical owner-local Work/Plan source image for Maintenance package settlement.
 * Both callers share this one fixed statement so the TS read tail carries no
 * duplicate literal. Callers pass only owner-owned relation and alias fragments;
 * no request SQL or relation name is accepted. */
const ownerSourceSql = (table:string,alias:string) =>
  aliasRowsSql(alias,`,COALESCE(asset.source_valid AND asset.branch_id=${alias}.branch_id AND asset.department_id IS NOT DISTINCT FROM ${alias}.department_id,false) source_valid FROM ${table} ${alias} LEFT JOIN (${assets.assets}) asset ON asset.id=${alias}.asset_id AND asset.company_id=${alias}.company_id`);
const work=ownerSourceSql("maintenance_work_orders","work"),plans=ownerSourceSql("maintenance_preventive_plans","plan");
/** Canonical owner-local full-row read shared by the occurrence and work-event
 * settlement sources. Callers pass only an owner-fixed table from the closed
 * union, never request-authored SQL; both composed strings stay byte-identical. */
const settlementEventRows=(table:"maintenance_preventive_occurrences"|"maintenance_work_events")=>settlementRefSource("*",table);
export const maintenancePackageSettlementSources={work,plans,consumptions:maintenanceSettlementConsumptions,occurrences:settlementEventRows("maintenance_preventive_occurrences"),workEvents:settlementEventRows("maintenance_work_events")} as const;
export async function lockMaintenancePackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await nativeMaintenanceLock(database,MAINTENANCE_LK_PACKAGE_SOURCES,[],{companyId});await database.batch(maintenanceSettlementInventoryReadLocks(database));sources.set(database,companyId);}
export function assertMaintenancePackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("MAINTENANCE_PACKAGE_OBLIGATION_SOURCE_REQUIRED");assertAssetPackageObligationSources(owner,database,companyId);}
export async function maintenancePackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertMaintenancePackageObligationSources(owner,database,input.companyId);if(input.moduleId!=="maintenance"||!["assets","assets-preventive","assets-parts-costs"].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("MAINTENANCE_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeMaintenanceReadAll<{kind:string;id:string;version:number;state:string;pending:boolean}>(MAINTENANCE_RD_PACKAGE_FACTS,[input.companyId,input.packageId],database,{companyId:input.companyId})).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"maintenance",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageId:input.packageId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending).length};
}
