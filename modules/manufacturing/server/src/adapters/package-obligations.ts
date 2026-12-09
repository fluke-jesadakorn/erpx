import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {manufacturingPurchaseOrderRows,manufacturingPurchaseSourceReadLocks} from "@erpx/manufacturing-server/adapters/purchases";
import {manufacturingRowsSelect} from "./manufacturing-read-sql-fragments";
import {manufacturingStockFootprintSelect} from "./manufacturing-read-tail-r23-sql";
import {manufacturingOwnerTableSelect} from "./manufacturing-read-tail-r36-sql";
import {manufacturingProjectionFromSelect} from "./manufacturing-read-tail-r37-sql";
import {nativeManufacturingLock,nativeManufacturingReadAll,MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS,MANUFACTURING_RD_PACKAGE_OBLIGATIONS_FACTS} from "./native-manufacturing-read";
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockManufacturingPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await database.batch(manufacturingPurchaseSourceReadLocks(database));await database.batch(await nativeManufacturingLock(MANUFACTURING_LOCK_PACKAGE_OBLIGATIONS,[],database));sources.set(database,companyId);}
export function assertManufacturingPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("MANUFACTURING_PACKAGE_OBLIGATION_SOURCE_REQUIRED");}
/** Raw native rows include broken lineage as an obligation; a filtered purchase
 * or valid-only Work/Finance projection can never manufacture a zero. */
export const manufacturingPackageSettlementSources={
 orders:manufacturingOwnerTableSelect("o.*,COALESCE(valid.advanced,false) advanced,valid.id IS NOT NULL source_valid",`orders o LEFT JOIN (${manufacturingPurchaseOrderRows}) valid ON valid.id=o.id AND valid.company_id=o.company_id`),
 postings:manufacturingOwnerTableSelect("p.*,profile.chart_id,profile.currency profile_currency,profile.wip_account_id","order_postings p LEFT JOIN manufacturing_accounting_profiles profile ON profile.id=p.profile_id AND profile.company_id=p.company_id"),
 costMovements:manufacturingRowsSelect("manufacturing_cost_movements"),
 costPools:manufacturingRowsSelect("manufacturing_cost_pools"),
 costAllocations:manufacturingRowsSelect("manufacturing_cost_allocations"),
 materialReservations:manufacturingRowsSelect("manufacturing_material_reservations"),
 stockFootprint:`${manufacturingStockFootprintSelect("o.id order_id,o.company_id,o.warehouse_id,s.output_product_id product_id","manufacturing_specifications","s","s.id=o.specification_id AND s.company_id=o.company_id")} UNION ${manufacturingStockFootprintSelect("o.id,o.company_id,o.warehouse_id,line.product_id","manufacturing_specification_lines","line","line.specification_id=o.specification_id")}`,
} as const;
/** Byte-identical settlement orders CTE head. The owner-local r37 emitter owns
 * the projection-from-source head; the caller still prepares and executes the
 * full facts statement on its own transaction and binds. Text only and outside
 * the RD_* read registry. */
export const manufacturingPackageSettlementOrdersCte = () =>
  `orders AS MATERIALIZED(${manufacturingProjectionFromSelect("o.*", `(${manufacturingPackageSettlementSources.orders}) o,scope WHERE o.company_id=scope.company_id AND (scope.full OR o.advanced OR NOT o.source_valid)`)})`;
/** Text-only cost-allocation probe shared by the cost-pool settlement fact. The
 * two probes were byte-identical apart from the optional orders join; the
 * shared r36 owner-table emitter renders each one verbatim on the caller's
 * statement. It never prepares or executes and stays outside the RD_* read
 * registry. */
export const manufacturingCostAllocationProbe = (joined: boolean) =>
  manufacturingOwnerTableSelect("1", `cost_allocations allocation${joined ? " JOIN orders o ON o.id=allocation.order_id" : ""} WHERE allocation.pool_id=pool.id`);
export async function manufacturingPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertManufacturingPackageObligationSources(owner,database,input.companyId);if(input.moduleId!=="manufacturing"||!["manufacturing","manufacturing-mrp"].includes(input.packageId)||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("MANUFACTURING_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeManufacturingReadAll<Record<string,string>>(MANUFACTURING_RD_PACKAGE_OBLIGATIONS_FACTS,{companyId:input.companyId,full:input.packageId==="manufacturing"},database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"manufacturing",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.length};
}
