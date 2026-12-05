import "server-only";
import {FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS,nativeFinanceReadAll} from './native-finance-read';
import { columnByIdSql } from './finance-read-tail-r53-sql';
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {withFinancePurchasedRead,requireFinanceCurrentAuthority} from "@erpx/finance-server/adapters/purchase-boundary";
import {financeSourceAccess} from "@erpx/finance-server/adapters/source-purchases";
import {requireFinanceDocumentHistory} from "@erpx/finance-server/adapters/document-purchases";
import {financePackageEnforcementMode,readPurchasedAccesses,checkPurchasedCapability} from "@erpx/commercial-server/public/purchase-command-boundary";
import {commerceFinanceRecordSources} from "@erpx/commerce-server/public/finance-record-sources";
import {ApiError} from "@erpx/platform-runtime-server/public/http";

import {supplierPaymentPresentation,type SupplierPaymentSourcePurchase} from "@erpx/finance-server/domain/supplier-payment-purchase";
export type {SupplierPaymentSourcePurchase} from "@erpx/finance-server/domain/supplier-payment-purchase";

type BatchTarget={type:"batch"|"instruction";id:string};
type ReadTarget=BatchTarget|{type:"invoice";id:string};
export function supplierBatchOwnedSql(alias:string){return `EXISTS(SELECT 1 FROM finance_supplier_instructions owned_item WHERE owned_item.batch_id=${alias}.id) AND NOT EXISTS(SELECT 1 FROM finance_supplier_instructions owned_item WHERE owned_item.batch_id=${alias}.id AND NOT EXISTS(SELECT 1 FROM (${commerceFinanceRecordSources.purchase.invoice}) owned_source WHERE owned_source.id=owned_item.invoice_id AND owned_source.company_id=${alias}.company_id))`;}
async function source(database:SqlDatabase,actor:WorkContext,target:BatchTarget){
 const batch=await database.prepare(target.type==="batch"?columnByIdSql('id', 'finance_supplier_batches'):"SELECT b.id FROM finance_supplier_batches b JOIN finance_supplier_instructions i ON i.batch_id=b.id WHERE i.id=? AND b.company_id=?").bind(target.id,actor.companyId).first<{id:string}>();
 if(!batch)throw new ApiError(404,"BATCH_NOT_FOUND","Supplier batch not found in this Company.");
 const invoiceIds=(await nativeFinanceReadAll<{invoice_id:string}>(FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS, [batch.id], database)).results.map(row=>row.invoice_id);if(!invoiceIds.length)throw new ApiError(409,"SUPPLIER_BATCH_SOURCE_REQUIRED","Supplier batches require their original invoice instructions.");return {id:batch.id,invoiceIds};
}
export async function supplierPaymentSourceOptions(database:SqlDatabase,actor:WorkContext,target?:ReadTarget):Promise<{sourceOnly:boolean;purchase?:SupplierPaymentSourcePurchase}>{
 const mode=await financePackageEnforcementMode();if(mode==="disabled")return {sourceOnly:false};
 await requireFinanceCurrentAuthority(database,actor,`supplier-source-read:${crypto.randomUUID()}`);const access=await readPurchasedAccesses(database,mode,actor.companyId,["finance.banking","finance.inventory-valuation"]);
 const purchased=access["finance.inventory-valuation"];
 if(access["finance.banking"].history){
  if(target&&purchased.history){const ids=target.type==="invoice"?[target.id]:(await source(database,actor,target)).invoiceIds;let actual=ids.length>0;for(const id of ids)if(!await database.prepare(`SELECT 1 FROM (${commerceFinanceRecordSources.purchase.invoice}) owned WHERE id=? AND company_id=?`).bind(id,actor.companyId).first()){actual=false;break;}if(actual)return supplierPaymentPresentation(true,purchased,true);}
  return supplierPaymentPresentation(true,purchased,false);
 }
 await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability:"finance.inventory-valuation",purpose:"history"});return supplierPaymentPresentation(false,purchased,!!target);
}
export async function withSupplierPaymentPurchaseRead<Result>(actor:WorkContext,run:(database?:SqlDatabase)=>Promise<Result>,target?:ReadTarget){
 if(await financePackageEnforcementMode()==="disabled")return withFinancePurchasedRead(actor,run,"finance.banking");const database=(await holdingResources(actor.holdingId)).write,options=await supplierPaymentSourceOptions(database,actor);
 if(options.sourceOnly&&target){const ids=target.type==="invoice"?[target.id]:(await source(database,actor,target)).invoiceIds;for(const id of ids){const access=await requireFinanceDocumentHistory(database,actor,"invoice",id);if(access.capability!=="finance.inventory-valuation")throw new ApiError(403,"PACKAGE_REQUIRED","This supplier batch includes an invoice outside the purchased Supply source.");}}
 return run(database);
}
export async function supplierPaymentWorkAccess(actor:WorkContext){const database=(await holdingResources(actor.holdingId)).write,access=await financeSourceAccess(database,actor,["finance.banking","finance.inventory-valuation"]);return {newWork:access["finance.banking"].newWork||access["finance.inventory-valuation"].newWork,settleExisting:access["finance.banking"].settleExisting||access["finance.inventory-valuation"].settleExisting,history:access["finance.banking"].history||access["finance.inventory-valuation"].history};}
