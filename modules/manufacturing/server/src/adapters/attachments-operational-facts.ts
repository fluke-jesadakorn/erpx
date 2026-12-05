import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import type {TargetRow} from "@erpx/files-server/public/contracts/attachments-operational";
import {nativeManufacturingGuard,nativeManufacturingReadFirst,MANUFACTURING_GUARD_ATTACHMENT_SPECIFICATION_VERSION,MANUFACTURING_RD_ATTACHMENT_ORDER_DESCRIPTOR,MANUFACTURING_RD_ATTACHMENT_SPECIFICATION_DESCRIPTOR} from "./native-manufacturing-read";
import {nativeManufacturingWrite,MANUFACTURING_WRITE_SPECIFICATION_VERSION_STEP} from "./native-manufacturing-plan";
const versionOwners:Record<string,string>={"manufacturing_spec": "manufacturing_specifications"};
const allowedTargets=new Set<string>(["manufacturing_spec"]);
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
  return nativeManufacturingGuard(
    db,
    commandId,
    `attachment-owner-${index}`,
    MANUFACTURING_GUARD_ATTACHMENT_SPECIFICATION_VERSION,
    {id:targetId,companyId,version},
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
  return nativeManufacturingWrite(
    MANUFACTURING_WRITE_SPECIFICATION_VERSION_STEP,
    db,
    [now, targetId, expectedVersion],
  );
}
export function OperationalAttachmentManufacturingFacts(db:SqlDatabase){return {
readModuleScoped:(facts:{targetType:string;targetId:string;companyId:string;})=>{const kind=facts.targetType==="production_run"?MANUFACTURING_RD_ATTACHMENT_ORDER_DESCRIPTOR:undefined;if(!kind)throw new TypeError("Unknown operational attachment target.");return nativeManufacturingReadFirst<TargetRow>(kind,{id:facts.targetId,companyId:facts.companyId},db);},
readManufacturingSpecifications1:(facts:{targetId:string;companyId:string;})=>nativeManufacturingReadFirst<TargetRow>(MANUFACTURING_RD_ATTACHMENT_SPECIFICATION_DESCRIPTOR,{id:facts.targetId,companyId:facts.companyId},db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>remainingOperationalAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>remainingOperationalAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
