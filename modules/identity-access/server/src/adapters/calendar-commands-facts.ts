import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { activeRecipientsSql } from "./iam-probe-sql";
import { planIdentityStatement, PC_CALENDAR_COMMAND_AUTHORITY, PC_CALENDAR_SAME_PERSON } from "./native-control-read-plan";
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
        read28: (facts: {
            value1: string;
            value2: string[];
            value3: number;
        }) => db.prepare(activeRecipientsSql(facts.value2, "\n        ")).bind(facts.value1, ...facts.value2, facts.value3, facts.value3).all<{
            user_id: string;
        }>() };
}
