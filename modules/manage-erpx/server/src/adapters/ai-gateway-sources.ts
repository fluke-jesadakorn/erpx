import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {betaBootstrapPointSql} from './beta-bootstrap-point-sql';
import {ME_RD_BETA_BOOTSTRAP_BINDING,ME_RD_BETA_BOOTSTRAP_SCOPE,nativeManageOwnerReadFirst} from './native-owner-read';
/** One canonical beta_bootstrap scope read shared by the fence and the scope caller. */
export const betaBootstrapScope = betaBootstrapPointSql('1', 'h', ' AND h.holding_id=?');
/** Native source fragments retain the bootstrap fence inside the caller's atomic INSERT. */
export function aiGatewayBootstrapSources(db:SqlDatabase){return {
 scopeFence:`EXISTS(${betaBootstrapScope})`,
 statementSource:'FROM beta_bootstrap h WHERE h.singleton=1 AND h.holding_id=?',
 async binding(){return nativeManageOwnerReadFirst<{holding_id:string}>(ME_RD_BETA_BOOTSTRAP_BINDING,[],db);},
 async scope(holdingId:string){return (await nativeManageOwnerReadFirst(ME_RD_BETA_BOOTSTRAP_SCOPE,[holdingId],db))!==null;},
};}
