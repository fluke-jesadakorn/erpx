import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { executeNativeAll } from "@erpx/platform-runtime-server/public/native-plan";
import { planIdentityStatement, PC_CALENDAR_ACTIVE_RECIPIENTS, PC_CALENDAR_COMMAND_AUTHORITY, PC_CALENDAR_SAME_PERSON, planIdentityControlRead } from "./native-control-read-plan";
export function calendarCommandsIdentityAccessFacts(db: SqlDatabase) {
    return { read6: (facts: {
            value1: string;
            value2: string;
            value3: number;
        }) => planIdentityStatement(db, PC_CALENDAR_COMMAND_AUTHORITY, [facts.value1, facts.value2, facts.value3]).first<Record<string, unknown>>(),
        read10: (facts: {
            value1: string | null;
            value2: string;
            value3: string;
        }) => planIdentityStatement(db, PC_CALENDAR_SAME_PERSON, [facts.value1, facts.value2, facts.value3]).first<Record<string, unknown>>(),
        read28: async (facts: {
            value1: string;
            value2: string[];
            value3: number;
        }) => executeNativeAll<{
            user_id: string;
        }>(db, await planIdentityControlRead(PC_CALENDAR_ACTIVE_RECIPIENTS, [facts.value1, facts.value2.join(','), facts.value3, facts.value3])) };
}
