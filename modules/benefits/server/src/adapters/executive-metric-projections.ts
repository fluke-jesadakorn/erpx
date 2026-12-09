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
import { nativeBenefitReadPlan, RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_KINDS, RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN, RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS, RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_KINDS, RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN } from "@erpx/benefits-server/adapters/native-benefit-read";
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
/** Executive metric main-read kinds (9 census statements per metric in
 * `native_owner_read_sql.rs`) plus the active-elections enforced source
 * kinds (12 of 16 census shapes; the auth+hr shapes bind 65/67 values,
 * over the 64-bind bridge/service cap, and keep the retained private
 * composition). Dispatch is exact: a kind is selected only when the
 * rendered scope would be byte-identical to the registered statement —
 * the open scope, or an enforced scope whose permission segment,
 * current-assignment bind count (22/26/28/32 scope args) and trailing
 * scheduled predicate all match a census shape. Every other shape
 * (including the engineering-verification scheduled predicate, whose
 * attestation literals are deployment state owned outside Benefits, not
 * fixed text or caller binds) keeps the retained TypeScript builder
 * below and, for the source drilldown, the retained private-scope
 * composition from the planned main text. */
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
const activeSourceKind = (scopeWhere: string, scopeArgsLength: number, mainBindsLength: number, privateWhere: string, privateArgsLength: number): string => {
    if (!scopeWhere.endsWith('AND TRUE)') || !privateWhere.endsWith('AND TRUE)')) return '';
    const shapes: Record<number, { current: string; mainBinds: number; privateArgs: number }> = {
        22: { current: 'noauth_nohr', mainBinds: 23, privateArgs: 22 },
        26: { current: 'noauth_hr', mainBinds: 27, privateArgs: 26 },
        28: { current: 'auth_nohr', mainBinds: 29, privateArgs: 28 },
    };
    const shape = shapes[scopeArgsLength];
    if (!shape || mainBindsLength !== shape.mainBinds) return '';
    const permitted = scopeWhere.includes('workforce_actor_scope WHERE TRUE AND ') ? 'perm' : scopeWhere.includes('workforce_actor_scope WHERE FALSE AND ') ? 'noperm' : '';
    const review = privateWhere.includes("benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')") ? 'rev' : privateWhere.includes("benefit_source.kind='election' AND FALSE") ? 'norev' : '';
    if (!permitted || !review || privateArgsLength !== shape.privateArgs + (review === 'rev' ? 2 : 0)) return '';
    const kinds: Record<string, string> = RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS;
    return kinds[`${permitted}_${shape.current}_${review}`] ?? '';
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
    return { raw, referenceAtOverride, source: async (group, reported) => {
        const current=await benefitMetricHistoryAccess(sourceDb,a);if(current[id as keyof typeof current]===false)throw new ApiError(403,"METRIC_SOURCE_UNAVAILABLE","The Benefits source authority changed.");
        const privateScope=id==="active-benefit-elections"?await benefitMetricRecordSourceScope(a):null;
        const description=`${spec.dateBasis} · ${f.from} to ${f.to} · ${f.currency}`;
        if(privateScope){
            const sourceKind=activeSourceKind(scope.where, scope.args.length, plannedValues.length, privateScope.where, privateScope.args.length);
            if(sourceKind){
                const sourcePlanned=await nativeBenefitReadPlan(sourceKind, [...plannedValues, ...privateScope.args]);
                return readMetricSources(sourceDb, id, sourcePlanned.sql, [...sourcePlanned.values], group, raw, description, reported);
            }
        }
        const sourceSql=privateScope?plannedSql.replace(" GROUP BY e.status",` AND ${privateScope.where} GROUP BY e.status`):plannedSql;
        return readMetricSources(sourceDb, id, sourceSql, privateScope?[...plannedValues,...privateScope.args]:plannedValues, group, raw, description, reported);
    }, watermarks: async () => [] };
}
