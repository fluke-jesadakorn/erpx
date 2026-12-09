import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_COMPANY_ACCEPTANCE_INCOMPLETE_PLACEMENT} from './native-people-payroll-read';
export function companyAcceptanceFacts(db:SqlDatabase){return {
async incompletePlacement(companyId:string){return nativePeoplePayrollReadAll<{ count: number }>(PEOPLE_PAYROLL_RD_COMPANY_ACCEPTANCE_INCOMPLETE_PLACEMENT,[companyId],db).then(result=>result.results[0]??null);}
};}
