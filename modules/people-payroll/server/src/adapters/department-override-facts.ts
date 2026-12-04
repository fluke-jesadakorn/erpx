import {ppRd32TwoColProjection} from './pp-read-tail-r32-sources';
import {nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_DEPARTMENT_OVERRIDE_APPROVER_NAME} from './native-people-payroll-read';
import "server-only";
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
const tables={expense:'finance_expenses',leave:'leave_requests',overtime:'overtime_requests'} as const;
export async function departmentOverrideRecordVersion(db:SqlDatabase,companyId:string,kind:keyof typeof tables,id:string){return (await db.prepare(ppRd32TwoColProjection("version",tables[kind],"id","company_id")).bind(id,companyId).first<{version:number}>())?.version??null;}
export async function departmentOverrideApproverName(db:SqlDatabase,companyId:string,id:string){return (await nativePeoplePayrollReadAll<{legal_name:string}>(PEOPLE_PAYROLL_RD_DEPARTMENT_OVERRIDE_APPROVER_NAME,[companyId,id],db)).results[0]?.legal_name??null;}
export async function departmentOverrideOvertimeState(db:SqlDatabase,companyId:string,id:string){return (await db.prepare(ppRd32TwoColProjection("state","overtime_requests","id","company_id")).bind(id,companyId).first<{state:string}>())?.state??null;}
