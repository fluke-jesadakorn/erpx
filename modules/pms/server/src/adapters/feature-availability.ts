import 'server-only';
import { oasisDemoStagingEnabled } from '@erpx/platform-runtime-ui/lib/holding-hosts';
import {moduleRegistry} from '@erpx/platform-catalogue/module-registry';
import {isReleaseModule} from '@erpx/platform-shared-ui/lib/hospitality-rollout';
import {legalProductionScope} from '@erpx/platform-catalogue/production-scope';
import artifact from '@erpx/platform-catalogue/release-artifact.json';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {acceptedReleasePredicate} from '@erpx/platform-administration-server/public/release-predicate';
import {engineeringVerificationPredicate,isolatedEngineeringVerification} from '@erpx/platform-administration-server/public/engineering-verification';
import {createFeatureAvailability,type FeatureAvailabilityRepository} from '@erpx/pms-server/application/feature-availability';
import { fillScheduledFeatureFragment, nativePmsFeatureGuard, nativePmsGuard, nativePmsLockStatement, nativePmsReadAll, nativePmsReadFirst, PMS_GUARD_FEATURE_ISOLATED_ENG, PMS_GUARD_FEATURE_ROLLOUT, PMS_GUARD_FEATURE_ROLLOUT_BUILT, PMS_GUARD_FEATURE_ROLLOUT_ENG, PMS_LOCK_FEATURE_ROLLOUT, PMS_RD_ROLLOUT_ACTIVE, PMS_RD_ROLLOUT_ENABLED, PMS_RD_ROLLOUT_ENABLED_MODULES, PMS_SCHEDULED_FEATURE_CONTRACT } from './native-pms-read';
/** Every production shape is planned in Rust: the fixed unbuilt guard, the
 * built-artifact guard (release literal substituted from the same compiled
 * artifact) and the engineering-attestation guards, whose renderer-computed
 * `engineeringVerificationPredicate('?')` fragment is re-validated and
 * reconstructed identity-exact by the PMS dynamic planner before use. The
 * dispatch below is the exact gate each kind was censused under. */
export function productionFeatureGuard(db: SqlDatabase, key: string, companyId: string, moduleId: string) {
    if (process.env.NODE_ENV !== 'production')
        return [];
    const engineering = moduleRegistry.some(module => module.id === moduleId) ? engineeringVerificationPredicate('?') : 'FALSE';
    if (!isReleaseModule(moduleId)) {
        if (engineering === 'FALSE')
            throw new ApiError(403, 'FEATURE_COMING_SOON', 'This feature is outside the approved release scopes');
        return [nativePmsFeatureGuard(PMS_GUARD_FEATURE_ISOLATED_ENG, key, 'isolated-engineering', [companyId, engineering])];
    }
    const lock = nativePmsLockStatement(PMS_LOCK_FEATURE_ROLLOUT, [companyId, moduleId], db);
    if (engineering === 'FALSE')
        return artifact.softwareVersion === 'unbuilt' ? [lock, nativePmsGuard(PMS_GUARD_FEATURE_ROLLOUT, key, 'feature-rollout', [companyId, moduleId])] : [lock, nativePmsFeatureGuard(PMS_GUARD_FEATURE_ROLLOUT_BUILT, key, 'feature-rollout', [companyId, moduleId])];
    return [lock, nativePmsFeatureGuard(PMS_GUARD_FEATURE_ROLLOUT_ENG, key, 'feature-rollout', [companyId, moduleId, companyId, engineering])];
}
/** Caller-expression allow-list for the sync bundled scheduled-feature
 * contract: a bind placeholder or a bare/qualified identifier only, so no
 * caller SQL, quote or operator can enter the rendered fragment. Module
 * ids are lower-case registry tokens; aliases are bare identifiers. Any
 * other input fails closed with the native-read unavailable error. */
const SCHEDULED_COMPANY_EXPRESSION = /^(\?|[a-z_][a-z0-9_]*(\.[a-z_][a-z0-9_]*)?)$/;
const SCHEDULED_MODULE_ID = /^[a-z][a-z0-9_]{0,63}$/;
const SCHEDULED_ALIAS = /^[a-z_][a-z0-9_]*$/;
function scheduledContractUnavailable(): never {
    throw new ApiError(503, 'PMS_NATIVE_READ_UNAVAILABLE', 'The native PMS read service is unavailable.');
}
/** Synchronous scheduled-feature predicate. The PMS-owned fragment heads
 * come from the bundled contract in `native-pms-read.ts` (mirrored in
 * `native_read_sql.rs`); the release-acceptance and engineering
 * attestation fragments are Platform Administration-owned typed context
 * supplied by `acceptedReleasePredicate`/`engineeringVerificationPredicate`
 * and never rebuilt here. Outside production the predicate is `TRUE` and
 * the caller inputs are not interpolated, exactly as before. */
export function scheduledFeaturePredicate(companyExpression: string, moduleId: string) {
    if (process.env.NODE_ENV !== 'production')
        return 'TRUE';
    if (!SCHEDULED_COMPANY_EXPRESSION.test(companyExpression) || !SCHEDULED_MODULE_ID.test(moduleId))
        scheduledContractUnavailable();
    const engineering = moduleRegistry.some(module => module.id === moduleId) ? engineeringVerificationPredicate('engineering_subject.company_id') : 'FALSE';
    if (engineering === 'FALSE')
        return !isReleaseModule(moduleId) ? 'FALSE' : fillScheduledFeatureFragment(PMS_SCHEDULED_FEATURE_CONTRACT.exists, { company: companyExpression, module: moduleId, active: activeRolloutPredicate('f') });
    const accepted = isReleaseModule(moduleId) ? fillScheduledFeatureFragment(PMS_SCHEDULED_FEATURE_CONTRACT.exists, { company: 'engineering_subject.company_id', module: moduleId, active: activeRolloutPredicate('f') }) : 'FALSE';
    return fillScheduledFeatureFragment(PMS_SCHEDULED_FEATURE_CONTRACT.engineeringWrap, { accepted, engineering, company: companyExpression });
}
export function activeRolloutPredicate(alias: string) {
    if (!SCHEDULED_ALIAS.test(alias))
        scheduledContractUnavailable();
    return fillScheduledFeatureFragment(PMS_SCHEDULED_FEATURE_CONTRACT.activeRollout, { alias, legal: acceptedReleasePredicate(`${alias}.company_id`, legalProductionScope.version), prod: acceptedReleasePredicate(`${alias}.company_id`) });
}
function repository(write:SqlDatabase):FeatureAvailabilityRepository{return {engineering:companyId=>isolatedEngineeringVerification(write,companyId),enabled: (companyId, modules) => nativePmsReadAll<{
            module_id: string;
        }>(modules ? PMS_RD_ROLLOUT_ENABLED_MODULES : PMS_RD_ROLLOUT_ENABLED, modules ? [companyId, ...modules] : [companyId], write).then(rows => rows.results),active: (companyId, moduleId) => nativePmsReadFirst(PMS_RD_ROLLOUT_ACTIVE, [companyId, moduleId], write)};}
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
