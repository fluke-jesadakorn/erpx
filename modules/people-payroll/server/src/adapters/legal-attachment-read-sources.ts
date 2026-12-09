import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {workforceSourceReadLocks} from '@erpx/people-payroll-server/adapters/workforce-purchases';
import {nativePpLock} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {PP_LOCK_LEGAL_EXPENSE_SOURCES_SRE,PP_LOCK_LEGAL_PEOPLE_SHARE,PP_LOCK_LEGAL_APPROVALS_SRE} from './pp-lock-tail-r68-native';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_LEGAL_ATTACHMENT_LEAVE,PEOPLE_PAYROLL_RD_LEGAL_ATTACHMENT_CLAIM,PEOPLE_PAYROLL_RD_LEGAL_ATTACHMENT_PAYMENT} from './native-people-payroll-read';
export type LegalPeopleAttachmentType='expense_claim'|'expense_payment'|'leave_request';
/** These query-free leases protect native source/participant changes. They
 * neither purchase People nor replace the original Expense/Leave reader. */
export function legalPeopleAttachmentSourceLocks(database:SqlDatabase,kind:LegalPeopleAttachmentType){
 return [...(kind==='leave_request'?workforceSourceReadLocks(database):[nativePpLock(PP_LOCK_LEGAL_EXPENSE_SOURCES_SRE,[]).withContext({db:database}),nativePpLock(PP_LOCK_LEGAL_PEOPLE_SHARE,[]).withContext({db:database})]),nativePpLock(PP_LOCK_LEGAL_APPROVALS_SRE,[]).withContext({db:database})];
}
const sourceKinds:Record<LegalPeopleAttachmentType,string>={leave_request:PEOPLE_PAYROLL_RD_LEGAL_ATTACHMENT_LEAVE,expense_claim:PEOPLE_PAYROLL_RD_LEGAL_ATTACHMENT_CLAIM,expense_payment:PEOPLE_PAYROLL_RD_LEGAL_ATTACHMENT_PAYMENT};
export function legalPeopleAttachmentSourceImage(database:SqlDatabase,companyId:string,kind:LegalPeopleAttachmentType,id:string){return nativePeoplePayrollReadAll<{image:string}>(sourceKinds[kind],[id,companyId],database).then(result=>result.results[0]?.image??null);}
