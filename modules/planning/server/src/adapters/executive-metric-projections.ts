import {requireManufacturingPurchasedRead} from "@erpx/manufacturing-server/public/purchases";
import {manufacturingPackageEnforcementMode} from "@erpx/commercial-server/public/purchase-command-boundary";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativePlanningPlan } from "./native-lane-36/client";
import {
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_BRANCH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_MONTH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_STATUS,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_BRANCH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_MONTH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_STATUS,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_BRANCH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_MONTH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_STATUS,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_BRANCH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_MONTH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_STATUS,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_BRANCH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_MONTH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_STATUS,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_BRANCH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_MONTH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_STATUS,
} from "./native-planning-read";
/** Census dispatch for the native executive metric reads: breakdown collapses
 * to status/branch/month exactly as the retired label branches did, and the
 * enforced arm is the manufacturing package mode after the purchased-read
 * gate (the RD enforced binds are the four scope binds [department,
 * assignment, user, role]; the open arm has none). Ids outside the three
 * Planning metrics fail closed; the composition only routes those three ids here. */
function execMetricKind(id: MetricId, breakdown: Breakdown, enforced: boolean): string | null {
    const shape = breakdown === "status" ? "STATUS" : breakdown === "branch" ? "BRANCH" : "MONTH";
    if (id === "planning-shortage-scenarios") return enforced
        ? shape === "STATUS" ? PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_STATUS : shape === "BRANCH" ? PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_BRANCH : PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_MONTH
        : shape === "STATUS" ? PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_STATUS : shape === "BRANCH" ? PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_BRANCH : PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_MONTH;
    if (id === "proposed-planning-recommendations") return enforced
        ? shape === "STATUS" ? PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_STATUS : shape === "BRANCH" ? PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_BRANCH : PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_MONTH
        : shape === "STATUS" ? PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_STATUS : shape === "BRANCH" ? PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_BRANCH : PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_MONTH;
    if (id === "capacity-feasible-recommendations") return enforced
        ? shape === "STATUS" ? PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_STATUS : shape === "BRANCH" ? PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_BRANCH : PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_MONTH
        : shape === "STATUS" ? PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_STATUS : shape === "BRANCH" ? PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_BRANCH : PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_MONTH;
    return null;
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    await requireManufacturingPurchasedRead(sourceDb,a,{module:"planning",capabilities:["planning.basic"]});
    const enforced = await manufacturingPackageEnforcementMode() === "enforced";
    const spec = specs[id];
    const kind = execMetricKind(id, breakdown, enforced);
    if (!kind) throw new ApiError(422, 'PLANNING_READ_PLAN_INVALID', 'Review the Planning owner read plan.');
    const values: unknown[] = [...(enforced ? [a.departmentId, a.assignmentId, a.userId, a.role] : []), a.companyId, a.branchId, a.branchId, f.from, f.to];
    const plan = await nativePlanningPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, plan)).results;
    return { raw, referenceAtOverride: null, source: async (group, reported) => {await requireManufacturingPurchasedRead(sourceDb,a,{module:"planning",capabilities:["planning.basic"]});return readMetricSources(a, id, "planning", kind, [...plan.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
