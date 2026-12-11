import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { requirePmsMetricPurchase } from "@erpx/pms-server/adapters/metric-purchases";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativePmsReadAll, PMS_RD_EXEC_METRIC_HOTEL_ADR, PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE, PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS, PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY, PMS_RD_EXEC_METRIC_HOTEL_REVPAR, PMS_RD_EXEC_METRIC_HOTEL_ROOMS } from "./native-pms-read";
export function executiveMetricValues(a: WorkContext, id: MetricId, f: Filters): unknown[] {
    if (id === "hotel-rooms") return [a.companyId, a.branchId, a.branchId];
    if (id === "hotel-occupancy") return [a.companyId, a.branchId, a.branchId, f.from, f.to];
    if (id === "hotel-adr" || id === "hotel-revpar") return [a.companyId, a.branchId, a.branchId, f.currency, f.from, f.to, f.from, f.to];
    if (id === "hotel-guest-account-balance") return [a.companyId, a.branchId, a.branchId, f.currency];
    if (id === "hotel-night-audit-blockers") return [a.companyId, a.branchId, a.branchId, f.from, f.to];
    return [];
}

export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    await requirePmsMetricPurchase(sourceDb, a, id);
    const spec = specs[id];
    const referenceAtOverride: number | null = null;
    const values = executiveMetricValues(a, id, f);
    const kind = id === "hotel-rooms" ? PMS_RD_EXEC_METRIC_HOTEL_ROOMS
        : id === "hotel-occupancy" ? PMS_RD_EXEC_METRIC_HOTEL_OCCUPANCY
            : id === "hotel-adr" ? PMS_RD_EXEC_METRIC_HOTEL_ADR
                : id === "hotel-revpar" ? PMS_RD_EXEC_METRIC_HOTEL_REVPAR
                    : id === "hotel-guest-account-balance" ? PMS_RD_EXEC_METRIC_HOTEL_GUEST_ACCOUNT_BALANCE
                        : PMS_RD_EXEC_METRIC_HOTEL_NIGHT_AUDIT_BLOCKERS;
    const planValues = id === "hotel-rooms" ? values : [breakdown, ...values];
    const raw = (await nativePmsReadAll<RawMetricRow>(kind, planValues, sourceDb)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => { await requirePmsMetricPurchase(sourceDb, a, id); return readMetricSources(a, id, "pms", kind, values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported); }, watermarks: async () => [] };
}
