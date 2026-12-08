import {peoplePayrollFinalOwnerProjections as organizationFinalOwnerProjections} from "@erpx/organization-server/public/people-payroll-final-owner-projections";
const organizationFinalSources=organizationFinalOwnerProjections();
import {peoplePayrollFinalOwnerProjections as workflowFinalOwnerProjections} from "@erpx/workflow-server/public/people-payroll-final-owner-projections";
const workflowFinalSources=workflowFinalOwnerProjections();
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {ppRd28ApprovalChainSql} from './pp-read-tail-r28-sources';
import {ppRd32TwoColProjection} from './pp-read-tail-r32-sources';
import {nativePpGuard} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_EXPENSE_LEGACY_TWO_COLUMN,PEOPLE_PAYROLL_RD_EXPENSE_REROUTE_EFFECT,PEOPLE_PAYROLL_RD_EXPENSE_REROUTE_CLAIM} from './native-people-payroll-read';
export function createApprovalsSourceRepository(database:SqlDatabase){return {guard4(key:string,value:"override-current-chain",companyId:string,assignedUserId:string,companyId2:string,companyId3:string,userId:string){return nativePpGuard("pp_guard_expense_approval_chain",key,value,[companyId,assignedUserId,companyId2,companyId3,userId]);},
readInitializeLegacyApprovalExpense(record_id:string,company_id:string){return nativePeoplePayrollReadAll<{ created_by: string; prepared_by: string | null }>(PEOPLE_PAYROLL_RD_EXPENSE_LEGACY_TWO_COLUMN,[record_id,company_id],database).then(result=>result.results[0]);},
guard35(key:string,value:"override-reporting-chain",companyId:string,approver_user_id:string,companyId2:string,companyId3:string,userId:string){return nativePpGuard("pp_guard_expense_approval_chain",key,value,[companyId,approver_user_id,companyId2,companyId3,userId]);},
guard37(key:string,value:"override-expense-preparer",id:string,company_id:string,userId:string,userId2:string){return nativePpGuard("pp_guard_expense_preparer_separation",key,value,[id,company_id,userId,userId2]);},
guard38(key:string,value:"expense-separation",id:string,userId:string,userId2:string,id2:string,ordinal:number,userId3:string){return nativePpGuard("pp_guard_expense_separation",key,value,[id,userId,userId2,id2,ordinal,userId3]);},
readRerouteApprovalEffect(record_id:string,approverUserId:string,approverUserId2:string){return nativePeoplePayrollReadAll<Record<string,unknown>>(PEOPLE_PAYROLL_RD_EXPENSE_REROUTE_EFFECT,[record_id,approverUserId,approverUserId2],database).then(result=>result.results[0]);},
readRerouteApprovalClaim(record_id:string,company_id:string){return nativePeoplePayrollReadAll<{ claimant_user_id: string; prepared_by: string }>(PEOPLE_PAYROLL_RD_EXPENSE_REROUTE_CLAIM,[record_id,company_id],database).then(result=>result.results[0]);}};}
