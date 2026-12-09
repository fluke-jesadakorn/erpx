import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_OPERATIONS_PEOPLE_EVALUATION_ROLE_PERIOD_HISTORY } from './native-people-payroll-read';
export function peopleEvaluationOperationsFacts(database: SqlDatabase) { return { readValidateEvaluationRolePeriodHistory(companyId: string, id: string) { return nativePeoplePayrollReadAll<{
        before_json: string;
        after_json: string;
        created_at: number;
    }>(PEOPLE_PAYROLL_RD_OPERATIONS_PEOPLE_EVALUATION_ROLE_PERIOD_HISTORY, [companyId, id], database); } }; }
