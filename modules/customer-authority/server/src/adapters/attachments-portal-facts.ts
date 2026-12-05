import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {PortalBindingRow} from "@erpx/files-server/public/contracts/attachments-portal";
import {customerPortalPurchaseAllowed} from '@erpx/customer-authority-server/adapters/portal-read-purchases';
import {CA_GD_PORTAL_BINDING_VERSION,CA_RD_PORTAL_BINDING_FACTS_EXTERNAL,CA_RD_PORTAL_BINDING_FACTS_STAFF,nativePortalGuard,nativePortalReadFirst} from './native-owner-read';
export function portalAttachmentCustomerAuthorityFacts(db:SqlDatabase){return {
readPortalBinding:async(facts:{external:boolean;values:Array<string|number>})=>{const row=await nativePortalReadFirst<PortalBindingRow>(facts.external?CA_RD_PORTAL_BINDING_FACTS_EXTERNAL:CA_RD_PORTAL_BINDING_FACTS_STAFF,facts.external?facts.values:facts.values.slice(0,2),db);return row&&await customerPortalPurchaseAllowed(db,row.company_id,'history')?row:null;},
versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>targetType==="customer_access_binding"?nativePortalGuard(CA_GD_PORTAL_BINDING_VERSION,commandId,`attachment-owner-${index}`,[targetId,companyId,version],db):null
};}
