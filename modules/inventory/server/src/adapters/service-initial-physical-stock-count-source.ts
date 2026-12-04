import 'server-only';
import {INVENTORY_RD_COUNT_MARKED_EXISTS,INVENTORY_RD_SERVICE_COUNT_SOURCE_PROOF,nativeInventoryReadFirst} from './native-inventory-read';
import {serviceInitialCountExists,nativeServiceCountPersistedMarker} from './native-service-count-source';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {requireQueuedCommandAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import {requirePermission} from '@erpx/identity-access-server/public/iam-permissions';
import {checkPurchasedCapability} from '@erpx/commercial-server/public/purchase-command-boundary';
import {serviceInitialPhysicalStockCommerceLocks} from '@erpx/commerce-server/public/service-initial-physical-stock-sources';
import {initialPhysicalStockCountFinanceLeases} from '@erpx/finance-server/public/initial-physical-stock-count-sources';
import { assertProductionModuleEnabled } from "@erpx/pms-server/public/feature-availability";
import {type SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {holdingResources} from '@erpx/platform-runtime-server/public/runtime';
import {serviceInitialPhysicalStockCapabilities,serviceInitialPhysicalStockMarker} from '@erpx/inventory-server/adapters/service-initial-physical-stock-count-source-sql';
export {serviceInitialPhysicalStockCapabilities,serviceInitialPhysicalStockMarker,serviceInitialPhysicalStockCountSourceRows,serviceInitialPhysicalStockMarkedRows,type ServiceInitialPhysicalStockProof} from '@erpx/inventory-server/adapters/service-initial-physical-stock-count-source-sql';
/** Routing hint only: current authorization and full source evidence are rechecked by Rust. */
export async function serviceCountWriterOwner(actor:WorkContext,id:string):Promise<'service'|'other'>{
 const database=(await holdingResources(actor.holdingId)).write;
 return serviceCountWriterOwnerInDatabase(database,actor,id);
}
export async function serviceCountWriterOwnerInDatabase(database:SqlDatabase,actor:WorkContext,id:string):Promise<'service'|'other'>{
 const marked=await serviceCountPersistedMarker(database,id);
 if(!marked)return 'other';
 const native=await serviceInitialCountExists(database,id,actor.companyId);
 if(!native||!await serviceInitialPhysicalStockCountSource(database,actor,id))throw new ApiError(404,'COUNT_NOT_FOUND','Stock count not found in this workspace.');
 return 'service';
}
/** Marker detection deliberately ignores Company so corrupt and foreign markers
 * cannot be mistaken for ordinary legacy-owned counts. */
export async function serviceCountPersistedMarker(database:SqlDatabase,id:string):Promise<boolean>{
 return nativeServiceCountPersistedMarker(database,id);
}
export async function serviceInitialPhysicalStockCountMarked(database:SqlDatabase,id:string){return !!(await nativeInventoryReadFirst(INVENTORY_RD_COUNT_MARKED_EXISTS,[serviceInitialPhysicalStockMarker,id],database));}
export async function serviceInitialPhysicalStockCountSource(database:SqlDatabase,scope:{companyId:string;branchId:string|null},id:string){const row=await nativeInventoryReadFirst<{proof:string}>(INVENTORY_RD_SERVICE_COUNT_SOURCE_PROOF,[id,scope.companyId,scope.branchId,scope.branchId],database);return row?.proof??null;}
export function serviceInitialPhysicalStockSourceLeases(database:SqlDatabase){return [database.prepare('LOCK TABLE command_receipts IN SHARE ROW EXCLUSIVE MODE'),database.prepare('LOCK TABLE inventory_ledger,inventory_counts,inventory_count_lines,inventory_count_lot_lines,inventory_count_decisions,inventory_adjustment_moves,inventory_lots,inventory_lot_balances,inventory_lot_moves,inventory_order_reservations,inventory_quality_holds IN SHARE ROW EXCLUSIVE MODE'),...serviceInitialPhysicalStockCommerceLocks(database),...initialPhysicalStockCountFinanceLeases(database)];}
export async function requireServiceInitialPhysicalStockAuthority(database:SqlDatabase,actor:WorkContext,permission='inventory.read'){
 if(actor.departmentId)throw new ApiError(403,'INVENTORY_SCOPE_REQUIRED','Use a current Company or Branch Stock assignment.');
 requirePermission(actor,'inventory.read');requirePermission(actor,permission);
 const current=await requireQueuedCommandAuthority(database,actor,permission);requirePermission(current,'inventory.read');
 for(const moduleId of ['field_service','inventory','finance'] as const)await assertProductionModuleEnabled(database,actor.companyId,moduleId);
 return current;
}
export async function requireServiceInitialPhysicalStockHistory(database:SqlDatabase,actor:WorkContext,id:string){
 await requireServiceInitialPhysicalStockAuthority(database,actor);
 const source=await serviceInitialPhysicalStockCountSource(database,actor,id);if(!source)throw new ApiError(404,'COUNT_NOT_FOUND','The original Initial Physical Stock Count is unavailable.');
 for(const capability of serviceInitialPhysicalStockCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose:'history'});return source;
}
