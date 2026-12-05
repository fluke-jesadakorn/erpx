import 'server-only';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {requireQueuedCommandAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import {commerceCompleteOwnerSourceReadLocks} from '@erpx/commerce-server/public/owner-source-locks';
import {commercePackageEnforcementMode,checkPurchasedCapability,readPurchasedAccesses,purchaseCommandFailure} from '@erpx/commercial-server/public/purchase-command-boundary';
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import {portalReleaseAllowed} from './portal-release-gate';
import {CA_RD_PORTAL_PURCHASE_SOURCE,nativeOwnerReadFirst} from './native-owner-read';
import {holdingResources} from '../../../../../platform/runtime/server/src/public/runtime';
import {isTransactionalSqlDatabase,type SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {financialConstraintError} from '@erpx/workflow-server/public/command-guards';
import {customerPortalSourceReadLocks} from '@erpx/customer-authority-server/adapters/portal-source-locks';
import {CA_LOCK_COMPANY_PACKAGE_GRANTS,nativeCustomerAuthorityLock} from './native-lock-plan';
type BindingSource={id:string;company_id:string;branch_id:string;department_id:string|null;created_by:string;version:number;source_state:string;identity:string;image:string};
async function source(database:SqlDatabase,actor:WorkContext,id:string){
 const row=await nativeOwnerReadFirst<BindingSource>(CA_RD_PORTAL_PURCHASE_SOURCE,[id,actor.companyId,actor.branchId,actor.branchId,actor.departmentId,actor.departmentId],database,actor.holdingSlug);
 if(!row)throw new ApiError(404,'CUSTOMER_ACCESS_NOT_FOUND','Customer access request not found in this scope.');return row;
}
async function current(database:SqlDatabase,actor:WorkContext,review=false){
 const bound=await requireQueuedCommandAuthority(database,actor,'commerce.read');await requireQueuedCommandAuthority(database,bound,'commerce.sales');if(review)await requireQueuedCommandAuthority(database,bound,'commerce.approve');
 if(!await portalReleaseAllowed(database,actor.companyId,actor.holdingSlug))throw new ApiError(403,'FEATURE_COMING_SOON','Customer access is not released for this Company.');return bound;
}
export async function customerAccessPurchaseControls(database:SqlDatabase,actor:WorkContext){
 const mode=await commercePackageEnforcementMode();if(mode==='disabled')return undefined;await current(database,actor);const access=(await readPurchasedAccesses(database,mode,actor.companyId,['sales.portal']))['sales.portal'];return {newWork:access.newWork,settleExisting:access.settleExisting,history:access.history,revision:access.revision};
}
export async function requireCustomerAccessPurchasedRead(database:SqlDatabase,actor:WorkContext,id?:string){
 const mode=await commercePackageEnforcementMode();if(mode==='disabled')return;await current(database,actor);if(id)await source(database,actor,id);await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability:'sales.portal',purpose:'history'});
}
/** Public accounts have no staff Company assignment. This short source unit
 * fences grant writes before its first query, then locks the actual native
 * binding/order/action chain. It creates no staff authority or entitlement. */
export async function customerPortalOwnedUnit<Result>(owner:SqlDatabase,run:(database:SqlDatabase)=>Promise<Result>){
 const mode=await commercePackageEnforcementMode();if(mode==='disabled')return run(owner);if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'CUSTOMER_PORTAL_TRANSACTION_REQUIRED','Customer portal access requires its owned Holding transaction.');
 try{return await owner.transaction(async database=>{await nativeCustomerAuthorityLock(database,CA_LOCK_COMPANY_PACKAGE_GRANTS).run();await database.batch([...commerceCompleteOwnerSourceReadLocks(database),...customerPortalSourceReadLocks(database)]);return run(database);});}catch(error){throw purchaseCommandFailure(error)??financialConstraintError(error)??error;}
}
