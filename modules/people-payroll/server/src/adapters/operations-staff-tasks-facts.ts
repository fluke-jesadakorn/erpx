import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { type TaskDetail } from '@erpx/operations-server/public/staff-tasks-contract';
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_OPERATIONS_STAFF_TASK_DELEGATION_HISTORY } from './native-people-payroll-read';
export function StaffTasksPeoplePayrollFacts(database: SqlDatabase) {
    return { readTaskDetailDelegationHistory(companyId: string, id: string) {
            return nativePeoplePayrollReadAll<TaskDetail["delegationHistory"][number]>(PEOPLE_PAYROLL_RD_OPERATIONS_STAFF_TASK_DELEGATION_HISTORY, [companyId, id], database);
        } };
}
