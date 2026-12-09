import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeAll } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_CALENDAR_ACTIVE_RECIPIENTS, planIdentityControlRead } from "./native-control-read-plan";
export function calendarAvailabilityIdentityAccessFacts(db: SqlDatabase) {
    return { read1: async (facts: {
            value1: string;
            value2: string[];
            value3: number;
        }) => {
            return executeNativeAll<{
                user_id: string;
            }>(db, await planIdentityControlRead(PC_CALENDAR_ACTIVE_RECIPIENTS, [facts.value1, facts.value2.join(','), facts.value3, facts.value3]));
        } };
}
