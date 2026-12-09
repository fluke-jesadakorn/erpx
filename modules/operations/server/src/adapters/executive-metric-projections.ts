import {routineSourceReadScope} from "@erpx/operations-server/adapters/routine-source-read";
import {workTaskProjectionReadScope,workMetricHistoryAccess} from "@erpx/operations-server/adapters/record-purchases";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {executeNativeAll} from '@erpx/platform-runtime-server/public/native-plan';
import { finalRootOwnerProjectionSources as organizationProjectionSources } from "@erpx/organization-server/public/final-root-owner-projection-sources";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { nativeOperationsReadSql } from './native-operations-read';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { operationsMetrics, operationsTaskCohort, operationsTaskVisibility, type OperationsMetricId } from '@erpx/platform-runtime-server/public/executive/operations-access';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { operationsAliasSelectAll } from './operations-alias-select-all';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
/** Canonical branch/department org-node label projection, shared by the two
 * breakdown fragments so the COALESCE subquery cannot drift. Yields the exact
 * prior SQL; only the node column and fallback label vary per caller. */
const orgNodeLabel = (column: string, fallback: string) => `COALESCE((SELECT n.display_name FROM (${organizationProjectionSources.organization_nodes}) n WHERE n.id=t.${column} AND n.company_id=t.company_id),'${fallback}')`;
/** Canonical count projection shared by the three executive count readers.
 *  Label/table/where/separator/tail text is parameterized so each caller
 *  renders byte-identical SQL; bind arrays are unchanged. */
const countProjectionSql = (label: string, table: string, where: string, sep = ' ', tail = ' GROUP BY 1 ORDER BY 1') =>
  `SELECT ${label} label,count(*)::text value FROM ${table} t${sep}WHERE ${where}${tail}`;
/** Native executive-metric read kinds (22 census statements in
 * `native_operations_read_sql.rs`). Dispatch is exact: a kind is selected
 * only when the rendered TypeScript SQL would be byte-identical to the
 * registered statement — the purchase/routine scope fragment is the literal
 * `TRUE` with no binds, an assignment is selected (task-visibility shape),
 * and the label is not the time-varying age-band. Every other shape keeps
 * the retained TypeScript builder below. */
const OPERATIONS_RD_EXEC_METRIC_MY_TASKS = 'operations_rd_exec_metric_my_tasks';
const OPERATIONS_RD_EXEC_METRIC_ROUTINES = 'operations_rd_exec_metric_routines';
const EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_KINDS: Record<string, string> = {
    month_bscope: 'operations_rd_exec_metric_exception_resolution_time_month_bscope',
    month_dscope: 'operations_rd_exec_metric_exception_resolution_time_month_dscope',
    default_bscope: 'operations_rd_exec_metric_exception_resolution_time_default_bscope',
    default_dscope: 'operations_rd_exec_metric_exception_resolution_time_default_dscope',
};
const EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_KINDS: Record<string, string> = {
    status_bscope: 'operations_rd_exec_metric_open_operations_exceptions_status_bscope',
    status_dscope: 'operations_rd_exec_metric_open_operations_exceptions_status_dscope',
    branch_bscope: 'operations_rd_exec_metric_open_operations_exceptions_branch_bscope',
    branch_dscope: 'operations_rd_exec_metric_open_operations_exceptions_branch_dscope',
    department_bscope: 'operations_rd_exec_metric_open_operations_exceptions_department_bscope',
    department_dscope: 'operations_rd_exec_metric_open_operations_exceptions_department_dscope',
    default_bscope: 'operations_rd_exec_metric_open_operations_exceptions_default_bscope',
    default_dscope: 'operations_rd_exec_metric_open_operations_exceptions_default_dscope',
};
const EXEC_METRIC_OPERATIONS_ESCALATIONS_KINDS: Record<string, string> = {
    status_bscope: 'operations_rd_exec_metric_operations_escalations_status_bscope',
    status_dscope: 'operations_rd_exec_metric_operations_escalations_status_dscope',
    branch_bscope: 'operations_rd_exec_metric_operations_escalations_branch_bscope',
    branch_dscope: 'operations_rd_exec_metric_operations_escalations_branch_dscope',
    department_bscope: 'operations_rd_exec_metric_operations_escalations_department_bscope',
    department_dscope: 'operations_rd_exec_metric_operations_escalations_department_dscope',
    default_bscope: 'operations_rd_exec_metric_operations_escalations_default_bscope',
    default_dscope: 'operations_rd_exec_metric_operations_escalations_default_dscope',
};
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const access=await workMetricHistoryAccess(sourceDb,a);if(access[id as keyof typeof access]===false)throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','This Work metric requires its retained purchase and current original authority.');
    const purchase=await workTaskProjectionReadScope(sourceDb,a);
    const spec = specs[id], scopedAlias = (alias: string) => `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, scopeArgs = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    let sql = '', values: unknown[] = [], referenceAtOverride: number | null = null, kind = '';
    const purchaseTrue = purchase.where === 'TRUE' && purchase.args.length === 0;
    if (id === "my-tasks") {
        values = [...scopeArgs, a.userId, Date.parse(f.from), Date.parse(f.to) + 86400000,...purchase.args];
        if (purchaseTrue) kind = OPERATIONS_RD_EXEC_METRIC_MY_TASKS;
        else sql = countProjectionSql('t.state', 'staff_tasks', `${scopedAlias("t")} AND t.assignee_user_id=? AND t.state NOT IN ('draft','completed','cancelled') AND t.due_at>=? AND t.due_at<? AND ${purchase.where}`);
    }
    if (operationsMetrics.includes(id as OperationsMetricId)) {
        const metric = id as OperationsMetricId, now = Date.now();
        referenceAtOverride = now;
        const visibility = operationsTaskVisibility(a, now), cohort = operationsTaskCohort(metric, "t", a, f, now);
        values = [...visibility.values, ...cohort.values,...purchase.args];
        const visibilityScope = a.departmentId ? 'dscope' : 'bscope';
        if (metric === "exception-resolution-time") {
            if (purchaseTrue && a.assignmentId) kind = EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_KINDS[`${breakdown === "month" ? "month" : "default"}_${visibilityScope}`];
            else {
            const label = breakdown === "month"
                ? `to_char(to_timestamp(t.updated_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM')`
                : "'Median overdue time to completion'";
            sql = `WITH visible_tasks AS (
          ${operationsAliasSelectAll('t','staff_tasks',`${visibility.sql} AND ${cohort.sql} AND ${purchase.where}`)}
        ), grouped AS (
          SELECT ${label} label,
            ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (t.updated_at-t.due_at)::double precision))::bigint::text value
          FROM visible_tasks t GROUP BY 1
        ), overall AS (
          SELECT count(*)::text count_value,
            COALESCE(ROUND(percentile_cont(0.5) WITHIN GROUP (ORDER BY (updated_at-due_at)::double precision))::bigint,0)::text total
          FROM visible_tasks
        )
        SELECT grouped.label,grouped.value,overall.total,overall.count_value FROM overall LEFT JOIN grouped ON TRUE ORDER BY grouped.label`;
            }
        }
        else if (purchaseTrue && a.assignmentId && breakdown !== "age-band") {
            const labelGroup = breakdown === "status" ? "status" : breakdown === "branch" ? "branch" : breakdown === "department" ? "department" : "default";
            kind = metric === "operations-escalations"
                ? EXEC_METRIC_OPERATIONS_ESCALATIONS_KINDS[`${labelGroup}_${visibilityScope}`]
                : EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_KINDS[`${labelGroup}_${visibilityScope}`];
        }
        else {
            const ageBand = `CASE WHEN t.due_at>=${now}-86400000 THEN 'Less than 1 day'
        WHEN t.due_at>=${now}-604800000 THEN '1–7 days'
        WHEN t.due_at>=${now}-2592000000 THEN '8–30 days' ELSE 'Over 30 days' END`;
            const label = breakdown === "status" ? "t.state"
                : breakdown === "branch" ? orgNodeLabel('branch_id','Company-wide')
                    : breakdown === "department" ? orgNodeLabel('department_id','No department')
                        : breakdown === "age-band" ? ageBand
                            : metric === "operations-escalations" ? "'Overdue escalations sent to current reader'"
                                : "'Overdue operational tasks'";
            sql = countProjectionSql(label, 'staff_tasks', `${visibility.sql} AND ${cohort.sql} AND ${purchase.where}`, '\n        ');
        }
    }
    if (id === "routines") {
        const routine=await routineSourceReadScope(sourceDb,a);
        values = [...scopeArgs, a.userId,...routine.args];
        if (routine.where === 'TRUE' && routine.args.length === 0) kind = OPERATIONS_RD_EXEC_METRIC_ROUTINES;
        else sql = countProjectionSql("'Published'", 'routine_templates', `${scopedAlias("t")} AND t.assignee_user_id=? AND t.published=1 AND ${routine.where}`, ' ', '');
    }
    let plannedSql = sql, plannedValues = values, raw: RawMetricRow[];
    if (kind) {
        const planned = await nativeOperationsReadSql(kind, values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedSql = planned.sql;
        plannedValues = [...planned.values];
    } else {
        raw = (await sourceDb.prepare(sql).bind(...values).all<RawMetricRow>()).results;
    }
    return { raw, referenceAtOverride, source: async (group, reported) => {const current=await workMetricHistoryAccess(sourceDb,a);if(current[id as keyof typeof current]===false)throw new ApiError(403,'METRIC_SOURCE_UNAVAILABLE','The current Work source authority changed.');return readMetricSources(sourceDb, id, plannedSql, plannedValues, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
