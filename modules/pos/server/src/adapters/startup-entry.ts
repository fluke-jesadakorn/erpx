import 'server-only';
import {createHash} from 'node:crypto';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {loadIamAuthority} from '@erpx/identity-access-server/public/iam-store';
import {assignmentReadSql} from '@erpx/identity-access-server/public/record-source-authority';
import {platformOwnerProjectionSources as identitySources} from '@erpx/identity-access-server/public/platform-owner-projection-sources';
import {readPurchasedAccesses} from '@erpx/commercial-server/public/purchase-command-boundary';
import {packageClockSql,purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import { posScopeHeadSql } from "./read-tail-r43-scope-sql";
import { nativePosStartupEntryProdUnbuiltStatement, nativePosStartupEntryStatement } from "./native-pos-core-statement";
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
 const finance=scope.branchId?'FALSE':`(${permission('finance.read')} AND (${permission('finance.write')} OR ${permission('finance.approve')}))`;
 const stock=`(${permission('inventory.read')} AND ${permission('inventory.prepare')})`;
 const scheduled=['pos','inventory','finance'].map(module=>scheduledFeaturePredicate('pos_startup_scope.company_id',module)).join(' AND ');
 const scheduledEngineering=(moduleId:string)=>moduleRegistry.some(module=>module.id===moduleId)?engineeringVerificationPredicate('engineering_subject.company_id'):'FALSE';
 const prodUnbuilt=process.env.NODE_ENV==='production'&&artifact.softwareVersion==='unbuilt'&&['pos','inventory','finance'].every(moduleId=>scheduledEngineering(moduleId)==='FALSE'&&isReleaseModule(moduleId));
 /** The native kinds cover the fixed non-production scheduled segment and
  * the fixed production unbuilt-artifact segment (release modules,
  * engineering FALSE); the built-artifact and engineering-attestation
  * segments embed deployment literals and keep the retained builder below
  * byte-identical. */
 const startupFacts={companyId:scope.companyId,branchId:scope.branchId,assignmentId:scope.assignmentId,userId:scope.userId,role:scope.role,assignmentVersion:scope.assignmentVersion,permissionArgs};
 const current=scheduled==='TRUE AND TRUE AND TRUE'
 ?await nativePosStartupEntryStatement(database,startupFacts)
 :prodUnbuilt?await nativePosStartupEntryProdUnbuiltStatement(database,startupFacts)
 :await database.prepare(`WITH pos_startup_clock AS MATERIALIZED(SELECT ${packageClockSql} now_ms) SELECT a.id FROM (${identitySources.assignments}) a CROSS JOIN ${posScopeHeadSql()}NULL::text department_id) pos_startup_scope CROSS JOIN pos_startup_clock
 WHERE a.id=? AND a.user_id=? AND a.company_id=pos_startup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind IN ('holding','branch')
 AND (${finance} OR ${stock})
 AND ${['pos','inventory','finance'].map(module=>scheduledFeaturePredicate('pos_startup_scope.company_id',module)).join(' AND ')}
 AND ${capabilities.map(capability=>purchasedCapabilityPredicate('pos_startup_scope.company_id',capability,'history','pos_startup_clock.now_ms')).join(' AND ')}`)
 .bind(scope.companyId,scope.branchId,scope.assignmentId,scope.userId,scope.role,scope.assignmentVersion,...permissionArgs).first();
 return current?{revision:createHash('sha256').update(JSON.stringify([scope.companyId,scope.branchId,scope.assignmentId,scope.assignmentVersion,scope.role,iam.identityVersion,iam.roleRevision,iam.hrAppointmentVersion,...capabilities.map(capability=>access[capability].revision)])).digest('hex'),purchasePurpose:'history' as const}:null;
}
