import {recordAttachmentVersionSourceReadLocks} from '@erpx/files-server/public/record-version-receipts';
import 'server-only';
import {createHash} from 'node:crypto';
import type {PostgresDatabase} from '@erpx/platform-runtime-server/public/runtime/postgres';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {packageSettlementSource,type PackageSettlementSourceLock} from '@erpx/commercial-server/public/package-settlement-sources';
import {assertSalesPackageObligationSources} from '@erpx/sales-server/public/package-obligations';
import {salesQualitySettlementSources as baseQuality,salesQualitySettlementSourceReadLocks} from '@erpx/quality-server/public/sales-package-sources';
import {inventoryLotMovesSql} from '@erpx/inventory-server/adapters/inventory-read-projections';
import {disposalCountsSql} from './read-tail-sql';
import {INVENTORY_LOCK_SALES_PACKAGE_OBLIGATIONS,nativeInventoryLock,nativeInventoryReadAll,INVENTORY_RD_SALES_PACKAGE_OBLIGATIONS_SALES,INVENTORY_RD_SALES_PACKAGE_OBLIGATIONS_ECOMMERCE} from './native-inventory-read';
type Input={companyId:string;packageId:string;packageVersion:number;moduleId:string;now:number};const sources=new WeakMap<SqlDatabase,string>();
export async function lockSalesInventoryPackageObligationSources(owner:PostgresDatabase,lock:PackageSettlementSourceLock){const {database,companyId}=packageSettlementSource(owner,lock);await database.batch(salesQualitySettlementSourceReadLocks(database));await database.batch(recordAttachmentVersionSourceReadLocks(database));await database.batch(await nativeInventoryLock(INVENTORY_LOCK_SALES_PACKAGE_OBLIGATIONS,[],database));sources.set(database,companyId);}
export function assertSalesInventoryPackageObligationSources(owner:PostgresDatabase,database:SqlDatabase,companyId:string){owner.assertActiveTransaction(database);if(sources.get(database)!==companyId)throw Error('SALES_INVENTORY_PACKAGE_OBLIGATION_SOURCE_REQUIRED');assertSalesPackageObligationSources(owner,database,companyId);}
/** Raw reciprocal disposal identity is retained even when a malformed source
 * would be excluded by the normal valid-only Count/Files presentation port. */
export const salesInventorySettlementSources={
 disposalCounts:disposalCountsSql(baseQuality.holds, " WHERE hold.source_type='customer_return'"),
 reservations:'SELECT * FROM inventory_order_reservations',lots:'SELECT * FROM inventory_lots',lotBalances:'SELECT * FROM inventory_lot_balances',lotMoves:inventoryLotMovesSql,fulfillmentLots:'SELECT * FROM inventory_fulfillment_lot_allocations'
} as const;
export async function readSalesInventorySettlementFacts(database:SqlDatabase,companyId:string,selection:'sales'|'ecommerce'){
 const kind=selection==='ecommerce'?INVENTORY_RD_SALES_PACKAGE_OBLIGATIONS_ECOMMERCE:INVENTORY_RD_SALES_PACKAGE_OBLIGATIONS_SALES;
 return (await nativeInventoryReadAll<{kind:string;id:string;fact:unknown;pending:boolean}>(kind,[companyId],database)).results;
}
export async function salesInventoryPackageObligations(owner:PostgresDatabase,database:SqlDatabase,input:Input){
 assertSalesInventoryPackageObligationSources(owner,database,input.companyId);if(input.moduleId!=='inventory'||input.packageId!=='sales'||input.packageVersion!==1||!Number.isSafeInteger(input.now)||input.now<0)throw Error('SALES_INVENTORY_PACKAGE_OBLIGATION_SCOPE_REQUIRED');
 const facts=await readSalesInventorySettlementFacts(database,input.companyId,'sales');
 return {companyId:input.companyId,packageId:input.packageId,moduleId:'inventory',observedAt:input.now,revision:createHash('sha256').update(JSON.stringify({companyId:input.companyId,packageVersion:input.packageVersion,facts})).digest('hex'),outstanding:facts.filter(fact=>fact.pending).length};
}
