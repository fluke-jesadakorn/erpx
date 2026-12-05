import "server-only";
import {FINANCE_RD_PMS_ROLLOUT_FINANCE_READY,nativeFinanceReadFirst} from './native-finance-read';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
export function pmsRolloutFinanceFacts(db: SqlDatabase) {
    return {
        finance: (companyId: string) => nativeFinanceReadFirst(FINANCE_RD_PMS_ROLLOUT_FINANCE_READY, [companyId], db)
    };
}
