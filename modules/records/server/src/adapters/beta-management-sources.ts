import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { requestAiUsageProjection } from './ai-usage-projection';
/** Only the usage projection is reachable. The former monthly-count `requests`
 * reader had no importer and its SQL execution has been retired. */
// Callers still pass the unit; this projection-only source no longer executes SQL on it.
// eslint-disable-next-line @typescript-eslint/no-unused-vars
export function betaManagementRequestSources(_db: SqlDatabase) {
    return {
        aiUsageSource: requestAiUsageProjection('company_id,month,input_tokens,output_tokens'),
    };
}
