import {recordAttachmentVersionSourceReadLocks} from "@erpx/files-server/public/record-version-receipts";
import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {qualityPurchaseSourceReadLocks} from "@erpx/quality-server/public/purchase-sources";
import {INVENTORY_LOCK_SUPPLY_PACKAGE_OBLIGATIONS,nativeInventoryLock,nativeInventoryReadAll,INVENTORY_RD_SUPPLY_PACKAGE_OBLIGATIONS} from './native-inventory-read';

type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockSupplyInventoryPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
 const {database,companyId}=packageSettlementSource(owner,lock);
 await database.batch(qualityPurchaseSourceReadLocks(database));
 await database.batch(recordAttachmentVersionSourceReadLocks(database));
 await database.batch(await nativeInventoryLock(INVENTORY_LOCK_SUPPLY_PACKAGE_OBLIGATIONS,[],database));
 sources.set(database,companyId);
}
export function assertSupplyInventoryPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){
 owner.assertActiveTransaction(database);
 if(sources.get(database)!==companyId)throw Error("SUPPLY_INVENTORY_PACKAGE_OBLIGATION_SOURCE_REQUIRED");
}
export const supplyInventorySettlementSources={
 counts:"SELECT * FROM inventory_counts",countLines:"SELECT * FROM inventory_count_lines",countDecisions:"SELECT * FROM inventory_count_decisions",
 transfers:"SELECT * FROM inventory_transfers",transferLines:"SELECT * FROM inventory_transfer_lines",transferDecisions:"SELECT * FROM inventory_transfer_decisions",
 transit:"SELECT * FROM inventory_transit",transitLines:"SELECT * FROM inventory_transit_lines",transitEvents:"SELECT * FROM inventory_transit_events",
 landedCosts:"SELECT * FROM inventory_landed_costs",landedCostLines:"SELECT * FROM inventory_landed_cost_lines",landedCostEvents:"SELECT * FROM inventory_landed_cost_events",
} as const;
/** Native Supply documents remain obligations until their original decisions
 * and quantity/value effects agree. Retained positive Stock is not unfinished
 * work. Only proven Sales-return disposal is delegated to the Sales owner.
 *
 * The statement is planned by the native read registry
 * (`inventory_rd_supply_package_obligations`) and executed on the
 * caller's open unit by `nativeInventoryReadAll`, so it observes the
 * Commercial dispatcher's uncommitted effects in its serializable
 * transaction, exactly as the retired TypeScript literal did.
 */
export async function supplyInventoryPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertSupplyInventoryPackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="inventory"||!["supply","supply-quality","supply-advanced"].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("SUPPLY_INVENTORY_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeInventoryReadAll<{kind:string;id:string;fact:unknown;pending:boolean}>(INVENTORY_RD_SUPPLY_PACKAGE_OBLIGATIONS,[input.companyId,input.packageId==="supply",input.packageId==="supply-quality",input.packageId==="supply-advanced"],database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"inventory",observedAt:input.now,
 revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending!==false).length};
}
