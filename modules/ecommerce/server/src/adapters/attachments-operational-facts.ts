import "server-only";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import { nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import type {TargetRow} from "@erpx/files-server/public/contracts/attachments-operational";
import { ecommerceListingChannelRow, ecommerceExistsGuard } from "./read-tail-sql";
import { ecommerceAttachmentVersionStep } from "./ecommerce-read-tail-r32-sources";
const versionOwners:Record<string,string>={"ecommerce_listing": "ecommerce_listings"};
const allowedTargets=new Set<string>(["ecommerce_listing"]);
/** r18: the r9 attachment-owner guard and the r14 owner guard share one
 *  byte-identical parameterized EXISTS-head frame. Alias the single shared
 *  frame so both callers rebuild byte-identically.
 *  Text only: binds, locks and emitted SQL are unchanged. */
const attachmentVersionGuardSql = ecommerceExistsGuard;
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
  if (targetType === "ecommerce_listing")
    return assertion(
      db,
      commandId,
      `attachment-owner-${index}`,
      attachmentVersionGuardSql("ecommerce_listings l JOIN ecommerce_channels c ON c.id=l.channel_id", "l.id=? AND c.company_id=? AND l.version=?"),
      [targetId, companyId, version],
    );
  const table = versionOwners[targetType];
  if (!table) return null;
  return assertion(
    db,
    commandId,
    `attachment-owner-${index}`,
    attachmentVersionGuardSql(table, "id=? AND company_id=? AND version=?"),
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
  const sql = ecommerceAttachmentVersionStep(targetType);
  if (!sql) return null;
  return nativeStatement(db, { sql, values: [now, targetId, expectedVersion] });
}
export function OperationalAttachmentEcommerceFacts(db:SqlDatabase){return {
readEcommerceListings1:(facts:{targetId:string;companyId:string;})=>db.prepare(ecommerceListingChannelRow("c.company_id,NULL::text branch_id,NULL::text department_id,l.version")).bind(facts.targetId,facts.companyId).first<TargetRow>(),versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>remainingOperationalAttachmentTargetVersionGuard(db,commandId,targetType,targetId,companyId,version,index),versionStep:(targetType:string,targetId:string,expectedVersion:number,now:number)=>remainingOperationalAttachmentRecordVersionStep(db,targetType,targetId,expectedVersion,now)
};}
