import {peoplePayrollFinalOwnerProjections as benefitsFinalOwnerProjections} from "@erpx/benefits-server/public/people-payroll-final-owner-projections";
const benefitsFinalSources=benefitsFinalOwnerProjections();
import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import { nativePpStatement } from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import { ppRd26AttachmentTargetScopeSql } from './pp-read-tail-r26-sources';
import { attachAdvanceScope, attachCaseScope, attachFinalPayScope, attachPersonBranch, attachTaskScope } from './pp-read-tail-r69-native';
const sensitiveVersionKinds: Record<string, string> = {
  hr_evaluation_assessment: 'pp_attach_sensitive_evaluation',
  hr_person: 'pp_attach_sensitive_person',
  people_lifecycle_case: 'pp_attach_sensitive_lifecycle_case',
  people_clearance_task: 'pp_attach_sensitive_clearance_task',
  payroll_run: 'pp_attach_sensitive_payroll_run',
  payroll_advance: 'pp_attach_sensitive_payroll_advance',
  payroll_final_pay: 'pp_attach_sensitive_final_pay',
};
const sensitiveTables:Record<string,string>={hr_evaluation_assessment:"hr_evaluation_assessments",hr_person:"hr_people",people_lifecycle_case:"people_lifecycle_cases",people_clearance_task:"people_preparation_tasks",payroll_run:"hr_payroll_runs",payroll_advance:"hr_payroll_advances",payroll_final_pay:"hr_payroll_final_pay_preparations"};
const sensitiveRecordTables = new Set([
  "hr_evaluation_assessment",
  "hr_person",
  "people_lifecycle_case",
  "payroll_advance",
  "payroll_final_pay",
  "talent_candidate",
  "talent_offer",
  "learning_course",
  "learning_assignment",
  "benefit_plan",
  "benefit_dependent",
  "benefit_election",
]);

function sensitiveAttachmentTargetVersionGuard(
  db: SqlDatabase,
  commandId: string,
  targetType: string,
  targetId: string,
  companyId: string,
  version: number,
  index: number,
): SqlStatement | null {
  const table = sensitiveTables[targetType];
  if (!table) return null;
  return assertion(
    db,
    commandId,
    `sensitive-attachment-owner-${index}`,
    `EXISTS(SELECT 1 FROM ${table} WHERE id=? AND company_id=? AND version=?)`,
    [targetId, companyId, version],
  );
}
function sensitiveAttachmentRecordVersionStep(
  _db: SqlDatabase,
  targetType: string,
  targetId: string,
  expectedVersion: number,
  now = Date.now(),
): SqlStatement | null {
  if (!sensitiveRecordTables.has(targetType)) return null;
  // Table selection is fixed by this allow-list; the owner owns the SQL.
  const kind = sensitiveVersionKinds[targetType];
  if (!kind) return null;
  return nativePpStatement(kind).bind(now, targetId, expectedVersion);
}
export function SensitiveAttachmentPeoplePayrollFacts(db:SqlDatabase){return {
readHrPeople1:(facts:{userId:string;targetId:string;companyId:string;})=>attachPersonBranch<{
      company_id: string;
      user_id: string | null;
      version: number;
      branch_id: string | null;
      department_id: string | null;
      is_self: number;
    }>(db,facts.userId,facts.targetId,facts.companyId),
readPeopleLifecycleCases1:(facts:{targetId:string;companyId:string;})=>attachCaseScope<{
      company_id: string;
      version: number;
      branch_id: string | null;
      department_id: string | null;
    }>(db,facts.targetId,facts.companyId),
readPeoplePreparationTasks1:(facts:{targetId:string;companyId:string;})=>attachTaskScope<{
      company_id: string;
      version: number;
      status: string;
      assignee_id: string | null;
      completed_by: string | null;
      clearance_type: import("@erpx/people-payroll-ui/lib/retirement").ClearanceKind;
      branch_id: string | null;
      department_id: string | null;
    }>(db,facts.targetId,facts.companyId),
readHrPayrollRuns1:(facts:{targetId:string;companyId:string;})=>db.prepare(ppRd26AttachmentTargetScopeSql('hr_payroll_runs')).bind(facts.targetId,facts.companyId).first<{ company_id: string; branch_id: null; department_id: null; version: number }>(),
readHrPayrollAdvances1:(facts:{userId:string;targetId:string;companyId:string;})=>attachAdvanceScope<{
      company_id: string;
      version: number;
      status: string;
      requested_by: string;
      branch_id: string | null;
      department_id: string | null;
      is_self: number;
    }>(db,facts.userId,facts.targetId,facts.companyId),
readHrPayrollFinalPayPreparations1:(facts:{targetId:string;companyId:string;})=>attachFinalPayScope<{
      company_id: string;
      version: number;
      status: string;
      assignee_id: string | null;
      completed_by: string | null;
      clearance_type: import("@erpx/people-payroll-ui/lib/retirement").ClearanceKind;
      branch_id: string | null;
      department_id: string | null;
    }>(db,facts.targetId,facts.companyId),
readHrPeople2:(facts:{userId:string;targetId:string;companyId:string;})=>db.prepare(`SELECT p.company_id,p.version,NULL::text branch_id,NULL::text department_id,p.status,
        CASE WHEN EXISTS(SELECT 1 FROM hr_people h JOIN hr_engagements e ON e.person_id=h.id AND e.company_id=h.company_id WHERE h.company_id=p.company_id AND h.user_id=? AND h.status='active' AND h.merged_into_id IS NULL AND e.status='active') THEN 1 ELSE 0 END is_employee
      ${benefitsFinalSources.attachments_sensitive_facts_benefit_plans_p_from} WHERE p.id=? AND p.company_id=?`).bind(facts.userId,facts.targetId,facts.companyId).first<{
      company_id: string;
      version: number;
      branch_id: null;
      department_id: null;
      status: string;
      is_employee: number;
    }>(),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>sensitiveAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>sensitiveAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
