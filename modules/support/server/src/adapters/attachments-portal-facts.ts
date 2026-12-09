import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeSupportGuardEffect, SUPPORT_GD_ATTACHMENT_INCIDENT_VERSION} from "@erpx/support-server/adapters/native-support-read";
export function portalAttachmentSupportFacts(db:SqlDatabase){return {
versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>targetType==="support_incident"?nativeSupportGuardEffect(SUPPORT_GD_ATTACHMENT_INCIDENT_VERSION,commandId,`attachment-owner-${index}`,[targetId,companyId,version],db):null
};}
