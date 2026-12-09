import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_PROFILE_WORK_MEMBER} from './native-people-payroll-read';
export async function memberProfileWork(write:SqlDatabase,userId:string){
    return (await nativePeoplePayrollReadAll<{company_name:string;job_title:string|null}>(PEOPLE_PAYROLL_RD_PROFILE_WORK_MEMBER,[userId,userId],write)).results;
}
