import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { AGENT_RD_EXEC_METRIC_APPROVED_VERSIONS, AGENT_RD_EXEC_METRIC_INVOCATION_MONTH, AGENT_RD_EXEC_METRIC_INVOCATION_STATUS, nativeAgentReadPlan } from './native-agent-read';
/** Census dispatch (misc12): every breakdown collapses to the approved-version
 * projection or to invocation status/month; the owner registry holds both
 * exact statements and values stay in the retired order. */
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let kind = '', values: unknown[] = [];
    const referenceAtOverride: number | null = null;
    if (id === "approved-agent-versions") {
        kind = AGENT_RD_EXEC_METRIC_APPROVED_VERSIONS;
        values = [a.companyId];
    }
    if (id === "agent-invocation-outcomes") {
        kind = breakdown === "status" ? AGENT_RD_EXEC_METRIC_INVOCATION_STATUS : AGENT_RD_EXEC_METRIC_INVOCATION_MONTH;
        values = [a.companyId, Date.parse(f.from), Date.parse(f.to) + 86400000];
    }
    const planned = await nativeAgentReadPlan(kind, values);
    const raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, planned.sql, [...planned.values], group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
