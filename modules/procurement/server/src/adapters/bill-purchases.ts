import "server-only";
import {randomUUID} from "node:crypto";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {iamMutationGuards} from "@erpx/identity-access-server/public/iam-store";
import {workContextGuards,financialConstraintError} from '@erpx/workflow-server/public/command-guards';
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {isTransactionalSqlDatabase,type SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {flushFinanceDeferredEffects} from "@erpx/finance-server/public/finance-transactions";
import {commercePackageEnforcementMode,checkPurchasedCapability,readPurchasedAccess,companyPurchaseReadLocks,purchaseCommandBoundary,purchaseCommandFailure,runPurchaseBoundary} from "@erpx/commercial-server/public/purchase-command-boundary";
import type {CapabilityPurpose} from "@erpx/commercial-server/public/rules/packages";
import {supplierBillSchema,requestedBillReceipts} from "@erpx/procurement-server/domain/supplier-bills";
import {clearWorkflowCommandAssertions} from "@erpx/workflow-server/public/command-assertion-effects";
import {nativeProcurementLock,nativeProcurementReadFirst,PROCUREMENT_LOCK_PURCHASE_RECEIPT_ROW,PROCUREMENT_LOCK_SUPPLIER_BILL_SOURCE_READ,PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ,PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE,PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ,PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE,PROCUREMENT_RD_COMMAND_RECEIPT_REPLAY,PROCUREMENT_RD_SUPPLIER_BILL_PURCHASE_IMAGE} from './native-procurement-read';

const capability="supply.purchasing",foundations=[capability,"supply.receiving","finance.inventory-valuation"] as const;
export type SupplierBillPurchase={newWork:boolean;settleExisting:boolean;history:boolean;revision:string};
const billScopeKinds:Record<string,string>={"commerce.read":PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ,"finance.read":PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ,"finance.write":PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE,"finance.approve":PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE};
async function authority(database:SqlDatabase,actor:WorkContext,permissions:readonly string[],key:string){
 for(const permission of permissions){const kind=billScopeKinds[permission];if(!kind)throw new ApiError(403,"SUPPLIER_BILL_ACCESS_CHANGED","Choose a current authorized supplier-invoice work role.");const row=await nativeProcurementReadFirst<{allowed:boolean}>(kind,[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId],database);if(!row?.allowed)throw new ApiError(403,"SUPPLIER_BILL_ACCESS_CHANGED","Choose a current authorized supplier-invoice work role.");}
 await database.batch([...workContextGuards(database,actor,key),...iamMutationGuards(database,actor,key),clearWorkflowCommandAssertions(database, key)]);
}
export async function supplierBillPurchaseAccess(database:SqlDatabase,actor:WorkContext){const mode=await commercePackageEnforcementMode();if(mode==="disabled")return undefined;await authority(database,actor,["finance.read"],`bill-read:${randomUUID()}`);return readPurchasedAccess(database,mode,{companyId:actor.companyId,capability});}
export async function withSupplierBillPurchasedRead<Result>(actor:WorkContext,run:(database?:SqlDatabase,purchase?:SupplierBillPurchase)=>Promise<Result>,provided?:SqlDatabase,id?:string){const mode=await commercePackageEnforcementMode();if(mode==="disabled")return run(provided);const database=provided??(await holdingResources(actor.holdingId)).write;await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability,purpose:"history"});const access=await supplierBillPurchaseAccess(database,actor);if(id&&!await image(database,actor,id))throw new ApiError(404,"SUPPLIER_BILL_NOT_FOUND","The actual supplier invoice source was not found.");return run(database,access?{newWork:access.newWork,settleExisting:access.settleExisting,history:access.history,revision:access.revision}:undefined);}
export {supplierBillOwnerPredicate} from "@erpx/procurement-server/adapters/bill-source-sql";
async function image(database:SqlDatabase,actor:WorkContext,id:string){
 return nativeProcurementReadFirst<string>(PROCUREMENT_RD_SUPPLIER_BILL_PURCHASE_IMAGE,[id,actor.companyId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId],database);
}
/** Bill matching discharges actual received Purchase obligations. It cannot
 * authorize a standalone AP invoice or a Sales/foreign receipt by its label. */
export async function withSupplierBillPurchasedCommand<Result>(actor:WorkContext,command:{key:string;operation:string;id:string;purpose:CapabilityPurpose;capture?:unknown;policy?:boolean;permissions:readonly string[]},run:(database:SqlDatabase)=>Promise<Result>){
 const owner=(await holdingResources(actor.holdingId)).write,mode=await commercePackageEnforcementMode();if(mode==="disabled")return run(owner);if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,"TRANSACTION_REQUIRED","Supplier invoice matching requires its original Holding transaction.");
 try{return await owner.transaction(async database=>{
  const locks=companyPurchaseReadLocks(database,actor.companyId);await database.batch([locks[0],await nativeProcurementLock(PROCUREMENT_LOCK_SUPPLIER_BILL_SOURCE_READ,[],database),...locks.slice(1)]);
  const replay=await nativeProcurementReadFirst(PROCUREMENT_RD_COMMAND_RECEIPT_REPLAY,[command.key,command.operation,actor.userId,actor.companyId],database),purpose=replay?"history" as const:command.purpose,key=`bill-purchase:${randomUUID()}`,boundaries=foundations.map((capability,index)=>({key:`${key}:${index}`,scope:{companyId:actor.companyId,capability,purpose}}));
  for(const item of boundaries)await checkPurchasedCapability(database,mode,item.scope);await authority(database,actor,command.permissions,key);
  if(command.capture&&!replay)for(const receipt of requestedBillReceipts(supplierBillSchema.parse(command.capture))){const lock=await nativeProcurementLock(PROCUREMENT_LOCK_PURCHASE_RECEIPT_ROW,[receipt.fulfillmentId,actor.companyId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId],database),source=await lock.first();if(!source)throw new ApiError(404,"RECEIPT_NOT_FOUND","The actual Purchase receipt is not available in this workspace.");}
  else if(!command.policy&&!await image(database,actor,command.id))throw new ApiError(404,"SUPPLIER_BILL_NOT_FOUND","The actual supplier invoice source was not found.");
  const purchases=boundaries.map(item=>({...item,boundary:purchaseCommandBoundary(database,mode,item.key,item.scope)!}));await runPurchaseBoundary(database,purchases.flatMap(item=>item.boundary.before));
  const result=await run(database),witness=command.policy?null:await image(database,actor,command.id);if(!command.policy&&!witness)throw new ApiError(409,"SUPPLIER_BILL_SOURCE_CHANGED","The actual Purchase invoice source changed.");
  await flushFinanceDeferredEffects(database);await authority(database,actor,command.permissions,key);
  if(witness){const after=await image(database,actor,command.id);if(after!==witness)throw new ApiError(409,"SUPPLIER_BILL_SOURCE_CHANGED","The actual Purchase invoice source changed before commit.");}
  const observed=await runPurchaseBoundary(database,purchases.flatMap(item=>[...item.boundary.after,clearWorkflowCommandAssertions(database, item.key)]));purchases[0]?.boundary.observe?.(observed);return result;
 });}catch(error){throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
