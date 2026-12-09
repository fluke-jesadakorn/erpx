import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeTalentGuard,nativeTalentReadFirst,nativeTalentWriteStatement,TALENT_WRITE_ATTACHMENT_VERSION_CANDIDATE,TALENT_WRITE_ATTACHMENT_VERSION_OFFER} from "./native-talent-read";
// Table selection is fixed by this allow-list; the owner write registry owns the SQL.
const sensitiveVersionKinds:Record<string,string>={talent_candidate:TALENT_WRITE_ATTACHMENT_VERSION_CANDIDATE,talent_offer:TALENT_WRITE_ATTACHMENT_VERSION_OFFER};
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
  if (!sensitiveVersionKinds[targetType]) return null;
  const kind = targetType === "talent_offer"
    ? "talent_gd_sensitive_offer_version"
    : "talent_gd_sensitive_candidate_version";
  return nativeTalentGuard(
    db,
    commandId,
    `sensitive-attachment-owner-${index}`,
    kind,
    [targetId, companyId, version],
  );
}
function sensitiveAttachmentRecordVersionStep(
  db: SqlDatabase,
  targetType: string,
  targetId: string,
  expectedVersion: number,
  now = Date.now(),
): SqlStatement | null {
  if (!sensitiveRecordTables.has(targetType)) return null;
  const kind = sensitiveVersionKinds[targetType];
  if(!kind)return null;
  return nativeTalentWriteStatement(db, kind, [now, targetId, expectedVersion]);
}
export function SensitiveAttachmentTalentFacts(db:SqlDatabase){return {
readTalentApplications1:(facts:{userId:string;userId2:string;userId3:string;targetId:string;companyId:string;})=>nativeTalentReadFirst<{
      company_id: string;
      version: number;
      owner_branch_id: string | null;
      owner_department_id: string | null;
      is_owner: number;
    }>('talent_rd_sensitive_applications',[facts.userId,facts.userId2,facts.userId3,facts.targetId,facts.companyId],db),
readTalentOffers1:(facts:{targetId:string;companyId:string;})=>nativeTalentReadFirst<{
      company_id: string;
      version: number;
      branch_id: string | null;
      department_id: string | null;
      owner_id: string;
      pending_hire_delivery: number;
    }>('talent_rd_sensitive_offer',[facts.targetId,facts.companyId],db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>sensitiveAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>sensitiveAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
