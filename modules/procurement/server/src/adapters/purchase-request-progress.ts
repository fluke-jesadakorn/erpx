import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {nativeEmployeeRequestDetailVariant} from '@erpx/records-server/public/native-employee-request-http';
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {BusinessRuleError} from "@erpx/platform-shared-server/index";
import {createPurchaseProgressApplication} from "@erpx/procurement-server/application/request-progress";
import {nativeProcurementReadAll,nativeProcurementReadFirst,PROCUREMENT_RD_REQUEST_ALLOCATIONS,PROCUREMENT_RD_PROGRESS_REQUEST_RFQS,PROCUREMENT_RD_PROGRESS_ORDERS,PROCUREMENT_RD_PROGRESS_QUANTITIES,PROCUREMENT_RD_PROGRESS_RECEIPTS,PROCUREMENT_RD_PROGRESS_BILLS,PROCUREMENT_RD_PROGRESS_PAYMENTS} from "./native-procurement-read";
import type {ProgressRow,PurchaseProgressRequest} from "@erpx/procurement-server/domain/request-progress";
export type {PurchaseProgressState,PurchaseProgressStep,PurchaseRequestProgress} from "@erpx/procurement-server/domain/request-progress";
async function facts(db:SqlDatabase,actor:WorkContext,request:PurchaseProgressRequest){
  const rfqs = (await nativeProcurementReadAll<ProgressRow>(PROCUREMENT_RD_PROGRESS_REQUEST_RFQS,[request.id,actor.companyId],db)).results;
  const orders=(await nativeProcurementReadAll<ProgressRow>(PROCUREMENT_RD_PROGRESS_ORDERS,[actor.companyId,request.purchase_order_id,request.id],db)).results;
  const quantities=await nativeProcurementReadFirst<ProgressRow>(PROCUREMENT_RD_PROGRESS_QUANTITIES,[actor.companyId,request.purchase_order_id,request.id],db);
  const receipts=await nativeProcurementReadFirst<ProgressRow>(PROCUREMENT_RD_PROGRESS_RECEIPTS,[actor.companyId,request.purchase_order_id,request.id],db);
  const bills=await nativeProcurementReadFirst<ProgressRow>(PROCUREMENT_RD_PROGRESS_BILLS,[actor.companyId,request.purchase_order_id,request.id,actor.companyId,request.purchase_order_id,request.id],db);
  const payments=await nativeProcurementReadFirst<ProgressRow>(PROCUREMENT_RD_PROGRESS_PAYMENTS,[actor.companyId,request.purchase_order_id,request.id],db);
  const allocations=(await nativeProcurementReadAll<ProgressRow>(PROCUREMENT_RD_REQUEST_ALLOCATIONS,[request.id],db)).results;
 return {rfqs,orders,quantities,receipts,bills,payments,allocations};
}
export async function purchaseRequestProgress(db:SqlDatabase,actor:WorkContext,requestId:string,cookie:string|null=null){
 const application=createPurchaseProgressApplication({canPurchase:hasPermission(actor,"commerce.read"),canFinance:hasPermission(actor,"finance.read"),request:async(id)=>(await nativeEmployeeRequestDetailVariant(actor,id,cookie,{includeEvidence:false})).request as unknown as PurchaseProgressRequest,facts:(request)=>facts(db,actor,request)});
 try{return await application(requestId);}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}
}
