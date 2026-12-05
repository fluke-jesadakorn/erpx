import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {commerceReturnsPointSql} from "./guarded-source-dedupe-sql";
import {nativeCommerceGuard,RD_GUARD_RETURN_INVOICE_UNREJECTED,RD_GUARD_RETURN_PENDING_APPROVED} from "./native-commerce-read";
/** Return guards and refund count projection preserve Finance's owned transaction. */
export function financeCloseCommerceSource(db:SqlDatabase){return {
 guard:(key:string,companyId:string,endDate:string|number|null)=>nativeCommerceGuard(db,key,"unfinished-returns",RD_GUARD_RETURN_PENDING_APPROVED,[companyId,endDate]),
 reversalGuard:(key:string,label:string,invoiceId:string|number|null)=>nativeCommerceGuard(db,key,label,RD_GUARD_RETURN_INVOICE_UNREJECTED,[invoiceId]),
 pendingRefundCount:commerceReturnsPointSql('COUNT(*)',"company_id=? AND status='approved' AND return_date<=?"),
};}
