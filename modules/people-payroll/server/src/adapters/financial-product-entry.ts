import { PP_RD21_CLOCK_NOW_MS_SQL } from './pp-read-tail-r21-sources';
import 'server-only';
import {createHash} from 'node:crypto';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {loadIamAuthority} from '@erpx/identity-access-server/public/iam-store';
import {currentAssignmentReadScope} from '@erpx/identity-access-server/public/record-source-authority';
import {effectiveWorkModules} from '@erpx/identity-access-server/public/rules/work-modules';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {readPurchasedAccess} from '@erpx/commercial-server/public/purchase-command-boundary';
import type {StaffActor} from '@erpx/operations-server/public/staff-policy';
import {expenseVisibleRecordIds} from '@erpx/people-payroll-server/adapters/expense-read';
import {peopleFinancialPresentationAllowed,type PeopleFinancialEntry} from '@erpx/people-payroll-server/domain/financial-product-entry';
import {moduleRegistry} from '@erpx/platform-catalogue/module-registry';
import {isReleaseModule} from '@erpx/platform-shared-ui/lib/hospitality-rollout';
import {engineeringVerificationPredicate} from '@erpx/platform-administration-server/public/engineering-verification';
import artifact from '@erpx/platform-catalogue/release-artifact.json';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_EXPENSE_NOHR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_EXPENSE_HR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_PAYROLL_NOHR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_PAYROLL_HR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_EXPENSE_NOHR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_EXPENSE_HR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_PAYROLL_NOHR,PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_PAYROLL_HR} from './native-people-payroll-read';
export type PeopleFinancialProductScope={companyId:string;branchId:string|null;departmentId:string|null;userId:string;assignmentId:string;assignmentVersion:number;role:string;sessionId:string;beta?:boolean};
/** Read-only candidate proof before Work selection. The original IAM, actual
 * module ceiling and native record reader authorize only these owner pages;
 * this does not construct an acting WorkContext or grant general discovery. */
export async function peopleFinancialProductEntry(database:SqlDatabase,scope:PeopleFinancialProductScope,target:PeopleFinancialEntry){
 if(scope.beta||scope.branchId||scope.departmentId||!scope.sessionId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;
 let iam:Awaited<ReturnType<typeof loadIamAuthority>>;
 try{iam=await loadIamAuthority(database,scope.companyId,scope.userId,scope.role,scope.sessionId);}
 catch(error){if(error instanceof ApiError&&[401,403].includes(error.status))return null;throw error;}
 const capability=target.kind==='expense'?'people.expenses':'people.payroll';
 const purchase=await readPurchasedAccess(database,'enforced',{companyId:scope.companyId,capability});
 if(!purchase.history)return null;
 const actor:StaffActor={userId:scope.userId,assignmentId:scope.assignmentId,role:scope.role,companyId:scope.companyId,branchId:null,departmentId:null,iam};
 const current=currentAssignmentReadScope(actor,'workforce_actor_scope');
 const scheduledEngineering=(moduleId:string)=>moduleRegistry.some(module=>module.id===moduleId)?engineeringVerificationPredicate('engineering_subject.company_id'):'FALSE';
 const hr=iam.hrAppointmentVersion!==undefined;
 const nativeKind=process.env.NODE_ENV!=='production'?(target.kind==='payroll'?(hr?PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_PAYROLL_HR:PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_PAYROLL_NOHR):(hr?PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_EXPENSE_HR:PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_DEV_EXPENSE_NOHR)):artifact.softwareVersion==='unbuilt'&&['people_payroll','finance'].every(moduleId=>scheduledEngineering(moduleId)==='FALSE'&&isReleaseModule(moduleId)===true)?(target.kind==='payroll'?(hr?PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_PAYROLL_HR:PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_PAYROLL_NOHR):(hr?PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_EXPENSE_HR:PEOPLE_PAYROLL_RD_FINANCIAL_PRODUCT_ENTRY_PROD_UNBUILT_EXPENSE_NOHR)):null;
 const query=`WITH people_financial_clock AS MATERIALIZED${PP_RD21_CLOCK_NOW_MS_SQL}
 SELECT a.modules_json FROM assignments a CROSS JOIN(SELECT ?::text company_id,NULL::text branch_id,NULL::text department_id)workforce_actor_scope CROSS JOIN people_financial_clock
 WHERE a.id=? AND a.user_id=? AND a.role=? AND a.company_id=workforce_actor_scope.company_id AND a.scope_kind='holding' AND a.version=?
 AND (${current.where})
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions revoked WHERE revoked.session_id=? AND revoked.company_id=workforce_actor_scope.company_id AND revoked.user_id=a.user_id)
 AND ${['people_payroll','finance'].map(feature=>scheduledFeaturePredicate('workforce_actor_scope.company_id',feature)).join(' AND ')}
 AND ${purchasedCapabilityPredicate('workforce_actor_scope.company_id',capability,'history','people_financial_clock.now_ms')}
 AND (?::text IS NULL OR ${target.kind==='payroll'?'EXISTS(SELECT 1 FROM hr_payroll_runs r WHERE r.id=? AND r.company_id=workforce_actor_scope.company_id)':'EXISTS(SELECT 1 FROM finance_expenses e WHERE e.id=? AND e.company_id=workforce_actor_scope.company_id)'})`;
 const binds=[scope.companyId,scope.assignmentId,scope.userId,scope.role,scope.assignmentVersion,...current.args,scope.sessionId,target.id??null,target.id??null];
 const bind=()=>database.prepare(query).bind(...binds);
 const row=await (nativeKind?(await nativePeoplePayrollReadAll<{modules_json:string|string[]}>(nativeKind,binds,database)).results[0]??null:await bind().first<{modules_json:string|string[]}>()) as {modules_json:string|string[]}|null;if(!row)return null;
 const assigned=typeof row.modules_json==='string'?JSON.parse(row.modules_json) as string[]:row.modules_json;
 const modules=effectiveWorkModules(scope.role,assigned,iam.permissions,false);
 if(!peopleFinancialPresentationAllowed({scopeKind:'holding',beta:false,modules,permissions:iam.permissions},target.kind))return null;
 // Reuse the original Expense visibility+second-stage reader, including
 // cancelled-parent native payment duties. Inspection performs no Flow writes.
 if(target.kind==='expense'&&target.id&&!(await expenseVisibleRecordIds(database,actor,[target.id],true)).has(target.id))return null;
 const final=await (nativeKind?(await nativePeoplePayrollReadAll<{modules_json:string|string[]}>(nativeKind,binds,database)).results[0]??null:await bind().first<{modules_json:string|string[]}>()) as {modules_json:string|string[]}|null;
 if(!final||JSON.stringify(final.modules_json)!==JSON.stringify(row.modules_json))return null;
 return {revision:createHash('sha256').update(JSON.stringify([scope,target,iam.identityVersion,iam.roleRevision,iam.hrAppointmentVersion,modules,purchase.revision])).digest('hex'),purchasePurpose:'history' as const};
}
