import {legalReadScope} from '@erpx/legal-server/adapters/purchases';
import {legalItemSelectSql} from '../legal-read-tail-r16-sources';
import { legalEnvelopeSignerReadHead } from '../legal-read-tail-r43-sources';
import contract from '../legal-integrations-sources.json' with {type:'json'};
import {nativeLegalReadAll,LEGAL_RD_INTEGRATIONS_RECORDS_N_OPEN,LEGAL_RD_INTEGRATIONS_RECORDS_N_ENF,LEGAL_RD_INTEGRATIONS_RECORDS_N_MGR,LEGAL_RD_INTEGRATIONS_RECORDS_R_OPEN,LEGAL_RD_INTEGRATIONS_RECORDS_R_ENF,LEGAL_RD_INTEGRATIONS_RECORDS_R_MGR,LEGAL_RD_INTEGRATIONS_APPROVALS_N_OPEN,LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENF,LEGAL_RD_INTEGRATIONS_APPROVALS_N_MGR,LEGAL_RD_INTEGRATIONS_APPROVALS_R_OPEN,LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENF,LEGAL_RD_INTEGRATIONS_APPROVALS_R_MGR,LEGAL_RD_INTEGRATIONS_CALENDAR_N_OPEN,LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENF,LEGAL_RD_INTEGRATIONS_CALENDAR_N_MGR,LEGAL_RD_INTEGRATIONS_CALENDAR_R_OPEN,LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENF,LEGAL_RD_INTEGRATIONS_CALENDAR_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_OPEN,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_ENF,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_ENF,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_MGR,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_MGR,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_RECORDS_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_RECORDS_N_MGR_PROD,LEGAL_RD_INTEGRATIONS_RECORDS_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_RECORDS_R_MGR_PROD,LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_APPROVALS_N_MGR_PROD,LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_APPROVALS_R_MGR_PROD,LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENF_PROD,LEGAL_RD_INTEGRATIONS_CALENDAR_N_MGR_PROD,LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENF_PROD,LEGAL_RD_INTEGRATIONS_CALENDAR_R_MGR_PROD} from '../native-legal-read';
import {scheduledFeaturePredicate} from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate} from "@erpx/platform-administration-server/public/engineering-verification";
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEGAL_INTEGRATIONS_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};
import {filterLegalPurchasedWork} from '@erpx/legal-server/adapters/work-purchases';
import { finalRootOwnerProjectionSources as workflowProjectionSources } from "@erpx/workflow-server/public/final-root-owner-projection-sources";
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import {featureSpecs} from "@erpx/legal-ui/lib/legal/features";
import type {CalendarQuery} from "@erpx/work-projection-ui/lib/calendar";
import type {LegalItem} from "@erpx/legal-server/domain/model";
import {visibility} from "@erpx/legal-server/adapters/legal/access";
import {createLegalIntegrations} from "@erpx/legal-server/application/integrations";
const INTEGRATION_KINDS={
  records:{n:{open:LEGAL_RD_INTEGRATIONS_RECORDS_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_RECORDS_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_RECORDS_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_RECORDS_N_ENF_PROD,mgrProd:LEGAL_RD_INTEGRATIONS_RECORDS_N_MGR_PROD},r:{open:LEGAL_RD_INTEGRATIONS_RECORDS_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_RECORDS_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_RECORDS_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_RECORDS_R_ENF_PROD,mgrProd:LEGAL_RD_INTEGRATIONS_RECORDS_R_MGR_PROD}},
  approvals:{n:{open:LEGAL_RD_INTEGRATIONS_APPROVALS_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_APPROVALS_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENF_PROD,mgrProd:LEGAL_RD_INTEGRATIONS_APPROVALS_N_MGR_PROD},r:{open:LEGAL_RD_INTEGRATIONS_APPROVALS_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_APPROVALS_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENF_PROD,mgrProd:LEGAL_RD_INTEGRATIONS_APPROVALS_R_MGR_PROD}},
  calendar:{n:{open:LEGAL_RD_INTEGRATIONS_CALENDAR_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_CALENDAR_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENF_PROD,mgrProd:LEGAL_RD_INTEGRATIONS_CALENDAR_N_MGR_PROD},r:{open:LEGAL_RD_INTEGRATIONS_CALENDAR_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_CALENDAR_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENF_PROD,mgrProd:LEGAL_RD_INTEGRATIONS_CALENDAR_R_MGR_PROD}},
} as const;
const TASK_KINDS={
  case_event:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_ENF_PROD}},
  compliance_action:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_ENF_PROD}},
  privacy_case:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_ENF_PROD}},
  corporate_action:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_ENF_PROD}},
  ip_action:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_ENF_PROD}},
  counsel_entry:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_ENF_PROD}},
  schedule:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_ENF_PROD}},
  custody:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_ENF_PROD}},
  policy_ack:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_ENF_PROD}},
  intake:{n:{open:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_ENF_PROD},r:{open:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_OPEN,enf:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_ENF,mgr:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_MGR,enfProd:LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_ENF_PROD}},
} as const;
// Exact gated dispatch (Legal precedent: kinds freeze the non-production
// scheduled render). Any other purchase/scheduled shape keeps the retained
// TypeScript builders below verbatim.
function integrationsKind(family:keyof typeof INTEGRATION_KINDS,a:WorkContext,purchase:{where:string}){
  const requester=a.role==='legal_requester'?'r':'n';
  if(purchase.where==='TRUE')return INTEGRATION_KINDS[family][requester].open;
  const scheduled=scheduledFeaturePredicate('i.company_id','legal');
  const manager=!a.branchId&&!a.departmentId&&hasPermission(a,'legal.manage');
  if(scheduled==='TRUE'){
    if(manager&&purchase.where.endsWith("OR i.kind IN ('rule','template'))"))return INTEGRATION_KINDS[family][requester].mgr;
    if(!manager&&purchase.where.endsWith('AND TRUE'))return INTEGRATION_KINDS[family][requester].enf;
    return null;
  }
  if(process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled.startsWith('EXISTS(')&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")){
    if(manager&&purchase.where.endsWith(`(${scheduled} OR i.kind IN ('rule','template'))`))return INTEGRATION_KINDS[family][requester].mgrProd;
    if(!manager&&purchase.where.endsWith(`AND ${scheduled}`))return INTEGRATION_KINDS[family][requester].enfProd;
  }
  return null;
}
function application(db:SqlDatabase,a:WorkContext){const v=visibility(a);let purchase:ReturnType<typeof legalReadScope>|undefined;const readScope=()=>purchase??=legalReadScope(db,a);return createLegalIntegrations({canRead:()=>hasPermission(a,"legal.read"),canEdit:()=>hasPermission(a,"legal.edit"),canApprove:()=>hasPermission(a,"legal.approve"),clock:{now:()=>Date.now()},featureCategories:Object.keys(featureSpecs),repository:{records:async(now)=>{const purchase=await readScope();const kind=integrationsKind('records',a,purchase);if(kind)return nativeLegalReadAll<LegalItem>(kind,[...v.values,a.userId,a.userId,now,a.userId],db);return db
      .prepare(
        `${legalItemSelectSql}${v.sql} AND ${purchase.where} AND i.state NOT IN ('archived','closed','cancelled','terminated','expired','completed') AND (i.owner_id=? OR i.created_by=? OR EXISTS(${legalEnvelopeSignerReadHead('1')}e.item_id=i.id AND e.state='sent' AND e.expires_at>? AND s.user_id=? AND s.state='pending')) ORDER BY i.updated_at DESC LIMIT 200`,
      )
      .bind(...v.values, a.userId, a.userId, now, a.userId)
      .all<LegalItem>();},tasks:async(category)=>{const purchase=await readScope();const taskKinds=TASK_KINDS[category as keyof typeof TASK_KINDS]?.[a.role==='legal_requester'?'r':'n'];const scheduledProd=scheduledFeaturePredicate('i.company_id','legal');const kind=purchase.where==='TRUE'?taskKinds?.open:!a.branchId&&!a.departmentId&&hasPermission(a,'legal.manage')&&scheduledFeaturePredicate('i.company_id','legal')==='TRUE'&&purchase.where.endsWith("OR i.kind IN ('rule','template'))")?taskKinds?.mgr:scheduledFeaturePredicate('i.company_id','legal')==='TRUE'&&!(!a.branchId&&!a.departmentId&&hasPermission(a,'legal.manage'))&&purchase.where.endsWith('AND TRUE')?taskKinds?.enf:process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduledProd.startsWith('EXISTS(')&&scheduledProd.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")&&!(!a.branchId&&!a.departmentId&&hasPermission(a,'legal.manage'))&&purchase.where.endsWith(`AND ${scheduledProd}`)?taskKinds?.enfProd:undefined;if(kind)return nativeLegalReadAll<{id:string;item_id:string;title:string;record_title:string;state:string;updated_at:number}>(kind,[...v.values,a.userId],db);return db
        .prepare(
          fill(contract.tasks,{table:featureSpecs[category as keyof typeof featureSpecs].table,visibility:v.sql,purchase:purchase.where}),
        )
        .bind(...v.values, a.userId)
        .all<{
          id: string;
          item_id: string;
          title: string;
          record_title: string;
          state: string;
          updated_at: number;
        }>();},approvals:async()=>{const purchase=await readScope();const kind=integrationsKind('approvals',a,purchase);if(kind)return nativeLegalReadAll<LegalItem>(kind,[...v.values,a.userId],db);return db
      .prepare(
        fill(contract.approvals,{approvalInstances:workflowProjectionSources.approval_instances,approvalSteps:workflowProjectionSources.approval_steps,visibility:v.sql,purchase:purchase.where}),
      )
      .bind(...v.values, a.userId)
      .all<LegalItem>();},calendar:async(q,from,to,take)=>{const purchase=await readScope();const kind=integrationsKind('calendar',a,purchase);if(kind)return nativeLegalReadAll<LegalItem & { item_id: string }>(kind,[...v.values,from,to,q.mode ?? "mine",a.userId,q.search,q.search,take],db);return db
      .prepare(
        fill(contract.calendarRows,{sources:[contract.calendarBase,...Object.values(featureSpecs).map(spec=>fill(contract.calendarFeature,{table:spec.table}))].join(" UNION ALL "),visibility:v.sql.replace("lm.item_id=i.id", "lm.item_id=i.item_id"),purchase:purchase.where}),
      )
      .bind(
        ...v.values,
        from,
        to,
        q.mode ?? "mine",
        a.userId,
        q.search,
        q.search,
        take,
      )
      .all<LegalItem & { item_id: string }>();}}});}
export async function legalWork(db:SqlDatabase,a:WorkContext){return filterLegalPurchasedWork(db,a,await application(db,a).legalWork(a));}
export function legalCalendar(db:SqlDatabase,a:WorkContext,q:CalendarQuery,from:string,to:string,take:number){return application(db,a).legalCalendar(a,q,from,to,take);}
