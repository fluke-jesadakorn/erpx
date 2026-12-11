import {manufacturingMetricSource} from "@erpx/manufacturing-server/public/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativeManufacturingReadAll, type NativeManufacturingReadScope, MANUFACTURING_RD_METRIC_ORDERS_MONTH, MANUFACTURING_RD_METRIC_ORDERS_MONTH_ENFORCED, MANUFACTURING_RD_METRIC_ORDERS_MONTH_SCRAP, MANUFACTURING_RD_METRIC_ORDERS_MONTH_SCRAP_ENFORCED, MANUFACTURING_RD_METRIC_ORDERS_BRANCH, MANUFACTURING_RD_METRIC_ORDERS_BRANCH_ENFORCED, MANUFACTURING_RD_METRIC_ORDERS_BRANCH_SCRAP, MANUFACTURING_RD_METRIC_ORDERS_BRANCH_SCRAP_ENFORCED, MANUFACTURING_RD_METRIC_PRODUCTION_COST_MONTH, MANUFACTURING_RD_METRIC_PRODUCTION_COST_MONTH_ENFORCED, MANUFACTURING_RD_METRIC_PRODUCTION_COST_BRANCH, MANUFACTURING_RD_METRIC_PRODUCTION_COST_BRANCH_ENFORCED, MANUFACTURING_RD_METRIC_PRODUCTION_COST_PRODUCT, MANUFACTURING_RD_METRIC_PRODUCTION_COST_PRODUCT_ENFORCED, MANUFACTURING_RD_METRIC_PRODUCTION_COST_WAREHOUSE, MANUFACTURING_RD_METRIC_PRODUCTION_COST_WAREHOUSE_ENFORCED, MANUFACTURING_RD_METRIC_PRODUCTION_COST_TOTAL, MANUFACTURING_RD_METRIC_PRODUCTION_COST_TOTAL_ENFORCED } from './native-manufacturing-read';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const source=await manufacturingMetricSource(sourceDb,a,id);
    const spec = specs[id];
    let values: unknown[] = [];
    if (id === "completed-manufacturing-orders" || id === "manufacturing-orders-with-scrap") {
        values = [a.companyId, a.branchId, a.branchId, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    if (id === "production-cost") {
        values = [f.currency, a.companyId, a.branchId, a.branchId, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    values=[...source.args,...values];
    const enforced = source.args.length > 0;
    // The executive dispatcher routes exactly the three implemented ids here
    // (platform executive metrics metricOwner table); any other id fails
    // closed through the bridge's unknown-kind 503 instead of preparing ''.
    let kind = '';
    let planScope: NativeManufacturingReadScope = {};
    if (id === "completed-manufacturing-orders" || id === "manufacturing-orders-with-scrap") {
        const pair = id === "manufacturing-orders-with-scrap"
            ? (breakdown === "branch" ? [MANUFACTURING_RD_METRIC_ORDERS_BRANCH_SCRAP, MANUFACTURING_RD_METRIC_ORDERS_BRANCH_SCRAP_ENFORCED] : [MANUFACTURING_RD_METRIC_ORDERS_MONTH_SCRAP, MANUFACTURING_RD_METRIC_ORDERS_MONTH_SCRAP_ENFORCED])
            : (breakdown === "branch" ? [MANUFACTURING_RD_METRIC_ORDERS_BRANCH, MANUFACTURING_RD_METRIC_ORDERS_BRANCH_ENFORCED] : [MANUFACTURING_RD_METRIC_ORDERS_MONTH, MANUFACTURING_RD_METRIC_ORDERS_MONTH_ENFORCED]);
        kind = enforced ? pair[1] : pair[0];
        planScope = { ...(enforced ? { departmentId: a.departmentId ?? undefined, assignmentId: a.assignmentId, userId: a.userId, role: a.role } : {}), companyId: a.companyId, branchId: a.branchId ?? undefined, fromMs: Date.parse(f.from), toMs: Date.parse(f.to) + 86400000 };
    } else if (id === "production-cost") {
        const pair = breakdown === "month" ? [MANUFACTURING_RD_METRIC_PRODUCTION_COST_MONTH, MANUFACTURING_RD_METRIC_PRODUCTION_COST_MONTH_ENFORCED]
            : breakdown === "branch" ? [MANUFACTURING_RD_METRIC_PRODUCTION_COST_BRANCH, MANUFACTURING_RD_METRIC_PRODUCTION_COST_BRANCH_ENFORCED]
                : breakdown === "product" ? [MANUFACTURING_RD_METRIC_PRODUCTION_COST_PRODUCT, MANUFACTURING_RD_METRIC_PRODUCTION_COST_PRODUCT_ENFORCED]
                    : breakdown === "warehouse" ? [MANUFACTURING_RD_METRIC_PRODUCTION_COST_WAREHOUSE, MANUFACTURING_RD_METRIC_PRODUCTION_COST_WAREHOUSE_ENFORCED]
                        : [MANUFACTURING_RD_METRIC_PRODUCTION_COST_TOTAL, MANUFACTURING_RD_METRIC_PRODUCTION_COST_TOTAL_ENFORCED];
        kind = enforced ? pair[1] : pair[0];
        planScope = { ...(enforced ? { departmentId: a.departmentId ?? undefined, assignmentId: a.assignmentId, userId: a.userId, role: a.role } : {}), currency: f.currency, companyId: a.companyId, branchId: a.branchId ?? undefined, fromMs: Date.parse(f.from), toMs: Date.parse(f.to) + 86400000 };
    }
    const raw = (await nativeManufacturingReadAll<RawMetricRow>(kind, planScope, sourceDb)).results;
    return { raw, referenceAtOverride: null, source: async (group, reported) => {await manufacturingMetricSource(sourceDb,a,id);return readMetricSources(a, id, "manufacturing", kind, values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
