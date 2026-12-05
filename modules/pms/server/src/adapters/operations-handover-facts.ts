import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativePmsReadFirst, PMS_RD_HANDOVER_SOURCE } from "./native-pms-read";
export function HandoverPmsFacts(database: SqlDatabase) {
    return { readPublishHandoverAccessible(recipientId: string, id: string, companyId: string) {
            return nativePmsReadFirst(PMS_RD_HANDOVER_SOURCE, [recipientId, id, companyId], database);
        } };
}
