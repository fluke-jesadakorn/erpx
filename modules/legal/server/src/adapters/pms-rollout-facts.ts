import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeLegalReadFirst,LEGAL_RD_SETTINGS_ENABLED_FLAG} from './native-legal-read';
export function pmsRolloutLegalFacts(db: SqlDatabase) {
    return {
        legal: (companyId: string) => nativeLegalReadFirst(LEGAL_RD_SETTINGS_ENABLED_FLAG,[companyId],db)
    };
}
