import {learningMetricSource} from "@erpx/learning-server/adapters/metric-purchases";
import {metricLabelProjection} from "./learning-read-sql";
import {learningTalentSnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/learning-talent-snapshot-sources';
const organizationSources=organizationSnapshotSources();
/* r6 read-tail family: the branch and department org-node labels share byte-identical
 * framing and differ only by the scope field and fallback text. One parameterized
 * source replaces the two inlined statements; r3/r4/r5 helpers, every lock
 * statement and all other read families stay untouched. */
const orgNodeLabel = (field: string, fallback: string) => `COALESCE((SELECT n.display_name ${organizationSources.learning_adapters_executive_metric_projections_organization_nodes_n_from} WHERE n.id=a.${field}_id AND n.company_id=a.company_id),'${fallback}')`;
const branchLabel = orgNodeLabel('branch', 'Branch');
const departmentLabel = orgNodeLabel('department', 'Unassigned');
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativeLearningPlan, type LearningPlanValue, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_MONTH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_TITLE } from "./native-learning-plan";
/** Census dispatch for the native executive metric reads: the source-mode arm
 * is the purchased-source args arm (open returns no args, enforced returns
 * assignment/user/role), the enforced scheduled render is recomputed through
 * the same public predicate the source builder uses — its fixed TRUE render
 * selects the non-production enforced kinds and its fixed FALSE render
 * selects the production enforced kinds — and any other scheduled render
 * (rollout EXISTS or engineering-attestation dynamic forms) returns null so
 * the retained statement below runs verbatim. Metric ids outside the source
 * capability map already threw in `learningMetricSource`, and any other
 * source args shape is unreachable, so both plan kind '' and fail closed. */
function execMetricKind(id: MetricId, breakdown: Breakdown, argsLength: number): string | null {
    if (argsLength !== 0 && argsLength !== 3) return '';
    const enforced = argsLength === 3;
    const scheduled = enforced ? scheduledFeaturePredicate('learning_metric_owned.company_id', 'learning') : null;
    if (enforced && scheduled !== 'TRUE' && scheduled !== 'FALSE') return null;
    const sel = (open: string, enf: string, prod: string) => enforced ? (scheduled === 'FALSE' ? prod : enf) : open;
    if (id === "learning-completions") {
        return breakdown === "branch" ? sel(LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_BRANCH)
            : breakdown === "department" ? sel(LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_DEPARTMENT)
                : sel(LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_MONTH);
    }
    if (id === "overdue-required-learning") {
        return breakdown === "status" ? sel(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_STATUS)
            : breakdown === "branch" ? sel(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_BRANCH)
                : breakdown === "department" ? sel(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_DEPARTMENT)
                    : sel(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_TITLE);
    }
    return '';
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopedAlias = (alias: string) => `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    const source=await learningMetricSource(sourceDb,a,id);
    const referenceAtOverride: number | null = null;
    const kind = execMetricKind(id, breakdown, source.args.length);
    if (kind === null) {
        let sql = '', values: unknown[] = [];
        if (id === "learning-completions") {
            const label = breakdown === "branch" ? branchLabel
                : breakdown === "department" ? departmentLabel
                    : "to_char(to_timestamp(e.created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM')";
            sql = metricLabelProjection(label, `learning_assignment_events e JOIN (${source.sql}) a ON a.id=e.assignment_id JOIN learning_courses c ON c.id=a.course_id AND c.company_id=a.company_id WHERE ${scopedAlias("a")} AND e.action='complete' AND e.status='completed' AND e.created_at>=? AND e.created_at<?`);
            values = [...scopeArgs, Date.parse(f.from), Date.parse(f.to) + 86400000];
        }
        if (id === "overdue-required-learning") {
            const label = breakdown === "status" ? "a.status"
                : breakdown === "branch" ? branchLabel
                    : breakdown === "department" ? departmentLabel
                        : "c.title";
            sql = metricLabelProjection(label, `(${source.sql}) a JOIN learning_courses c ON c.id=a.course_id AND c.company_id=a.company_id WHERE ${scopedAlias("a")} AND c.required_for IS NOT NULL AND a.due_date<to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD') AND a.status IN ('assigned','in_progress')`);
            values = scopeArgs;
        }
        values=[...source.args,...values];
        const raw = (await sourceDb.prepare(sql).bind(...values).all<RawMetricRow>()).results;
        return { raw, referenceAtOverride, source: async (group, reported) => {await learningMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, sql, values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
    }
    const values: LearningPlanValue[] = id === "learning-completions"
        ? [...(source.args as LearningPlanValue[]), ...scopeArgs, Date.parse(f.from), Date.parse(f.to) + 86400000]
        : [...(source.args as LearningPlanValue[]), ...scopeArgs];
    const planned = nativeLearningPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await learningMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
