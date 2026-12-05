import {withLegalPortalOriginalRead} from '@erpx/legal-server/adapters/portal-original-read';
import {withLegalPortalSnapshotRead} from '@erpx/legal-server/adapters/portal-snapshot-read';
import {legalPortalPurchasePredicate,withLegalPortalPurchasedCommand,legalPortalPurchaseControls} from '@erpx/legal-server/adapters/portal-purchases';
import {legalPackageEnforcementMode} from '@erpx/commercial-server/public/purchase-command-boundary';
import "server-only";
import type {SqlDatabase,SqlStatement,FileStore} from "@erpx/platform-runtime-server/public/runtime/types";
import {PostgresDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import {holdingBindingBySlug,holdingResources} from "../../../../../../platform/runtime/server/src/public/runtime";
import {currentSession} from "@erpx/identity-access-server/public/authorization";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {legalPortalBindingStatements} from "@erpx/collaboration-server/public/native/native-legal-portal-binding";
import {legalPortalRepository} from '@erpx/files-server/public/legal-portal-repository';
import {flushFinanceDeferredEffects} from '@erpx/finance-server/public/finance-transactions';
import {legalPortalJournal} from "@erpx/workflow-server/public/legal-portal-journal";
import {lock} from "@erpx/legal-server/adapters/legal/access";
import {hash} from "@erpx/legal-server/adapters/legal/service";
import {portalAttachmentBytes,stagePortalAttachment} from "@erpx/legal-server/adapters/legal/portal-attachments";
import {nativeLegalReadAll,nativeLegalReadFirst,LEGAL_RD_PORTAL_ACTIONABLE_ENVELOPE,LEGAL_RD_PORTAL_BILLING,LEGAL_RD_PORTAL_COMMENTS,LEGAL_RD_PORTAL_DOCUMENT,LEGAL_RD_PORTAL_DOCUMENT_SUMMARY,LEGAL_RD_PORTAL_ENABLED,LEGAL_RD_PORTAL_ENVELOPES,LEGAL_RD_PORTAL_ITEM,LEGAL_RD_PORTAL_RECEIPT,LEGAL_RD_PORTAL_RETENTION_FROZEN,LEGAL_RD_PORTAL_UPLOAD_RECEIPT} from '../native-legal-read';
import type {DocumentVersion} from "@erpx/legal-server/domain/model";
import {legalPortalActor,type PortalActor} from "@erpx/legal-server/domain/portal";
import {createLegalPortalApplication,type LegalPortalWrite,type LegalPortalUnit,type LegalPortalRepository,type LegalPortalShare,type LegalPortalShareFacts} from "@erpx/legal-server/application/portal";
import { legalPortalWrites } from '@erpx/collaboration-server/public/native/native-legal-portal-writes';
import {legalShareDocumentReadHead} from '../legal-read-tail-r41-sources';
export type {PortalActor} from "@erpx/legal-server/domain/portal";
export async function portalContext(slug:string){const {session}=await currentSession();const actor=legalPortalActor(session.user,session.session.id,(status,code,message)=>new ApiError(status,code,message)),binding=await holdingBindingBySlug(slug),resources=await holdingResources(binding.id);return {...resources,actor};}
async function shareRecord(database:SqlDatabase,facts:LegalPortalShareFacts,strictHistory=false){return database.prepare(`${legalShareDocumentReadHead('s.*,i.company_id,i.branch_id,i.department_id,i.version AS item_version,i.kind')}WHERE ${await legalPortalPurchasePredicate('i',strictHistory)} AND s.id=? AND lower(s.email)=? AND (s.user_id IS NULL OR s.user_id=?) AND s.revoked_at IS NULL AND s.expires_at>?`).bind(facts.id,facts.email,facts.actorId,facts.now).first<LegalPortalShare>();}
function unit(db:SqlDatabase):LegalPortalUnit{const nw=legalPortalWrites(db);const legalNative=legalPortalBindingStatements(db),journal=legalPortalJournal(db),writes=new WeakMap<LegalPortalWrite,SqlStatement>();function stage(statement:SqlStatement):LegalPortalWrite{const write:LegalPortalWrite={owner:"legal"};writes.set(write,statement);return write;}
return {
shares:async(facts:{email:string;actorId:string;now:number;})=>db.prepare(`SELECT s.id,s.document_id,s.expires_at,s.user_id,d.name,d.version,d.checksum FROM legal_shares s JOIN legal_documents d ON d.id=s.document_id AND d.item_id=s.item_id JOIN legal_items i ON i.id=s.item_id WHERE ${await legalPortalPurchasePredicate()} AND lower(s.email)=? AND (s.user_id IS NULL OR s.user_id=?) AND s.revoked_at IS NULL AND s.expires_at>? ORDER BY s.created_at DESC LIMIT 100`).bind(facts.email,facts.actorId,facts.now).all(),
share:facts=>shareRecord(db,facts),
uploadRecoveryShare:facts=>shareRecord(db,facts,true),
uploadRecoverySource:facts=>legalPortalRepository(db).recoverySource(facts),
retentionFrozen:(facts:{item_id:string;})=>nativeLegalReadFirst(LEGAL_RD_PORTAL_RETENTION_FROZEN,[facts.item_id],db),
documentSummary:(facts:{document_id:string;})=>nativeLegalReadFirst(LEGAL_RD_PORTAL_DOCUMENT_SUMMARY,[facts.document_id],db),
comments:(facts:{item_id:string;document_id:string;})=>nativeLegalReadAll(LEGAL_RD_PORTAL_COMMENTS,[facts.item_id,facts.document_id],db),
envelopes:(facts:{item_id:string;document_id:string;actorId:string;})=>nativeLegalReadAll(LEGAL_RD_PORTAL_ENVELOPES,[facts.item_id,facts.document_id,facts.actorId],db),
viewRead:facts=>(async()=>{await (await nw.accessEvent({...facts,action:facts.fact4})).run();return {results:[]};})(),
billing:(facts:{item_id:string;actorId:string;})=>nativeLegalReadAll<{id:string;title:string;state:string;data:unknown;version:number}>(LEGAL_RD_PORTAL_BILLING,[facts.item_id,facts.actorId],db),
document:(facts:{document_id:string;})=>nativeLegalReadFirst<DocumentVersion>(LEGAL_RD_PORTAL_DOCUMENT,[facts.document_id],db),
downloadRead:facts=>(async()=>{await (await nw.accessEvent({companyId:facts.companyId,identifier:facts.identifier,item_id:facts.item_id,document_id:facts.id,actorId:facts.actorId,action:facts.fact4,now:facts.now})).run();return {results:[]};})(),
receipt:(facts:{key:string;})=>nativeLegalReadFirst<{ user_id: string; request_hash: string; result_json: string }>(LEGAL_RD_PORTAL_RECEIPT,[facts.key],db),
enabled:(facts:{company_id:string;})=>nativeLegalReadFirst(LEGAL_RD_PORTAL_ENABLED,[facts.company_id],db),
acceptShare:facts=>(async()=>{await (await nw.acceptShare(facts)).run();return {results:[]};})(),
externalComment:facts=>(async()=>{await (await nw.externalComment(facts)).run();return {results:[]};})(),
counselEntry:facts=>(async()=>{await (await nw.counselEntry(facts)).run();return {results:[]};})(),
counselHistory:facts=>(async()=>{await (await nw.counselHistory(facts)).run();return {results:[]};})(),
advanceItem:facts=>(async()=>{await (await nw.advanceItem(facts)).run();return {results:[]};})(),
actionableEnvelope:(facts:{envelopeId:string | undefined;item_id:string;document_id:string;actorId:string;now:number;})=>nativeLegalReadFirst<{
          id: string;
          ordinal: number;
          viewed_at: number | null;
          consent: string;
          document_hash: string;
        }>(LEGAL_RD_PORTAL_ACTIONABLE_ENVELOPE,[facts.envelopeId??null,facts.item_id,facts.document_id,facts.actorId,facts.now],db),
viewEnvelope:facts=>(async()=>{await (await nw.viewEnvelope(facts)).run();return {results:[]};})(),
interactionEvent:facts=>(async()=>{await (await nw.interactionEvent(facts)).run();return {results:[]};})(),
interactionReceipt:facts=>(async()=>{await (await nw.receipt(facts)).run();return {results:[]};})(),
uploadReceipt:(facts:{key:string;actorId:string;})=>nativeLegalReadFirst<{ request_hash: string; result_json: string }>(LEGAL_RD_PORTAL_UPLOAD_RECEIPT,[facts.key,facts.actorId],db),
uploadEnabled:(facts:{company_id:string;})=>nativeLegalReadFirst(LEGAL_RD_PORTAL_ENABLED,[facts.company_id],db),
uploadReplay:(facts:{key:string;actorId:string;})=>nativeLegalReadFirst<{ request_hash: string; result_json: string }>(LEGAL_RD_PORTAL_UPLOAD_RECEIPT,[facts.key,facts.actorId],db),
externalUpload:facts=>(async()=>{await (await nw.externalUpload(facts)).run();return {results:[]};})(),
bindLink:async facts=>stage(await legalNative.bindLink(facts)),
bindSet:async facts=>stage(await legalNative.bindSet(facts)),
advanceUploadItem:async facts=>stage(await nw.advanceUploadItem({companyId:facts.company_id,now:facts.now,item_id:facts.item_id,expectedTargetVersion:facts.expectedTargetVersion})),
bindEvent:async facts=>stage(await legalNative.bindEvent(facts)),
uploadEvent:facts=>(async()=>{await (await nw.uploadEvent(facts)).run();return {results:[]};})(),
uploadCommandReceipt:facts=>(async()=>{await (await nw.receipt(facts)).run();return {results:[]};})(),
item:(facts:{itemId:string;})=>nativeLegalReadFirst<{
      company_id: string;
      branch_id: string | null;
      department_id: string | null;
      version: number;
    }>(LEGAL_RD_PORTAL_ITEM,[facts.itemId],db),
audit:facts=>journal.audit(facts),
outbox:facts=>journal.outbox(facts),lock:companyId=>lock(db,companyId).run(),batch:steps=>db.batch(steps.map(write=>{const statement=writes.get(write);if(!statement)throw new Error("LEGAL_PORTAL_REPOSITORY_MISMATCH");return statement;})),};}
function application(db:SqlDatabase,a:PortalActor,files?:FileStore,command?:{shareId:string;key:string;assertCurrent?:()=>Promise<void>}){const repository:LegalPortalRepository={...unit(db),transaction:async work=>{if(command&&(command.assertCurrent||await legalPackageEnforcementMode()!=="disabled"))return withLegalPortalPurchasedCommand(db,a,command,tx=>work(unit(tx)),command.assertCurrent);if(!(db instanceof PostgresDatabase))throw new Error("LEGAL_PORTAL_TRANSACTION_REQUIRED");return db.transaction(tx=>work(unit(tx)));}};return createLegalPortalApplication({requestUploadReplay:!!command?.assertCurrent,actor:a,repository,clock:{now:()=>Date.now()},identifiers:{next:()=>crypto.randomUUID()},hash,decode:bytes=>Buffer.from(bytes).toString(),error:(status,code,message)=>new ApiError(status,code,message),attachments:{read:input=>{if(!files)throw new Error("LEGAL_PORTAL_FILES_REQUIRED");return portalAttachmentBytes(db,files,input);},stage:(actorId,scope,name,mediaType,bytes,key)=>{if(!files||!(db instanceof PostgresDatabase))throw new Error("LEGAL_PORTAL_UPLOAD_CONTEXT_REQUIRED");return stagePortalAttachment(db,files,actorId,scope,name,mediaType,bytes,key);}}});}
export function portalList(db:SqlDatabase,a:PortalActor){return application(db,a).portalList();}
export async function portalSnapshot(db:SqlDatabase,a:PortalActor,selectedId?:string,assertCurrent?:()=>Promise<void>){return withLegalPortalSnapshotRead(db,a,async database=>{
 const portal=application(database,a),initial=await portal.portalList();
 if(!selectedId)return {initial,initialDetail:undefined};
 const detail=await portal.portalDetail(selectedId),purchase=await legalPortalPurchaseControls(database,a,selectedId);
 return {initial,initialDetail:{...detail,signingEnabled:false as const,...(purchase?{purchase}:{})}};
},assertCurrent);}
export async function portalDetail(db:SqlDatabase,a:PortalActor,id:string,assertCurrent?:()=>Promise<void>){return withLegalPortalOriginalRead(db,a,id,async database=>{const detail=await application(database,a).portalDetail(id),purchase=await legalPortalPurchaseControls(database,a,id);return {...detail,signingEnabled:false as const,...(purchase?{purchase}:{})};},assertCurrent);}
export async function portalDownload(db:SqlDatabase,files:FileStore,a:PortalActor,id:string,assertCurrent?:()=>Promise<void>){return withLegalPortalOriginalRead(db,a,id,async database=>{const content=await application(database,a,files).portalDownload(id);return new Response(new Uint8Array(content.bytes),{headers:{"Content-Type":content.mediaType,"Content-Disposition":`attachment; filename="document"; filename*=UTF-8''${encodeURIComponent(content.filename)}`,"Cache-Control":"private, no-store","X-Content-Type-Options":"nosniff"}});},assertCurrent);}
export function portalCommand(db:PostgresDatabase,a:PortalActor,raw:unknown,key:string,assertCurrent?:()=>Promise<void>){const shareId=raw&&typeof raw==="object"&&"shareId" in raw&&typeof raw.shareId==="string"?raw.shareId:null;return application(db,a,undefined,shareId?{shareId,key,assertCurrent}:undefined).portalCommand(raw,key);}
export function portalUpload(db:PostgresDatabase,files:FileStore,a:PortalActor,shareId:string,name:string,mediaType:string,bytes:Uint8Array,key:string,assertCurrent?:()=>Promise<void>){return application(db,a,files,{shareId,key,assertCurrent}).portalUpload(shareId,name,mediaType,bytes,key);}
/** No storage or business write is repeated. Its private File/receipt witness
 * is checked after deferred effects and never returned as presentation data. */
export function portalUploadRecovery(db:SqlDatabase,a:PortalActor,shareId:string,name:string,mediaType:string,bytes:Uint8Array,key:string,assertCurrent:()=>Promise<void>){return withLegalPortalSnapshotRead(db,a,async database=>{
 const app=application(database,a),before=await app.portalUploadRecovery(shareId,name,mediaType,bytes,key);
 await flushFinanceDeferredEffects(database);
 const after=await app.portalUploadRecovery(shareId,name,mediaType,bytes,key);
 if(before.witness!==after.witness)throw new ApiError(409,'LEGAL_UPLOAD_RECOVERY_CHANGED','The original shared upload could not be confirmed.');
 return after.result;
},assertCurrent);}
