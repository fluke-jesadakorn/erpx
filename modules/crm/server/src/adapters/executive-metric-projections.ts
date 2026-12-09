import {crmMetricSource} from "@erpx/crm-server/adapters/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import {nativeCrmReadPlan,CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE,CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_MONTH,CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_BRANCH,CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED,CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED_MONTH,CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED_BRANCH,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_MONTH,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_STATUS,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_BRANCH,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_DEPARTMENT,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_MONTH,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_STATUS,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_BRANCH,CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_DEPARTMENT} from './native-crm-read';
/** Executive metric reads are native owner plans (16 census statements in
 * `native_read_analytics_sql.rs`: per metric, the legacy and enforced
 * purchased-source tiers crossed with the collapsed breakdown labels).
 * Dispatch is exact: the tier is the purchased source's bind count (0 =
 * legacy, non-zero = enforced scoped source) and the label follows the
 * retired ternary collapses (pipeline: branch/month, else stage;
 * overdue: status/branch/department/month, else the default label).
 * The planned SQL text and values are handed to `readMetricSources`
 * unchanged for the source drilldown, as the retired builder composed them. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    const purchased=await crmMetricSource(sourceDb,a,id);
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "opportunity-pipeline") {
        kind = purchased.args.length === 0
            ? breakdown === "branch" ? CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_BRANCH
                : breakdown === "month" ? CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_MONTH : CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE
            : breakdown === "branch" ? CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED_BRANCH
                : breakdown === "month" ? CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED_MONTH : CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED;
        values = [...purchased.args,...scopeArgs, f.currency, f.from, f.to];
    }
    if (id === "overdue-followups") {
        kind = purchased.args.length === 0
            ? breakdown === "status" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_STATUS
                : breakdown === "branch" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_BRANCH
                    : breakdown === "department" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_DEPARTMENT
                        : breakdown === "month" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_MONTH : CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS
            : breakdown === "status" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_STATUS
                : breakdown === "branch" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_BRANCH
                    : breakdown === "department" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_DEPARTMENT
                        : breakdown === "month" ? CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_MONTH : CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED;
        values = [...purchased.args,...scopeArgs, f.from, f.to];
    }
    const planned = await nativeCrmReadPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await crmMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
