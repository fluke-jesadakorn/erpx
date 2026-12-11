import {talentMetricSource} from "@erpx/talent-server/adapters/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import {nativeTalentPlan} from "./native-talent-read";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    const source = await talentMetricSource(sourceDb, a, id);
    const referenceAtOverride: number | null = null;
    let kind = '', values: unknown[] = [];
    if (id === "open-requisitions") {
        kind = source.args.length === 6
            ? breakdown === "status" ? 'talent_rd_exec_metric_open_requisitions_enforced_status'
                : breakdown === "branch" ? 'talent_rd_exec_metric_open_requisitions_enforced_branch'
                    : breakdown === "department" ? 'talent_rd_exec_metric_open_requisitions_enforced_department'
                        : 'talent_rd_exec_metric_open_requisitions_enforced_default'
            : source.args.length === 0
                ? breakdown === "status" ? 'talent_rd_exec_metric_open_requisitions_open_status'
                    : breakdown === "branch" ? 'talent_rd_exec_metric_open_requisitions_open_branch'
                        : breakdown === "department" ? 'talent_rd_exec_metric_open_requisitions_open_department'
                            : 'talent_rd_exec_metric_open_requisitions_open_default'
                : '';
        values = [...source.args, ...scopeArgs];
    }
    if (id === "application-stage-counts") {
        kind = source.args.length === 6
            ? breakdown === "branch" ? 'talent_rd_exec_metric_application_stage_counts_enforced_branch'
                : breakdown === "department" ? 'talent_rd_exec_metric_application_stage_counts_enforced_department'
                    : 'talent_rd_exec_metric_application_stage_counts_enforced_default'
            : source.args.length === 0
                ? breakdown === "branch" ? 'talent_rd_exec_metric_application_stage_counts_open_branch'
                    : breakdown === "department" ? 'talent_rd_exec_metric_application_stage_counts_open_department'
                        : 'talent_rd_exec_metric_application_stage_counts_open_default'
                : '';
        values = [...source.args, ...scopeArgs, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    const planned = await nativeTalentPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await talentMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
