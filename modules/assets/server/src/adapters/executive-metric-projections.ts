import {assetMetricSource} from "@erpx/assets-server/adapters/metric-purchases";
import { finalRootOwnerProjectionSources as organizationProjectionSources } from "@erpx/organization-server/public/final-root-owner-projection-sources";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import {assetProjectionFromSql} from "./asset-scope-tuple";
import {nativeAssetsPlan, type NativeAssetsReadScope, ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_BRANCH, ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEFAULT, ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEPARTMENT, ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_BRANCH, ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEFAULT, ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEPARTMENT, ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_BRANCH, ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_DEFAULT, ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_RETIRED, ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_BRANCH, ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_DEFAULT, ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_RETIRED} from "./native-assets-read";
/** Owner-local fixed label projections shared by the Assets executive breakdowns.
 * Branch and department labels generate one parameterized org-node lookup literal
 * so the TS read tail carries no duplicate statement. */
export const assetNodeDisplayNameLabel = (column: "branch_id" | "department_id", fallback: string) =>
    `COALESCE((${assetProjectionFromSql("n.display_name",` (${organizationProjectionSources.organization_nodes}) n`,` WHERE n.id=a.${column} AND n.company_id=a.company_id`)}),'${fallback}')`;
/** Canonical owner-local fixed aggregate prefix for Assets executive breakdowns.
 * The in-service and retirement projections share this one literal so the TS
 * read tail carries no duplicate statement. Callers pass only an owner-owned
 * label expression; no SQL or relation name is accepted from a request. */
export const assetMetricBreakdownProjectionSql = (label: string) =>
    assetProjectionFromSql(`${label} label,count(*)::text value`,"");
export const assetBranchDisplayNameLabel = assetNodeDisplayNameLabel("branch_id", "Company-wide");
/** Native executive metric projection. The owner registry resolves each closed
 * (metric, source-mode, collapsed-breakdown) kind to the exact statement the
 * retired TypeScript composition rendered; this module composes no SQL. The
 * retirements dispatch collapses every Breakdown value except branch and
 * month/default onto the retired-assets label, so an unhandled metric or
 * source shape plans kind '' and fails closed in the bridge. The retained
 * `assetMetricSource` authority gate still runs first, so unsupported ids and
 * unavailable history keep their exact errors. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    const source=await assetMetricSource(sourceDb,a,id);
    const referenceAtOverride: number | null = null;
    let kind = '';
    if (id === "active-assets" || id === "asset-condition-location") {
        kind = source.args.length === 3
            ? breakdown === "branch" ? ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_BRANCH
                : breakdown === "department" ? ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEPARTMENT
                    : ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEFAULT
            : source.args.length === 0
                ? breakdown === "branch" ? ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_BRANCH
                    : breakdown === "department" ? ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEPARTMENT
                        : ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEFAULT
                : '';
    }
    if (id === "asset-retirements") {
        kind = source.args.length === 3
            ? breakdown === "branch" ? ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_BRANCH
                : breakdown === "month" || breakdown === "default" ? ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_DEFAULT
                    : ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_RETIRED
            : source.args.length === 0
                ? breakdown === "branch" ? ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_BRANCH
                    : breakdown === "month" || breakdown === "default" ? ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_DEFAULT
                        : ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_RETIRED
                : '';
    }
    const scope: NativeAssetsReadScope = {
        companyId: a.companyId,
        branchId: a.branchId,
        departmentId: a.departmentId,
        ...(source.args.length === 3 ? { assignmentId: a.assignmentId, userId: a.userId, role: a.role } : {}),
        ...(id === "asset-retirements" ? { fromMs: Date.parse(f.from), toMs: Date.parse(f.to) + 86400000 } : {}),
    };
    const planned = await nativeAssetsPlan(kind, scope);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await assetMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
