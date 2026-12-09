import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import {nativeProcurementReadPlan,PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT,PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH,PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS,PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH} from './native-procurement-read';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let sql = '', values: unknown[] = [], kind = '';
    const referenceAtOverride: number | null = null;
    if (id === "invoice-match-exceptions") {
        kind = breakdown === "status" ? PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS : breakdown === "branch" ? PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH : breakdown === "month" ? PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH : PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT;
        values = [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, f.from, f.to, f.currency];
    }
    let plannedSql = sql, plannedValues = values, raw: RawMetricRow[];
    if (kind) {
        const planned = await nativeProcurementReadPlan(kind, values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedSql = planned.sql;
        plannedValues = [...planned.values];
    } else {
        // Fail closed: the executive dispatcher routes only
        // `invoice-match-exceptions` to this owner (metricOwner in
        // platform/runtime executive metrics; sole importer), so no other
        // id has a statement here. Mirrors the native Procurement bridge
        // unavailable shape (native-procurement-read.ts) instead of
        // preparing the empty string.
        throw new ApiError(503, 'PROCUREMENT_NATIVE_READ_UNAVAILABLE', 'The native Procurement read service is unavailable.');
    }
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, plannedSql, plannedValues, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
