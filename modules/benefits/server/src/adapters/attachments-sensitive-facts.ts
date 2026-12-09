import {nativeBenefitGuard,nativeBenefitReadFirst,nativeBenefitWriteStatement,GUARD_ATTACHMENT_DEPENDENT_VERSION,GUARD_ATTACHMENT_ELECTION_VERSION,GUARD_ATTACHMENT_PLAN_VERSION,WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT,WRITE_ATTACHMENT_VERSION_STEP_ELECTION,WRITE_ATTACHMENT_VERSION_STEP_PLAN,RD_ATTACHMENT_BENEFIT_DEPENDENTS,RD_ATTACHMENT_BENEFIT_ELECTIONS} from "@erpx/benefits-server/adapters/native-benefit-read";
import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
const versionSteps:Record<string,string>={benefit_plan:WRITE_ATTACHMENT_VERSION_STEP_PLAN,benefit_dependent:WRITE_ATTACHMENT_VERSION_STEP_DEPENDENT,benefit_election:WRITE_ATTACHMENT_VERSION_STEP_ELECTION};
const versionGuards:Record<string,string>={benefit_plan:GUARD_ATTACHMENT_PLAN_VERSION,benefit_dependent:GUARD_ATTACHMENT_DEPENDENT_VERSION,benefit_election:GUARD_ATTACHMENT_ELECTION_VERSION};
type SensitiveFact={company_id:string;version:number;status:string;branch_id:string|null;department_id:string|null;is_owner:number};

function sensitiveAttachmentTargetVersionGuard(
  db: SqlDatabase,
  commandId: string,
  targetType: string,
  targetId: string,
  companyId: string,
  version: number,
  index: number,
): SqlStatement | null {
  const kind = versionGuards[targetType];
  if (!kind) return null;
  return nativeBenefitGuard(
    db,
    kind,
    commandId,
    `sensitive-attachment-owner-${index}`,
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
  const kind = versionSteps[targetType];
  if(!kind)return null;
  return nativeBenefitWriteStatement(db, kind, [now, targetId, expectedVersion]);
}
/** The dependent/election point reads are owned by the native Benefits read
 * plan registry; no TypeScript SQL remains for the pair. */
export function SensitiveAttachmentBenefitsFacts(db:SqlDatabase){return {
readBenefitDependents1:(facts:{userId:string;targetId:string;companyId:string;})=>nativeBenefitReadFirst<SensitiveFact>(RD_ATTACHMENT_BENEFIT_DEPENDENTS,[facts.userId,facts.targetId,facts.companyId],db),
readBenefitElections1:(facts:{userId:string;targetId:string;companyId:string;})=>nativeBenefitReadFirst<SensitiveFact>(RD_ATTACHMENT_BENEFIT_ELECTIONS,[facts.userId,facts.targetId,facts.companyId],db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>sensitiveAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>sensitiveAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
