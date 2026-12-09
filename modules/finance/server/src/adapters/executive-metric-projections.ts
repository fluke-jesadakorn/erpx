import {requireFinanceMetricPurchase} from "@erpx/finance-server/adapters/source-purchases";
export {financeMetricHistoryAccess} from "@erpx/finance-server/adapters/source-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { nativeFinanceReadStatement, FINANCE_RD_EXEC_METRIC_ACTIVE_CUSTOMERS, FINANCE_RD_EXEC_METRIC_CASH_RECEIPTS_MONTH, FINANCE_RD_EXEC_METRIC_CASH_RECEIPTS_POSTED, FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_MONTH, FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_OPEN, FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_STATUS, FINANCE_RD_EXEC_METRIC_INVOICED_SALES_MONTH, FINANCE_RD_EXEC_METRIC_INVOICED_SALES_STATUS, FINANCE_RD_EXEC_METRIC_OPEN_INVOICE_MONTH, FINANCE_RD_EXEC_METRIC_OPEN_INVOICE_STATUS } from "./native-finance-read";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    await requireFinanceMetricPurchase(sourceDb,a,id);
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (["receivables", "payables", "invoiced-sales"].includes(id)) {
        const sales = id === "invoiced-sales";
        kind = sales
            ? breakdown === "month" || breakdown === "default" ? FINANCE_RD_EXEC_METRIC_INVOICED_SALES_MONTH : FINANCE_RD_EXEC_METRIC_INVOICED_SALES_STATUS
            : breakdown === "month" ? FINANCE_RD_EXEC_METRIC_OPEN_INVOICE_MONTH : FINANCE_RD_EXEC_METRIC_OPEN_INVOICE_STATUS;
        values = [a.companyId, id === "payables" ? "payable" : "receivable", f.currency, f.from, f.to];
    }
    if (id === "cash-receipts") {
        kind = breakdown === "month" || breakdown === "default"
            ? FINANCE_RD_EXEC_METRIC_CASH_RECEIPTS_MONTH
            : FINANCE_RD_EXEC_METRIC_CASH_RECEIPTS_POSTED;
        values = [a.companyId, f.currency, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    if (id === "close-blockers") {
        kind = breakdown === "month"
            ? FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_MONTH
            : breakdown === "status" ? FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_STATUS : FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_OPEN;
        values = [a.companyId, a.companyId, f.from, f.to];
    }
    if (id === "active-customers") {
        kind = FINANCE_RD_EXEC_METRIC_ACTIVE_CUSTOMERS;
        values = [a.companyId];
    }
    const planned = await nativeFinanceReadStatement(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await requireFinanceMetricPurchase(sourceDb,a,id);return readMetricSources(sourceDb,id,planned.sql,[...planned.values],group,raw,`${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`,reported);}, watermarks: async () => [] };
}
