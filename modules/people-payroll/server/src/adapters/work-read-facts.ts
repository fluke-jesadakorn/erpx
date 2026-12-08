import {peoplePackageEnforcementMode} from '@erpx/commercial-server/public/purchase-command-boundary';
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkRow} from "@erpx/work-projection-ui/lib/work-queue";
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_WORK_PENDING_LEAVE_OPEN,PEOPLE_PAYROLL_RD_WORK_PENDING_LEAVE_ENFORCED,PEOPLE_PAYROLL_RD_WORK_VISIBLE_LEAVE_OPEN,PEOPLE_PAYROLL_RD_WORK_VISIBLE_LEAVE_ENFORCED} from './native-people-payroll-read';
export function workReadPeoplePayrollFacts(db:SqlDatabase){return {pendingLeave:async(facts:{companyId:string;})=>nativePeoplePayrollReadAll<{id:string}>(await peoplePackageEnforcementMode()==='enforced'?PEOPLE_PAYROLL_RD_WORK_PENDING_LEAVE_ENFORCED:PEOPLE_PAYROLL_RD_WORK_PENDING_LEAVE_OPEN,[facts.companyId],db),
visibleLeave:async(facts:{companyId:string;userId:string;assignmentId:string;})=>nativePeoplePayrollReadAll<WorkRow>(await peoplePackageEnforcementMode()==='enforced'?PEOPLE_PAYROLL_RD_WORK_VISIBLE_LEAVE_ENFORCED:PEOPLE_PAYROLL_RD_WORK_VISIBLE_LEAVE_OPEN,[facts.companyId,facts.userId,facts.userId,facts.userId,facts.assignmentId,facts.userId,facts.assignmentId],db)};}
