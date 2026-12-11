import {assetMetricSource} from "@erpx/assets-server/public/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_ASSET, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_BRANCH, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_DEFAULT, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_DEPARTMENT, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_ASSET, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_BRANCH, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_DEFAULT, MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_DEPARTMENT, MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_ENFORCED_BRANCH, MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_ENFORCED_DEFAULT, MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_ENFORCED_DEPARTMENT, MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_OPEN_BRANCH, MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_OPEN_DEFAULT, MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_OPEN_DEPARTMENT, MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_ENFORCED_BRANCH, MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_ENFORCED_DEFAULT, MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_ENFORCED_DEPARTMENT, MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_OPEN_BRANCH, MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_OPEN_DEFAULT, MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_OPEN_DEPARTMENT, nativeMaintenancePlan } from './native-maintenance-plan';
/** Native executive metric projection. The owner registry resolves each closed
 * (metric, source-mode, collapsed-breakdown) kind to the exact statement the
 * retired TypeScript composition rendered; this module composes no SQL. The
 * breakdown dispatch collapses every Breakdown value except branch/department
 * (and asset for downtime) onto the default label, so an unhandled metric or
 * source shape plans kind '' and fails closed in the bridge. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    const source=await assetMetricSource(sourceDb,a,id);
    const referenceAtOverride: number | null = null;
    let kind = '', values: unknown[] = [];
    if (id === "open-work-orders" || id === "blocked-maintenance") {
        kind = id === "open-work-orders"
            ? source.args.length === 3
                ? breakdown === "branch" ? MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_ENFORCED_BRANCH
                    : breakdown === "department" ? MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_ENFORCED_DEPARTMENT
                        : MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_ENFORCED_DEFAULT
                : source.args.length === 0
                    ? breakdown === "branch" ? MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_OPEN_BRANCH
                        : breakdown === "department" ? MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_OPEN_DEPARTMENT
                            : MAINTENANCE_RD_EXEC_METRIC_OPEN_WORK_ORDERS_OPEN_DEFAULT
                    : ''
            : source.args.length === 3
                ? breakdown === "branch" ? MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_ENFORCED_BRANCH
                    : breakdown === "department" ? MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_ENFORCED_DEPARTMENT
                        : MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_ENFORCED_DEFAULT
                : source.args.length === 0
                    ? breakdown === "branch" ? MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_OPEN_BRANCH
                        : breakdown === "department" ? MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_OPEN_DEPARTMENT
                            : MAINTENANCE_RD_EXEC_METRIC_BLOCKED_MAINTENANCE_OPEN_DEFAULT
                    : '';
        values = [...source.args,...scopeArgs];
    }
    if (id === "asset-downtime") {
        const from = Date.parse(`${f.from}T00:00:00.000Z`), to = Date.parse(f.to) + 86400000;
        kind = source.args.length === 3
            ? breakdown === "asset" ? MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_ASSET
                : breakdown === "branch" ? MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_BRANCH
                    : breakdown === "department" ? MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_DEPARTMENT
                        : MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_ENFORCED_DEFAULT
            : source.args.length === 0
                ? breakdown === "asset" ? MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_ASSET
                    : breakdown === "branch" ? MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_BRANCH
                        : breakdown === "department" ? MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_DEPARTMENT
                            : MAINTENANCE_RD_EXEC_METRIC_ASSET_DOWNTIME_OPEN_DEFAULT
                : '';
        values = [from, to,...source.args, ...scopeArgs, to, from];
    }
    const planned = await nativeMaintenancePlan(kind, values, a);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await assetMetricSource(sourceDb,a,id);return readMetricSources(a, id, "maintenance", kind, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
