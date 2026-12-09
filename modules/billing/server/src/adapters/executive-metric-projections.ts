import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { nativeBillingOwnerStatement } from './native-billing-owner-write';
/** Census dispatch (misc12): active-subscriptions collapses to status/plan/
 * default labels and overdue-invoices to month/status/default; values keep
 * the retired order (`now` sampled once per call, exactly as before). */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "active-subscriptions") {
        kind = breakdown === "status" ? 'billing_rd_exec_metric_active_subscriptions_status' : breakdown === "plan" ? 'billing_rd_exec_metric_active_subscriptions_plan' : 'billing_rd_exec_metric_active_subscriptions_default';
        const now = Date.now();
        values = [a.holdingId, now, now, a.holdingId, now];
    }
    if (id === "overdue-invoices") {
        kind = breakdown === "month" ? 'billing_rd_exec_metric_overdue_invoices_month' : breakdown === "status" ? 'billing_rd_exec_metric_overdue_invoices_status' : 'billing_rd_exec_metric_overdue_invoices_default';
        values = [a.holdingId, Date.parse(f.from), Date.parse(f.to) + 86400000, Date.now()];
    }
    const planned = await nativeBillingOwnerStatement(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
