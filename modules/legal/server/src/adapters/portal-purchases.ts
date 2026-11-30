import 'server-only';
import { nativeClearCommandAssertions } from '@erpx/collaboration-server/public/native/native-command-assertions';
import {randomUUID} from 'node:crypto';
import {isTransactionalSqlDatabase,type SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import type {PortalActor} from '@erpx/legal-server/domain/portal';
import type {LegalKind} from '@erpx/legal-server/domain/model';
import {legalKindCapability} from '@erpx/legal-server/domain/purchases';
import {legalItemPurchasePredicate,inLegalOwnerUnit,deferLegalOwnerCheck,legalSourceWitness} from '@erpx/legal-server/adapters/purchases';
import {legalPackageEnforcementMode,checkPurchasedCapability,purchaseCommandBoundary} from '@erpx/commercial-server/public/purchase-command-boundary';
import {packageClockSql,purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {legalPurchaseClockExistsSql} from './legal-read-tail-r29-sources';
import {legalPointByIdAndKeySql} from './legal-read-tail-r34-sources';
import {legalShareDocumentReadHead} from './legal-read-tail-r41-sources';
import {legalActiveDestructionGuardHead} from './legal-read-tail-r46-sources';
import {legalShareDocumentImageHead} from './legal-read-tail-r49-sources';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {lockScheduledFeatureSources} from '@erpx/pms-server/public/scheduled-feature-source-locks';
import {attachmentPrivateReadSourceLocks} from '@erpx/files-server/public/private-attachment-reads';
import contract from './legal-portal-purchases-sources.json' with {type:'json'};
const fill = (template: string, values: Record<string, string>) => {
  let rendered = template;
  for (const [name, value] of Object.entries(values)) {
    const token = `{${name}}`;
    if (!rendered.includes(token)) throw new Error('LEGAL_PORTAL_PURCHASES_CONTRACT_INVALID');
    rendered = rendered.split(token).join(value);
  }
  return rendered;
};
export async function legalPortalPurchasePredicate(alias='i',strictHistory=false){
 if(!strictHistory&&await legalPackageEnforcementMode()!=='enforced')return 'TRUE';
 const clock='legal_portal_purchase_clock.now_ms';return legalPurchaseClockExistsSql('legal_portal_purchase_clock',`${legalItemPurchasePredicate(alias,'history',clock)} AND ${purchasedCapabilityPredicate(`${alias}.company_id`,'legal.documents','history',clock)} AND ${purchasedCapabilityPredicate(`${alias}.company_id`,'legal.access','history',clock)} AND ${scheduledFeaturePredicate(`${alias}.company_id`,'legal')}`);
}
/** One verified Legal active-destruction guard. Both portal enrollment source
 * reads interpolate the same shared head so the two holders cannot drift apart. */
export function legalActiveDestructionGuard(alias='i'){
  return legalActiveDestructionGuardHead('destruction', alias);
}
/** One verified Legal portal source image. The snapshot read and the original
 * read interpolate the same fixed projection; keep its authorization-bearing
 * subqueries in one place so the two holders cannot drift apart. */
export function legalPortalSourceImageFields(){
 return contract.portalImageFields;
}
export async function legalPortalSnapshotSourceImage(database:SqlDatabase,actor:PortalActor,id?:string){
 const projection=`COALESCE(jsonb_agg(jsonb_build_object(
 'share',to_jsonb(s),'item',to_jsonb(i),'document',to_jsonb(d),
 ${legalPortalSourceImageFields()}
 ) ORDER BY s.id),'[]'::jsonb)::text image
`;
 const row=await database.prepare(`${legalShareDocumentImageHead(projection)}
 WHERE lower(s.email)=? AND (s.user_id IS NULL OR s.user_id=?) AND (?::text IS NULL OR s.id=?) AND s.revoked_at IS NULL
 AND s.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND ${await legalPortalPurchasePredicate()}`)
 .bind(actor.userId,actor.userId,actor.email,actor.userId,id??null,id??null).first<{image:string}>();
 if(!row)throw new ApiError(503,'LEGAL_PORTAL_READ_UNAVAILABLE','The shared Legal collection could not be read.');
 return row.image;
}

async function share(database:SqlDatabase,actor:PortalActor,id:string){return database.prepare(`${legalShareDocumentReadHead('s.id,s.item_id,s.document_id,s.version,i.company_id,i.kind')}WHERE s.id=? AND lower(s.email)=? AND (s.user_id IS NULL OR s.user_id=?) AND s.revoked_at IS NULL AND s.expires_at>${packageClockSql}`).bind(id,actor.email,actor.userId).first<{id:string;item_id:string;document_id:string;version:number;company_id:string;kind:LegalKind}>();}
/** The external actor is authenticated by the normal verified-email Portal
 * context. Its actual share/token/source is revalidated inside the complete
 * existing owner unit; no Company assignment is fabricated for this user. */
export async function withLegalPortalPurchasedCommand<Result>(owner:SqlDatabase,actor:PortalActor,target:{shareId:string;key:string},run:(database:SqlDatabase)=>Promise<Result>,assertCurrent?:()=>Promise<void>){
 const mode=await legalPackageEnforcementMode();if(mode==='disabled'&&!assertCurrent)return run(owner);
 if(assertCurrent&&!isTransactionalSqlDatabase(owner))throw new ApiError(503,'LEGAL_PORTAL_TRANSACTION_REQUIRED','The current shared Legal command requires its original owned transaction.');
 const identified=await share(owner,actor,target.shareId);if(!identified)throw new ApiError(404,'LEGAL_SHARE_UNAVAILABLE','This share expired or is unavailable.');
 return inLegalOwnerUnit(owner,identified.company_id,async database=>{
  const before=await share(database,actor,target.shareId);if(!before||before.company_id!==identified.company_id||before.item_id!==identified.item_id||before.document_id!==identified.document_id)throw new ApiError(409,'LEGAL_SHARE_CHANGED','The actual shared Legal source changed.');
  const replay=!!await database.prepare(legalPointByIdAndKeySql("1","legal_portal_receipts","user_id")).bind(target.key,actor.userId).first(),purpose=replay?'history' as const:'settle-existing' as const,scopes=[legalKindCapability(before.kind),'legal.documents','legal.access'].map(capability=>({companyId:before.company_id,capability,purpose}));
  const boundaries=scopes.flatMap(scope=>{const key=`legal-portal-purchase:${randomUUID()}`,boundary=purchaseCommandBoundary(database,mode,key,scope);return boundary?[{key,boundary}]:[];});for(const scope of scopes)await checkPurchasedCapability(database,mode,scope);await database.batch(boundaries.flatMap(item=>item.boundary.before));
  if(assertCurrent)await assertCurrent();
  const result=await run(database),expected=await legalSourceWitness(database,{companyId:before.company_id},before.item_id),expectedToken=await share(database,actor,target.shareId),expectedPortal=assertCurrent?await legalPortalSnapshotSourceImage(database,actor,target.shareId):null;if(!expectedToken)throw new ApiError(409,'LEGAL_SHARE_CHANGED','The current shared Legal source became unavailable.');
  deferLegalOwnerCheck(database,before.company_id,async()=>{const final=await share(database,actor,target.shareId);if(!final||final.company_id!==before.company_id||final.item_id!==before.item_id||final.document_id!==before.document_id||JSON.stringify(final)!==JSON.stringify(expectedToken)||expected!==await legalSourceWitness(database,{companyId:before.company_id},before.item_id))throw new ApiError(409,'LEGAL_SHARE_CHANGED','The shared Legal source or current token changed during its owner effects.');if(mode!=='disabled'&&!await database.prepare(fill(contract.releaseProbe,{scheduledFeaturePredicate:scheduledFeaturePredicate('legal_portal_release.company_id', 'legal')})).bind(before.company_id).first())throw new ApiError(403,'LEGAL_SHARE_UNAVAILABLE','Legal is unavailable for this Company.');await database.batch([...(await Promise.all(boundaries.map(async item=>[...item.boundary.after, await nativeClearCommandAssertions(database, before.company_id, item.key)]))).flat()]);if(assertCurrent){if(expectedPortal!==await legalPortalSnapshotSourceImage(database,actor,target.shareId))throw new ApiError(409,'LEGAL_SHARE_CHANGED','The completed shared Legal command source changed.');await assertCurrent();}});return result;
 },assertCurrent?async database=>{await database.batch([database.prepare('LOCK TABLE legal_settings,legal_destructions,legal_comments,legal_envelopes,legal_signers,legal_counsel_entries IN SHARE ROW EXCLUSIVE MODE'),attachmentPrivateReadSourceLocks(database)]);await lockScheduledFeatureSources(database);}:undefined);
}
export async function legalPortalPurchaseControls(database:SqlDatabase,actor:PortalActor,id:string){const mode=await legalPackageEnforcementMode();if(mode==='disabled')return;const source=await share(database,actor,id);if(!source)throw new ApiError(404,'LEGAL_SHARE_UNAVAILABLE','This share expired or is unavailable.');const {readPurchasedAccesses}=await import('@erpx/commercial-server/public/purchase-command-boundary'),codes=[legalKindCapability(source.kind),'legal.documents','legal.access'],access=await readPurchasedAccesses(database,mode,source.company_id,codes);return {settleExisting:codes.every(code=>access[code].settleExisting),history:codes.every(code=>access[code].history),revision:access[codes[0]].revision};}

export async function legalPortalReadWitness(database:SqlDatabase,actor:PortalActor,id:string){
 if(await legalPackageEnforcementMode()==='disabled')return null;
 const predicate=await legalPortalPurchasePredicate('i'),source=await share(database,actor,id);if(!source)throw new ApiError(404,'LEGAL_SHARE_UNAVAILABLE','This share expired or is unavailable.');
 const witness=await database.prepare(`${legalShareDocumentReadHead("jsonb_build_object('share',s.id,'shareVersion',s.version,'item',i.id,'company',i.company_id,'kind',i.kind,'document',d.id,'documentVersion',d.version,'checksum',d.checksum,'bytes',d.bytes,'link',d.attachment_link_id,'source',d.attachment_source_id,'object',d.object_key)::text image")}WHERE s.id=? AND ${predicate}`).bind(id).first<string>('image');if(!witness)throw new ApiError(404,'LEGAL_SHARE_UNAVAILABLE','This shared Legal source is unavailable.');return witness;
}
