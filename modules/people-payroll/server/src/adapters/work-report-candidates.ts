import {expenseCompanyHistoryScope} from '@erpx/people-payroll-server/public/expense-company-history-scope';
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkReportCandidate} from "@erpx/work-projection-server/public/work-reports";
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_WORK_REPORT_EXPENSE_OPEN,PEOPLE_PAYROLL_RD_WORK_REPORT_EXPENSE_ENFORCED,PEOPLE_PAYROLL_RD_WORK_REPORT_LEAVE} from './native-people-payroll-read';
export async function workReportPeoplePayrollCandidates(db:SqlDatabase,companyId:string){const scope=await expenseCompanyHistoryScope(db,companyId);const [expense,leave]=await Promise.all([nativePeoplePayrollReadAll<WorkReportCandidate>(scope==='TRUE'?PEOPLE_PAYROLL_RD_WORK_REPORT_EXPENSE_OPEN:PEOPLE_PAYROLL_RD_WORK_REPORT_EXPENSE_ENFORCED,[companyId],db),nativePeoplePayrollReadAll<WorkReportCandidate>(PEOPLE_PAYROLL_RD_WORK_REPORT_LEAVE,[companyId],db)]);return [...expense.results,...leave.results];}
