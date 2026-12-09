import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import type {TargetRow} from "@erpx/files-server/public/contracts/attachments-operational";
import {nativeInventoryReadFirst,INVENTORY_RD_ATTACHMENT_OPERATIONAL_TRANSFER,INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS,INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSFERS,INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSIT,INVENTORY_GUARD_ATTACHMENT_OWNER_LOTS,INVENTORY_GUARD_ATTACHMENT_OWNER_LANDED_COSTS,nativeInventoryGuard} from './native-inventory-read';
const attachmentOwnerKinds:Record<string,string>={"inventory_counts":INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS,"inventory_transfers":INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSFERS,"inventory_transit":INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSIT,"inventory_lots":INVENTORY_GUARD_ATTACHMENT_OWNER_LOTS,"inventory_landed_costs":INVENTORY_GUARD_ATTACHMENT_OWNER_LANDED_COSTS};
const versionOwners:Record<string,string>={};
const allowedTargets=new Set<string>([]);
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
  const kind = attachmentOwnerKinds[table];
  if (!kind) return null;
  return nativeInventoryGuard(kind, commandId, `attachment-owner-${index}`, [targetId, companyId, version]);
}
function remainingOperationalAttachmentRecordVersionStep(
  db: SqlDatabase,
  targetType: string,
  targetId: string,
  expectedVersion: number,
  now: number,
): SqlStatement | null {
  // Census: `allowedTargets` and `versionOwners` are both empty, so this
  // step returned null for every target type and the retired UPDATE was
  // unreachable. No statement is composed for the empty owner set.
  void db; void targetId; void expectedVersion; void now;
if(!allowedTargets.has(targetType))return null;
  const table = versionOwners[targetType];
  if (!table) return null;
  return null;
}
export function OperationalAttachmentInventoryFacts(db:SqlDatabase){return {
/** Owner-native read: planned by `RD_ATTACHMENT_OPERATIONAL_TRANSFER` and
 * executed on the caller's unit; this module carries no SQL for it. */
readInventoryTransfers1:(facts:{targetId:string;companyId:string;})=>nativeInventoryReadFirst<TargetRow & {
        source_branch_id: string;
        target_branch_id: string;
        status: string;
        created_by: string;
        prepared_by: string;
        delivery_mode: string;
      }>(INVENTORY_RD_ATTACHMENT_OPERATIONAL_TRANSFER,[facts.targetId,facts.companyId],db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>remainingOperationalAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>remainingOperationalAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
