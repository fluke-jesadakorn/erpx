import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { planBrandRead } from "./native-brand-read-ports";
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    const updates = id === "brand-profile-updates";
    // Kind literals mirror the Rust owner allow-list (native_read_sql.rs
    // RD_METRIC_*); no TypeScript discriminator is exported for them.
    const kind = updates
        ? (breakdown === "branch" ? "brand_rd_metric_updates_branch" : "brand_rd_metric_updates_month")
        : (breakdown === "branch" ? "brand_rd_metric_profiles_branch" : "brand_rd_metric_profiles_label");
    const values: unknown[] = [a.companyId, a.branchId, a.branchId, ...(updates ? [Date.parse(f.from), Date.parse(f.to) + 86400000] : [])];
    const plan = await planBrandRead(kind, values, a);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, plan)).results;
    return { raw, referenceAtOverride: null, source: (group, reported) => readMetricSources(sourceDb, id, plan.sql, plan.values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
