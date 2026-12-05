import {withLegalPurchasedCommand,legalPurchaseControls,requireLegalItemPurchasedRead,inLegacyLegalOperationsUnit} from '@erpx/legal-server/adapters/purchases';
import {legalPackageEnforcementMode} from '@erpx/commercial-server/public/purchase-command-boundary';
import "server-only";
import {samePerson} from "@erpx/identity-access-ui/lib/iam";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativeLegalCommandCommit} from "../native-legal-command";
import {access,guards,eligible,personGuard,lock} from "@erpx/legal-server/adapters/legal/access";
import type {LegalWrite} from "@erpx/legal-server/application/service";
import {createLegalGovernanceApplication} from "@erpx/legal-server/application/governance";
import { legalGovernance } from '@erpx/collaboration-server/public/native/native-legal-governance';
import {nativeLegalAuxiliaryRead} from '../native-legal-auxiliary';
import {legalSignerAccessPrefix,legalSignerAccessSuffix} from '../legal-signer-access-sources';
import {nativeLegalGuard,nativeLegalReadFirst,LEGAL_GUARD_AUTHORITY_VERSION,LEGAL_GUARD_FORM_DRAFT,LEGAL_RD_AUTHORITY,LEGAL_RD_DOCUMENT_ITEM_PAIR,LEGAL_RD_INTAKE_FORM,LEGAL_RD_INTAKE_FORM_APPROVED,LEGAL_RD_MEMBER_PRESENT} from '../native-legal-read';
/** Exact projection of the native `governance` auxiliary read; the transport accepts
 * every authoritative field and no SQL text remains in TypeScript. */
type LegalGovernanceRead={forms:Record<string,unknown>[];authorities:Record<string,unknown>[];settings:(Record<string,unknown>&{enabled:boolean;ai_enabled:boolean;reminder_days:number})|null;};
function application(db:SqlDatabase,a:WorkContext,view?:LegalGovernanceRead){const nativeWrites=new WeakMap<LegalWrite,SqlStatement>();const nativeGov=legalGovernance(db,a.companyId,a.userId);const stage=(statement:SqlStatement):LegalWrite=>{const write:LegalWrite={owner:"legal"};nativeWrites.set(write,statement);return write;};
return createLegalGovernanceApplication({actor:a,access:(id,p)=>access(db,a,id,p),eligible:(id,item,p)=>eligible(db,a,id,item,p),samePerson:id=>samePerson(a,id),require:permission=>requirePermission(a,permission),clock:{now:()=>Date.now()},identifiers:{next:()=>crypto.randomUUID()},error:(status,code,message)=>new ApiError(status,code,message),repository:{
forms:async()=>({results:view?.forms??[]}),
authorities:async()=>({results:view?.authorities??[]}),
settings:async()=>view?.settings??null,
async createForm(facts){return stage(await nativeGov.createForm(facts));},
form:(facts:{formId:string;companyId:string;})=>nativeLegalReadFirst<{ created_by: string; state: string; version: number }>(LEGAL_RD_INTAKE_FORM,[facts.formId,facts.companyId],db),
async approveForm(facts){return stage(await nativeGov.approveForm(facts));},
approvedForm:(facts:{formId:string;companyId:string;})=>nativeLegalReadFirst<{ fields: string; sla_days: number }>(LEGAL_RD_INTAKE_FORM_APPROVED,[facts.formId,facts.companyId],db),
escalationMember:(facts:{itemId:string;escalationOwner:string;})=>nativeLegalReadFirst(LEGAL_RD_MEMBER_PRESENT,[facts.itemId,facts.escalationOwner],db),
async applyIntake(facts){return stage(await nativeGov.applyIntake(facts));},
authorityDocument:(facts:{documentId:string;itemId:string;})=>nativeLegalReadFirst(LEGAL_RD_DOCUMENT_ITEM_PAIR,[facts.documentId,facts.itemId],db),
signerAccess:(facts:{itemId:string;userId:string;itemId2:string;userId2:string;now:number;})=>db.prepare(legalSignerAccessPrefix+"user_id=?"+legalSignerAccessSuffix).bind(facts.itemId,facts.userId,facts.itemId2,facts.userId2,facts.now).first(),
async createAuthority(facts){return stage(await nativeGov.createAuthority(facts));},
authority:(facts:{authorityId:string;itemId:string;})=>nativeLegalReadFirst<{ created_by: string; state: string; version: number }>(LEGAL_RD_AUTHORITY,[facts.authorityId,facts.itemId],db),
async decideAuthority(facts){return stage(await nativeGov.decideAuthority(facts));},
async advanceRecord(facts){return stage(await nativeGov.advanceRecord(facts));},
requireFormCurrent:(key,values)=>stage(nativeLegalGuard(LEGAL_GUARD_FORM_DRAFT,key,"form-current",values,db)),
requireAuthorityCurrent:(key,values)=>stage(nativeLegalGuard(LEGAL_GUARD_AUTHORITY_VERSION,key,"authority-current",values,db)),
guardChanges:(id,version,key,edit)=>guards(db,a,id,version,key,edit).map(stage),companyLock:()=>stage(lock(db,a.companyId)),personGuard:(key,id,item,permission)=>stage(personGuard(db,a,key,id,item,permission)),
async event(id,action,note,version,identifier,now){return stage(await nativeGov.event({id,action,note,version,identifier,now}));},
replay:(key,operation,id,input)=>replayCommand(db,a,key,operation,id,input),
commit:(key,operation,input,id,version,result,writes)=>nativeLegalCommandCommit(db,a,key,operation,input,id,version,result,writes.map(write=>{const statement=nativeWrites.get(write);if(!statement)throw new Error("LEGAL_REPOSITORY_MISMATCH");return statement;})),
}});}
export async function governanceView(db:SqlDatabase,a:WorkContext,id?:string){if(await legalPackageEnforcementMode()==="disabled"){const view=await nativeLegalAuxiliaryRead<LegalGovernanceRead>(a,'governance',id);return application(db,a,view).governanceView(id);}if(id)await requireLegalItemPurchasedRead(db,a,await access(db,a,id),["legal.access","legal.documents"]);const purchases=await legalPurchaseControls(db,a),view=await nativeLegalAuxiliaryRead<LegalGovernanceRead>(a,'governance',id),data=await application(db,a,view).governanceView(id);return {...data,...(purchases?.["legal.matters"]?.history===false?{forms:[]}:{}),purchases};}
export async function governanceCommand(db:SqlDatabase,a:WorkContext,raw:unknown,key:string){
 const input=(raw&&typeof raw==='object'?raw:{}) as Record<string,unknown>,action=String(input.action),form=action.startsWith('form.');
 if(!form&&await legalPackageEnforcementMode()==='disabled')return inLegacyLegalOperationsUnit(db,a.companyId,tx=>application(tx,a).governanceCommand(raw,key));
 return withLegalPurchasedCommand(db,a,{key,id:form?undefined:typeof input.id==='string'?input.id:undefined,operation:action,purpose:['form.create','intake.apply','authority.create'].includes(action)?'new-work':'settle-existing',permission:form?'legal.manage':action==='authority.approve'?'legal.approve':'legal.edit',additional:form||action==='intake.apply'?['legal.matters']:['legal.access','legal.documents'],ownerSource:form?{table:'legal_intake_forms',id:action==='form.create'?key:String(input.formId)}:undefined},tx=>application(tx,a).governanceCommand(raw,key));
}
