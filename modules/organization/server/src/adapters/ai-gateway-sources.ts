import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {companyNodeScopeSource} from './organization-read-tail-sources-r39';
import {nativeOrgOne} from './native-organization-owner-write';
/** Company scope stays in the caller's guarded statement and uses the supplied database. */
export function aiGatewayCompanySources(db:SqlDatabase){return {
 scopeFence:`EXISTS(${companyNodeScopeSource})`,
 async scope(companyId:string){return !!await nativeOrgOne(db,companyId,'ai_gateway_company_scope',[companyId,companyId]);},
};}
