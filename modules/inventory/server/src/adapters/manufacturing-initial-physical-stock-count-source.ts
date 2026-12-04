import 'server-only';
import {commandReplayExists} from './native-replay-probe';
import {countStatus} from './native-count-status';
import {randomUUID} from 'node:crypto';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {lockQueuedCommandAuthority,requireQueuedCommandAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import {requirePermission} from '@erpx/identity-access-server/public/iam-permissions';
import {lockPackageSettlementSources} from '@erpx/commercial-server/public/package-locks';
import {companyPurchaseReadLocks,checkPurchasedCapability,purchaseCommandBoundary,purchaseCommandFailure} from '@erpx/commercial-server/public/purchase-command-boundary';
import type {CapabilityPurpose} from '@erpx/commercial-server/public/rules/packages';
import {manufacturingInitialPhysicalStockCommerceLocks} from '@erpx/commerce-server/public/manufacturing-initial-physical-stock-sources';
import {manufacturingInitialPhysicalStockSourceLocks} from '@erpx/manufacturing-server/public/initial-physical-stock-sources';
import {initialPhysicalStockCountFinanceLeases} from '@erpx/finance-server/public/initial-physical-stock-count-sources';
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import {lockScheduledFeatureSources} from '@erpx/pms-server/public/scheduled-feature-source-locks';
import { assertProductionModuleEnabled } from "@erpx/pms-server/public/feature-availability";
import {financialConstraintError} from '@erpx/workflow-server/public/command-guards';
import {isTransactionalSqlDatabase,type SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {BusinessRuleError} from '@erpx/platform-shared-server/index';
import {manufacturingInitialPhysicalStockCapabilities,manufacturingInitialPhysicalStockSourceImages,manufacturingInitialPhysicalStockMarker} from '@erpx/inventory-server/adapters/manufacturing-initial-physical-stock-count-source-sql';
import {clearWorkflowCommandAssertions} from "@erpx/workflow-server/public/command-assertion-effects";
export {manufacturingInitialPhysicalStockCapabilities,manufacturingInitialPhysicalStockMarker,manufacturingInitialPhysicalStockCountSourceRows,manufacturingInitialPhysicalStockMarkedRows,type ManufacturingInitialPhysicalStockProof} from '@erpx/inventory-server/adapters/manufacturing-initial-physical-stock-count-source-sql';
import {initialPhysicalCountImageSql} from './read-tail-sql';
import {INVENTORY_RD_COUNT_MARKED_EXISTS,INVENTORY_RD_MANUFACTURING_COUNT_SOURCE_PROOF,nativeInventoryReadFirst} from './native-inventory-read';
export async function manufacturingInitialPhysicalStockCountMarked(database:SqlDatabase,id:string){return !!(await nativeInventoryReadFirst(INVENTORY_RD_COUNT_MARKED_EXISTS,[manufacturingInitialPhysicalStockMarker,id],database));}
export async function manufacturingInitialPhysicalStockCountSource(database:SqlDatabase,scope:{companyId:string;branchId:string|null},id:string){const row=await nativeInventoryReadFirst<{proof:string}>(INVENTORY_RD_MANUFACTURING_COUNT_SOURCE_PROOF,[id,scope.companyId,scope.branchId,scope.branchId],database);return row?.proof??null;}
export async function manufacturingInitialPhysicalStockCountImage(database:SqlDatabase,scope:{companyId:string;branchId:string|null},id:string){return database.prepare(initialPhysicalCountImageSql(manufacturingInitialPhysicalStockSourceImages)).bind(id,scope.companyId,scope.branchId,scope.branchId).first<string>('image');}
export function manufacturingInitialPhysicalStockSourceLeases(database:SqlDatabase){return [database.prepare('LOCK TABLE command_receipts IN SHARE ROW EXCLUSIVE MODE'),database.prepare('LOCK TABLE inventory_counts,inventory_count_lines,inventory_count_lot_lines,inventory_count_decisions,inventory_adjustment_moves,inventory_lots,inventory_lot_balances,inventory_lot_moves,inventory_order_reservations,inventory_quality_holds IN SHARE ROW EXCLUSIVE MODE'),...manufacturingInitialPhysicalStockCommerceLocks(database),...manufacturingInitialPhysicalStockSourceLocks(database),...initialPhysicalStockCountFinanceLeases(database)];}
export async function requireManufacturingInitialPhysicalStockAuthority(database:SqlDatabase,actor:WorkContext,permission='inventory.read'){
 if(actor.departmentId)throw new ApiError(403,'INVENTORY_SCOPE_REQUIRED','Use a current Company or Branch Stock assignment.');
 requirePermission(actor,'inventory.read');requirePermission(actor,permission);
 const current=await requireQueuedCommandAuthority(database,actor,permission);requirePermission(current,'inventory.read');
 for(const moduleId of ['manufacturing','inventory','finance'] as const)await assertProductionModuleEnabled(database,actor.companyId,moduleId);
 return current;
}
export async function requireManufacturingInitialPhysicalStockHistory(database:SqlDatabase,actor:WorkContext,id:string){
 await requireManufacturingInitialPhysicalStockAuthority(database,actor);
 const source=await manufacturingInitialPhysicalStockCountSource(database,actor,id);if(!source)throw new ApiError(404,'COUNT_NOT_FOUND','The original Initial Physical Stock Count is unavailable.');
 for(const capability of manufacturingInitialPhysicalStockCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose:'history'});return source;
}
type ManufacturingInitialPhysicalUnitCommand={key:string;operation:string;id?:string;purpose:CapabilityPurpose;permission?:string;readOnly?:boolean;flowStep?:string;saveDefault?:boolean};
const manufacturingInitialUnits=new WeakMap<SqlDatabase,{binding:string;source:string|null;replay:boolean;current:WorkContext;register:(guard:()=>Promise<void>)=>void}>();
const binding=(actor:WorkContext,command:ManufacturingInitialPhysicalUnitCommand)=>JSON.stringify([actor.holdingId,actor.companyId,actor.branchId,actor.departmentId,actor.userId,actor.assignmentId,actor.role,actor.authority??null,actor.iam??null,command.key,command.operation,command.id??null,command.flowStep??null,command.saveDefault??false]);
export async function withManufacturingInitialPhysicalStockCountUnit<Result>(owner:SqlDatabase,actor:WorkContext,command:ManufacturingInitialPhysicalUnitCommand,run:(database:SqlDatabase,source:string|null,replay:boolean,current:WorkContext,finalGuard:(guard:()=>Promise<void>)=>void)=>Promise<Result>){
 const borrowed=manufacturingInitialUnits.get(owner);
 if(borrowed){if(borrowed.binding!==binding(actor,command))throw new ApiError(503,'MANUFACTURING_INITIAL_PHYSICAL_STOCK_UNIT_MISMATCH','A different command cannot borrow the Initial Physical Stock Count transaction.');return run(owner,borrowed.source,borrowed.replay,borrowed.current,borrowed.register);}
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'TRANSACTION_REQUIRED','Initial Physical Stock Counts require their owned Holding transaction.');
 try{return await owner.transaction(async database=>{
  const purchase=companyPurchaseReadLocks(database,actor.companyId);await lockPackageSettlementSources(database);await database.batch(manufacturingInitialPhysicalStockSourceLeases(database));
  await lockQueuedCommandAuthority(database);await lockScheduledFeatureSources(database);await database.batch(purchase.slice(1));
  const current=await requireManufacturingInitialPhysicalStockAuthority(database,actor,command.permission);
  const replay=!command.readOnly&&await commandReplayExists(database,command.key,command.operation,actor.userId,actor.companyId);
  const before=command.id?await manufacturingInitialPhysicalStockCountSource(database,actor,command.id):null;
  if(command.id&&!before)throw new ApiError(404,'COUNT_NOT_FOUND','The original Initial Physical Stock Count is unavailable.');
  const readImage=command.id&&command.readOnly?await manufacturingInitialPhysicalStockCountImage(database,actor,command.id):null;
  const flow=command.flowStep&&command.id?await countStatus(database,command.id,actor.companyId):null;
  const flowNewWork=!!command.flowStep&&(command.saveDefault||command.flowStep==='draft'||['draft','rejected'].includes(flow?.status??''));
  const purpose=replay?'history':flowNewWork?'new-work':command.purpose,key=`manufacturing-initial-stock:${randomUUID()}`;
  for(const capability of manufacturingInitialPhysicalStockCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose});
  const boundaries=manufacturingInitialPhysicalStockCapabilities.map((capability,index)=>({key:`${key}:${index}`,boundary:purchaseCommandBoundary(database,'enforced',`${key}:${index}`,{companyId:actor.companyId,capability,purpose})!}));
  if(!command.readOnly)await database.batch(boundaries.flatMap(item=>item.boundary.before));
  const finalGuards:Array<()=>Promise<void>>=[],register=(guard:()=>Promise<void>)=>{finalGuards.push(guard);};
  manufacturingInitialUnits.set(database,{binding:binding(actor,command),source:before,replay,current,register});
  let result:Result;try{result=await run(database,before,replay,current,register);}finally{manufacturingInitialUnits.delete(database);}
  const completedImage=command.id&&!command.readOnly?await manufacturingInitialPhysicalStockCountImage(database,actor,command.id):readImage;
  if(!command.readOnly)await database.batch(boundaries.flatMap(item=>[...item.boundary.after,clearWorkflowCommandAssertions(database, item.key)]));
  if(!command.readOnly)await flushFinanceDeferredEffects(database);
  for(const guard of finalGuards)await guard();
  if(command.id&&completedImage!==await manufacturingInitialPhysicalStockCountImage(database,actor,command.id))throw new ApiError(409,'MANUFACTURING_INITIAL_PHYSICAL_STOCK_SOURCE_CHANGED','The original Count image changed before completion.');
  if(before!==null&&before!==await manufacturingInitialPhysicalStockCountSource(database,actor,command.id!))throw new ApiError(409,'MANUFACTURING_INITIAL_PHYSICAL_STOCK_SOURCE_CHANGED','The original Count source changed before completion.');
  await requireManufacturingInitialPhysicalStockAuthority(database,actor,command.permission);
  for(const capability of manufacturingInitialPhysicalStockCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose});
  return result;
 });}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
