import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {commerceReturnsPointSql} from "./guarded-source-dedupe-sql";
import {nativeCommerceGuard} from "./native-commerce-read";
/** Return guards and refund count projection preserve Finance's owned transaction. */
export function financeCloseCommerceSource(db:SqlDatabase){return {
 guard:(key:string,companyId:string,endDate:string|number|null)=>nativeCommerceGuard(db,key,"unfinished-returns",'commerce_rd_guard_return_pending_approved',[companyId,endDate]),
 reversalGuard:(key:string,label:string,invoiceId:string|number|null)=>nativeCommerceGuard(db,key,label,'commerce_rd_guard_return_invoice_unrejected',[invoiceId]),
 pendingRefundCount:commerceReturnsPointSql('COUNT(*)',"company_id=? AND status='approved' AND return_date<=?"),
};}
