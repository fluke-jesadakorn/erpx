import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {peoplePackageEnforcementMode} from "@erpx/commercial-server/public/purchase-command-boundary";
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_CAL_LEAVE_ROWS_OPEN,PEOPLE_PAYROLL_RD_CAL_LEAVE_ROWS_ENFORCED,PEOPLE_PAYROLL_RD_CAL_HOLIDAYS_OPEN,PEOPLE_PAYROLL_RD_CAL_HOLIDAYS_ENFORCED} from "./native-people-payroll-read";
export function calendarLeavePeoplePayrollFacts(db: SqlDatabase) {
    return { read1: async(facts: {
            value1: string;
            value2: string;
            value3: string;
            value4: string;
            value5: string;
            value6: string;
            value7: boolean;
            value8: string | null;
            value9: string;
            value10: number;
        }) => {
            return nativePeoplePayrollReadAll<{
                id: string;
                person_id: string;
                name: string;
                start_date: string;
                end_date: string | null;
                days: number;
                state: string;
                version: number;
                branch_id: string | null;
                department_id: string | null;
                full_detail: boolean;
                leave_date: string | null;
                segment: string | null;
                timezone: string;
            }>(await peoplePackageEnforcementMode()==='enforced'?PEOPLE_PAYROLL_RD_CAL_LEAVE_ROWS_ENFORCED:PEOPLE_PAYROLL_RD_CAL_LEAVE_ROWS_OPEN,[facts.value1, facts.value1, facts.value1, facts.value2, facts.value3, facts.value4, facts.value5, facts.value3, facts.value6, facts.value7, facts.value8, facts.value8, facts.value9, facts.value9, facts.value9, facts.value10],db).then(result => result.results);
        },
        read2: async(facts: {
            value1: string;
            value2: string;
            value3: string;
            value4: string;
            value5: string | null;
            value6: boolean;
            value7: string;
            value8: string;
            value9: number;
        }) => {
            return nativePeoplePayrollReadAll<{
                id: string;
                name: string;
                holiday_date: string;
                timezone: string;
                calendar: string;
                participants: string | {
                    id: string;
                    name: string;
                }[];
                department_id: string | null;
                branch_id: string | null;
            }>(await peoplePackageEnforcementMode()==='enforced'?PEOPLE_PAYROLL_RD_CAL_HOLIDAYS_ENFORCED:PEOPLE_PAYROLL_RD_CAL_HOLIDAYS_OPEN,[facts.value1, facts.value2, facts.value3, facts.value4, facts.value5, facts.value5, facts.value6, facts.value7, facts.value8, facts.value8, facts.value8, facts.value9],db).then(result => result.results);
        } };
}
