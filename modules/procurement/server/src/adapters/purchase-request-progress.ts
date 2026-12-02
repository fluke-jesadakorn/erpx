import { platformOwnerProjectionSources as commercePlatformSources } from "@erpx/commerce-server/public/platform-owner-projection-sources";
import { platformOwnerProjectionSources as financePlatformSources } from "@erpx/finance-server/public/platform-owner-projection-sources";
import "server-only";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {nativeEmployeeRequestDetailVariant} from '@erpx/records-server/public/native-employee-request-http';
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {BusinessRuleError} from "@erpx/platform-shared-server/index";
import {createPurchaseProgressApplication} from "@erpx/procurement-server/application/request-progress";
import {nativeProcurementReadAll,PROCUREMENT_RD_REQUEST_ALLOCATIONS,PROCUREMENT_RD_PROGRESS_REQUEST_RFQS} from "./native-procurement-read";
import {requestOrderLink} from './read-tail-r19';
import {orderScopedAggregate} from './read-tail-r30';
import {progressOrderAggregate} from './read-tail-r32';
import type {ProgressRow,PurchaseProgressRequest} from "@erpx/procurement-server/domain/request-progress";
export type {PurchaseProgressState,PurchaseProgressStep,PurchaseRequestProgress} from "@erpx/procurement-server/domain/request-progress";
async function facts(db:SqlDatabase,actor:WorkContext,request:PurchaseProgressRequest){
  const rfqs = (await nativeProcurementReadAll<ProgressRow>(PROCUREMENT_RD_PROGRESS_REQUEST_RFQS,[request.id,actor.companyId],db)).results;
  const orders=(await db.prepare(orderScopedAggregate('DISTINCT o.id,o.number,o.state,o.created_at',`(${commercePlatformSources.commerce_orders}) o`,requestOrderLink("l","o"),'o'," AND o.kind='purchase'",' ORDER BY o.created_at DESC,o.id DESC')).bind(actor.companyId,request.purchase_order_id,request.id).all<ProgressRow>()).results;
  const quantities=await db.prepare(orderScopedAggregate('COALESCE(SUM(l.quantity_milli),0) ordered_milli,COALESCE(SUM(l.fulfilled_milli),0) received_milli',`(${commercePlatformSources.commerce_order_lines}) l JOIN (${commercePlatformSources.commerce_orders}) o ON o.id=l.order_id`,requestOrderLink("link","o"),'o')).bind(actor.companyId,request.purchase_order_id,request.id).first<ProgressRow>();
  const receipts=await db.prepare(orderScopedAggregate('COUNT(*) receipt_count',`(${commercePlatformSources.commerce_fulfillments}) f JOIN (${commercePlatformSources.commerce_orders}) o ON o.id=f.order_id`,requestOrderLink("link","o"),'o')).bind(actor.companyId,request.purchase_order_id,request.id).first<ProgressRow>();
  const bills=await db
        .prepare(
          progressOrderAggregate(
            `COUNT(*) bill_count,
             COUNT(*) FILTER (WHERE m.status='posted') posted_count,
             COUNT(m.invoice_id) invoice_count,
             COUNT(*) FILTER (WHERE i.status='paid' OR COALESCE(i.outstanding_minor,0)=0) paid_count,
             (SELECT COUNT(DISTINCT br.fulfillment_id)
                FROM procurement_bill_match_receipts br
                JOIN procurement_bill_matches covered ON covered.id=br.match_id
               JOIN (${commercePlatformSources.commerce_orders}) covered_order ON covered_order.id=covered.order_id
               WHERE covered.company_id=? AND (covered_order.id=? OR ${requestOrderLink("link","covered_order")}) AND covered.status<>'returned' AND br.active=TRUE) matched_receipt_count`,
            `procurement_bill_matches m
           LEFT JOIN (${financePlatformSources.finance_invoices}) i ON i.id=m.invoice_id
           JOIN (${commercePlatformSources.commerce_orders}) matched_order ON matched_order.id=m.order_id`,
            'm',
            'matched_order',
            "m.status<>'returned'",
            requestOrderLink("link","matched_order"),
          ),
        )
        .bind(actor.companyId,request.purchase_order_id,request.id,actor.companyId,request.purchase_order_id,request.id)
        .first<ProgressRow>();
  const payments = await db
        .prepare(
          progressOrderAggregate(
            `COUNT(*) instruction_count,
             COUNT(*) FILTER (WHERE s.status='confirmed') confirmed_count,
             MIN(s.batch_id) batch_id`,
            `(${financePlatformSources.finance_supplier_instructions}) s
           JOIN (${financePlatformSources.finance_invoices}) i ON i.id=s.invoice_id
           JOIN procurement_bill_matches m ON m.invoice_id=i.id
           JOIN (${commercePlatformSources.commerce_orders}) paid_order ON paid_order.id=m.order_id`,
            'm',
            'paid_order',
            "s.status<>'cancelled'",
            requestOrderLink("link","paid_order"),
          ),
        )
        .bind(actor.companyId,request.purchase_order_id,request.id)
        .first<ProgressRow>();
  const allocations=(await nativeProcurementReadAll<ProgressRow>(PROCUREMENT_RD_REQUEST_ALLOCATIONS,[request.id],db)).results;
 return {rfqs,orders,quantities,receipts,bills,payments,allocations};
}
export async function purchaseRequestProgress(db:SqlDatabase,actor:WorkContext,requestId:string,cookie:string|null=null){
 const application=createPurchaseProgressApplication({canPurchase:hasPermission(actor,"commerce.read"),canFinance:hasPermission(actor,"finance.read"),request:async(id)=>(await nativeEmployeeRequestDetailVariant(actor,id,cookie,{includeEvidence:false})).request as unknown as PurchaseProgressRequest,facts:(request)=>facts(db,actor,request)});
 try{return await application(requestId);}catch(error){if(error instanceof BusinessRuleError)throw new ApiError(error.status,error.code,error.message);throw error;}
}
