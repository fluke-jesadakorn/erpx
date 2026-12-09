import 'server-only';
import {createHash} from 'node:crypto';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {loadIamAuthority} from '@erpx/identity-access-server/public/iam-store';
import {assignmentReadSql} from '@erpx/identity-access-server/public/record-source-authority';
import {platformOwnerProjectionSources as identitySources} from '@erpx/identity-access-server/public/platform-owner-projection-sources';
import {readPurchasedAccesses} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {manufacturingClockCte} from '@erpx/manufacturing-server/adapters/purchases';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate} from "@erpx/platform-administration-server/public/engineering-verification";
import {nativeManufacturingReadFirst,MANUFACTURING_RD_POSTING_SETUP_ENTRY,MANUFACTURING_RD_POSTING_SETUP_ENTRY_SCHEDULED} from "./native-manufacturing-read";
export type ManufacturingPostingSetupProductScope={companyId:string;branchId:string|null;departmentId:string|null;userId:string;assignmentId:string;assignmentVersion:number;role:string;sessionId:string;beta?:boolean};
const capabilities=['manufacturing.materials','manufacturing.costs','inventory.stock-core','finance.production-costing'] as const;
/** Exact setup eligibility before any Work role selection. A real current
 * native holding assignment is required; no module discovery/role is granted. */
export async function manufacturingPostingSetupProductEntry(database:SqlDatabase,scope:ManufacturingPostingSetupProductScope){
 if(scope.beta||scope.branchId||scope.departmentId||!scope.sessionId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;
 let iam:Awaited<ReturnType<typeof loadIamAuthority>>;try{iam=await loadIamAuthority(database,scope.companyId,scope.userId,scope.role,scope.sessionId);}catch(error){if(error instanceof ApiError&&(error.status===401||error.status===403))return null;throw error;}
 const access=await readPurchasedAccesses(database,'enforced',scope.companyId,capabilities);if(!capabilities.every(capability=>access[capability].history))return null;
 const scheduled=['manufacturing','inventory','finance'].map(module=>scheduledFeaturePredicate('manufacturing_setup_scope.company_id',module)),purchases=capabilities.map(capability=>purchasedCapabilityPredicate('manufacturing_setup_scope.company_id',capability,'history','manufacturing_setup_clock.now_ms'));
 let kind:string|null=null;
 if(scheduled.every(fragment=>fragment==='TRUE'))kind=MANUFACTURING_RD_POSTING_SETUP_ENTRY;
 else if(process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled[0]==='FALSE'&&scheduled[1].startsWith('EXISTS(')&&scheduled[1].includes("FROM company_feature_rollouts f WHERE f.company_id=manufacturing_setup_scope.company_id AND f.module_id='inventory'")&&scheduled[2].startsWith('EXISTS(')&&scheduled[2].includes("FROM company_feature_rollouts f WHERE f.company_id=manufacturing_setup_scope.company_id AND f.module_id='finance'")&&purchases.every(fragment=>fragment.startsWith('(')&&fragment.includes('company_package_history_rights')))kind=MANUFACTURING_RD_POSTING_SETUP_ENTRY_SCHEDULED;
 const current=kind?await nativeManufacturingReadFirst(kind,{companyId:scope.companyId,assignmentId:scope.assignmentId,userId:scope.userId,role:scope.role,version:scope.assignmentVersion},database):await database.prepare(`WITH ${manufacturingClockCte("manufacturing_setup_clock")} SELECT a.id FROM (${identitySources.assignments}) a CROSS JOIN (SELECT ?::text company_id,NULL::text branch_id,NULL::text department_id) manufacturing_setup_scope CROSS JOIN manufacturing_setup_clock
 WHERE a.id=? AND a.user_id=? AND a.company_id=manufacturing_setup_scope.company_id AND a.role=? AND a.version=? AND a.scope_kind='holding'
 AND ${assignmentReadSql('manufacturing_setup_scope','finance.read')} AND (${assignmentReadSql('manufacturing_setup_scope','finance.write')} OR ${assignmentReadSql('manufacturing_setup_scope','finance.approve')})
 AND ${scheduled.join(' AND ')}
 AND ${purchases.join(' AND ')}`)
 .bind(scope.companyId,scope.assignmentId,scope.userId,scope.role,scope.assignmentVersion,scope.assignmentId,scope.userId,scope.role,scope.assignmentId,scope.userId,scope.role,scope.assignmentId,scope.userId,scope.role).first();
 return current?{revision:createHash('sha256').update(JSON.stringify([scope.companyId,scope.assignmentId,scope.assignmentVersion,scope.role,iam.identityVersion,iam.roleRevision,iam.hrAppointmentVersion,...capabilities.map(capability=>access[capability].revision)])).digest('hex'),purchasePurpose:'history' as const}:null;
}
