/**
 * Read-only generic stock-count compatibility surface.
 *
 * Draft create/revision and every transition now belong to the native command
 * mount (`modules/inventory/server/src/public/counts.rs` + composition); this
 * module keeps only the current Count reads, options and permission helpers so
 * workplaces, projections and records can list and open a Count.
 */
import {serviceInitialPhysicalStockMarkedRows,serviceInitialPhysicalStockCountSourceRows} from '@erpx/inventory-server/adapters/service-initial-physical-stock-count-source-sql';
import {posInitialPhysicalStockMarkedRows,posInitialPhysicalStockCountSourceRows} from '@erpx/inventory-server/adapters/pos-initial-physical-stock-count-source-sql';
import {manufacturingInitialPhysicalStockMarkedRows,manufacturingInitialPhysicalStockCountSourceRows} from '@erpx/inventory-server/adapters/manufacturing-initial-physical-stock-count-source-sql';
import {initialPhysicalStockMarkedRows,initialPhysicalStockCountSourceRows} from '@erpx/inventory-server/adapters/initial-physical-stock-count-source-sql';
import {requireQueuedCommandAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import {commercePackageEnforcementMode} from "@erpx/commercial-server/public/purchase-command-boundary";
import {countSourcePurchasePredicate} from "@erpx/inventory-server/adapters/count-record-purchases";
import {countSourceAccess} from "@erpx/inventory-server/adapters/count-purchases";
import {inventoryReadProjection as inventorycommerceProjection} from '@erpx/commerce-server/public/inventory-read-projections';
import {inventoryReadProjection as inventoryfinanceProjection} from '@erpx/finance-server/public/inventory-read-projections';
import {readListPage} from "@erpx/work-projection-server/public/list-page";
import {allInitialPhysicalStockMarkedRowsSql,clockCteSql,countInitialPhysicalSourceMarkersSql,countSelectHeadSql} from './read-tail-sql';
import {INVENTORY_RD_COUNT_DECISIONS,INVENTORY_RD_COUNT_HISTORY_LIST_CONTEXTLESS,INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_CURRENT,INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_STALE,INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_CURRENT,INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_STALE,INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_CURRENT,INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_STALE,INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_CURRENT,INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_STALE,INVENTORY_RD_COUNT_LINES,INVENTORY_RD_COUNT_SCOPED,nativeInventoryReadAll,nativeInventoryReadFirst} from './native-inventory-read';
import {readLane17CountRows,LANE17_RD_COUNT_LOT_LINES} from './native-lane-17/client';

import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import type {CountRow} from '@erpx/inventory-server/domain/counts';
import {canReadCounts} from '@erpx/inventory-server/domain/counts';
export {countSchema,countActionSchema,canReadCounts,canPrepareCounts,canApproveCounts,canEditCount,canReviewCount} from '@erpx/inventory-server/domain/counts';
export type {CountRow} from '@erpx/inventory-server/domain/counts';
import {inventoryCountSources as owner0} from '@erpx/workflow-server/public/inventory-counts-sources';
import {inventoryCountSources as owner1} from '@erpx/commerce-server/public/inventory-counts-sources';
import {inventoryCountSources as owner2} from '@erpx/finance-server/public/inventory-counts-sources';
import {requireCountPurchasedRead} from '@erpx/inventory-server/adapters/count-purchases';
async function exposed<T>(action:()=>Promise<T>){try{return await action();}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}}
type CountListScope={where:string;probe:string;list:string};
async function countListScope(db:SqlDatabase,actor:WorkContext):Promise<CountListScope>{
 const mode=await commercePackageEnforcementMode();await countSourceAccess(db,actor);
 let current=true;try{await requireQueuedCommandAuthority(db,actor,'inventory.read');}catch(error){if(error instanceof ApiError&&(error.status===401||error.status===403))current=false;else throw error;}
 const marked=`EXISTS(${allInitialPhysicalStockMarkedRowsSql(initialPhysicalStockMarkedRows,manufacturingInitialPhysicalStockMarkedRows,posInitialPhysicalStockMarkedRows,serviceInitialPhysicalStockMarkedRows)} initial_marker WHERE initial_marker.id=c.id)`;
 const predicate=countSourcePurchasePredicate('c.id','c.company_id','history','count_list_clock.now_ms');
 const variants=current
  ?mode==='enforced'?[INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_CURRENT,INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_CURRENT]:[INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_CURRENT,INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_CURRENT]
  :mode==='enforced'?[INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_STALE,INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_STALE]:[INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_STALE,INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_STALE];
 return {where:`EXISTS(WITH ${clockCteSql('count_list_clock')} SELECT 1 FROM count_list_clock WHERE CASE WHEN ${marked} THEN ${current?'TRUE':'FALSE'} AND ${predicate} ELSE ${mode==='enforced'?predicate:'TRUE'} END)`,probe:variants[0]!,list:variants[1]!};
}
async function requireCountListHistory(db:SqlDatabase,actor:WorkContext){
 const access=await countSourceAccess(db,actor);if(!access||access.history)return;
 const scope=await countListScope(db,actor);
 const included=await nativeInventoryReadFirst<{exists:boolean}>(scope.probe,[actor.companyId,actor.branchId,actor.branchId],db);
 if(!included)await requireCountPurchasedRead(db,actor);
}
function repository(db:SqlDatabase,context?:WorkContext){
 return {
 async counts(companyId:string,branchId:string | null,branchId2:string | null){const kind=context?(await countListScope(db,context)).list:INVENTORY_RD_COUNT_HISTORY_LIST_CONTEXTLESS;return nativeInventoryReadAll<CountRow>(kind,[companyId,branchId,branchId2],db);},
 async readPage(actor:WorkContext,query:{q?:string;status?:string;cursor?:string}){const purchase=(await countListScope(db,actor)).where;return readListPage<CountRow & {id:string;page_key:string}>(db,{
   sql:`${countSelectHeadSql}chart.base_currency currency,c.updated_at::text AS page_key,${countInitialPhysicalSourceMarkersSql(initialPhysicalStockCountSourceRows,manufacturingInitialPhysicalStockCountSourceRows,posInitialPhysicalStockCountSourceRows,serviceInitialPhysicalStockCountSourceRows)} FROM inventory_counts c
    ${inventorycommerceProjection.countWarehouse} ${inventorycommerceProjection.countSettings} ${inventoryfinanceProjection.countCurrency}
    WHERE c.company_id=? AND (?::text IS NULL OR c.branch_id=?) AND (?='' OR c.status=?)
    AND (?='' OR strpos(lower(c.number||' '||w.name||' '||c.reason),lower(?))>0) AND ${purchase}`,
   args:[actor.companyId,actor.branchId,actor.branchId,query.status??'',query.status??'',query.q??'',query.q??''],
   cursor:query.cursor,descending:true,scope:[actor.companyId,actor.branchId,'counts',query.q??'',query.status??''],
 });},
 async scopedCount(id:string,companyId:string,branchId:string | null,branchId2:string | null){return nativeInventoryReadFirst<CountRow>(INVENTORY_RD_COUNT_SCOPED,[id,companyId,branchId,branchId2],db);},
 async countLines(warehouse_id:string | number | null,id:string){return nativeInventoryReadAll<CountRow>(INVENTORY_RD_COUNT_LINES,[warehouse_id,id],db);},
 async countLotLines(warehouse_id:string | number | null,id:string,actor:WorkContext){return readLane17CountRows<CountRow>(LANE17_RD_COUNT_LOT_LINES,[warehouse_id,id],actor);},
 async countDecisions(companyId:string,id:string){return nativeInventoryReadAll<CountRow>(INVENTORY_RD_COUNT_DECISIONS,[companyId,id],db);},
 ...owner0(db),...owner1(db),...owner2(db)};
}
function readable(actor:WorkContext){if(!canReadCounts(actor))throw new BusinessRuleError(403,"INVENTORY_SCOPE_REQUIRED","Use a branch or holding inventory or finance assignment.");}
export async function listCounts(actor:WorkContext){readable(actor);const {write}=await holdingResources(actor.holdingId);await requireCountListHistory(write,actor);return exposed(async()=>(await repository(write,actor).counts(actor.companyId,actor.branchId,actor.branchId)).results);}
export async function countsPage(actor:WorkContext,query:{q?:string;status?:string;cursor?:string}){readable(actor);const {write}=await holdingResources(actor.holdingId);await requireCountListHistory(write,actor);return exposed(()=>repository(write,actor).readPage(actor,query));}
export async function getCount(actor:WorkContext,id:string,provided?:SqlDatabase){readable(actor);const write=provided??(await holdingResources(actor.holdingId)).write;await requireCountPurchasedRead(write,actor,id);const row=await exposed(()=>repository(write).scopedCount(id,actor.companyId,actor.branchId,actor.branchId));if(!row)throw new ApiError(404,"COUNT_NOT_FOUND","Stock count not found in your workspace.");return row;}
export async function countDetail(actor:WorkContext,id:string){const {write}=await holdingResources(actor.holdingId);await requireCountPurchasedRead(write,actor,id);const count=await getCount(actor,id,write);const [lines,lotLines,history,decisions]=await Promise.all([repository(write).countLines(count.warehouse_id,id),repository(write).countLotLines(count.warehouse_id,id,actor),repository(write).countHistory(actor.companyId,id),repository(write).countDecisions(actor.companyId,id)]);return {count,lines:lines.results,lotLines,history:history.results,decisions:decisions.results};}
export async function countOptions(actor:WorkContext){readable(actor);const {write}=await holdingResources(actor.holdingId);const [warehouses,products,stock,settings]=await Promise.all([repository(write).activeWarehouses(actor.companyId,actor.branchId,actor.branchId),repository(write).activeProducts(actor.companyId),repository(write).stockOptions(actor.companyId,actor.branchId,actor.branchId),repository(write).functionalCurrency(actor.companyId)]);return {warehouses:warehouses.results,products:products.results,stock:stock.results,lots:[],currency:settings?.currency??""};}
/** In-unit reads for owner adapters that already hold the Holding transaction. */
export async function readCountDetail(database:SqlDatabase,actor:WorkContext,id:string){
 const count=await repository(database).scopedCount(id,actor.companyId,actor.branchId,actor.branchId);
 if(!count)throw new ApiError(404,"COUNT_NOT_FOUND","Stock count not found in your workspace.");
 const [lines,lotLines,history,decisions]=await Promise.all([repository(database).countLines(count.warehouse_id,id),repository(database).countLotLines(count.warehouse_id,id,actor),repository(database).countHistory(actor.companyId,id),repository(database).countDecisions(actor.companyId,id)]);
 return {count,lines:lines.results,lotLines,history:history.results,decisions:decisions.results};
}
export async function readScopedCount(database:SqlDatabase,actor:WorkContext,id:string){
 const count=await repository(database).scopedCount(id,actor.companyId,actor.branchId,actor.branchId);
 if(!count)throw new ApiError(404,"COUNT_NOT_FOUND","Stock count not found in your workspace.");
 return count;
}
/** Native command only: the composition mount owns create/revision/transition. */
type CountCommandResult={id:string;status:string;version:number;journalId?:string|null};
export async function saveCount(..._input:unknown[]):Promise<CountCommandResult>{void _input;throw new ApiError(503,'NATIVE_INVENTORY_COUNT_REQUIRED','The native stock Count command is required.');}
export async function transitionCount(..._input:unknown[]):Promise<CountCommandResult>{void _input;throw new ApiError(503,'NATIVE_INVENTORY_COUNT_REQUIRED','The native stock Count command is required.');}
/** Retained diagnostic shape for engineering fixtures; writes fail closed to native. */
export function inventoryCountApplication(database:SqlDatabase){return {saveCount,transitionCount,countDetail:(actor:WorkContext,id:string)=>readCountDetail(database,actor,id),getCount:(actor:WorkContext,id:string)=>readScopedCount(database,actor,id)};}
