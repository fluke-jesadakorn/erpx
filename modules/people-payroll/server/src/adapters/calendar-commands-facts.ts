import {nativeCalendarRetirementNotification} from "./native-calendar-retirement-notification";
import { nativePeopleBatchB } from '@erpx/collaboration-server/public/native/native-people-batch-b';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_CALENDAR_TASK_ROW,PEOPLE_PAYROLL_RD_CALENDAR_PERSON_ID,PEOPLE_PAYROLL_RD_CALENDAR_TASK_ASSIGNEE,PEOPLE_PAYROLL_RD_CALENDAR_UNLINKED_USER} from './native-people-payroll-read';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { PreparationTask } from "@erpx/people-payroll-ui/lib/people-lifecycle";
export function calendarCommandsPeoplePayrollFacts(db: SqlDatabase, actor?: WorkContext) {
    return { read5: (facts: {
            value1: string;
            value2: string;
        }) => nativePeoplePayrollReadAll<PreparationTask & {
            id: string;
            kind: string;
            status: string;
            version: number;
            privileged: boolean;
            assignee_id: string | null;
            branch_id: string | null;
            department_id: string | null;
        }>(PEOPLE_PAYROLL_RD_CALENDAR_TASK_ROW,[facts.value1,facts.value2],db).then(result=>result.results[0]??null),
        read7: (facts: {
            value1: string;
            value2: string;
        }) => nativePeoplePayrollReadAll<{
            id: string;
        }>(PEOPLE_PAYROLL_RD_CALENDAR_PERSON_ID,[facts.value1,facts.value2],db).then(result=>result.results[0]??null),
        write8: (facts: {
            value1: string | null;
            value2: string | null;
            value3: string;
            value4: number;
            value5: string;
            value6: string;
        }) => nativePeopleBatchB(db).prepReschedule(facts.value6,[facts.value1, facts.value2, facts.value3, facts.value4, facts.value5, facts.value6]).then(s=>s.run()),
        write9: (facts: {
            value1: string;
            value2: string;
            value3: string;
            value4: string;
            value5: number;
            value6: string;
            value7: number;
        }) => {
            if (!actor) throw new Error('CALENDAR_NOTIFICATION_ACTOR_REQUIRED');
            return nativeCalendarRetirementNotification(db, actor, facts);
        },
        write11: (facts: {
            value1: "completed" | "not_required";
            value2: string;
            value3: string;
            value4: string;
            value5: number;
            value6: string;
            value7: string;
        }) => nativePeopleBatchB(db).prepComplete(facts.value7,[facts.value1, facts.value2, facts.value3, facts.value4, facts.value5, facts.value5, facts.value6, facts.value7]).then(s=>s.run()),
        read25: (facts: {
            value1: string;
            value2: string;
        }) => nativePeoplePayrollReadAll<{
            assignee_id: string | null;
            responsibility: string;
        }>(PEOPLE_PAYROLL_RD_CALENDAR_TASK_ASSIGNEE,[facts.value1,facts.value2],db).then(result=>result.results[0]??null),
        read27: (facts: {
            value1: string;
            value2: string;
        }) => nativePeoplePayrollReadAll<{
            id: string;
        }>(PEOPLE_PAYROLL_RD_CALENDAR_UNLINKED_USER,[facts.value1,facts.value2],db).then(result=>result.results[0]??null) };
}
