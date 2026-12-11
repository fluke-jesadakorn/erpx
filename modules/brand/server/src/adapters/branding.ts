import "server-only";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { companyAuthority } from "@erpx/operations-server/public/staff-policy";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { BusinessRuleError } from "@erpx/platform-shared-server/index";
import {
  nativeBrandProfileEvidence,
  nativeResolveDocumentBrand,
  nativeResolveWorkspaceBrand,
} from "./native-brand-presentation";
import { nativeBrandManagementBranch, nativeBrandManagementCompanyExists } from "./native-brand-management";
/** Native active-Branch guard. No TypeScript statement remains on this path. */
const branch=(db:SqlDatabase,actor:WorkContext,id:string)=>nativeBrandManagementBranch(db,actor,id);
/** Native workspace brand for the selected scope. The Brand owner resolves the
 * Holding label, media URL precedence and document mode on the current Holding
 * transaction; no TypeScript Brand SQL read remains on this path. */
export async function resolveWorkspaceBrand(a:WorkContext){
 return nativeResolveWorkspaceBrand(a);
}
/** Native document brand choice. Holding mode is the no-Branch default and a
 * requested Branch mode is ignored for a document without a Branch. */
export async function resolveDocumentBrand(a:WorkContext,scope:{branchId:string|null;requestedMode?:string|null}){
 return nativeResolveDocumentBrand(a,scope);
}
/** Native active-Company guard. No TypeScript statement remains on this path. */
async function companyExists(db:SqlDatabase,actor:WorkContext,id:string){return nativeBrandManagementCompanyExists(db,actor,id);}
export async function requireBrandManagement(db:SqlDatabase,a:WorkContext,type:"holding_brand"|"branch_brand"|"company_storefront_brand",id:string){
 const allowed=type==="holding_brand"?id===a.holdingId&&await companyAuthority(db,a,["holding_owner"])
  :type==="branch_brand"?await companyAuthority(db,a,"organization.manage")&&!!await branch(db,a,id)
  :id===a.companyId&&await companyAuthority(db,a,"organization.manage")&&await companyExists(db,a,id);
 if(!allowed)throw new BusinessRuleError(403,"BRAND_MANAGEMENT_FORBIDDEN","A Holding owner or authorized organization administrator is required.");
}
/** Native executive Brand profile evidence row for one active Branch. */
export async function readBrandProfileEvidence(a:WorkContext,branchId:string){
 return nativeBrandProfileEvidence(a,branchId);
}
