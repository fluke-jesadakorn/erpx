import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_PMS_RECORD_CONTROL_ROWS,FINANCE_RD_PMS_RECORD_CONTROL_BALANCE} from './native-finance-read';
export function pmsRecordDetailFacts(db: SqlDatabase) {
    return {
        controlRows: (facts: {
            propertyId: string;
            account: string;
            offset: number;
        }) => nativeFinanceReadAll<Record<string,unknown>>(FINANCE_RD_PMS_RECORD_CONTROL_ROWS,[facts.propertyId, facts.account, facts.offset],db),
        controlBalance: (facts: {
            propertyId: string;
            account: string;
        }) => nativeFinanceReadFirst<{
            balance: number;
        }>(FINANCE_RD_PMS_RECORD_CONTROL_BALANCE,[facts.propertyId, facts.account],db)
    };
}
