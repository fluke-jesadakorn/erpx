import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { requirePosMetricPurchase } from "@erpx/pos-server/adapters/metric-purchases";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativePosExecutiveMetricPlan, POS_EXEC_NET_POS_SALES_BRANCH_KIND, POS_EXEC_NET_POS_SALES_MONTH_KIND, POS_EXEC_POS_PAYMENT_MIX_BRANCH_KIND, POS_EXEC_POS_PAYMENT_MIX_DEFAULT_KIND, POS_EXEC_POS_PAYMENT_MIX_MONTH_KIND, POS_EXEC_POS_SALES_BRANCH_KIND, POS_EXEC_POS_SALES_MONTH_KIND, POS_EXEC_POS_SALES_STATUS_KIND } from './native-pos-core-statement';
/** Executive metric reads are native owner plans (8 census statements in
 * `read_tail_r34_reads`: per metric, the collapsed breakdown labels — pos-sales
 * status/branch/month, net-pos-sales branch/month, pos-payment-mix
 * branch/month/default). Dispatch is exact: a kind is selected only from the
 * retired ternary collapses, so every rendered label matches a registered
 * statement byte-for-byte. The planned SQL text and values are handed to
 * `readMetricSources` unchanged for the source drilldown, as the retired
 * builder composed them. */

export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    await requirePosMetricPurchase(sourceDb, a, id);
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "pos-sales") {
        kind = breakdown === "status" ? POS_EXEC_POS_SALES_STATUS_KIND : breakdown === "branch" ? POS_EXEC_POS_SALES_BRANCH_KIND : POS_EXEC_POS_SALES_MONTH_KIND;
        values = [a.companyId, a.branchId, a.branchId, f.currency, f.from, f.to];
    }
    if (id === "net-pos-sales") {
        kind = breakdown === "branch" ? POS_EXEC_NET_POS_SALES_BRANCH_KIND : POS_EXEC_NET_POS_SALES_MONTH_KIND;
        values = [a.companyId, a.branchId, a.branchId, f.currency, f.from, f.to, a.companyId, a.branchId, a.branchId, f.currency, f.from, f.to];
    }
    if (id === "pos-payment-mix") {
        kind = breakdown === "branch" ? POS_EXEC_POS_PAYMENT_MIX_BRANCH_KIND : breakdown === "month" ? POS_EXEC_POS_PAYMENT_MIX_MONTH_KIND : POS_EXEC_POS_PAYMENT_MIX_DEFAULT_KIND;
        values = [a.companyId, a.branchId, a.branchId, f.currency, f.from, f.to];
    }
    const planned = await nativePosExecutiveMetricPlan(a.companyId, kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => { await requirePosMetricPurchase(sourceDb, a, id); return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported); }, watermarks: async () => [] };
}
