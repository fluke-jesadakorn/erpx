import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { nativeQualityReadSql, RD_EXEC_METRIC_INSPECTION_PASS_RATE_BRANCH, RD_EXEC_METRIC_INSPECTION_PASS_RATE_DEFAULT, RD_EXEC_METRIC_INSPECTION_PASS_RATE_MONTH, RD_EXEC_METRIC_QUALITY_HOLDS_BRANCH, RD_EXEC_METRIC_QUALITY_HOLDS_DEFAULT, RD_EXEC_METRIC_QUALITY_HOLDS_MONTH, RD_EXEC_METRIC_QUALITY_RELEASES_BRANCH, RD_EXEC_METRIC_QUALITY_RELEASES_MONTH, RD_EXEC_METRIC_QUALITY_RELEASES_RELEASED, RD_EXEC_METRIC_QUALITY_RELEASES_STATUS } from "./native-quality-read";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "quality-holds" || id === "quality-releases") {
        const releases = id === "quality-releases";
        kind = breakdown === "branch" ? releases ? RD_EXEC_METRIC_QUALITY_RELEASES_BRANCH : RD_EXEC_METRIC_QUALITY_HOLDS_BRANCH
            : breakdown === "month" || releases && breakdown === "default" ? releases ? RD_EXEC_METRIC_QUALITY_RELEASES_MONTH : RD_EXEC_METRIC_QUALITY_HOLDS_MONTH
                : breakdown === "status" ? releases ? RD_EXEC_METRIC_QUALITY_RELEASES_STATUS : RD_EXEC_METRIC_QUALITY_HOLDS_DEFAULT
                    : releases ? RD_EXEC_METRIC_QUALITY_RELEASES_RELEASED : RD_EXEC_METRIC_QUALITY_HOLDS_DEFAULT;
        values = releases
            ? [a.companyId, a.branchId, a.branchId, Date.parse(f.from), Date.parse(f.to) + 86400000]
            : [a.companyId, a.branchId, a.branchId];
    }
    if (id === "inspection-pass-rate") {
        kind = breakdown === "month" ? RD_EXEC_METRIC_INSPECTION_PASS_RATE_MONTH
            : breakdown === "branch" ? RD_EXEC_METRIC_INSPECTION_PASS_RATE_BRANCH
                : RD_EXEC_METRIC_INSPECTION_PASS_RATE_DEFAULT;
        values = [a.companyId, a.branchId, a.branchId, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    const planned = await nativeQualityReadSql(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
