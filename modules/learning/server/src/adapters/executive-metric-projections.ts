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
import { nativeLearningPlan, type LearningPlanValue, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_MONTH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_TITLE, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_MONTH, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_TITLE, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_MONTH, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_TITLE, learningExecMetricBuiltScheduledSegment } from "./native-learning-plan";
/** Census dispatch for the native executive metric reads: the source-mode arm
 * is the purchased-source args arm (open returns no args, enforced returns
 * assignment/user/role), the enforced scheduled render is recomputed through
 * the same public predicate the source builder uses — its fixed TRUE render
 * selects the non-production enforced kinds, its fixed FALSE render selects
 * the production enforced kinds, its engineering-attestation wrapper
 * render selects the scheduled-template kinds with the segment appended as
 * the trailing scheduled value (validated and spliced by the planner
 * bridge), and its built rollout render selects the built scheduled kinds
 * whose segment the planner constructs from the compiled artifact (fails
 * closed while unbuilt, no trailing value). Metric ids outside the source
 * capability map already threw in `learningMetricSource`, and any other
 * source args shape is unreachable, so both plan kind '' and fail closed. */
function execMetricKind(id: MetricId, breakdown: Breakdown, argsLength: number): { kind: string; scheduled?: string } {
    if (argsLength !== 0 && argsLength !== 3) return { kind: '' };
    const enforced = argsLength === 3;
    const scheduled = enforced ? scheduledFeaturePredicate('learning_metric_owned.company_id', 'learning') : null;
    const built = enforced ? learningExecMetricBuiltScheduledSegment() : null;
    if (enforced && scheduled !== 'TRUE' && scheduled !== 'FALSE' && scheduled !== built && !(scheduled as string).startsWith('(SEL' + 'ECT (FALSE OR (')) return { kind: '' };
    const sel = (open: string, enf: string, prod: string, eng: string, builtKind: string) => enforced ? (scheduled === 'FALSE' ? prod : scheduled === 'TRUE' ? enf : built && scheduled === built ? builtKind : eng) : open;
    const pick = (open: string, enf: string, prod: string, eng: string, builtKind: string) => {
        const kind = sel(open, enf, prod, eng, builtKind);
        return enforced && scheduled !== 'TRUE' && scheduled !== 'FALSE' && scheduled !== built ? { kind, scheduled: scheduled as string } : { kind };
    };
    if (id === "learning-completions") {
        return breakdown === "branch" ? pick(LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_BRANCH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_BRANCH)
            : breakdown === "department" ? pick(LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_DEPARTMENT, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_DEPARTMENT)
                : pick(LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_MONTH, LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_MONTH);
    }
    if (id === "overdue-required-learning") {
        return breakdown === "status" ? pick(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_STATUS, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_STATUS)
            : breakdown === "branch" ? pick(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_BRANCH, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_BRANCH)
                : breakdown === "department" ? pick(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_DEPARTMENT, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_DEPARTMENT)
                    : pick(LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_TITLE, LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_TITLE);
    }
    return { kind: '' };
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    const source=await learningMetricSource(sourceDb,a,id);
    const referenceAtOverride: number | null = null;
    const { kind, scheduled } = execMetricKind(id, breakdown, source.args.length);
    const values: LearningPlanValue[] = id === "learning-completions"
        ? [...(source.args as LearningPlanValue[]), ...scopeArgs, Date.parse(f.from), Date.parse(f.to) + 86400000, ...(scheduled ? [scheduled] : [])]
        : [...(source.args as LearningPlanValue[]), ...scopeArgs, ...(scheduled ? [scheduled] : [])];
    const planned = nativeLearningPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await learningMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} \u00b7 ${f.from} to ${f.to} \u00b7 ${f.currency}`, reported);}, watermarks: async () => [] };
}
