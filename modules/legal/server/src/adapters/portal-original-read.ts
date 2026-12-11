import 'server-only';
import {isTransactionalSqlDatabase,type SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {holdingPurchaseReadLocks} from '@erpx/commercial-server/public/purchase-command-boundary';
import {attachmentPrivateReadSourceLocks,attachmentReadSource} from '@erpx/files-server/public/private-attachment-reads';
import {lockScheduledFeatureSources} from '@erpx/pms-server/public/scheduled-feature-source-locks';
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import type {PortalActor} from '@erpx/legal-server/domain/portal';
import {legalPortalPurchasePredicate} from '@erpx/legal-server/adapters/portal-purchases';
import {scheduledFeaturePredicate} from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate,engineeringVerificationContext} from "@erpx/platform-administration-server/public/engineering-verification";
import {denied} from './attachment-read-state';
import {nativeLegalLock,LEGAL_LOCK_PORTAL_SOURCES} from './native-legal-lock';
import {nativeLegalReadAll,nativeLegalReadFirst,LEGAL_RD_PORTAL_ACCESS_AUDIT,LEGAL_RD_PORTAL_ORIGINAL_IMAGE,LEGAL_RD_PORTAL_ORIGINAL_IMAGE_ENF,LEGAL_RD_PORTAL_ORIGINAL_IMAGE_PROD,LEGAL_RD_PORTAL_ORIGINAL_IMAGE_ENG} from './native-legal-read';

async function originalImage(database:SqlDatabase,actor:PortalActor,id:string){
 const purchase=await legalPortalPurchasePredicate();
 const scheduled=scheduledFeaturePredicate('i.company_id','legal');
 const engContext=engineeringVerificationContext();
 let kind:string|null=null;let extra:(string|number|null)[]=[];
 if(purchase==='TRUE')kind=LEGAL_RD_PORTAL_ORIGINAL_IMAGE;
 else if(scheduled==='TRUE')kind=LEGAL_RD_PORTAL_ORIGINAL_IMAGE_ENF;
 else if(process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled.startsWith('EXISTS(')&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")&&purchase.endsWith(`${scheduled})`))kind=LEGAL_RD_PORTAL_ORIGINAL_IMAGE_PROD;
 else if(engContext&&scheduled.includes('engineering_verification_contexts')&&purchase.endsWith(`${scheduled})`)){kind=LEGAL_RD_PORTAL_ORIGINAL_IMAGE_ENG;extra=['enf',scheduled];}
 if(!kind)throw new ApiError(500,'NATIVE_LEGAL_READ_PLAN_INVALID','The native Legal read plan was invalid.');
 const row=await nativeLegalReadFirst<{company_id:string;attachment_link_id:string|null;image:string}>(kind,[actor.userId,actor.userId,id,actor.email,actor.userId,...extra],database);
 if(!row)throw new ApiError(404,'LEGAL_SHARE_UNAVAILABLE','This share expired or is unavailable.');
 const file=row.attachment_link_id?await attachmentReadSource(database,row.company_id,row.attachment_link_id):null;
 return {image:JSON.stringify([row,file]),linkId:row.attachment_link_id};
}
/** External shares retain their own verified actor; no Company assignment is
 * fabricated. Buffering and both original access audits belong to this fresh
 * Holding read. Control-session composition is a separate request concern. */
export async function withLegalPortalOriginalRead<Result>(owner:SqlDatabase,actor:PortalActor,id:string,read:(database:SqlDatabase)=>Promise<Result>,assertCurrent?:()=>Promise<void>){
 if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,'LEGAL_PORTAL_READ_TRANSACTION_REQUIRED','Shared Legal originals require their fresh owned read.');
 const context=JSON.stringify(actor);
 type Outcome={kind:"read";result:Result}|{kind:"denied";error:ApiError};
 const outcome=await owner.transaction(async(database):Promise<Outcome>=>{
  const purchaseLocks=holdingPurchaseReadLocks(database);
  await database.batch([purchaseLocks[0],nativeLegalLock(database, LEGAL_LOCK_PORTAL_SOURCES),attachmentPrivateReadSourceLocks(database)]);
  await lockScheduledFeatureSources(database);await database.batch(purchaseLocks.slice(1));
  const before=await originalImage(database,actor,id);
  const audits=async()=> (await nativeLegalReadAll<{id:string;outcome:string;reason:string|null;image:string}>(LEGAL_RD_PORTAL_ACCESS_AUDIT,[actor.userId,before.linkId],database)).results;
  const checkpoint=new Set((await audits()).map(event=>event.id));
  const check=async()=>{
   await flushFinanceDeferredEffects(database);
   if(JSON.stringify(actor)!==context||(await originalImage(database,actor,id)).image!==before.image)throw new ApiError(409,'LEGAL_SHARE_CHANGED','The current shared Legal original changed.');
   if(assertCurrent)await assertCurrent();
  };
  let result:Result;
  try{result=await read(database);}catch(error){
   // Retain only the one original, currently authorized File denial. Never
   // commit an allowed audit after a failed or expired share continuation.
   if(!(error instanceof ApiError)||!(denied(error)||error.status===409&&error.code==='LEGAL_INTEGRITY'))throw error;
   const captured=await audits(),added=captured.filter(event=>!checkpoint.has(event.id));
   if(added.length!==1||added[0].outcome!=='denied'||added[0].reason!==error.code)throw error;
   await check();
   if(JSON.stringify(await audits())!==JSON.stringify(captured))throw new ApiError(409,'LEGAL_SHARE_CHANGED','The current shared Legal file audit changed.');
   return {kind:'denied',error};
  }
  await check();return {kind:'read',result};
 });
 if(outcome.kind==='denied')throw outcome.error;return outcome.result;
}
