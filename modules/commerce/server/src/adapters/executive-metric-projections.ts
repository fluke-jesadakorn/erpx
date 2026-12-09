import { commercialOwnerProjectionSources as organizationProjectionSources } from "@erpx/organization-server/public/commercial-owner-projection-sources";
import { COMMERCE_BRANCH_LABEL_SQL } from './projection-source-dedupe-sql';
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
 * registered commerce kinds. recent-customer-activity is planned by the
 * Customer 360 dynamic timeline-metric planner (six closed fragments,
 * exhaustive over its five axes — proven against the 32 registered events
 * kinds in Rust); no retained statement remains below. Any other id has
 * no plan and fails closed with the bridge unavailable error. */
function execMetricKind(id: MetricId, breakdown: Breakdown) {
    if (id === "sales-fulfillment-rate") return breakdown === "month" ? RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_MONTH : breakdown === "status" ? RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_STATUS : breakdown === "branch" ? RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_BRANCH : RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_DEFAULT;
    if (id === "sales-orders" || id === "purchase-orders") return breakdown === "status" ? RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_STATUS : breakdown === "branch" ? RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_BRANCH : RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_DEFAULT;
    if (id === "sales-cancellations") return breakdown === "branch" ? RD_EXEC_METRIC_SALES_CANCELLATIONS_BRANCH : breakdown === "month" ? RD_EXEC_METRIC_SALES_CANCELLATIONS_MONTH : RD_EXEC_METRIC_SALES_CANCELLATIONS_DEFAULT;
    if (id === "sales-cancellation-value") return breakdown === "branch" ? RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_BRANCH : breakdown === "month" ? RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_MONTH : RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_DEFAULT;
    if (id === "open-po-receipts") return breakdown === "status" ? RD_EXEC_METRIC_OPEN_PO_RECEIPTS_STATUS : breakdown === "branch" ? RD_EXEC_METRIC_OPEN_PO_RECEIPTS_BRANCH : breakdown === "month" ? RD_EXEC_METRIC_OPEN_PO_RECEIPTS_MONTH : RD_EXEC_METRIC_OPEN_PO_RECEIPTS_DEFAULT;
    return null;
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopedAlias = (alias: string) => `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    let sql = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "sales-fulfillment-rate") {
        const label = breakdown === "month" ? "substring(o.order_date,1,7)"
            : breakdown === "status" ? "o.state"
                : breakdown === "branch" ? COMMERCE_BRANCH_LABEL_SQL
                    : "'Eligible sales orders'";
        sql = `SELECT ${label} label,count(*) FILTER (WHERE o.state='fulfilled')::text numerator,count(*)::text denominator
      FROM commerce_orders o WHERE ${scopedAlias("o")} AND o.kind='sales'
        AND o.state IN ('confirmed','partially_fulfilled','fulfilled') AND o.order_date BETWEEN ? AND ?
        AND EXISTS(SELECT 1 FROM commerce_order_lines l WHERE l.order_id=o.id)
      GROUP BY 1 ORDER BY 1`;
        values = [...scopeArgs, f.from, f.to];
    }
    if (id === "sales-cancellations" || id === "sales-cancellation-value") {
        const label = breakdown === "branch"
            ? COMMERCE_BRANCH_LABEL_SQL
            : breakdown === "month"
                ? "to_char(to_timestamp(o.updated_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM')"
                : id === "sales-cancellations" ? "'Cancelled sales orders'" : "'Confirmed cancellation value'";
        const amount = id === "sales-cancellations" ? "count(*)::text" : "sum(o.subtotal_minor::numeric+o.tax_minor::numeric)::text";
        const approved = id === "sales-cancellation-value" ? "AND o.approved_by IS NOT NULL AND o.currency=?" : "";
        sql = `SELECT ${label} label,${amount} value FROM commerce_orders o
      WHERE ${scopedAlias("o")} AND o.kind='sales' AND o.state='cancelled' ${approved}
        AND o.updated_at>=? AND o.updated_at<? GROUP BY 1 ORDER BY 1`;
        values = [...scopeArgs, ...(id === "sales-cancellation-value" ? [f.currency] : []), Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    if (id === "sales-orders" || id === "purchase-orders") {
        sql = `SELECT ${breakdown === "status" ? "o.state" : breakdown === "branch" ? `COALESCE((SELECT display_name FROM (${organizationProjectionSources.organization_nodes}) organization_nodes WHERE id=o.branch_id AND company_id=o.company_id),'Company-wide')` : "substring(o.order_date,1,7)"} label,sum(o.subtotal_minor+o.tax_minor)::text value FROM commerce_orders o WHERE ${scopedAlias("o")} AND o.kind=? AND o.currency=? AND o.order_date BETWEEN ? AND ? AND o.state IN ('confirmed','partially_fulfilled','fulfilled') GROUP BY 1 ORDER BY 1`;
        values = [...scopeArgs, id === "sales-orders" ? "sales" : "purchase", f.currency, f.from, f.to];
    }
    if (id === "open-po-receipts") {
        const label = breakdown === "status" ? "o.state"
            : breakdown === "branch" ? COMMERCE_BRANCH_LABEL_SQL
                : breakdown === "month" ? "substring(o.due_date,1,7)" : "'Open PO receipts'";
        sql = `SELECT ${label} label,count(*)::text value FROM commerce_orders o
      WHERE ${scopedAlias("o")} AND o.kind='purchase' AND o.state IN ('confirmed','partially_fulfilled')
        AND o.due_date BETWEEN ? AND ?
        AND EXISTS(SELECT 1 FROM commerce_order_lines l WHERE l.order_id=o.id AND l.quantity_milli>l.fulfilled_milli)
      GROUP BY 1 ORDER BY 1`;
        values = [...scopeArgs, f.from, f.to];
    }
    let metricPlanned: { sql: string; values: unknown[] } | null = null;
    if (id === "recent-customer-activity") {
        metricPlanned = await nativeC360TimelineMetricStatement(a, sourceDb, breakdown === "month", Date.parse(f.from), Date.parse(f.to) + 86400000);
        sql = metricPlanned.sql;
        values = [...metricPlanned.values];
    }
    const kind = execMetricKind(id, breakdown);
    const planned = kind ? await nativeCommerceReadPlan(kind, values) : metricPlanned;
    // Fail closed (bridge unavailable shape): the executive dispatcher
    // routes only the seven commerce-owned ids here, every one of which
    // plans above (registered kinds or the Customer 360 planner), so no
    // production caller can reach an unplanned statement. The former
    // defensive prepare executed the empty string for foreign ids.
    if (!planned) throw new NativeCommerceReadError('COMMERCE_READ_UNAVAILABLE', 503, 'The native Commerce read service is unavailable.');
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, planned ? planned.sql : sql, planned ? [...planned.values] : values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
