import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { PC_EXEC_ACTIVE_METRIC_BRANCH_BRANCH, PC_EXEC_ACTIVE_METRIC_BRANCH_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_BRANCH_HOLDING, PC_EXEC_ACTIVE_METRIC_DEFAULT_BRANCH, PC_EXEC_ACTIVE_METRIC_DEFAULT_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING, PC_EXEC_ACTIVE_METRIC_DEPARTMENT_BRANCH, PC_EXEC_ACTIVE_METRIC_DEPARTMENT_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_DEPARTMENT_HOLDING, PC_EXEC_ACTIVE_METRIC_STATUS_BRANCH, PC_EXEC_ACTIVE_METRIC_STATUS_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_STATUS_HOLDING, PC_EXEC_PENDING_METRIC_BRANCH_BRANCH, PC_EXEC_PENDING_METRIC_BRANCH_DEPARTMENT, PC_EXEC_PENDING_METRIC_BRANCH_HOLDING, PC_EXEC_PENDING_METRIC_DEFAULT_BRANCH, PC_EXEC_PENDING_METRIC_DEFAULT_DEPARTMENT, PC_EXEC_PENDING_METRIC_DEFAULT_HOLDING, PC_EXEC_PENDING_METRIC_DEPARTMENT_BRANCH, PC_EXEC_PENDING_METRIC_DEPARTMENT_DEPARTMENT, PC_EXEC_PENDING_METRIC_DEPARTMENT_HOLDING, PC_EXEC_PENDING_METRIC_STATUS_BRANCH, PC_EXEC_PENDING_METRIC_STATUS_DEPARTMENT, PC_EXEC_PENDING_METRIC_STATUS_HOLDING, planIdentityControlRead } from './native-control-read-plan';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "active-assignments") {
        kind = a.departmentId
            ? breakdown === "branch" ? PC_EXEC_ACTIVE_METRIC_BRANCH_DEPARTMENT
                : breakdown === "department" ? PC_EXEC_ACTIVE_METRIC_DEPARTMENT_DEPARTMENT
                    : breakdown === "status" ? PC_EXEC_ACTIVE_METRIC_STATUS_DEPARTMENT
                        : PC_EXEC_ACTIVE_METRIC_DEFAULT_DEPARTMENT
            : a.branchId
                ? breakdown === "branch" ? PC_EXEC_ACTIVE_METRIC_BRANCH_BRANCH
                    : breakdown === "department" ? PC_EXEC_ACTIVE_METRIC_DEPARTMENT_BRANCH
                        : breakdown === "status" ? PC_EXEC_ACTIVE_METRIC_STATUS_BRANCH
                            : PC_EXEC_ACTIVE_METRIC_DEFAULT_BRANCH
                : breakdown === "branch" ? PC_EXEC_ACTIVE_METRIC_BRANCH_HOLDING
                    : breakdown === "department" ? PC_EXEC_ACTIVE_METRIC_DEPARTMENT_HOLDING
                        : breakdown === "status" ? PC_EXEC_ACTIVE_METRIC_STATUS_HOLDING
                            : PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING;
        const now = Date.now();
        values = [a.companyId, now, now, now, ...(a.departmentId ? [a.branchId, a.departmentId] : a.branchId ? [a.branchId, a.branchId] : [])];
    }
    if (id === "pending-access-reviews") {
        kind = a.departmentId
            ? breakdown === "branch" ? PC_EXEC_PENDING_METRIC_BRANCH_DEPARTMENT
                : breakdown === "department" ? PC_EXEC_PENDING_METRIC_DEPARTMENT_DEPARTMENT
                    : breakdown === "status" ? PC_EXEC_PENDING_METRIC_STATUS_DEPARTMENT
                        : PC_EXEC_PENDING_METRIC_DEFAULT_DEPARTMENT
            : a.branchId
                ? breakdown === "branch" ? PC_EXEC_PENDING_METRIC_BRANCH_BRANCH
                    : breakdown === "department" ? PC_EXEC_PENDING_METRIC_DEPARTMENT_BRANCH
                        : breakdown === "status" ? PC_EXEC_PENDING_METRIC_STATUS_BRANCH
                            : PC_EXEC_PENDING_METRIC_DEFAULT_BRANCH
                : breakdown === "branch" ? PC_EXEC_PENDING_METRIC_BRANCH_HOLDING
                    : breakdown === "department" ? PC_EXEC_PENDING_METRIC_DEPARTMENT_HOLDING
                        : breakdown === "status" ? PC_EXEC_PENDING_METRIC_STATUS_HOLDING
                            : PC_EXEC_PENDING_METRIC_DEFAULT_HOLDING;
        values = [a.companyId, ...(a.departmentId ? [a.branchId, a.departmentId] : a.branchId ? [a.branchId, a.branchId] : [])];
    }
    const planned = await planIdentityControlRead(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(a, id, "identity_access", kind, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
