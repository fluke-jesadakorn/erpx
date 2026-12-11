import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativePeoplePayrollReadPlan, PEOPLE_PAYROLL_RD_EXEC_METRIC_APPROVED_LEAVE_DURATION_BRANCH, PEOPLE_PAYROLL_RD_EXEC_METRIC_APPROVED_LEAVE_DURATION_DEFAULT, PEOPLE_PAYROLL_RD_EXEC_METRIC_APPROVED_LEAVE_DURATION_DEPARTMENT, PEOPLE_PAYROLL_RD_EXEC_METRIC_AUTHORIZED_OVERTIME_DURATION_BRANCH, PEOPLE_PAYROLL_RD_EXEC_METRIC_AUTHORIZED_OVERTIME_DURATION_DEFAULT, PEOPLE_PAYROLL_RD_EXEC_METRIC_AUTHORIZED_OVERTIME_DURATION_DEPARTMENT, PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_BRANCH, PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_DEFAULT, PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_DEPARTMENT, PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_LEVEL, PEOPLE_PAYROLL_RD_EXEC_METRIC_PAYROLL_SUMMARY_DEFAULT, PEOPLE_PAYROLL_RD_EXEC_METRIC_PAYROLL_SUMMARY_MONTH } from './native-people-payroll-read';
/** Executive metric reads are native owner plans (12 census statements in
 * `native_read_sql.rs`: per metric, the collapsed breakdown labels —
 * headcount default/branch/department/level, approved-leave-duration
 * default/branch/department, authorized-overtime-duration
 * default/branch/department, payroll-summary default/month). Dispatch is
 * exact: a kind is selected only from the retired breakdown ternaries, so
 * every rendered label matches a registered statement byte-for-byte, and a
 * metric id with no retired statement fails closed in the native plan
 * instead of preparing empty SQL. The planned SQL text and values are
 * handed to `readMetricSources` unchanged for the source drilldown, as the
 * retired builder composed them. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "headcount") {
        kind = breakdown === "branch" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_BRANCH : breakdown === "department" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_DEPARTMENT : breakdown === "level" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_LEVEL : PEOPLE_PAYROLL_RD_EXEC_METRIC_HEADCOUNT_DEFAULT;
        values = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId];
    }
    if (id === "approved-leave-duration") {
        kind = breakdown === "branch" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_APPROVED_LEAVE_DURATION_BRANCH : breakdown === "department" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_APPROVED_LEAVE_DURATION_DEPARTMENT : PEOPLE_PAYROLL_RD_EXEC_METRIC_APPROVED_LEAVE_DURATION_DEFAULT;
        values = [a.companyId, f.from, f.to, a.branchId, a.branchId, a.departmentId, a.departmentId, a.userId, a.userId, a.userId, a.assignmentId, a.userId, a.assignmentId];
    }
    if (id === "authorized-overtime-duration") {
        kind = breakdown === "branch" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_AUTHORIZED_OVERTIME_DURATION_BRANCH : breakdown === "department" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_AUTHORIZED_OVERTIME_DURATION_DEPARTMENT : PEOPLE_PAYROLL_RD_EXEC_METRIC_AUTHORIZED_OVERTIME_DURATION_DEFAULT;
        values = [a.companyId, f.from, f.to, a.branchId, a.branchId, a.departmentId, a.departmentId, a.userId, a.userId, a.assignmentId];
    }
    if (id === "payroll-summary") {
        kind = breakdown === "month" ? PEOPLE_PAYROLL_RD_EXEC_METRIC_PAYROLL_SUMMARY_MONTH : PEOPLE_PAYROLL_RD_EXEC_METRIC_PAYROLL_SUMMARY_DEFAULT;
        values = [a.companyId, f.currency, f.from, f.to];
    }
    const planned = await nativePeoplePayrollReadPlan(kind, values);
    if (!planned) throw new ApiError(503, 'PEOPLE_PAYROLL_NATIVE_READ_UNAVAILABLE', 'The native People Payroll read service is unavailable.');
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(a, id, "people_payroll", kind, planned.values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
