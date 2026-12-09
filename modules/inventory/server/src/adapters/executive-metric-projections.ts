import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativeInventoryReadPlan, INVENTORY_RD_EXECUTIVE_METRIC_INVENTORY, INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_PRODUCT, INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_WAREHOUSE, INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_DEFAULT, INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_PRODUCT, INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_WAREHOUSE, INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_DEFAULT, INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_MOVEMENT_TYPE, INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_WAREHOUSE, INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_UNIT, INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_DEFAULT } from './native-inventory-read';
/** Executive metric reads are native owner plans (11 census statements:
 * inventory ignores breakdown; available-stock and inventory-shortages
 * collapse to product/warehouse/default; inventory-movements collapses
 * to movement-type/warehouse/unit/default). Dispatch is exact: a kind is
 * selected only from the retired ternary collapses, so every rendered
 * label/group matches a registered statement byte-for-byte. The planned
 * SQL text and values are handed to `readMetricSources` unchanged for
 * the source drilldown, as the retired builder composed them. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "inventory") {
        kind = INVENTORY_RD_EXECUTIVE_METRIC_INVENTORY;
        values = [a.companyId];
    }
    if (id === "available-stock") {
        kind = breakdown === "product" ? INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_PRODUCT
            : breakdown === "warehouse" ? INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_WAREHOUSE
                : INVENTORY_RD_EXECUTIVE_METRIC_AVAILABLE_STOCK_DEFAULT;
        values = [a.companyId, a.branchId, a.branchId];
    }
    if (id === "inventory-shortages") {
        kind = breakdown === "warehouse" ? INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_WAREHOUSE
            : breakdown === "product" ? INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_PRODUCT
                : INVENTORY_RD_EXECUTIVE_METRIC_SHORTAGES_DEFAULT;
        values = [a.companyId, a.branchId, a.branchId];
    }
    if (id === "inventory-movements") {
        kind = breakdown === "movement-type" ? INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_MOVEMENT_TYPE
            : breakdown === "warehouse" ? INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_WAREHOUSE
                : breakdown === "unit" ? INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_UNIT
                    : INVENTORY_RD_EXECUTIVE_METRIC_MOVEMENTS_DEFAULT;
        values = [a.companyId, a.branchId, a.branchId, f.from, f.to];
    }
    const planned = await nativeInventoryReadPlan(kind, values, sourceDb);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
