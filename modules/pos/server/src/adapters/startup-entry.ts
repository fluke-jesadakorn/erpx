import 'server-only';
import {createHash} from 'node:crypto';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {loadIamAuthority} from '@erpx/identity-access-server/public/iam-store';
import {assignmentReadSql} from '@erpx/identity-access-server/public/record-source-authority';
import {readPurchasedAccesses} from '@erpx/commercial-server/public/purchase-command-boundary';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import { nativePosStartupEntryProdBuiltStatement, nativePosStartupEntryProdEngStatement, nativePosStartupEntryProdUnbuiltStatement, nativePosStartupEntryStatement } from "./native-pos-core-statement";
import { moduleRegistry } from '@erpx/platform-catalogue/module-registry';
import { isReleaseModule } from '@erpx/platform-shared-ui/lib/hospitality-rollout';
import { engineeringVerificationPredicate } from '@erpx/platform-administration-server/public/engineering-verification';
import artifact from '@erpx/platform-catalogue/release-artifact.json';
export type PosStartupProductScope={companyId:string;branchId:string|null;departmentId:string|null;userId:string;assignmentId:string;assignmentVersion:number;role:string;sessionId:string;beta?:boolean};
const capabilities=['pos.sales','inventory.stock-core','finance.pos-posting'] as const;
/** Exact setup eligibility before any Work role selection. A real current
 * native Company Finance or Company/Branch Stock assignment is required; no
 * module discovery, role selection or new assignment is granted. */
export async function posStartupProductEntry(database:SqlDatabase,scope:PosStartupProductScope){
 if(scope.departmentId||!scope.sessionId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;
 let iam:Awaited<ReturnType<typeof loadIamAuthority>>;try{iam=await loadIamAuthority(database,scope.companyId,scope.userId,scope.role,scope.sessionId);}catch(error){if(error instanceof ApiError&&(error.status===401||error.status===403))return null;throw error;}
 const access=await readPurchasedAccesses(database,'enforced',scope.companyId,capabilities);if(!capabilities.every(capability=>access[capability].history))return null;
 const permissionArgs:(string|number|null)[]=[];
 const permission=(name:string)=>{permissionArgs.push(scope.assignmentId,scope.userId,scope.role);return assignmentReadSql('pos_startup_scope',name);};
 // Permission binds in the retired order (finance segment only when
 // non-branch, then the stock segment); the segments themselves are
 // planned in Rust.
 if(!scope.branchId){permission('finance.read');permission('finance.write');permission('finance.approve');}
 permission('inventory.read');permission('inventory.prepare');
 const scheduledModules=['pos','inventory','finance'] as const;
 const scheduled=scheduledModules.map(module=>scheduledFeaturePredicate('pos_startup_scope.company_id',module)).join(' AND ');
 const scheduledEngineering=(moduleId:string)=>moduleRegistry.some(module=>module.id===moduleId)?engineeringVerificationPredicate('engineering_subject.company_id'):'FALSE';
 const engPredicates=scheduledModules.map(scheduledEngineering);
 const releaseAll=scheduledModules.every(moduleId=>isReleaseModule(moduleId));
 const production=process.env.NODE_ENV==='production';
 const prodUnbuilt=production&&artifact.softwareVersion==='unbuilt'&&engPredicates.every(predicate=>predicate==='FALSE')&&releaseAll;
 /** Every production shape is planned in Rust: the fixed unbuilt segment,
  * the built segment (release literal stamped from the same compiled
  * artifact; planner fails closed while unbuilt) and the
  * engineering-attestation segment (the identical non-FALSE predicate for
  * every scheduled module, re-validated and reconstructed identity-exact
  * by the Rust planner). The dispatch below is the exact gate each kind
  * was censused under; a mixed registry/attestation shape (unreachable
  * with the current catalogue) fails closed. */
 const prodEng=production&&releaseAll&&engPredicates[0]!=='FALSE'&&engPredicates.every(predicate=>predicate===engPredicates[0]);
 const prodBuilt=production&&artifact.softwareVersion!=='unbuilt'&&engPredicates.every(predicate=>predicate==='FALSE')&&releaseAll;
 const startupFacts={companyId:scope.companyId,branchId:scope.branchId,assignmentId:scope.assignmentId,userId:scope.userId,role:scope.role,assignmentVersion:scope.assignmentVersion,permissionArgs};
 const current=scheduled==='TRUE AND TRUE AND TRUE'
 ?await nativePosStartupEntryStatement(database,startupFacts)
 :prodUnbuilt?await nativePosStartupEntryProdUnbuiltStatement(database,startupFacts)
 :prodEng?await nativePosStartupEntryProdEngStatement(database,{...startupFacts,engineering:engPredicates[0]})
 :prodBuilt?await nativePosStartupEntryProdBuiltStatement(database,startupFacts)
 :(():never=>{throw new ApiError(503,'NATIVE_POS_OWNER_UNAVAILABLE','The native POS owner service is unavailable.');})();
 return current?{revision:createHash('sha256').update(JSON.stringify([scope.companyId,scope.branchId,scope.assignmentId,scope.assignmentVersion,scope.role,iam.identityVersion,iam.roleRevision,iam.hrAppointmentVersion,...capabilities.map(capability=>access[capability].revision)])).digest('hex'),purchasePurpose:'history' as const}:null;
}
