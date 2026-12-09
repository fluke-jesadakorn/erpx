import "server-only";
import {createHash} from "node:crypto";
import type {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {packageSettlementSource,type PackageSettlementSourceLock} from "@erpx/commercial-server/public/package-settlement-sources";
import {supplyCommerceSettlementSourceReadLocks} from "@erpx/commerce-server/public/supply-package-sources";
import {recordAttachmentVersionSourceReadLocks} from "@erpx/files-server/public/record-version-receipts";
import {nativeProcurementLock,nativeProcurementReadAll,PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES,PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS} from './native-procurement-read';
import {tableRead} from './read-tail-r19';
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};
const sources=new WeakMap<SqlDatabase,string>();
export async function lockSupplyProcurementPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){
 const {database,companyId}=packageSettlementSource(owner,lock);
 await database.batch(supplyCommerceSettlementSourceReadLocks(database));
 await database.batch(recordAttachmentVersionSourceReadLocks(database));
 await database.batch([await nativeProcurementLock(PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES,[],database)]);
 sources.set(database,companyId);
}
export function assertSupplyProcurementPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error("SUPPLY_PROCUREMENT_PACKAGE_OBLIGATION_SOURCE_REQUIRED");}
export const supplyProcurementSettlementSources={
 rfqs:tableRead("procurement_rfqs"),bills:tableRead("procurement_bill_matches"),billReceipts:tableRead("procurement_bill_match_receipts"),
 billLines:tableRead("procurement_bill_match_lines"),billEvents:tableRead("procurement_bill_match_events"),promises:tableRead("procurement_delivery_promises"),
} as const;
/** Standing supplier/product identity and reviewed matching configuration are
 * retained history. An actual unresolved demand, receipt or promise is duty;
 * an unsupported terminal label cannot erase its original owner evidence. */
export async function supplyProcurementPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertSupplyProcurementPackageObligationSources(owner,database,input.companyId);
 if(input.moduleId!=="procurement"||input.packageId!=="supply"||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error("SUPPLY_PROCUREMENT_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
 const facts=(await nativeProcurementReadAll<{kind:string;id:string;fact:string;pending:boolean}>(PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS,[input.companyId],database)).results;
 return {companyId:input.companyId,packageId:input.packageId,moduleId:"procurement",observedAt:input.now,revision:createHash("sha256").update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest("hex"),outstanding:facts.filter(fact=>fact.pending!==false).length};
}
