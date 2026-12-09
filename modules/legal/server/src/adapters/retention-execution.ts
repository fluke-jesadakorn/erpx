import 'server-only';
import {createHash} from 'node:crypto';
import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {lockQueuedCommandAuthority,requireQueuedCommandAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import type {PostgresDatabase} from '@erpx/platform-runtime-server/public/runtime/postgres';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {legalPackageEnforcementMode,checkPurchasedCapability} from '@erpx/commercial-server/public/purchase-command-boundary';
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import {legalKindCapability} from '@erpx/legal-server/domain/purchases';
import type {LegalKind} from '@erpx/legal-server/domain/model';
import {inLegalOwnerUnit} from '@erpx/legal-server/adapters/purchases';
import {visibility} from '@erpx/legal-server/adapters/legal/access';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import { engineeringVerificationPredicate, engineeringVerificationContext } from "@erpx/platform-administration-server/public/engineering-verification";
import { legalRetentionAuthorization } from '@erpx/collaboration-server/public/native/native-legal-retention-authorization';
import { nativeLegalReadFirst, nativeLegalReadAll, LEGAL_RD_RETENTION_EXECUTION_SOURCE, LEGAL_RD_RETENTION_SAME_PERSON, LEGAL_RD_RETENTION_AUTHORIZATION, LEGAL_RD_RETENTION_HOLD_ACTIVE, LEGAL_RD_RETENTION_SOURCE_ACCESS_N, LEGAL_RD_RETENTION_SOURCE_ACCESS_R, LEGAL_RD_RETENTION_SOURCE_ACCESS_N_PROD, LEGAL_RD_RETENTION_SOURCE_ACCESS_R_PROD, LEGAL_RD_RETENTION_SOURCE_ACCESS_N_ENG, LEGAL_RD_RETENTION_SOURCE_ACCESS_R_ENG } from './native-legal-read';
import { nativeLegalLock, LEGAL_LOCK_RETENTION_EXECUTION } from './native-legal-lock';
type Source={id:string;item_id:string;company_id:string;kind:LegalKind;item_version:number;requested_by:string;approved_by:string|null;image:string};
async function source(database:SqlDatabase,id:string){return nativeLegalReadFirst<Source>(LEGAL_RD_RETENTION_EXECUTION_SOURCE,[id],database);}
const hash=(image:string)=>createHash('sha256').update(image).digest('hex');
/** Byte-identical independent-review guard; both assertions prepare and run it. */
function queuedAuthority(actor:WorkContext){const {holdingId,holdingSlug,holdingName,companyId,branchId,departmentId,userId,assignmentId,role,authority,iam,name,email,scope,assignmentScope,inherited,modules}=actor;return {holdingId,holdingSlug,holdingName,companyId,branchId,departmentId,userId,assignmentId,role,authority,iam,name,email,scope,assignmentScope,inherited,modules,assignments:[],workspaces:[]};}
/** Called only after the original complete approve/retry receipt in its owned
 * transaction. Original approvals and populated legacy rows are never rewritten. */
export async function recordLegalRetentionExecution(database:SqlDatabase,actor:WorkContext,key:string,operation:string,raw:unknown){
 if(await legalPackageEnforcementMode()==='disabled'||!['retention.approve','retention.retry'].includes(operation))return;
 const input=raw as {requestId?:unknown},id=typeof input?.requestId==='string'?input.requestId:null,original=id?await source(database,id):null;
 if(!original||original.company_id!==actor.companyId||!original.approved_by)throw new ApiError(409,'LEGAL_RETENTION_SOURCE_CHANGED','The original approved destruction source is unavailable.');
 if((await nativeLegalReadAll<{same:boolean}>(LEGAL_RD_RETENTION_SAME_PERSON,[actor.userId,original.requested_by,actor.companyId],database)).results[0]?.same)throw new ApiError(403,'LEGAL_INDEPENDENT_REVIEW','An independent current manager must authorize retained destruction work.');
 if(operation==='retention.approve'&&original.approved_by!==actor.userId)throw new ApiError(409,'LEGAL_RETENTION_SOURCE_CHANGED','The original approval identity changed.');
 const bound=await requireQueuedCommandAuthority(database,actor,'legal.destroy');
 await requireSourceAccess(database,bound,original.item_id);
 await legalRetentionAuthorization(database).authorize({ key, companyId: actor.companyId, destructionId: original.id, itemId: original.item_id, kind: operation==='retention.approve'?'approve':'retry', userId: actor.userId, assignmentId: actor.assignmentId, authority: JSON.stringify(queuedAuthority(bound)), sourceHash: hash(original.image), itemVersion: original.item_version, now: Date.now() });
}
async function requireSourceAccess(database:SqlDatabase,actor:WorkContext,itemId:string){const visible=visibility(actor);const scheduled=scheduledFeaturePredicate('i.company_id','legal');const engContext=engineeringVerificationContext();const vis=actor.role==='legal_requester'?'r':'n';let kind:string|null=null;let extra:(string|number|null)[]=[];if(scheduled==='TRUE')kind=vis==='n'?LEGAL_RD_RETENTION_SOURCE_ACCESS_N:LEGAL_RD_RETENTION_SOURCE_ACCESS_R;else if(process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled.startsWith('EXISTS(')&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'"))kind=vis==='n'?LEGAL_RD_RETENTION_SOURCE_ACCESS_N_PROD:LEGAL_RD_RETENTION_SOURCE_ACCESS_R_PROD;else if(engContext&&scheduled.includes('engineering_verification_contexts')){kind=vis==='n'?LEGAL_RD_RETENTION_SOURCE_ACCESS_N_ENG:LEGAL_RD_RETENTION_SOURCE_ACCESS_R_ENG;extra=['enf',scheduled];}if(!kind)throw new ApiError(500,'NATIVE_LEGAL_READ_PLAN_INVALID','The native Legal read plan was invalid.');if(!await nativeLegalReadFirst(kind,[itemId,...visible.values,...extra],database))throw new ApiError(403,'LEGAL_RETENTION_ACCESS_CHANGED','The exact retained Legal source is unavailable to its original queued reviewer.');}
type Lease={id:string;companyId:string;authorizedForDeletion:boolean};const leases=new WeakMap<SqlDatabase,Lease>();
async function assertCurrent(database:SqlDatabase,id:string){
 const lease=leases.get(database);if(!lease||lease.id!==id)throw new ApiError(503,'LEGAL_RETENTION_EXECUTION_UNIT_REQUIRED','Retained destruction requires its complete source-leased owner unit.');
 const original=await source(database,id),authorization=(await nativeLegalReadAll<{company_id:string;item_id:string;actor_id:string;assignment_id:string;authority_json:string;source_hash:string;item_version:number}>(LEGAL_RD_RETENTION_AUTHORIZATION,[id],database)).results[0];
 if(!original||!authorization||original.company_id!==lease.companyId||authorization.company_id!==original.company_id||authorization.item_id!==original.item_id||authorization.item_version!==original.item_version||authorization.source_hash!==hash(original.image))throw new ApiError(409,'LEGAL_RETENTION_SOURCE_CHANGED','Review the exact retained destruction source through its existing retry workflow.');
 const actor=JSON.parse(authorization.authority_json) as WorkContext;if(actor.userId!==authorization.actor_id||actor.assignmentId!==authorization.assignment_id||actor.companyId!==original.company_id)throw new ApiError(409,'LEGAL_RETENTION_SOURCE_CHANGED','The original queued authority binding changed.');
 await requireQueuedCommandAuthority(database,actor,'legal.destroy');
 await requireSourceAccess(database,actor,original.item_id);
 if((await nativeLegalReadAll<Record<string,unknown>>(LEGAL_RD_RETENTION_HOLD_ACTIVE,[original.item_id],database)).results[0])throw new ApiError(409,'LEGAL_HOLD','A current Legal hold prevents deletion.');
 if((await nativeLegalReadAll<{same:boolean}>(LEGAL_RD_RETENTION_SAME_PERSON,[actor.userId,original.requested_by,actor.companyId],database)).results[0]?.same)throw new ApiError(403,'LEGAL_INDEPENDENT_REVIEW','The retained destruction requires its independent authorized reviewer.');
 const mode=await legalPackageEnforcementMode();for(const capability of [legalKindCapability(original.kind),'legal.obligations'])await checkPurchasedCapability(database,mode,{companyId:original.company_id,capability,purpose:'history'});
}
/** These units preserve the existing durable journal before physical deletion.
 * A later database failure never claims to restore already deleted bytes. */
export async function withLegalRetentionExecutionUnit(owner:PostgresDatabase,companyId:string,id:string,run:(database:SqlDatabase)=>Promise<void>){
 if(await legalPackageEnforcementMode()==='disabled')return owner.transaction(run);
 return inLegalOwnerUnit(owner,companyId,async database=>{leases.set(database,{id,companyId,authorizedForDeletion:false});try{await assertCurrent(database,id);await run(database);await flushFinanceDeferredEffects(database);await assertCurrent(database,id);}finally{leases.delete(database);}},async database=>{await nativeLegalLock(database, LEGAL_LOCK_RETENTION_EXECUTION).run();await lockQueuedCommandAuthority(database);});
}
export async function authorizeLegalRetentionDeletion(database:SqlDatabase,id:string){if(await legalPackageEnforcementMode()==='disabled')return;await flushFinanceDeferredEffects(database);await assertCurrent(database,id);leases.get(database)!.authorizedForDeletion=true;}
/** Both local and remote private stores call this named owner check. */
export async function requireLegalRetentionDeletion(database:SqlDatabase,id:string){if(await legalPackageEnforcementMode()==='disabled')return;if(!leases.get(database)?.authorizedForDeletion)throw new ApiError(503,'LEGAL_RETENTION_EXECUTION_UNIT_REQUIRED','Storage requires the original retained-deletion unit.');await assertCurrent(database,id);}
