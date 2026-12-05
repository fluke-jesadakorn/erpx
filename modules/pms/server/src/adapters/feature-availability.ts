import 'server-only';
import { oasisDemoStagingEnabled } from '@erpx/platform-runtime-ui/lib/holding-hosts';
import {moduleRegistry} from '@erpx/platform-catalogue/module-registry';
import {isReleaseModule} from '@erpx/platform-shared-ui/lib/hospitality-rollout';
import {legalProductionScope} from '@erpx/platform-catalogue/production-scope';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {assertion} from '@erpx/workflow-server/public/command-assertions';
import {acceptedReleasePredicate} from '@erpx/platform-administration-server/public/release-predicate';
import {engineeringVerificationPredicate,isolatedEngineeringVerification} from '@erpx/platform-administration-server/public/engineering-verification';
import {createFeatureAvailability,type FeatureAvailabilityRepository} from '@erpx/pms-server/application/feature-availability';
import { PMS_ROLLOUT_ENABLED_SQL, PMS_ROLLOUT_ACTIVE_SQL } from './pms-read-tail-r22-sql';
import { nativePmsLockStatement, PMS_LOCK_FEATURE_ROLLOUT } from './native-pms-read';
export function productionFeatureGuard(db: SqlDatabase, key: string, companyId: string, moduleId: string) {
    if (process.env.NODE_ENV !== 'production')
        return [];
    const engineering = moduleRegistry.some(module => module.id === moduleId) ? engineeringVerificationPredicate('?') : 'FALSE';
    if (!isReleaseModule(moduleId)) {
        if (engineering === 'FALSE')
            throw new ApiError(403, 'FEATURE_COMING_SOON', 'This feature is outside the approved release scopes');
        return [assertion(db, key, 'isolated-engineering', engineering, [companyId])];
    }
    return [nativePmsLockStatement(PMS_LOCK_FEATURE_ROLLOUT, [companyId, moduleId], db), assertion(db, key, 'feature-rollout', `(EXISTS(${PMS_ROLLOUT_ACTIVE_SQL} ${activeRolloutPredicate('f')}) OR ${engineering})`, [companyId, moduleId, ...(engineering === 'FALSE' ? [] : [companyId])])];
}
export function scheduledFeaturePredicate(companyExpression: string, moduleId: string) {
    if (process.env.NODE_ENV !== 'production')
        return 'TRUE';
    const engineering = moduleRegistry.some(module => module.id === moduleId) ? engineeringVerificationPredicate('engineering_subject.company_id') : 'FALSE';
    if (engineering === 'FALSE')
        return !isReleaseModule(moduleId) ? 'FALSE' : `EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=${companyExpression} AND f.module_id='${moduleId}' AND ${activeRolloutPredicate('f')})`;
    const accepted = isReleaseModule(moduleId) ? `EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='${moduleId}' AND ${activeRolloutPredicate('f')})` : 'FALSE';
    return `(SELECT (${accepted} OR ${engineering}) FROM (SELECT ${companyExpression}::text company_id) engineering_subject)`;
}
export function activeRolloutPredicate(alias: string) {
    return `(CASE WHEN ${alias}.module_id='legal' THEN ${alias}.rollout_state IN ('pilot','available') AND ${acceptedReleasePredicate(`${alias}.company_id`, legalProductionScope.version)} ELSE (${alias}.rollout_state='pilot' OR (${alias}.rollout_state='available' AND ${acceptedReleasePredicate(`${alias}.company_id`)})) END)`;
}
function repository(write:SqlDatabase):FeatureAvailabilityRepository{return {engineering:companyId=>isolatedEngineeringVerification(write,companyId),enabled: (companyId, modules) => write.prepare(`${PMS_ROLLOUT_ENABLED_SQL} ${modules ? `AND module_id IN (${modules.map(() => '?').join(',')})` : ''} AND ${activeRolloutPredicate('f')}`).bind(companyId, ...(modules ?? [])).all<{
            module_id: string;
        }>().then(rows => rows.results),active: (companyId, moduleId) => write.prepare(`${PMS_ROLLOUT_ACTIVE_SQL} ${activeRolloutPredicate('f')}`).bind(companyId, moduleId).first()};}
const availability=createFeatureAvailability({environment:()=>process.env.NODE_ENV,deployment:()=>process.env.ERPX_ENVIRONMENT,error:(status,code,message)=>new ApiError(status,code,message)});
export function assertProductionFeatureRoute(db: SqlDatabase, companyId: string, destination: string, method: string) { return availability.assertProductionFeatureRoute(repository(db), companyId, destination, method); }
export async function assertProductionModuleEnabled(db: SqlDatabase, companyId: string, moduleId: string) {
    const rollout = repository(db);
    if (moduleId === 'sales' && oasisDemoStagingEnabled(process.env)) {
        if (!await rollout.active(companyId, moduleId))
            throw new ApiError(403, 'FEATURE_COMING_SOON', 'This Company has not activated the Sales demo pilot');
        return;
    }
    return availability.assertProductionModuleEnabled(rollout, companyId, moduleId);
}
export function enabledProductionModules(db: SqlDatabase, companyId: string) { return availability.enabledProductionModules(repository(db), companyId); }
