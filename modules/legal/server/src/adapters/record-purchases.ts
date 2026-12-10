import "server-only";
import {hasModuleAccess} from "@erpx/platform-catalogue/module-access";
import {hasPermission} from "@erpx/identity-access-ui/lib/permissions";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {assignmentReadSql} from "@erpx/identity-access-server/public/record-source-authority";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {legalPackageEnforcementMode,checkPurchasedCapability,readPurchasedAccesses} from "@erpx/commercial-server/public/purchase-command-boundary";
import {legalKindCapability} from "@erpx/legal-server/domain/purchases";
import type {LegalKind} from "@erpx/legal-server/domain/model";
import {visibility} from "@erpx/legal-server/adapters/legal/access";
import {legalItemPurchasePredicate,legalReleasePredicate} from "@erpx/legal-server/adapters/purchases";
import {scheduledFeaturePredicate} from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate,engineeringVerificationContext} from "@erpx/platform-administration-server/public/engineering-verification";
import {nativeLegalReadFirst,LEGAL_RD_ITEM_KIND,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENF,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENF,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_MGR,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_MGR,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENF,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENF,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_MGR,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_MGR,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENF_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENF_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_MGR_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_MGR_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENF_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENF_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_MGR_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_MGR_PROD,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENG,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENG,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENG,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENG,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENF_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_MGR_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENF_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_MGR_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENF_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_MGR_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENF_BUILT,LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_MGR_BUILT} from './native-legal-read';
const RECORD_GUARD_KINDS={n:{true:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENF,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_MGR},false:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENF,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_MGR}},r:{true:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENF,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_MGR},false:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENF,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_MGR}}} as const;
const RECORD_GUARD_PROD_KINDS={n:{true:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENF_PROD,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_MGR_PROD},false:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENF_PROD,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_MGR_PROD}},r:{true:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENF_PROD,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_MGR_PROD},false:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENF_PROD,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_MGR_PROD}}} as const;
const RECORD_GUARD_ENG_KINDS={n:{true:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENG,false:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENG},r:{true:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENG,false:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENG}} as const;
const RECORD_GUARD_BUILT_KINDS={n:{true:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_ENF_BUILT,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_TRUE_MGR_BUILT},false:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_ENF_BUILT,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_N_FALSE_MGR_BUILT}},r:{true:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_ENF_BUILT,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_TRUE_MGR_BUILT},false:{enf:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_ENF_BUILT,mgr:LEGAL_RD_RECORD_WORKSPACE_GUARD_R_FALSE_MGR_BUILT}}} as const;
import contract from './legal-record-sources.json' with {type:'json'};
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEGAL_RECORD_SOURCES_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};
function nativeSource(actor:WorkContext,id:string,company:string,purchased=true){const scope=visibility(actor,"legal_native");return {where:fill(contract.nativeSource,{id,company,scope:scope.sql,permission:hasModuleAccess(actor.modules,"legal")&&hasPermission(actor,"legal.read")?"TRUE":"FALSE",assignment:assignmentReadSql("legal_native","legal.read"),release:legalReleasePredicate(actor,"legal_native"),purchase:purchased?`AND ${legalItemPurchasePredicate("legal_native")}`:""}),args:[...scope.values,actor.assignmentId,actor.userId,actor.role]};}
/** Only persisted Legal sources are classified. Unrelated generic records keep
 * their original policy; a notification with a missing native source is hidden. */
export async function legalSourceReadScope(database:SqlDatabase,actor:WorkContext,surface:"records"|"staff"|"inbox"){
 const mode=await legalPackageEnforcementMode();if(mode!=="enforced"){if(mode==="shadow")await readPurchasedAccesses(database,mode,actor.companyId,["legal.contracts","legal.documents","legal.matters","legal.obligations","legal.access"]);return {where:"TRUE",args:[] as (string|number|null)[]};}
 const id=surface==="records"?"workspace_records.id":surface==="staff"?"staff_notifications.record_id":"e.source_id",company=surface==="records"?"workspace_records.company_id":surface==="staff"?"staff_notifications.company_id":"e.company_id",scope=nativeSource(actor,id,company);
 if(surface==="records")return {where:`(NOT(module_id='legal' AND ${fill(contract.actualSource,{id})}) OR ${scope.where})`,args:scope.args};
 const type=surface==="staff"?"staff_notifications.record_type":"e.source_type";return {where:`(${type}<>'legal' OR ${scope.where})`,args:scope.args};
}
export async function requireLegalWorkspaceRecordRead(database:SqlDatabase,actor:WorkContext,moduleId:string,id:string){
 const mode=await legalPackageEnforcementMode();if(mode==="disabled"||moduleId!=="legal")return;
 const native=await nativeLegalReadFirst<{kind:LegalKind}>(LEGAL_RD_ITEM_KIND,[id],database);if(!native)return;
 const scope=nativeSource(actor,"workspace_records.id","workspace_records.company_id",false);
 const guardVis=actor.role==='legal_requester'?'r':'n',guardPerm=hasModuleAccess(actor.modules,"legal")&&hasPermission(actor,"legal.read")?'true':'false',guardMgr=!actor.branchId&&!actor.departmentId&&hasPermission(actor,"legal.manage")?'mgr':'enf';
 const scheduledGuard=scheduledFeaturePredicate('legal_native.company_id','legal');
  // Prod FALSE-segment kinds: exact gate mirrors the retention/integrations
  // precedent plus the unbuilt-artifact FALSE tail. Built (stamp) and eng
  // forms dispatch to their templates below; every form is covered.
   // Census (retire.legal.record-prodeng-guards): 28 native guard kinds —
   // 8 base TRUE + 8 prod static + 4 eng dim-flag + 8 built. No fill
   // fallback remains for the guard; unmatched shapes fail closed (500).
  const prodGuard=process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduledGuard.startsWith('EXISTS(')&&scheduledGuard.includes("FROM company_feature_rollouts f WHERE f.company_id=legal_native.company_id AND f.module_id='legal'")&&scheduledGuard.includes('AND FALSE ELSE');
  const guardKind=scheduledGuard==='TRUE'?RECORD_GUARD_KINDS[guardVis][guardPerm][guardMgr]:prodGuard?RECORD_GUARD_PROD_KINDS[guardVis][guardPerm][guardMgr]:null;
  const engGuard=engineeringVerificationContext()&&scheduledGuard.includes('engineering_verification_contexts');
  const builtGuard=process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduledGuard.startsWith('EXISTS(')&&scheduledGuard.includes("FROM company_feature_rollouts f WHERE f.company_id=legal_native.company_id AND f.module_id='legal'")&&scheduledGuard.includes('company_release_acceptances')&&/release\.software_version='release-[0-9a-f]{64}'/.test(scheduledGuard);
 if(guardKind){if(!await nativeLegalReadFirst(guardKind,[id,...scope.args],database))throw new ApiError(404,"LEGAL_SOURCE_NOT_FOUND","The actual Legal source is unavailable in this workspace.");}else if(engGuard){if(!await nativeLegalReadFirst(RECORD_GUARD_ENG_KINDS[guardVis][guardPerm],[id,...scope.args,guardMgr,scheduledGuard],database))throw new ApiError(404,"LEGAL_SOURCE_NOT_FOUND","The actual Legal source is unavailable in this workspace.");}else if(builtGuard){if(!await nativeLegalReadFirst(RECORD_GUARD_BUILT_KINDS[guardVis][guardPerm][guardMgr],[id,...scope.args,scheduledGuard],database))throw new ApiError(404,"LEGAL_SOURCE_NOT_FOUND","The actual Legal source is unavailable in this workspace.");}else throw new ApiError(500,"NATIVE_LEGAL_READ_PLAN_INVALID","The native Legal read plan was invalid.");
 await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability:legalKindCapability(native.kind),purpose:"history"});
}
