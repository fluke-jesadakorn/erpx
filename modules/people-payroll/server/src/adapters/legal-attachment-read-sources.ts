import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {workforceSourceReadLocks} from '@erpx/people-payroll-server/adapters/workforce-purchases';
import {nativePpLock} from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {PP_LOCK_LEGAL_EXPENSE_SOURCES_SRE,PP_LOCK_LEGAL_PEOPLE_SHARE,PP_LOCK_LEGAL_APPROVALS_SRE} from './pp-lock-tail-r68-native';
export type LegalPeopleAttachmentType='expense_claim'|'expense_payment'|'leave_request';
/** These query-free leases protect native source/participant changes. They
 * neither purchase People nor replace the original Expense/Leave reader. */
export function legalPeopleAttachmentSourceLocks(database:SqlDatabase,kind:LegalPeopleAttachmentType){
 return [...(kind==='leave_request'?workforceSourceReadLocks(database):[nativePpLock(PP_LOCK_LEGAL_EXPENSE_SOURCES_SRE,[]).withContext({db:database}),nativePpLock(PP_LOCK_LEGAL_PEOPLE_SHARE,[]).withContext({db:database})]),nativePpLock(PP_LOCK_LEGAL_APPROVALS_SRE,[]).withContext({db:database})];
}
export function legalPeopleAttachmentSourceImage(database:SqlDatabase,companyId:string,kind:LegalPeopleAttachmentType,id:string){
 const approvals=(alias:string)=>`(SELECT jsonb_agg(jsonb_build_object('instance',to_jsonb(i),'steps',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.id) FROM approval_steps s WHERE s.instance_id=i.id),'decisions',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM approval_decisions d WHERE d.instance_id=i.id)) ORDER BY i.id) FROM approval_instances i WHERE i.record_id=${alias}.id AND i.company_id=${alias}.company_id)`;
 if(kind==='leave_request')return database.prepare(`SELECT jsonb_build_object('request',to_jsonb(l),'person',to_jsonb(p),'engagement',to_jsonb(e),'type',to_jsonb(t),'segments',(SELECT jsonb_agg(to_jsonb(s) ORDER BY to_jsonb(s)::text) FROM leave_day_segments s WHERE s.request_id=l.id),'balances',(SELECT jsonb_agg(to_jsonb(b) ORDER BY b.id) FROM leave_balance_entries b WHERE b.request_id=l.id),'approvals',${approvals('l')})::text image FROM leave_requests l LEFT JOIN hr_engagements e ON e.id=l.engagement_id AND e.company_id=l.company_id LEFT JOIN hr_people p ON p.id=e.person_id AND p.company_id=e.company_id LEFT JOIN leave_types t ON t.id=l.leave_type_id AND t.company_id=l.company_id WHERE l.id=? AND l.company_id=?`).bind(id,companyId).first<string>('image');
 const from=kind==='expense_payment'?'expense_payment_drafts d JOIN finance_expenses x ON x.id=d.expense_id AND x.company_id=d.company_id':'finance_expenses x',root=kind==='expense_payment'?'d':'x';
 return database.prepare(`SELECT jsonb_build_object('expense',to_jsonb(x),${kind==='expense_payment'?"'payment',to_jsonb(d),":''}'person',to_jsonb(p),'decisions',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM expense_decisions d WHERE d.expense_id=x.id),'payments',(SELECT jsonb_agg(to_jsonb(pay) ORDER BY pay.id) FROM expense_payment_drafts pay WHERE pay.expense_id=x.id AND pay.company_id=x.company_id),'approvals',${approvals('x')})::text image FROM ${from} LEFT JOIN hr_people p ON p.id=x.employee_id AND p.company_id=x.company_id WHERE ${root}.id=? AND ${root}.company_id=?`).bind(id,companyId).first<string>('image');
}
