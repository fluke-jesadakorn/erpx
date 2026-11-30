import {activeRolloutPredicate} from "@erpx/pms-server/adapters/feature-availability";
import { PMS_ROLLOUT_ENABLED_SQL, PMS_ROLLOUT_ACTIVE_SQL } from './pms-read-tail-r22-sql';
import 'server-only';
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativePmsExecuteCommand} from "./native-pms-command-ledger";
import { companyReleaseStatus } from "@erpx/platform-administration-server/public/release-acceptance";
import { authorityGuard } from "@erpx/operations-server/public/staff-policy";
import { isolatedEngineeringVerification } from "@erpx/platform-administration-server/public/engineering-verification";
import { createPmsRollout, type PmsRolloutRepository, type PmsRolloutRow } from "@erpx/pms-server/application/hospitality-rollout";
import { productionAccepted } from "@erpx/pms-server/public/hospitality-evidence";
import { nativePmsOwnerWrite } from "@erpx/pms-ui/public/native-pms";
import { nativePmsReadFirst, PMS_RD_ROLLOUT_SETUP_READY } from "./native-pms-read";
type Readiness = Record<string, boolean>;
async function setupReadiness(db: SqlDatabase, companyId: string): Promise<Readiness> {
    const posFacts = pmsRolloutPosFacts(db), financeFacts = pmsRolloutFinanceFacts(db), commerceFacts = pmsRolloutCommerceFacts(db), organizationFacts = pmsRolloutOrganizationFacts(db), legalFacts = pmsRolloutLegalFacts(db);
    const [pos, pms, finance, inventory, organization, commerce, legal] = await Promise.all([
        posFacts.pos(companyId),
        nativePmsReadFirst<Record<string, unknown>>(PMS_RD_ROLLOUT_SETUP_READY, [companyId], db),
        financeFacts.finance(companyId),
        commerceFacts.inventory(companyId),
        organizationFacts.organization(companyId),
        commerceFacts.commerce(companyId),
        legalFacts.legal(companyId),
    ]);
    return { pos: Boolean(pos), pms: Boolean(pms), finance: Boolean(finance), inventory: Boolean(inventory),
        organization: Boolean(organization), procurement: Boolean(commerce), sales: Boolean(commerce), legal: Boolean(legal) };
}
/** Keep a queued result from becoming visible if rollout changes during provider inference. */

/** SQL predicate for company-scoped scheduled reads and writes. Expressions are code-owned, never user input. */


function repository(write: SqlDatabase): PmsRolloutRepository {
    return {
        rollouts: companyId => write.prepare('SELECT module_id,rollout_state,version,reason,changed_at FROM company_feature_rollouts WHERE company_id=?').bind(companyId).all<PmsRolloutRow>().then(rows => rows.results),
        readiness: companyId => setupReadiness(write, companyId), release: (companyId, id, scope) => companyReleaseStatus(write, companyId, id, scope), engineering: companyId => isolatedEngineeringVerification(write, companyId),
        replay: (actor, key, commandId, input) => replayCommand(write, actor, key, 'feature.rollout.change', commandId, input),
        commit: async (actor, key, input, commandId, nextVersion, now, release, scope) => {
            return nativePmsExecuteCommand(write, actor, key, 'feature.rollout.change', input, commandId, nextVersion, { id: input.moduleId, state: input.state, version: nextVersion }, [
                nativePmsOwnerWrite(actor.companyId, 'pms_w001', [actor.companyId, input.moduleId, input.state, nextVersion, input.reason, actor.userId, now]),
                authorityGuard(write, key, actor, 'organization.manage'),
                ...pmsRolloutReleaseGuards(write, key, actor, release, scope),
                assertion(write, key, 'feature-rollout-version', 'COALESCE((SELECT version FROM company_feature_rollouts WHERE company_id=? AND module_id=?),0)=?', [actor.companyId, input.moduleId, input.expectedVersion]),
            ]);
        },
        enabled: (companyId, modules) => write.prepare(`${PMS_ROLLOUT_ENABLED_SQL} ${modules ? `AND module_id IN (${modules.map(() => '?').join(',')})` : ''} AND ${activeRolloutPredicate('f')}`).bind(companyId, ...(modules ?? [])).all<{
            module_id: string;
        }>().then(rows => rows.results),
        active: (companyId, moduleId) => write.prepare(`${PMS_ROLLOUT_ACTIVE_SQL} ${activeRolloutPredicate('f')}`).bind(companyId, moduleId).first()
    };
}
const application = createPmsRollout({ repository: async (actor) => repository((await holdingResources(actor.holdingId)).write), clock: { now: () => Date.now() }, require: requirePermission, error: (status, code, message) => new ApiError(status, code, message), environment: () => process.env.NODE_ENV, deployment: () => process.env.ERPX_ENVIRONMENT, inventoryAccepted: productionAccepted });
export const companyFeatureCatalogue = application.companyFeatureCatalogue;
export const changeCompanyFeatureRollout = application.changeCompanyFeatureRollout;



import { pmsRolloutPosFacts } from "@erpx/pos-server/public/pms-rollout-facts";
import { pmsRolloutFinanceFacts } from "@erpx/finance-server/public/pms-rollout-facts";
import { pmsRolloutCommerceFacts } from "@erpx/commerce-server/public/pms-rollout-facts";
import { pmsRolloutOrganizationFacts } from "@erpx/organization-server/public/pms-rollout-facts";
import { pmsRolloutLegalFacts } from "@erpx/legal-server/public/pms-rollout-facts";
import { pmsRolloutReleaseGuards } from "@erpx/platform-administration-server/public/pms-rollout-guards";
