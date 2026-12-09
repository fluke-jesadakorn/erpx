import {benefitMetricHistoryAccess,benefitMetricSourceScope,benefitMetricRecordSourceScope} from "@erpx/benefits-server/adapters/record-purchases";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import { readMetricSources } from '@erpx/platform-runtime-server/public/executive/metric-sources';
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import "server-only";
import { type Breakdown, type Filters, type MetricId } from "@erpx/platform-shared-ui/lib/executive/canvas";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { specs } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
import { nativeBenefitReadPlan, validateEngScheduled, RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENFORCED_KINDS, RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENG_KINDS, RD_EXEC_METRIC_ACTIVE_ELECTIONS_OPEN, RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS, RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_KINDS, RD_EXEC_METRIC_PUBLISHED_PLANS_ENFORCED_KINDS, RD_EXEC_METRIC_PUBLISHED_PLANS_ENG_KINDS, RD_EXEC_METRIC_PUBLISHED_PLANS_OPEN } from "@erpx/benefits-server/adapters/native-benefit-read";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import type { MetricSnapshot, RawMetricRow } from '@erpx/platform-runtime-server/public/executive/metric-projection-contract';
/** Executive metric main-read kinds (9 census statements per metric in
 * `native_owner_read_sql.rs`) plus the active-elections enforced source
 * kinds (all 16 census shapes; the auth+hr shapes bind 65/67 values
 * under the raised 72-bind bridge/service cap, with ENG templates for
 * their FALSE/engineering scheduled forms). Dispatch is exact: a kind is selected only when the
 * rendered scope would be byte-identical to the registered statement —
 * the open scope, or an enforced scope whose permission segment,
 * current-assignment bind count (22/26/28/32 scope args) and trailing
 * scheduled predicate all match a census shape. Every other shape
 * (including the engineering-verification scheduled predicate, whose
 * attestation literals are deployment state owned outside Benefits, not
 * fixed text or caller binds) keeps the retained TypeScript builder
 * below and, for the source drilldown, the retained private-scope
 * composition from the planned main text. FALSE/engineering scheduled
 * forms of the main read dispatch to the parameterized ENG template
 * kinds (scheduled string revalidated and spliced by the Rust planner,
 * company expression `workforce_actor_scope.company_id`); the source
 * drilldown composition above is unchanged. */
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
        32: { current: 'auth_hr', mainBinds: 33, privateArgs: 32 },
    };
    const shape = shapes[scopeArgsLength];
    if (!shape || mainBindsLength !== shape.mainBinds) return '';
    const permitted = scopeWhere.includes('workforce_actor_scope WHERE TRUE AND ') ? 'perm' : scopeWhere.includes('workforce_actor_scope WHERE FALSE AND ') ? 'noperm' : '';
    const review = privateWhere.includes("benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')") ? 'rev' : privateWhere.includes("benefit_source.kind='election' AND FALSE") ? 'norev' : '';
    if (!permitted || !review || privateArgsLength !== shape.privateArgs + (review === 'rev' ? 2 : 0)) return '';
    const kinds: Record<string, string> = RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENFORCED_KINDS;
    return kinds[`${permitted}_${shape.current}_${review}`] ?? '';
};
const execEngKind=(where:string,argsLength:number,id:MetricId):string=>{
    if(id!=="active-benefit-elections"&&id!=="published-benefit-plans")return '';
    const current=argsLength===22?'noauth_nohr':argsLength===26?'noauth_hr':argsLength===28?'auth_nohr':argsLength===32?'auth_hr':'';
    const permitted=where.includes('workforce_actor_scope WHERE TRUE AND ')?'perm':where.includes('workforce_actor_scope WHERE FALSE AND ')?'noperm':'';
    if(!current||!permitted)return '';
    const kinds:Record<string,string>=id==="active-benefit-elections"?RD_EXEC_METRIC_ACTIVE_ELECTIONS_ENG_KINDS:RD_EXEC_METRIC_PUBLISHED_PLANS_ENG_KINDS;
    return kinds[`${permitted}_${current}`]??'';
};
const activeSourceEngKind = (scopeWhere: string, scopeArgsLength: number, mainBindsLength: number, privateWhere: string, privateArgsLength: number): string => {
    const shapes: Record<number, { current: string; mainBinds: number; privateArgs: number }> = {
        22: { current: 'noauth_nohr', mainBinds: 23, privateArgs: 22 },
        26: { current: 'noauth_hr', mainBinds: 27, privateArgs: 26 },
        28: { current: 'auth_nohr', mainBinds: 29, privateArgs: 28 },
        32: { current: 'auth_hr', mainBinds: 33, privateArgs: 32 },
    };
    const shape = shapes[scopeArgsLength];
    if (!shape || mainBindsLength !== shape.mainBinds) return '';
    const permitted = scopeWhere.includes('workforce_actor_scope WHERE TRUE AND ') ? 'perm' : scopeWhere.includes('workforce_actor_scope WHERE FALSE AND ') ? 'noperm' : '';
    const review = privateWhere.includes("benefit_source.kind='election' AND iam_role_allows(?,?,'benefits.review')") ? 'rev' : privateWhere.includes("benefit_source.kind='election' AND FALSE") ? 'norev' : '';
    if (!permitted || !review || privateArgsLength !== shape.privateArgs + (review === 'rev' ? 2 : 0)) return '';
    const kinds: Record<string, string> = RD_EXEC_METRIC_ACTIVE_ELECTIONS_SOURCE_ENG_KINDS;
    return kinds[`${permitted}_${shape.current}_${review}`] ?? '';
};
export async function readExecutiveMetricProjection(sourceDb: SqlDatabase, a: WorkContext, id: MetricId, f: Filters, _breakdown: Breakdown): Promise<MetricSnapshot> {
    void _breakdown;
    const access=await benefitMetricHistoryAccess(sourceDb,a);if(access[id as keyof typeof access]===false)throw new ApiError(403,"METRIC_SOURCE_UNAVAILABLE","This Benefits metric requires its purchased history and current source authority.");
    const scope=await benefitMetricSourceScope(a);
    const spec = specs[id];
    let values: unknown[] = [], kind = '';
    const referenceAtOverride: number | null = null;
    if (id === "active-benefit-elections") {
        values = [a.companyId,...scope.args];
        kind = activeElectionsKind(scope.where, scope.args.length);
    }
    if (id === "published-benefit-plans") {
        values = [a.companyId,...scope.args];
        kind = publishedPlansKind(scope.where, scope.args.length);
    }
    let plannedSql = '', plannedValues = values, raw: RawMetricRow[];
    if (kind) {
        const planned = await nativeBenefitReadPlan(kind, values);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedSql = planned.sql;
        plannedValues = [...planned.values];
    } else {
        const scheduled = scheduledFeaturePredicate('workforce_actor_scope.company_id','benefits'), engKind = execEngKind(scope.where, scope.args.length, id);
        if (!engKind || !validateEngScheduled(scheduled, 'workforce_actor_scope.company_id')) throw new ApiError(503,"BENEFIT_OWNER_READ_UNAVAILABLE","The native Benefits read service is unavailable.");
        const planned = await nativeBenefitReadPlan(engKind, [...values, scheduled]);
        raw = (await executeNativeAll<RawMetricRow>(sourceDb, planned)).results;
        plannedSql = planned.sql;
        plannedValues = [...planned.values];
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
            const engSourceKind=activeSourceEngKind(scope.where, scope.args.length, plannedValues.length, privateScope.where, privateScope.args.length);
            if(engSourceKind){
                const schedMain=scheduledFeaturePredicate('workforce_actor_scope.company_id','benefits'),schedPriv=scheduledFeaturePredicate('benefit_source.company_id','benefits');
                if(validateEngScheduled(schedMain,'workforce_actor_scope.company_id')&&validateEngScheduled(schedPriv,'benefit_source.company_id')){
                    const engPlanned=await nativeBenefitReadPlan(engSourceKind, [...plannedValues, ...privateScope.args, schedMain, schedPriv]);
                    return readMetricSources(sourceDb, id, engPlanned.sql, [...engPlanned.values], group, raw, description, reported);
                }
            }
        }
        const sourceSql=privateScope?plannedSql.replace(" GROUP BY e.status",` AND ${privateScope.where} GROUP BY e.status`):plannedSql;
        return readMetricSources(sourceDb, id, sourceSql, privateScope?[...plannedValues,...privateScope.args]:plannedValues, group, raw, description, reported);
    }, watermarks: async () => [] };
}
