import { readMetricSources } from '@erpx/platform-runtime-server/adapters/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { nativeQualityReadSql } from "./native-quality-read";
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
        kind = breakdown === "branch" ? releases ? "quality_rd_exec_metric_quality_releases_branch" : "quality_rd_exec_metric_quality_holds_branch"
            : breakdown === "month" || releases && breakdown === "default" ? releases ? "quality_rd_exec_metric_quality_releases_month" : "quality_rd_exec_metric_quality_holds_month"
                : breakdown === "status" ? releases ? "quality_rd_exec_metric_quality_releases_status" : "quality_rd_exec_metric_quality_holds_default"
                    : releases ? "quality_rd_exec_metric_quality_releases_released" : "quality_rd_exec_metric_quality_holds_default";
        values = releases
            ? [a.companyId, a.branchId, a.branchId, Date.parse(f.from), Date.parse(f.to) + 86400000]
            : [a.companyId, a.branchId, a.branchId];
    }
    if (id === "inspection-pass-rate") {
        kind = breakdown === "month" ? "quality_rd_exec_metric_inspection_pass_rate_month"
            : breakdown === "branch" ? "quality_rd_exec_metric_inspection_pass_rate_branch"
                : "quality_rd_exec_metric_inspection_pass_rate_default";
        values = [a.companyId, a.branchId, a.branchId, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    const planned = await nativeQualityReadSql(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(a, id, "quality", kind, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
