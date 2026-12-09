import {marketingMetricSource} from "@erpx/marketing-server/adapters/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativeMarketingPlan, type NativeMarketingReadScope, MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_BRANCH, MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_DEPARTMENT, MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_MONTH, MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_STATUS, MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_BRANCH, MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_DEPARTMENT, MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_MONTH, MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_STATUS, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_BRANCH, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_DEPARTMENT, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_MONTH, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_STATUS, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_BRANCH, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_DEPARTMENT, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_MONTH, MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_STATUS } from "./native-marketing-read";
/** Native executive metric projection. The owner registry resolves each closed
 * (metric, source-mode, collapsed-breakdown) kind to the exact statement the
 * retired TypeScript composition rendered; this module composes no SQL. The
 * breakdown dispatch collapses every Breakdown value except the named labels
 * onto the candidate status label and the engagement month label, so an
 * unhandled metric or source shape plans kind '' and fails closed in the
 * bridge. The retained `marketingMetricSource` authority gate still runs
 * first, so unsupported ids and unavailable history keep their exact errors. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    const purchased = await marketingMetricSource(sourceDb, a, id);
    const referenceAtOverride: number | null = null;
    let kind = '';
    if (id === "marketing-lead-candidates") {
        kind = purchased.args.length === 4
            ? breakdown === "month" ? MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_MONTH
                : breakdown === "branch" ? MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_BRANCH
                    : breakdown === "department" ? MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_DEPARTMENT
                        : MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_STATUS
            : purchased.args.length === 0
                ? breakdown === "month" ? MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_MONTH
                    : breakdown === "branch" ? MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_BRANCH
                        : breakdown === "department" ? MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_DEPARTMENT
                            : MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_STATUS
                : '';
    }
    if (id === "marketing-engagement-events") {
        kind = purchased.args.length === 4
            ? breakdown === "status" ? MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_STATUS
                : breakdown === "branch" ? MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_BRANCH
                    : breakdown === "department" ? MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_DEPARTMENT
                        : MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_MONTH
            : purchased.args.length === 0
                ? breakdown === "status" ? MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_STATUS
                    : breakdown === "branch" ? MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_BRANCH
                        : breakdown === "department" ? MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_DEPARTMENT
                            : MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_MONTH
                : '';
    }
    const scope: NativeMarketingReadScope = {
        companyId: a.companyId,
        branchId: a.branchId,
        departmentId: a.departmentId,
        ...(purchased.args.length === 4 ? { assignmentId: a.assignmentId, userId: a.userId, role: a.role } : {}),
        ...(id === "marketing-engagement-events" ? { fromMs: Date.parse(f.from), toMs: Date.parse(f.to) + 86400000 } : {}),
    };
    const planned = await nativeMarketingPlan(kind, scope);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await marketingMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
