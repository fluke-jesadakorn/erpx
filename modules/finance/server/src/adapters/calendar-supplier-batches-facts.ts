import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {financeBankCalendarPurchase} from "@erpx/finance-server/adapters/calendar-purchases";
import {financePackageEnforcementMode} from '@erpx/commercial-server/public/purchase-command-boundary';
import {nativeFinanceReadAll,FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_DISABLED,FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_ENFORCED,FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_SHADOW} from './native-finance-read';
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
export function calendarSupplierBatchesFinanceFacts(db: SqlDatabase,actor:WorkContext) {
    return { read1: async (facts: {
            value1: string;
            value2: string;
            value3: string;
            value4: "mine" | "team";
            value5: string;
            value6: string | null;
            value7: string;
            value8: number;
        }) => {
            const purchase=await financeBankCalendarPurchase(db,actor,"b"),mode=await financePackageEnforcementMode();
            const kind=mode==="disabled"?FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_DISABLED:mode==="shadow"?FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_SHADOW:FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_ENFORCED;
            const args=mode==="disabled"?[facts.value1,facts.value2,facts.value3,facts.value4,facts.value5,facts.value5,facts.value5,facts.value6,facts.value6,facts.value7,facts.value7,facts.value8]:[facts.value1,facts.value2,facts.value3,facts.value4,facts.value5,facts.value5,facts.value5,facts.value6,facts.value6,facts.value7,facts.value7,...purchase.args,facts.value8];
            return (await nativeFinanceReadAll<{id:string;planned_date:string;status:string;version:number;unknown_count:number}>(kind,args,db)).results;
        } };
}
