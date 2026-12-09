import {benefitMetricHistoryAccess,benefitMetricSourceScope,benefitMetricRecordSourceScope} from "@erpx/benefits-server/adapters/record-purchases";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { benefitMetricCountSql } from '@erpx/benefits-server/adapters/benefits-read-sql';
import { nativeBenefitReadPlan, RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_KINDS, RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN, RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_KINDS, RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN } from "@erpx/benefits-server/adapters/native-benefit-read";
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
/** Executive metric main-read kinds (9 census statements per metric in
 * `native_owner_read_sql.rs`). Dispatch is exact: a kind is selected only
 * when the rendered scope would be byte-identical to the registered
 * statement — the open scope, or an enforced scope whose permission
 * segment, current-assignment bind count (22/26/28/32 scope args) and
 * trailing scheduled predicate all match a census shape. Every other
 * shape (including the engineering-verification scheduled predicate,
 * whose literals are not fixed text) keeps the retained TypeScript
 * builder below; the active-elections source drilldown likewise keeps
 * its retained private-scope composition from the planned main text. */
const publishedPlansKind = (where: string, argsLength: number): string => {
    if (where === 'TRUE' && argsLength === 0) return RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN;
    if (!where.endsWith('AND TRUE)')) return '';
    const current = argsLength === 22 ? 'noauth_nohr' : argsLength === 26 ? 'noauth_hr' : argsLength === 28 ? 'auth_nohr' : argsLength === 32 ? 'auth_hr' : '';
    const permitted = where.includes('workforce_actor_scope WHERE TRUE AND ') ? 'perm' : where.includes('workforce_actor_scope WHERE FALSE AND ') ? 'noperm' : '';
    if (!current || !permitted) return '';
    const kinds: Record<string, string> = RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_KINDS;
    return kinds[`${permitted}_${current}`] ?? '';
};
const activeElectionsKind = (where: string, argsLength: number): string => {
    if (where === 'TRUE' && argsLength === 0) return RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN;
    if (!where.endsWith('AND TRUE)')) return '';
    const current = argsLength === 22 ? 'noauth_nohr' : argsLength === 26 ? 'noauth_hr' : argsLength === 28 ? 'auth_nohr' : argsLength === 32 ? 'auth_hr' : '';
    const permitted = where.includes('workforce_actor_scope WHERE TRUE AND ') ? 'perm' : where.includes('workforce_actor_scope WHERE FALSE AND ') ? 'noperm' : '';
    if (!current || !permitted) return '';
    const kinds: Record<string, string> = RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_KINDS;
    return kinds[`${permitted}_${current}`] ?? '';
};
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, _breakdown: Breakdown): Promise<MetricSnapshot> {
    void _breakdown;
    const access=await benefitMetricHistoryAccess(sourceDb,a);if(access[id as keyof typeof access]===false)throw new ApiError(403,"METRIC_SOURCE_UNAVAILABLE","This Benefits metric requires its purchased history and current source authority.");
    const scope=await benefitMetricSourceScope(a);
    const spec = specs[id];
    let sql = '', values: unknown[] = [], kind = '';
    const referenceAtOverride: number | null = null;
    if (id === "active-benefit-elections") {
        values = [a.companyId,...scope.args];
        kind = activeElectionsKind(scope.where, scope.args.length);
        if (!kind) sql = benefitMetricCountSql('e.status','benefit_elections','e',"status<>'cancelled'",' GROUP BY e.status ORDER BY e.status',scope.where);
    }
    if (id === "published-benefit-plans") {
        values = [a.companyId,...scope.args];
        kind = publishedPlansKind(scope.where, scope.args.length);
        if (!kind) sql = benefitMetricCountSql("'Published plans'",'benefit_plans','',"status='published'",'',scope.where);
    }
    let plannedSql = sql, plannedValues = values, raw: RawMetricRow[];
    if (kind) {
        const planned = await nativeBenefitReadPlan(kind, values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedSql = planned.sql;
        plannedValues = [...planned.values];
    } else {
        raw = (await sourceDb.prepare(sql).bind(...values).all<RawMetricRow>()).results;
    }
    return { raw, referenceAtOverride, source: async (group, reported) => {const current=await benefitMetricHistoryAccess(sourceDb,a);if(current[id as keyof typeof current]===false)throw new ApiError(403,"METRIC_SOURCE_UNAVAILABLE","The Benefits source authority changed.");const privateScope=id==="active-benefit-elections"?await benefitMetricRecordSourceScope(a):null;const sourceSql=privateScope?plannedSql.replace(" GROUP BY e.status",` AND ${privateScope.where} GROUP BY e.status`):plannedSql;return readMetricSources(sourceDb, id, sourceSql, privateScope?[...plannedValues,...privateScope.args]:plannedValues, group, raw, `${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`, reported);}, watermarks: async () => [] };
}
