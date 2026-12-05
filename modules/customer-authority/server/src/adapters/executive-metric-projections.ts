import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { CA_RD_DUPLICATE_REVIEWS_PENDING, CA_RD_IDENTITY_CHANGE_EVENTS_ACTION, CA_RD_IDENTITY_CHANGE_EVENTS_MONTH, nativeOwnerExecute, nativeOwnerReadStatement, type OwnerReadStatement } from './native-owner-read';
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, breakdown: Breakdown): Promise<MetricSnapshot> {
    const spec = specs[id];
    let statement: OwnerReadStatement = { sql: '', values: [] };
    const referenceAtOverride: number | null = null;
    if (id === "duplicate-reviews-pending") {
        statement = await nativeOwnerReadStatement(CA_RD_DUPLICATE_REVIEWS_PENDING, [a.companyId], a.holdingSlug);
    }
    if (id === "identity-change-events") {
        const kind = breakdown === "month" || breakdown === "default"
            ? CA_RD_IDENTITY_CHANGE_EVENTS_MONTH
            : CA_RD_IDENTITY_CHANGE_EVENTS_ACTION;
        statement = await nativeOwnerReadStatement(kind, [a.companyId, Date.parse(f.from), Date.parse(f.to) + 86400000], a.holdingSlug);
    }
    const sql = statement.sql, values = [...statement.values];
    const raw = (await nativeOwnerExecute(statement, sourceDb).all<RawMetricRow>()).results;
    return { raw, referenceAtOverride, source: (group, reported) => readMetricSources(sourceDb, id, sql, values, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported), watermarks: async () => [] };
}
