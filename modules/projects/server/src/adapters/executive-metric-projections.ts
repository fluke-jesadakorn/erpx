import {projectMetricSource} from "@erpx/projects-server/adapters/metric-purchases";
import {projectMemberScopeSql} from "@erpx/projects-server/adapters/project-read-projections";
import {projectActualHoursFrom,projectMilestoneOwnerJoin,projectMilestoneProjectJoin,projectPostedCostFrom} from "./executive-evidence-chains";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { projectDependencyBlockerCohort, projectMilestoneOverdueCohort } from '@erpx/platform-runtime-server/public/executive/project-milestone-access';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import { nativeProjectReadPlan, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_MONTH, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_OTHER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_OWNER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_AGE_BAND, PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED, PROJECTS_RD_EXEC_METRIC_PROJECTS_OPEN, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_MONTH, PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER_PROD, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH_PROD, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH_PROD, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND_PROD, PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED_ENG, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT_ENG, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT_ENG, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER_ENG, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER_ENG, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND_ENG, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT_ENG, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT_ENG, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT_ENG, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH_ENG, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT_ENG, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT_ENG, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH_ENG, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT_ENG } from './native-projects-read';
/** Byte-identical grouped metric projection shared by the dependency-blocker,
 * actual-hours and posted-cost executive metric reads. Only the closed label and
 * value expressions vary; the value/count aliases and bind order stay exact. */
const groupedMetricSelect = (label: string, value: string) => `SELECT min(${label}) label,${value} value,count(*)::text count_value`;
/** Census dispatch for the native grouped reads (see the Rust registry
 * blocks): breakdown collapses exactly as the branches below, the enforced
 * arm is the purchase-source args arm (exec-evidence precedent), the fixed
 * production `FALSE` scheduled render selects the `_PROD` enforced kinds,
 * and any other (engineering) scheduled render selects the `_ENG` template
 * with the exact predicate string returned for the trailing wire value;
 * the native planner strictly validates it and rejects drift. */
function execMetricKind(id: MetricId, breakdown: Breakdown, enforced: boolean) {
    const scheduled = enforced ? scheduledFeaturePredicate('project_metric_owned.company_id', 'projects') : null;
    const sel = (open: string, enf: string, prod: string, eng: string) => enforced
        ? (scheduled === 'FALSE' ? { kind: prod, scheduled: null } : scheduled === 'TRUE' ? { kind: enf, scheduled: null } : { kind: eng, scheduled })
        : { kind: open, scheduled: null };
    if (id === 'projects') return sel(PROJECTS_RD_EXEC_METRIC_PROJECTS_OPEN, PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED, PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED_PROD, PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED_ENG);
    if (id === 'overdue-project-milestones') {
        const shape = breakdown === 'project' ? 'PROJECT' : breakdown === 'owner' ? 'OWNER' : breakdown === 'age-band' ? 'AGE_BAND' : breakdown === 'default' ? 'DEFAULT' : 'OTHER';
        const kinds = {
            PROJECT: [PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT_ENG],
            OWNER: [PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_OWNER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER_ENG],
            AGE_BAND: [PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_AGE_BAND, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND_ENG],
            DEFAULT: [PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT_ENG],
            OTHER: [PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_OTHER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER_PROD, PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER_ENG],
        } as const;
        const [open, enf, prod, eng] = kinds[shape];
        return sel(open, enf, prod, eng);
    }
    if (id === 'project-dependency-blockers') return breakdown === 'project'
        ? sel(PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT_ENG)
        : sel(PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT_ENG);
    if (id === 'project-actual-hours') return breakdown === 'month'
        ? sel(PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_MONTH, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH_PROD, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH_ENG)
        : breakdown === 'project'
            ? sel(PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT_ENG)
            : sel(PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT_ENG);
    if (id === 'project-posted-cost') return breakdown === 'month'
        ? sel(PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_MONTH, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH_PROD, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH_ENG)
        : breakdown === 'project'
            ? sel(PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_PROJECT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT_PROD, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT_ENG)
            : sel(PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_DEFAULT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT_PROD, PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT_ENG);
    return null;
}
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id], scopedAlias = (alias: string) => `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    const projectSource=await projectMetricSource(sourceDb,a,id);
    let sql = '', values: unknown[] = [], referenceAtOverride: number | null = null;
    if (id === "projects") {
        sql = `SELECT to_char(to_timestamp(p.created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') label,count(*)::text value FROM (${projectSource.sql}) p WHERE ${scopedAlias("p")} AND ${projectMemberScopeSql} AND p.created_at>=? AND p.created_at<? GROUP BY 1 ORDER BY 1`;
        values = [...scopeArgs, a.userId, a.userId, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    if (id === "overdue-project-milestones") {
        referenceAtOverride = Date.now();
        const ageBand = `CASE WHEN ${referenceAtOverride}-m.due_at<604800000 THEN '0-7 days' WHEN ${referenceAtOverride}-m.due_at<2592000000 THEN '8-30 days' ELSE 'Over 30 days' END`;
        const label = breakdown === "project" ? "p.title"
            : breakdown === "owner" ? "COALESCE(h.legal_name,m.owner_user_id)"
                : breakdown === "age-band" ? ageBand : "'Overdue project milestones'";
        const group = breakdown === "project" ? "p.id"
            : breakdown === "owner" ? "m.owner_user_id"
                : breakdown === "age-band" ? ageBand : "1";
        const cohort = projectMilestoneOverdueCohort(a, f, referenceAtOverride);
        const grouped = breakdown === "default" ? "" : `GROUP BY ${group}`;
        sql = `SELECT min(${label}) label,count(*)::text value FROM staff_project_milestones m
      ${projectMilestoneProjectJoin(projectSource.sql)}
      ${projectMilestoneOwnerJoin()}
      WHERE ${cohort.sql} ${grouped} ORDER BY 1 LIMIT 101`;
        values = cohort.values;
    }
    if (id === "project-dependency-blockers") {
        const label = breakdown === "project" ? "p.title" : "'Blocked project dependencies'";
        const cohort = projectDependencyBlockerCohort(a, f);
        const grouping = breakdown === "project" ? "GROUP BY p.id" : "";
        sql = `${groupedMetricSelect(label,'count(*)::text')}
      FROM staff_project_milestones m JOIN (${projectSource.sql}) p ON p.id=m.project_id AND p.company_id=m.company_id
      WHERE ${cohort.sql} ${grouping} ORDER BY 1 LIMIT 101`;
        values = cohort.values;
    }
    if (id === "project-actual-hours") {
        const label = breakdown === "month" ? "substring(l.work_date::text,1,7)"
            : breakdown === "project" ? "p.title" : "'Tracked project hours'";
        const group = breakdown === "month" ? "substring(l.work_date::text,1,7)"
            : breakdown === "project" ? "p.id" : null;
        const grouping = group ? `GROUP BY ${group}` : "";
        sql = `${groupedMetricSelect(label,'(sum(l.minutes::numeric)*60000)::text')}
      ${projectActualHoursFrom(projectSource.sql)}
      WHERE p.company_id=? AND (?::text IS NULL OR p.branch_id=?) AND (?::text IS NULL OR p.department_id=?)
        AND ${projectMemberScopeSql}
        AND l.state='approved' AND l.work_date BETWEEN ? AND ?
      ${grouping} ORDER BY 1 LIMIT 101`;
        values = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.userId, a.userId, f.from, f.to];
    }
    if (id === "project-posted-cost") {
        const label = breakdown === "month" ? "substring(j.entry_date::text,1,7)"
            : breakdown === "project" ? "p.title" : "'Posted project cost'";
        const group = breakdown === "month" ? "substring(j.entry_date::text,1,7)"
            : breakdown === "project" ? "p.id" : null;
        const grouping = group ? `GROUP BY ${group}` : "";
        sql = `${groupedMetricSelect(label,'sum(a.amount_minor::numeric)::text')}
      ${projectPostedCostFrom(projectSource.sql)}
      WHERE p.company_id=? AND (?::text IS NULL OR p.branch_id=?) AND (?::text IS NULL OR p.department_id=?)
        AND ${projectMemberScopeSql}
        AND a.state='approved' AND j.status='posted' AND ac.category IN ('expense','other_expense')
        AND j.currency=? AND j.entry_date BETWEEN ? AND ?
      ${grouping} ORDER BY 1 LIMIT 101`;
        values = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.userId, a.userId, f.currency, f.from, f.to];
    }
    values=[...projectSource.args,...values];
    const dispatch=execMetricKind(id,breakdown,projectSource.args.length>0);
    const ageBand=dispatch!==null&&id==='overdue-project-milestones'&&breakdown==='age-band';
    // Age-band binds interleave the one captured now around the prefixed
    // values (label slots, then group slots). Its source() closure keeps the
    // literal statement: the derived query cuts the GROUP BY arm, so its
    // binds stay aligned only against the non-parameterized form.
    const planValues=ageBand?[referenceAtOverride,referenceAtOverride,...values,referenceAtOverride,referenceAtOverride]:values;
    const planned=dispatch?await nativeProjectReadPlan(dispatch.kind,dispatch.scheduled?[...planValues,dispatch.scheduled]:planValues):null;
    if(!planned)throw new ApiError(503,'PROJECTS_NATIVE_READ_UNAVAILABLE','The native Projects read service is unavailable.');
    const raw=(await executeNativeAll<RawMetricRow>(sourceDb,planned)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await projectMetricSource(sourceDb,a,id);return readMetricSources(sourceDb, id, planned&&!ageBand?planned.sql:sql, planned&&!ageBand?[...planned.values]:values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
