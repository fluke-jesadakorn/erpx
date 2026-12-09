import 'server-only';
import {nativeCommerceReadFirst,RD_SERVICE_PARTS_POSTING_ENTRY,RD_SERVICE_PARTS_POSTING_ENTRY_BUILT,RD_SERVICE_PARTS_POSTING_ENTRY_ENG,RD_SERVICE_PARTS_POSTING_ENTRY_SCHEDULED} from './native-commerce-read';
import {createHash} from 'node:crypto';
import {scheduledFeaturePredicate} from '@erpx/pms-server/public/feature-availability';
import {engineeringVerificationContext,engineeringVerificationPredicate} from '@erpx/platform-administration-server/public/engineering-verification';
import {readPurchasedAccesses} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {loadIamAuthority} from '@erpx/identity-access-server/public/iam-store';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {servicePartsPostingCapabilities as capabilities} from '@erpx/commerce-server/adapters/service-parts-posting-proof';
export type ServicePartsPostingProductScope={companyId:string;branchId:string|null;departmentId:string|null;userId:string;assignmentId:string;assignmentVersion:number;role:string;sessionId:string};
export async function servicePartsPostingSetupProductEntry(database:SqlDatabase,scope:ServicePartsPostingProductScope){if(scope.departmentId||!scope.sessionId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;let iam:Awaited<ReturnType<typeof loadIamAuthority>>;try{iam=await loadIamAuthority(database,scope.companyId,scope.userId,scope.role,scope.sessionId);}catch(error){if(error instanceof ApiError&&[401,403].includes(error.status))return null;throw error;}const scheduled=['field_service','inventory','finance'].map(module=>scheduledFeaturePredicate('entry_scope.company_id',module)),purchases=capabilities.map(cap=>purchasedCapabilityPredicate('entry_scope.company_id',cap,'history','entry_clock.now_ms'));
const scheduledTrue=scheduled.every(fragment=>fragment==='TRUE');
// Production scheduled form: field_service is a FALSE segment, inventory and
// finance are EXISTS rollout forms with unbuilt FALSE acceptance segments;
// no engineering attestation. Built/engineering forms dispatch below.
const rolloutForms=["FROM company_feature_rollouts f WHERE f.company_id=entry_scope.company_id AND f.module_id='inventory'","FROM company_feature_rollouts f WHERE f.company_id=entry_scope.company_id AND f.module_id='finance'"];
const scheduledProd=process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled[0]==='FALSE'&&[1,2].every(index=>scheduled[index].startsWith('EXISTS(')&&scheduled[index].includes(rolloutForms[index-1])&&scheduled[index].includes('AND FALSE)) END))')&&!scheduled[index].includes('company_release_acceptances')&&!scheduled[index].includes('engineering_verification_contexts'))&&purchases.every(fragment=>fragment.startsWith('(')&&fragment.includes('company_package_history_rights'));
// Built form: field_service FALSE, inventory/finance stamped acceptance
// EXISTS; planner substitutes its compiled artifact stamp (fail-closed
// unbuilt).
const builtStamp=(fragment:string)=>fragment.match(/release\.software_version='([^']+)'/)?.[1];
const scheduledBuilt=process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled[0]==='FALSE'&&[1,2].every(index=>scheduled[index].startsWith('EXISTS(')&&scheduled[index].includes(rolloutForms[index-1])&&scheduled[index].includes('company_release_acceptances')&&builtStamp(scheduled[index])?.startsWith('release-')&&!scheduled[index].includes('engineering_verification_contexts'))&&builtStamp(scheduled[1])!==undefined&&builtStamp(scheduled[1])===builtStamp(scheduled[2])&&purchases.every(fragment=>fragment.startsWith('(')&&fragment.includes('company_package_history_rights'));
// Engineering form: compact literals from the attestation context; the
// planner reconstructs each wrapped segment. Unbuilt artifacts fail closed.
const engContext=process.env.NODE_ENV==='production'?engineeringVerificationContext():null;
const scheduledEng=engContext!==null&&scheduled.every(fragment=>fragment.startsWith('(SELECT ('))&&purchases.every(fragment=>fragment.startsWith('(')&&fragment.includes('company_package_history_rights'));
const entryBinds=[scope.companyId,scope.branchId,scope.assignmentId,scope.userId,scope.role,scope.assignmentVersion,...Array.from({length:5},()=>[scope.assignmentId,scope.userId,scope.role]).flat()];
const engValues=engContext?[...entryBinds,engContext.run,engContext.sourceFingerprint,engContext.fileManifestSha256,engContext.nativeRoster?'roster':'db',...(engContext.nativeRoster?[engContext.nativeRoster.postmasterStartedMs,engContext.nativeRoster.entries.filter(e=>/^H00[1-3]_DB$/.test(e.binding)).map(e=>`${e.token}:${e.oid}`).join(',')]:[])]:entryBinds;
const allowed=scheduledTrue?await nativeCommerceReadFirst<Record<string,unknown>>(RD_SERVICE_PARTS_POSTING_ENTRY,entryBinds,database):scheduledProd?await nativeCommerceReadFirst<Record<string,unknown>>(RD_SERVICE_PARTS_POSTING_ENTRY_SCHEDULED,entryBinds,database):scheduledBuilt?await nativeCommerceReadFirst<Record<string,unknown>>(RD_SERVICE_PARTS_POSTING_ENTRY_BUILT,entryBinds,database):scheduledEng?await nativeCommerceReadFirst<Record<string,unknown>>(RD_SERVICE_PARTS_POSTING_ENTRY_ENG,engValues,database):await Promise.reject(new ApiError(503,'COMMERCE_POSTING_ENTRY_UNAVAILABLE','The posting setup entry could not be planned.'));if(!allowed)return null;const accesses=await readPurchasedAccesses(database,'enforced',scope.companyId,capabilities);if(!capabilities.every(cap=>accesses[cap].history))return null;return {revision:createHash('sha256').update(JSON.stringify([scope,iam.queuedAssignmentVersion,iam.identityVersion,iam.roleRevision,iam.hrAppointmentVersion,capabilities.map(cap=>[cap,accesses[cap].revision])])).digest('hex'),purchasePurpose:'history' as const};}
