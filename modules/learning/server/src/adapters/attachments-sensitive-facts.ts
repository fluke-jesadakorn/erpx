import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {LEARNING_GUARD_SENSITIVE_ATTACHMENT_ASSIGNMENT_VERSION,LEARNING_GUARD_SENSITIVE_ATTACHMENT_COURSE_VERSION,LEARNING_RD_SENSITIVE_LEARNING_ASSIGNMENT,LEARNING_RD_SENSITIVE_LEARNING_COURSE,LEARNING_WR_SENSITIVE_ATTACHMENT_ASSIGNMENT_VERSION,LEARNING_WR_SENSITIVE_ATTACHMENT_COURSE_VERSION,nativeLearningGuard,nativeLearningReadFirst,nativeLearningWrite} from "./native-learning-plan";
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
const learningTables={
  learning_course:{read:LEARNING_RD_SENSITIVE_LEARNING_COURSE,guard:LEARNING_GUARD_SENSITIVE_ATTACHMENT_COURSE_VERSION,write:LEARNING_WR_SENSITIVE_ATTACHMENT_COURSE_VERSION},
  learning_assignment:{read:LEARNING_RD_SENSITIVE_LEARNING_ASSIGNMENT,guard:LEARNING_GUARD_SENSITIVE_ATTACHMENT_ASSIGNMENT_VERSION,write:LEARNING_WR_SENSITIVE_ATTACHMENT_ASSIGNMENT_VERSION},
} as const;

function sensitiveAttachmentTargetVersionGuard(
  db: SqlDatabase,
  commandId: string,
  targetType: string,
  targetId: string,
  companyId: string,
  version: number,
  index: number,
): SqlStatement | null {
  const kinds=learningTables[targetType as keyof typeof learningTables];
  if (!kinds) return null;
  return nativeLearningGuard(kinds.guard, commandId, `sensitive-attachment-owner-${index}`, [targetId, companyId, version], db);
}
function sensitiveAttachmentRecordVersionStep(
  db: SqlDatabase,
  targetType: string,
  targetId: string,
  expectedVersion: number,
  now = Date.now(),
): SqlStatement | null {
  if (!sensitiveRecordTables.has(targetType)) return null;
  const kinds=learningTables[targetType as keyof typeof learningTables];
  if(!kinds)return null;
  return nativeLearningWrite(kinds.write,[now,targetId,expectedVersion],db);
}
export function SensitiveAttachmentLearningFacts(db:SqlDatabase){return {
readLearningAssignments1:(facts:{userId:string;targetId:string;companyId:string;})=>nativeLearningReadFirst<{
      company_id: string;
      version: number;
      branch_id: null;
      department_id: null;
      status: string;
      is_learner: number;
    }>(learningTables.learning_course.read,[facts.userId,facts.targetId,facts.companyId],db),
readLearningAssignments2:(facts:{userId:string;targetId:string;companyId:string;})=>nativeLearningReadFirst<{
      company_id: string;
      version: number;
      branch_id: string | null;
      department_id: string | null;
      status: string;
      learner_id: string;
      is_learner: number;
    }>(learningTables.learning_assignment.read,[facts.userId,facts.targetId,facts.companyId],db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>sensitiveAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>sensitiveAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
