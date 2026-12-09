import {talentMetricSource} from "@erpx/talent-server/adapters/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { nativeTalentPlan, TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_ENFORCED_BRANCH, TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_ENFORCED_DEFAULT, TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_ENFORCED_DEPARTMENT, TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_OPEN_BRANCH, TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_OPEN_DEFAULT, TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_OPEN_DEPARTMENT, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_BRANCH, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_DEFAULT, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_DEPARTMENT, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_STATUS, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_BRANCH, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_DEFAULT, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_DEPARTMENT, TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_STATUS } from "./native-talent-read";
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
            ? breakdown === "status" ? TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_STATUS
                : breakdown === "branch" ? TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_BRANCH
                    : breakdown === "department" ? TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_DEPARTMENT
                        : TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_ENFORCED_DEFAULT
            : source.args.length === 0
                ? breakdown === "status" ? TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_STATUS
                    : breakdown === "branch" ? TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_BRANCH
                        : breakdown === "department" ? TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_DEPARTMENT
                            : TALENT_RD_EXEC_METRIC_OPEN_REQUISITIONS_OPEN_DEFAULT
                : '';
        values = [...source.args, ...scopeArgs];
    }
    if (id === "application-stage-counts") {
        kind = source.args.length === 6
            ? breakdown === "branch" ? TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_ENFORCED_BRANCH
                : breakdown === "department" ? TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_ENFORCED_DEPARTMENT
                    : TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_ENFORCED_DEFAULT
            : source.args.length === 0
                ? breakdown === "branch" ? TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_OPEN_BRANCH
                    : breakdown === "department" ? TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_OPEN_DEPARTMENT
                        : TALENT_RD_EXEC_METRIC_APPLICATION_STAGE_COUNTS_OPEN_DEFAULT
                : '';
        values = [...source.args, ...scopeArgs, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    const planned = await nativeTalentPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await talentMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
