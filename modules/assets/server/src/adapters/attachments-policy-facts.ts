import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ASSETS_RD_ATTACHMENT_DESCRIPTOR,nativeAssetsReadFirst} from "./native-assets-read";
type TargetRow={company_id:string;branch_id:string|null;department_id:string|null;version:number};
/** Owner-local attachment target descriptor. The fixed statement is planned by
 * the native Assets registry; this adapter binds only the closed target key and
 * Company and executes on the caller's open unit. */
export function policyAssetsFacts(db:SqlDatabase){
 return {
  readDescriptor:(facts:{targetId:string;companyId:string;targetType:string})=>facts.targetType!=="asset"?Promise.resolve(null):nativeAssetsReadFirst<TargetRow>(ASSETS_RD_ATTACHMENT_DESCRIPTOR,{targetId:facts.targetId,companyId:facts.companyId},db),
 };
}
