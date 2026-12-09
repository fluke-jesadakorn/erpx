import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_IAM_SUBJECT_FACTS } from './native-people-payroll-read';
export async function internalAccessPeople(database: SqlDatabase, companyId: string) {
  return (await nativePeoplePayrollReadAll<{personId:string;name:string;email:string;userId:string|null;departmentId:string|null;status:string}>(PEOPLE_PAYROLL_RD_IAM_SUBJECT_FACTS, [companyId], database)).results;
}
