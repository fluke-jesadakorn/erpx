import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from "@erpx/files-server/public/contracts/attachments-finance";
import { nativePmsGuard, nativePmsReadFirst, PMS_GUARD_ATTACHMENT_RECORD_VERSION, PMS_GUARD_ATTACHMENT_PROPERTY_VERSION, PMS_RD_ATTACHMENT_OWNER_FACT, PMS_RD_ATTACHMENT_PROPERTY_OWNER } from "./native-pms-read";
const versionDescriptors:Record<string,{table:string;column?:string;extra?:string}>={"pms_room_type": {"table": "pms_records", "extra": "kind='room_type'"}, "pms_guest": {"table": "pms_records", "extra": "kind='guest'"}, "pms_reservation": {"table": "pms_records", "extra": "kind='reservation'"}, "pms_stay": {"table": "pms_records", "extra": "kind='stay'"}, "pms_task": {"table": "pms_records", "extra": "kind='task'"}, "pms_lost_property": {"table": "pms_records", "extra": "kind='lost'"}, "pms_property": {"table": "pms_properties"}};
const pmsKinds:Record<string,string>={"pms_room_type": "room_type", "pms_guest": "guest", "pms_reservation": "reservation", "pms_stay": "stay", "pms_task": "task", "pms_lost_property": "lost"};
const allowedTargets=new Set(["pms_room_type", "pms_guest", "pms_reservation", "pms_stay", "pms_task", "pms_lost_property", "pms_property"]);
function financeOperationsAttachmentTargetVersionGuard(
  _db: SqlDatabase,
  commandId: string,
  targetType: string,
  targetId: string,
  companyId: string,
  version: number,
  index: number,
): SqlStatement | null {
if(!allowedTargets.has(targetType))return null;
  if (targetType in pmsKinds)
    return nativePmsGuard(PMS_GUARD_ATTACHMENT_RECORD_VERSION, commandId, `attachment-owner-${index}`, [targetId, companyId, version, pmsKinds[targetType]]);
  if (targetType === 'pms_property')
    return nativePmsGuard(PMS_GUARD_ATTACHMENT_PROPERTY_VERSION, commandId, `attachment-owner-${index}`, [targetId, companyId, version]);
  return null;
}
function financeOperationsAttachmentRecordVersionStep(
  db: SqlDatabase,
  targetType: string,
  targetId: string,
  expectedVersion: number,
  now: number,
): SqlStatement | null {
if(!allowedTargets.has(targetType))return null;
  const item = versionDescriptors[targetType];
  if (!item) return null;
  const column = item.column ?? "version";
  return db.prepare(`UPDATE ${item.table} SET ${column}=${column}+1,updated_at=? WHERE id=? AND ${column}=?${item.extra ? ` AND ${item.extra}` : ""}`)
    .bind(now, targetId, expectedVersion);
}
export function FinanceAttachmentPmsFacts(db:SqlDatabase){return {
readOwner4:(facts:{companyId:string;targetId:string;targetType:string;purposeKey:string;})=>nativePmsReadFirst<Row>(PMS_RD_ATTACHMENT_OWNER_FACT,[facts.targetId,facts.companyId],db),
readOwner5:(facts:{companyId:string;targetId:string;targetType:string;purposeKey:string;})=>nativePmsReadFirst<Row>(PMS_RD_ATTACHMENT_PROPERTY_OWNER,[facts.targetId,facts.companyId],db),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>financeOperationsAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>financeOperationsAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
