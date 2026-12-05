import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {planningPurchaseSourceReadLocks} from "@erpx/planning-server/adapters/purchase-sources";
import {nativePlanningReadAll,PLANNING_RD_PACKAGE_OBLIGATIONS} from "./native-planning-read";
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};const sources=new WeakMap<SqlDatabase,string>();
export async function lockManufacturingPlanningPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await database.batch(planningPurchaseSourceReadLocks(database));sources.set(database,companyId);}
export async function manufacturingPlanningPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 owner.assertActiveTransaction(database);if(sources.get(database)!==input.companyId)throw Error("MANUFACTURING_PLANNING_PACKAGE_OBLIGATION_SOURCE_REQUIRED");if(input.moduleId!=="planning"||!["manufacturing","manufacturing-mrp"].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("MANUFACTURING_PLANNING_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=await nativePlanningReadAll<Record<string,unknown>>(PLANNING_RD_PACKAGE_OBLIGATIONS,[input.companyId,input.packageId==="manufacturing"],database);
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"planning",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.length};
}
