import "server-only";
import {FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL,nativeFinanceReadFirst} from './native-finance-read';
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
/** Named Finance source facts for the full Inventory landed-cost owner. The
 * caller proves the actual Commerce receipt FK and original actor policy. */
export async function financeLandedCostReceiptSource(database:SqlDatabase,input:{companyId:string;receiptId:string;journalId:string}){
 return nativeFinanceReadFirst<{id:string;chart_id:string;currency:string;status:string}>(FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL, [input.journalId,input.companyId,input.receiptId], database);
}
