import {manufacturingInitialPhysicalStockSourceImages} from '@erpx/inventory-server/adapters/manufacturing-initial-physical-stock-count-source-sql';
import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {inventoryAttachmentCommerceSourceLocks,inventoryAttachmentCommerceSourceImage} from '@erpx/commerce-server/public/inventory-attachment-sources';
import {inventoryAttachmentFinanceSourceLocks,inventoryAttachmentFinanceSourceImage} from '@erpx/finance-server/public/inventory-attachment-sources';
import {qualityPurchaseSourceReadLocks} from '@erpx/quality-server/public/purchase-sources';
import {attachmentLotImage,attachmentQualityImage} from './native-scoped-field';
import {INVENTORY_RD_ATTACHMENT_IMAGE_STOCK_COUNT,INVENTORY_RD_ATTACHMENT_IMAGE_LANDED_COST,INVENTORY_RD_ATTACHMENT_IMAGE_LOT,INVENTORY_RD_ATTACHMENT_IMAGE_TRANSIT,INVENTORY_RD_ATTACHMENT_IMAGE_TRANSFER,nativeInventoryReadFirst} from './native-inventory-read';
const targets=['stock_count','inventory_stock_count','stock_transfer','inventory_transfer','inventory_transit','landed_cost','inventory_lot'] as const;
export type InventoryAttachmentReadTarget=typeof targets[number];
export function isInventoryAttachmentReadTarget(target:string):target is InventoryAttachmentReadTarget{return (targets as readonly string[]).includes(target);}
/** Every statement is a query-free lease, before any advisory lock or business
 * snapshot. Native child/lot rows and real Commerce/Finance FKs stay fenced. */
export function inventoryAttachmentReadSourceLocks(database:SqlDatabase){return [database.prepare('LOCK TABLE command_receipts IN SHARE ROW EXCLUSIVE MODE'),inventoryAttachmentCommerceSourceLocks(database),...qualityPurchaseSourceReadLocks(database),database.prepare(`LOCK TABLE inventory_counts,inventory_count_lines,inventory_count_lot_lines,inventory_count_decisions,inventory_adjustment_moves,inventory_transfers,inventory_transfer_lines,inventory_transfer_lot_allocations,inventory_transfer_decisions,inventory_transfer_moves,inventory_transit,inventory_transit_lines,inventory_transit_events,inventory_transit_lots,inventory_transit_lot_events,inventory_landed_costs,inventory_landed_cost_lines,inventory_landed_cost_lots,inventory_landed_cost_events,inventory_landed_cost_moves,inventory_lots,inventory_lot_balances,inventory_lot_moves,inventory_fulfillment_lot_allocations IN SHARE ROW EXCLUSIVE MODE`),inventoryAttachmentFinanceSourceLocks(database)];}
type Native={image:string;warehouse_ids:string[];product_ids:string[];lot_ids:string[];journal_ids:(string|null)[];receipt_id:string|null;quality_hold_id?:string|null};
const imageKind=(target:InventoryAttachmentReadTarget)=>target==='stock_count'||target==='inventory_stock_count'?INVENTORY_RD_ATTACHMENT_IMAGE_STOCK_COUNT:target==='landed_cost'?INVENTORY_RD_ATTACHMENT_IMAGE_LANDED_COST:target==='inventory_lot'?INVENTORY_RD_ATTACHMENT_IMAGE_LOT:target==='inventory_transit'?INVENTORY_RD_ATTACHMENT_IMAGE_TRANSIT:INVENTORY_RD_ATTACHMENT_IMAGE_TRANSFER;
/** Fixed owner image for one attachment source target. */
export async function inventoryAttachmentImage(database:SqlDatabase,companyId:string,target:InventoryAttachmentReadTarget,id:string){
 return nativeInventoryReadFirst<Native>(imageKind(target),[id,companyId],database);
}
/** Full private native identity, children and actual linked point observations.
 * Missing optional legacy relations are absence witnesses, never new grants. */
export async function inventoryAttachmentReadSourceImage(database:SqlDatabase,companyId:string,target:InventoryAttachmentReadTarget,id:string){
 const native=await inventoryAttachmentImage(database,companyId,target,id);if(!native)return null;
 const lotImage=await attachmentLotImage(database,companyId,native.lot_ids);
 const commerce=await inventoryAttachmentCommerceSourceImage(database,{companyId,warehouseIds:native.warehouse_ids,productIds:native.product_ids,receiptId:native.receipt_id});
 const journals=[...new Set([...native.journal_ids,commerce.journalId].filter((value):value is string=>!!value))].sort();
 const finance=await inventoryAttachmentFinanceSourceImage(database,companyId,journals);
 const quality=native.quality_hold_id?await attachmentQualityImage(database,id,companyId):null;
 const manufacturing=target==='stock_count'||target==='inventory_stock_count'?await database.prepare(`SELECT image FROM (${manufacturingInitialPhysicalStockSourceImages}) source WHERE id=? AND company_id=?`).bind(id,companyId).first<string>('image'):null;
 return JSON.stringify([native.image,lotImage,commerce.image,finance,quality,manufacturing]);
}
