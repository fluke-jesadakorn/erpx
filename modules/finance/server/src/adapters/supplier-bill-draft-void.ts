import { financeSupplierBill } from '@erpx/collaboration-server/public/native/native-finance-supplier-bill';
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFinanceGuard,FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED} from './native-finance-read';
export async function stageSupplierBillDraftVoid(db:SqlDatabase,companyId:string,input:{invoiceId:string;invoiceVersion:number;matchId:string},key:string,now:number){return [
 nativeFinanceGuard(FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED,key,'unposted-ap',[input.invoiceId,companyId,input.invoiceVersion,input.matchId]),
 await financeSupplierBill(db,companyId).voidDraft({now,invoiceId:input.invoiceId}),
 ];}
