import {financeOwnedSnapshotSources as commerceSnapshotSources} from "@erpx/commerce-server/public/finance-owned-snapshot-sources";
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFinanceReadAll,nativeFinanceReadFirst,nativeFinanceGuard,FINANCE_RD_ACTIVE_ACCOUNT_CATEGORY_PROBE,FINANCE_RD_ACTIVE_ACCOUNT_CHART_ID,FINANCE_RD_COMMERCE_GOODS_JOURNAL_LINES,FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY} from './native-finance-read';
import type {Row} from "@erpx/commerce-server/public/commerce-contracts";
export function CommerceGoodsFinanceFacts(db:SqlDatabase){return {
readFinanceAccounts1:(facts:{id:string;companyId:string;chartId:string;currency:string;category:"other_income" | "other_expense";})=>nativeFinanceReadFirst<Record<string, unknown>>(FINANCE_RD_ACTIVE_ACCOUNT_CATEGORY_PROBE,[facts.id,facts.companyId,facts.chartId,facts.currency,facts.category],db),
readFinanceAccounts2:(facts:{debit_account_id:string | number | null;companyId:string;})=>nativeFinanceReadFirst<{chart_id:string}>(FINANCE_RD_ACTIVE_ACCOUNT_CHART_ID,[facts.debit_account_id,facts.companyId],db),
readFinanceJournalLines1:(facts:{debit_account_id:string | number | null;debit_account_id2:string | number | null;id:string | number | null;companyId:string;chartId:string;branchId:string | null;branchId2:string | null;departmentId:string | null;departmentId2:string | null;})=>nativeFinanceReadAll<Row>(FINANCE_RD_COMMERCE_GOODS_JOURNAL_LINES,[facts.debit_account_id,facts.debit_account_id2,facts.id,facts.companyId,facts.chartId,facts.branchId,facts.branchId2,facts.departmentId,facts.departmentId2],db),
guardRule2:(facts:{key:string;guardId:string;values:string[];})=>nativeFinanceGuard(FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY,facts.key,facts.guardId,facts.values)
};}
