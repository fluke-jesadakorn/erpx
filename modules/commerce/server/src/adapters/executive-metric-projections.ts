import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeC360TimelineMetricStatement } from "../../../../customer-360/server/src/adapters/native-customer-360-read";
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { nativeCommerceReadPlan, NativeCommerceReadError, RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_DEFAULT, RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_MONTH, RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_STATUS, RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_BRANCH, RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_DEFAULT, RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_STATUS, RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_BRANCH, RD_EXEC_METRIC_SALES_CANCELLATIONS_DEFAULT, RD_EXEC_METRIC_SALES_CANCELLATIONS_MONTH, RD_EXEC_METRIC_SALES_CANCELLATIONS_BRANCH, RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_DEFAULT, RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_MONTH, RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_BRANCH, RD_EXEC_METRIC_OPEN_PO_RECEIPTS_DEFAULT, RD_EXEC_METRIC_OPEN_PO_RECEIPTS_MONTH, RD_EXEC_METRIC_OPEN_PO_RECEIPTS_STATUS, RD_EXEC_METRIC_OPEN_PO_RECEIPTS_BRANCH } from './native-commerce-read';
/** Census dispatch (commerce-ten-census-r2 + comfix-census): breakdown
 * collapses exactly as the branches below. sales-fulfillment-rate,
 * sales/purchase-orders, cancellations, cancellation-value and open-po are
 * registered commerce kinds (binds only cross this file; the SQL text lives
 * in `native_commerce_read_sql.rs`). recent-customer-activity is planned by
 * the Customer 360 dynamic timeline-metric planner: the
 * `customerTimelineEvents` union varies with service/finance/legal/support
 * visibility plus the DB support-policy axis, so the five flags and the
 * support-policy bindings are computed inside the C360 owner
 * (`nativeC360TimelineMetricStatement` -> `timelineScope` +
 * `timelinePurchasedSupport`) and Commerce composes that owner statement
 * instead of re-deriving the union — fragment/composition, no second copy
 * of the federation. Any other id has no plan and fails closed with the
 * bridge unavailable error. */
function execMetricKind(id: MetricId, breakdown: Breakdown) {
    if (id === "sales-fulfillment-rate") return breakdown === "month" ? RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_MONTH : breakdown === "status" ? RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_STATUS : breakdown === "branch" ? RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_BRANCH : RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_DEFAULT;
    if (id === "sales-orders" || id === "purchase-orders") return breakdown === "status" ? RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_STATUS : breakdown === "branch" ? RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_BRANCH : RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_DEFAULT;
    if (id === "sales-cancellations") return breakdown === "branch" ? RD_EXEC_METRIC_SALES_CANCELLATIONS_BRANCH : breakdown === "month" ? RD_EXEC_METRIC_SALES_CANCELLATIONS_MONTH : RD_EXEC_METRIC_SALES_CANCELLATIONS_DEFAULT;
    if (id === "sales-cancellation-value") return breakdown === "branch" ? RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_BRANCH : breakdown === "month" ? RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_MONTH : RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_DEFAULT;
    if (id === "open-po-receipts") return breakdown === "status" ? RD_EXEC_METRIC_OPEN_PO_RECEIPTS_STATUS : breakdown === "branch" ? RD_EXEC_METRIC_OPEN_PO_RECEIPTS_BRANCH : breakdown === "month" ? RD_EXEC_METRIC_OPEN_PO_RECEIPTS_MONTH : RD_EXEC_METRIC_OPEN_PO_RECEIPTS_DEFAULT;
    return null;
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    let values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    // Bind order mirrors the registered Rust kinds exactly (scope x5 first):
    // fulfillment scope+from,to; orders scope+kind,currency,from,to;
    // cancellations scope+from_ms,to_ms; cancellation-value
    // scope+currency,from_ms,to_ms; open-po scope+from,to.
    if (id === "sales-fulfillment-rate") {
        values = [...scopeArgs, f.from, f.to];
    }
    if (id === "sales-cancellations") {
        values = [...scopeArgs, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    if (id === "sales-cancellation-value") {
        values = [...scopeArgs, f.currency, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    if (id === "sales-orders" || id === "purchase-orders") {
        values = [...scopeArgs, id === "sales-orders" ? "sales" : "purchase", f.currency, f.from, f.to];
    }
    if (id === "open-po-receipts") {
        values = [...scopeArgs, f.from, f.to];
    }
    const metricPlanned = id === "recent-customer-activity"
        ? await nativeC360TimelineMetricStatement(a, sourceDb, breakdown === "month", Date.parse(f.from), Date.parse(f.to) + 86400000)
        : null;
    const kind = execMetricKind(id, breakdown);
    const planned = kind ? await nativeCommerceReadPlan(kind, values) : metricPlanned;
    // Fail closed (bridge unavailable shape): the executive dispatcher
    // routes only the seven commerce-owned ids here, every one of which
    // plans above (registered kinds or the Customer 360 planner), so no
    // production caller can reach an unplanned statement.
    if (!planned) throw new NativeCommerceReadError('COMMERCE_READ_UNAVAILABLE', 503, 'The native Commerce read service is unavailable.');
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(a, id, "commerce", kind ?? (breakdown === "month" ? 'c360_rd_timeline_metric_month' : 'c360_rd_timeline_metric_source'), [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
