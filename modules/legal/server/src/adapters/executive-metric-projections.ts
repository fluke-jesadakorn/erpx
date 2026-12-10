import {legalMetricReadScope} from "@erpx/legal-server/adapters/metric-purchases";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { visibility as legalVisibility } from "@erpx/legal-server/public/legal/access";
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { hasPermission } from "@erpx/identity-access-ui/lib/permissions";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativeLegalReadAll, nativeLegalPlannedStatement, LEGAL_RD_METRIC_RECORDS, LEGAL_RD_METRIC_CONTRACT_VALUE, LEGAL_RD_METRIC_EXPOSURE, LEGAL_RD_METRIC_OBLIGATIONS, LEGAL_RD_METRIC_HOLDS } from './native-legal-read';

export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id],purchase=await legalMetricReadScope(sourceDb,a,id);
    const referenceAtOverride: number | null = null;
    const visibility = legalVisibility(a);
    const scheduled = scheduledFeaturePredicate('i.company_id','legal');
    const mgr = !a.branchId&&!a.departmentId&&hasPermission(a,'legal.manage');
    let dim: 'open'|'enf'|'mgr', scheduledValue: string;
    if (purchase.where==='TRUE') { dim='open'; scheduledValue='TRUE'; }
    else {
        dim = mgr?'mgr':'enf'; scheduledValue = scheduled;
        const tail = mgr?`(${scheduled} OR i.kind IN ('rule','template'))`:`AND ${scheduled}`;
        if (!purchase.where.endsWith(tail)) throw new ApiError(500,'NATIVE_LEGAL_READ_PLAN_INVALID','The native Legal read plan was invalid.');
    }
    // Metric fragment census (retire.legal.remaining-misc-sites): 5 kinds x 2 visibility x (open + enf/mgr x prod/built/eng scheduled), labels obligations x3 / holds x2 = 112 caller shapes planned by the fragment templates; unmatched shapes fail closed (500) below.
    let kind: string, values: (string|number|null)[], label: string|undefined;
    if (["legal-records", "legal-contract-value", "legal-exposure"].includes(id)) {
        kind = id === "legal-records" ? LEGAL_RD_METRIC_RECORDS : id === "legal-contract-value" ? LEGAL_RD_METRIC_CONTRACT_VALUE : LEGAL_RD_METRIC_EXPOSURE;
        values = [...visibility.values, Date.parse(f.from), Date.parse(f.to) + 86400000, ...(id === "legal-records" ? [] : [f.currency])];
    } else if (id === "active-legal-obligations") {
        kind = LEGAL_RD_METRIC_OBLIGATIONS;
        label = breakdown === "status" ? "s.state" : breakdown === "month" ? "coalesce(to_char(to_date(s.due_date,'YYYY-MM-DD'),'YYYY-MM'),'No due date')" : "s.category";
        values = [...visibility.values];
    } else if (id === "active-legal-holds") {
        kind = LEGAL_RD_METRIC_HOLDS;
        label = breakdown === "status" ? "h.state" : "i.kind";
        values = [...visibility.values];
    } else {
        throw new ApiError(500,'NATIVE_LEGAL_READ_PLAN_INVALID','The native Legal read plan was invalid.');
    }
    const trailing = [visibility.sql, dim, scheduledValue, ...(label !== undefined ? [label] : [])];
    const plan = nativeLegalPlannedStatement(kind, [...values, ...trailing]);
    const raw = (await nativeLegalReadAll<RawMetricRow>(kind, [...values, ...trailing], sourceDb)).results;
    return { raw, referenceAtOverride, source: async (group, reported) => {await legalMetricReadScope(sourceDb,a,id);return readMetricSources(sourceDb, id, plan.sql, [...plan.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
