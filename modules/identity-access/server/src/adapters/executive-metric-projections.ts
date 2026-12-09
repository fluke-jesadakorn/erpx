import {identitySnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
const organizationSources=organizationSnapshotSources();
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { scopeLabel, branchScopeClauseSql } from './read-tail-family-r38';
import { execMetricLabelHead } from './read-tail-family-r40';
import { PC_EXEC_ACTIVE_METRIC_BRANCH_BRANCH, PC_EXEC_ACTIVE_METRIC_BRANCH_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_BRANCH_HOLDING, PC_EXEC_ACTIVE_METRIC_DEFAULT_BRANCH, PC_EXEC_ACTIVE_METRIC_DEFAULT_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING, PC_EXEC_ACTIVE_METRIC_DEPARTMENT_BRANCH, PC_EXEC_ACTIVE_METRIC_DEPARTMENT_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_DEPARTMENT_HOLDING, PC_EXEC_ACTIVE_METRIC_STATUS_BRANCH, PC_EXEC_ACTIVE_METRIC_STATUS_DEPARTMENT, PC_EXEC_ACTIVE_METRIC_STATUS_HOLDING, planIdentityControlRead } from './native-control-read-plan';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let sql = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "active-assignments") {
        const kind = a.departmentId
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
        const planned = await planIdentityControlRead(kind, values);
        sql = planned.sql;
        values = [...planned.values];
    }
    if (id === "pending-access-reviews") {
        const scope = scopeLabel('i', {
            nFrom: organizationSources.executive_metric_projections_organization_nodes_n_from,
            dFrom: organizationSources.executive_metric_projections_organization_nodes_d_from,
            dJoin: organizationSources.executive_metric_projections_organization_nodes_b_join,
            from: organizationSources.executive_metric_projections_organization_nodes_from,
        });
        const label = breakdown === "status" ? "i.scope_kind"
            : breakdown === "branch" ? scope.branch
                : breakdown === "department" ? scope.department
                    : "'Pending reviews'";
        const scopeClause = a.departmentId
            ? "AND (i.scope_kind='holding' OR (i.scope_kind='branch' AND i.scope_node_id=?) OR (i.scope_kind='department' AND i.scope_node_id=?))"
            : a.branchId
                ? branchScopeClauseSql('i', organizationSources.executive_metric_projections_organization_nodes_from)
                : "";
        sql = `${execMetricLabelHead(label)}iam_access_review_items i JOIN iam_access_review_campaigns c ON c.id=i.campaign_id AND c.company_id=i.company_id WHERE i.company_id=? AND i.decision='pending' AND c.status='open' ${scopeClause} GROUP BY 1 ORDER BY 1`;
        values = [a.companyId, ...(a.departmentId ? [a.branchId, a.departmentId] : a.branchId ? [a.branchId, a.branchId] : [])];
    }
    const raw = (await sourceDb.prepare(sql).bind(...values).all<RawMetricRow>()).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, sql, values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
