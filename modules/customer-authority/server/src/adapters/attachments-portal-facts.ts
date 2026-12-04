import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import type {PortalBindingRow} from "@erpx/files-server/public/contracts/attachments-portal";
import {customerPortalPurchaseAllowed} from '@erpx/customer-authority-server/adapters/portal-read-purchases';
import {existenceProbe} from './customer-authority-read-tail-r30-sources';
import {CA_RD_PORTAL_BINDING_FACTS_EXTERNAL,CA_RD_PORTAL_BINDING_FACTS_STAFF,nativePortalReadFirst} from './native-owner-read';
export function portalAttachmentCustomerAuthorityFacts(db:SqlDatabase){return {
readPortalBinding:async(facts:{external:boolean;values:Array<string|number>})=>{const row=await nativePortalReadFirst<PortalBindingRow>(facts.external?CA_RD_PORTAL_BINDING_FACTS_EXTERNAL:CA_RD_PORTAL_BINDING_FACTS_STAFF,facts.external?facts.values:facts.values.slice(0,2),db);return row&&await customerPortalPurchaseAllowed(db,row.company_id,'history')?row:null;},
versionGuard:(commandId:string,targetType:string,targetId:string,companyId:string,version:number,index:number)=>targetType==="customer_access_binding"?assertion(db,commandId,`attachment-owner-${index}`,`EXISTS(${existenceProbe('FROM customer_access_bindings',"id=? AND company_id=? AND version=? AND status='approved' AND expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint")})`,[targetId,companyId,version]):null
};}
