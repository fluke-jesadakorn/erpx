import "server-only";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import type { CustomerPortalSessionActor, CustomerPortalBindingScope, PortalBinding } from "@erpx/customer-360-server/public/portal-contract";
import {customerPortalPurchaseAllowed,customerPortalPurchaseScope} from '@erpx/customer-authority-server/adapters/portal-read-purchases';
import {customerAuthorityWave3Statement} from './native-customer-authority-wave3';
import {CA_RD_PORTAL_BINDING_LOCK,CA_RD_PORTAL_BINDING_SCOPE,CA_RD_PORTAL_IDENTITY_EXISTS,nativePortalReadFirst} from './native-owner-read';
export async function projectCustomerPortalAccess(db: SqlDatabase, actor: {userId:string;email:string}, now:number, readId:string) {
  const purchase=await customerPortalPurchaseScope(db,'b');
  return (await (await customerAuthorityWave3Statement(db,{kind:'system'},'portal_access_audit',[actor.userId,actor.email.toLowerCase(),actor.email.toLowerCase(),now,readId,actor.userId,now,actor.userId,purchase],`portal-access:${readId}`,now)).all<Record<string,unknown>>()).results;
}
export async function lockCustomerPortalBinding(db: SqlDatabase, id:string, email:string) {
  return nativePortalReadFirst<PortalBinding>(CA_RD_PORTAL_BINDING_LOCK,[id,email],db);
}
export async function customerPortalIdentityExists(db:SqlDatabase, bindingId:string,actor:CustomerPortalSessionActor) {
  return !!await nativePortalReadFirst(CA_RD_PORTAL_IDENTITY_EXISTS,[bindingId,actor.userId,actor.email.toLowerCase()],db);
}
export async function readCustomerPortalBindingScope(db:SqlDatabase,actor:Pick<CustomerPortalSessionActor,"userId"|"email">,bindingId:string,now:number) {
  const row=await nativePortalReadFirst<CustomerPortalBindingScope>(CA_RD_PORTAL_BINDING_SCOPE,[actor.userId,actor.email.toLowerCase(),bindingId,actor.email.toLowerCase(),now],db);
  return row&&await customerPortalPurchaseAllowed(db,row.company_id,'history')?row:null;
}
export async function prepareCustomerPortalEvidenceChange(db:SqlDatabase,input:{now:number;bindingId:string;companyId:string;version:number;actorId:string;key:string}):Promise<SqlStatement[]> {
  const scope={kind:'company' as const,id:input.companyId};
  return [
    await customerAuthorityWave3Statement(db,scope,'portal_evidence_binding_version',[input.now,input.bindingId,input.companyId,input.version],`portal-evidence-version:${input.key}`,input.now),
    await customerAuthorityWave3Statement(db,scope,'portal_evidence_event',[`customer-access-event-${input.key}`,input.bindingId,input.version+1,input.actorId,'Customer attached clean evidence to the support request',input.now],`portal-evidence-event:${input.key}`,input.now),
  ];
}
