import {requireTransferPurchasedRead,transferSourceAccess} from "@erpx/inventory-server/adapters/transfer-purchases";
import {inventoryTransitAuthorityColumns} from '@erpx/identity-access-server/public/inventory-authority-projections';
import {inventoryReadProjection as inventorycommerceProjection} from '@erpx/commerce-server/public/inventory-read-projections';
import 'server-only';
import {pendingLossSumSql,transitLossDecisionPendingSql} from './read-tail-sql';
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {TransferRow as Row} from "@erpx/inventory-server/public/inventory-transfers";

import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {transitWorkItem} from '@erpx/inventory-server/domain/transit';
import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import {createInventoryTransitReadApplication,type InventoryTransitReadRepository} from '@erpx/inventory-server/application/transit';
import {nativeInventoryReadAll,INVENTORY_RD_TRANSIT_EVENTS_WITH_RESOLUTION,INVENTORY_RD_TRANSIT_DETAIL_LOTS} from './native-inventory-read';
import {inventoryTransitSources} from '@erpx/finance-server/public/inventory-transit-sources';
const activeScope="d.company_id=? AND (?::text IS NULL OR d.source_branch_id=? OR d.target_branch_id=?)";
const pendingLossEligibility=`EXISTS(SELECT 1 FROM inventory_transit_events p WHERE p.transit_id=d.id AND p.kind='loss_requested' AND NOT iam_same_person(a.user_id,p.actor_id,d.company_id) AND ${transitLossDecisionPendingSql('decision','p.id')})`;
const select=`SELECT d.*,${inventoryTransitAuthorityColumns(pendingLossEligibility)},
 (SELECT count(*) FROM inventory_transit_lines l WHERE l.transit_id=d.id AND l.quantity_milli-l.received_milli-l.lost_milli>${pendingLossSumSql('e.quantity_milli', 'FROM inventory_transit_events e', "e.line_id=l.id AND e.kind='loss_requested' AND "+transitLossDecisionPendingSql('r','e.id'))}) receivable_count,t.number,s.name source_name,w.name target_name,(SELECT count(*) FROM inventory_transit_events p WHERE p.transit_id=d.id AND p.kind='loss_requested' AND ${transitLossDecisionPendingSql('decision','p.id')}) pending_losses,COALESCE((SELECT json_agg(p.actor_id)::text FROM inventory_transit_events p WHERE p.transit_id=d.id AND p.kind='loss_requested' AND ${transitLossDecisionPendingSql('decision','p.id')}),'[]') pending_loss_authors FROM inventory_transit d JOIN inventory_transfers t ON t.id=d.transfer_id ${inventorycommerceProjection.transitSource} ${inventorycommerceProjection.transitTarget}`;
async function exposed<T>(action:()=>Promise<T>){try{return await action();}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}}
function application(db:SqlDatabase){
const {postingPeriods,lossAccounts}=inventoryTransitSources(db);
const repository:InventoryTransitReadRepository={async scopedTransit(id:string,companyId:string,branchId:string | null,branchId2:string | null,branchId3:string | null){return db.prepare(`${select} WHERE d.id=? AND ${activeScope}`).bind(id,companyId,branchId,branchId2,branchId3).first<Row>();},
async transits(companyId:string,branchId:string | null,branchId2:string | null,branchId3:string | null){return db.prepare(`${select} WHERE ${activeScope} ORDER BY d.due_date,d.id`).bind(companyId,branchId,branchId2,branchId3).all<Row>();},
async transitLines(id:string){return db.prepare(`SELECT l.*,p.sku,p.name,p.tracking_mode,${pendingLossSumSql('e.quantity_milli', 'FROM inventory_transit_events e', "e.line_id=l.id AND e.kind='loss_requested' AND "+transitLossDecisionPendingSql('r','e.id'))} pending_loss_milli FROM inventory_transit_lines l ${inventorycommerceProjection.lineProduct} WHERE l.transit_id=? ORDER BY l.id`).bind(id).all<Row>();},
/** Owner-native read: planned by `RD_TRANSIT_DETAIL_LOTS` and executed on the
 * caller's unit; this module carries no SQL for it. */
async transitLots(id:string){return nativeInventoryReadAll<Row>(INVENTORY_RD_TRANSIT_DETAIL_LOTS,[id],db);},
/** Owner-native read: planned by `RD_TRANSIT_EVENTS_WITH_RESOLUTION` and executed
 * on the caller's unit; this module carries no SQL for it. */
async transitEvents(id:string){return nativeInventoryReadAll<Row>(INVENTORY_RD_TRANSIT_EVENTS_WITH_RESOLUTION,[id],db);},
postingPeriods,
lossAccounts,
};
return createInventoryTransitReadApplication(repository,(actor,permission)=>{
  try{return requirePermission(actor,permission);}
  catch(error){if(error instanceof ApiError)throw new BusinessRuleError(error.status,error.code,error.message);throw error;}
});
}
export async function getTransit(a:WorkContext,id:string){const {write:db}=await holdingResources(a.holdingId);await requireTransferPurchasedRead(db,a,{kind:"transit",id});return exposed(()=>application(db).getTransit(a,id));}
export async function listTransit(a:WorkContext){const {write:db}=await holdingResources(a.holdingId);await requireTransferPurchasedRead(db,a);return exposed(()=>application(db).listTransit(a));}
export async function transitDetail(a:WorkContext,id:string){const {write:db}=await holdingResources(a.holdingId);await requireTransferPurchasedRead(db,a,{kind:"transit",id});return exposed(()=>application(db).transitDetail(a,id));}
export async function transitWork(a:WorkContext){if(!hasPermission(a,"inventory.read")||a.departmentId)return [];const {write:db}=await holdingResources(a.holdingId),access=await transferSourceAccess(db,a);if(access&&!access.history)return [];const rows=await exposed(()=>application(db).listTransit(a));return rows.map(row=>transitWorkItem(a,row,access));}
