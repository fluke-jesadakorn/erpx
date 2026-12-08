import { financeSnapshotSources as pmsSnapshot } from "@erpx/pms-server/public/finance-snapshot-sources";
import { financeSnapshotSources as posSnapshot } from "@erpx/pos-server/public/finance-snapshot-sources";
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { Count } from "@erpx/pms-server/public/hospitality-day-control-contracts";
import {nativeFinanceReadFirst, FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES, FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS, FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS, FINANCE_RD_PMS_DAY_STOCK_LEDGER} from './native-finance-read';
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
        }) => db.prepare(`SELECT count(*) n FROM (
      SELECT j.id FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id
      WHERE j.company_id=? AND j.entry_date=? AND j.status='posted'
        AND ((j.source_type='pos' AND ${posSnapshot().linkedJournal} AND EXISTS(SELECT 1 FROM finance_journal_lines scoped WHERE scoped.journal_id=j.id AND scoped.dimension_json::jsonb->>'branchId'=?))
          OR ${pmsSnapshot().postedProperty})
      GROUP BY j.id HAVING SUM(l.debit_minor)<>SUM(l.credit_minor)
    ) unbalanced`).bind(facts.companyId, facts.businessDate, facts.propertyId, facts.branchId, facts.propertyId).first<Count>().then(row => Number(row?.n ?? 0))
    };
}
