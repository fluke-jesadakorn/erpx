import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_USER_ID_NAME_JSON, planIdentityControlRead } from './native-control-read-plan';
export function calendarAppointmentsIdentityAccessFacts(db: SqlDatabase) {
    return { read9: async (facts: {
            value1: string[];
        }) => {
            return (await executeNativeAll<{
                id: string;
                name: string;
            }>(db, await planIdentityControlRead(PC_USER_ID_NAME_JSON, [JSON.stringify(facts.value1)]))).results;
        } };
}
