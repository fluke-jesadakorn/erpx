import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { Count } from "@erpx/pms-server/public/hospitality-day-control-contracts";
import {nativeFinanceReadFirst, FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES, FINANCE_RD_PMS_DAY_UNBALANCED_JOURNALS, FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS, FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS, FINANCE_RD_PMS_DAY_STOCK_LEDGER} from './native-finance-read';
export function pmsDayControlFinanceFacts(db: SqlDatabase) {
    return {
                missingDirectInvoices: (facts: { propertyId: string; scope: [string,string]; businessDate: string; }) => nativeFinanceReadFirst<Count>(FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES,[...facts.scope,facts.businessDate,facts.propertyId],db).then(row => Number(row?.n ?? 0)),
                unmatchedVerifiedTransfers: (facts: { propertyId: string; scope: [string,string]; businessDate: string; }) => nativeFinanceReadFirst<Count>(FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS,[...facts.scope,facts.businessDate,facts.propertyId],db).then(row => Number(row?.n ?? 0)),
                unmatchedVerifiedHotelTransfers: (facts: { companyId: string; propertyId: string; businessDate: string; }) => nativeFinanceReadFirst<Count>(FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS,[facts.companyId,facts.propertyId,facts.businessDate],db).then(row => Number(row?.n ?? 0)),
                stockLedger: (facts: { propertyId: string; companyId: string; businessDate: string; branchId: string; branchId2: string; }) => nativeFinanceReadFirst<Count>(FINANCE_RD_PMS_DAY_STOCK_LEDGER,[facts.companyId,facts.businessDate,facts.branchId,facts.branchId2,facts.propertyId],db),
        unbalancedJournals: (facts: {
            companyId: string;
            businessDate: string;
            branchId: string;
            propertyId: string;
        }) => nativeFinanceReadFirst<Count>(FINANCE_RD_PMS_DAY_UNBALANCED_JOURNALS,[facts.companyId,facts.businessDate,facts.propertyId,facts.branchId,facts.propertyId],db).then(row => Number(row?.n ?? 0))
    };
}
