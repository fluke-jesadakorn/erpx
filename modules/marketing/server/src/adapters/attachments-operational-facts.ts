import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import type {TargetRow} from "@erpx/files-server/public/contracts/attachments-operational";
import { nativeMarketingGuard } from "./native-marketing-guard";
import { MARKETING_GUARD_ATTACHMENT_ASSET_VERSION, MARKETING_RD_ATTACHMENT_FACT_ASSET, nativeMarketingReadFirst } from "./native-marketing-read";
const versionOwners:Record<string,string>={"marketing_asset": "marketing_assets"};
const allowedTargets=new Set<string>(["marketing_asset"]);
function remainingOperationalAttachmentTargetVersionGuard(
  db: SqlDatabase,
  commandId: string,
  targetType: string,
  targetId: string,
  companyId: string,
  version: number,
  index: number,
): SqlStatement | null {
if(!allowedTargets.has(targetType))return null;
  const table = versionOwners[targetType];
  if (!table) return null;
  return nativeMarketingGuard(
    db,
    commandId,
    `attachment-owner-${index}`,
    MARKETING_GUARD_ATTACHMENT_ASSET_VERSION,
    [targetId, companyId, version],
  );
}
function remainingOperationalAttachmentRecordVersionStep(
  db: SqlDatabase,
  targetType: string,
  targetId: string,
  expectedVersion: number,
  now: number,
): SqlStatement | null {
if(!allowedTargets.has(targetType))return null;
  const table = versionOwners[targetType];
  if (!table) return null;
  return db
    .prepare(
      `UPDATE ${table} SET version=version+1,updated_at=? WHERE id=? AND version=?`,
    )
    .bind(now, targetId, expectedVersion);
}
export function OperationalAttachmentMarketingFacts(db:SqlDatabase){return {
readMarketingAssets1:(facts:{targetId:string;companyId:string;})=>nativeMarketingReadFirst<TargetRow & { kind: string }>(MARKETING_RD_ATTACHMENT_FACT_ASSET,{recordId:facts.targetId,companyId:facts.companyId},db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>remainingOperationalAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>remainingOperationalAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
