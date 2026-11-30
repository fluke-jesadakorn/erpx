import {withLegalPurchasedCommand,legalPurchaseControls,requireLegalItemPurchasedRead,inLegacyLegalOperationsUnit} from '@erpx/legal-server/adapters/purchases';
import {legalPackageEnforcementMode} from '@erpx/commercial-server/public/purchase-command-boundary';
import "server-only";
import {samePerson} from "@erpx/identity-access-ui/lib/iam";
import type {SqlDatabase,SqlStatement} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativeLegalCommandCommit} from "../native-legal-command";
import {access,guards,eligible,personGuard,lock} from "@erpx/legal-server/adapters/legal/access";
import type {LegalWrite} from "@erpx/legal-server/application/service";
import {createLegalGovernanceApplication} from "@erpx/legal-server/application/governance";
import { legalGovernance } from '@erpx/collaboration-server/public/native/native-legal-governance';
import {nativeLegalAuxiliaryRead} from '../native-legal-auxiliary';
import {legalMembershipSql} from '../legal-members-read-sources';
import {legalSignerAccessPrefix,legalSignerAccessSuffix} from '../legal-signer-access-sources';
import {legalDocumentsItemPairSql} from '../legal-read-tail-r9-sources';
import {legalVersionExistsSql} from '../legal-read-tail-r26-sources';
import {legalByIdAndItemSql} from '../legal-read-tail-r27-sources';
import {legalExistsPointGuardHeadSql} from '../legal-read-tail-r40-sources';
import {legalStatePointSql} from '../legal-read-tail-r33-sources';
import {legalByIdAndCompanySql} from '../legal-read-tail-r28-sources';
/** Exact projection of the native `governance` auxiliary read; the transport accepts
 * every authoritative field and no SQL text remains in TypeScript. */
type LegalGovernanceRead={forms:Record<string,unknown>[];authorities:Record<string,unknown>[];settings:(Record<string,unknown>&{enabled:boolean;ai_enabled:boolean;reminder_days:number})|null;};
function application(db:SqlDatabase,a:WorkContext,view?:LegalGovernanceRead){const nativeWrites=new WeakMap<LegalWrite,SqlStatement>();const nativeGov=legalGovernance(db,a.companyId,a.userId);const stage=(statement:SqlStatement):LegalWrite=>{const write:LegalWrite={owner:"legal"};nativeWrites.set(write,statement);return write;};
return createLegalGovernanceApplication({actor:a,access:(id,p)=>access(db,a,id,p),eligible:(id,item,p)=>eligible(db,a,id,item,p),samePerson:id=>samePerson(a,id),require:permission=>requirePermission(a,permission),clock:{now:()=>Date.now()},identifiers:{next:()=>crypto.randomUUID()},error:(status,code,message)=>new ApiError(status,code,message),repository:{
forms:async()=>({results:view?.forms??[]}),
authorities:async()=>({results:view?.authorities??[]}),
settings:async()=>view?.settings??null,
async createForm(facts){return stage(await nativeGov.createForm(facts));},
form:(facts:{formId:string;companyId:string;})=>db.prepare(legalByIdAndCompanySql("legal_intake_forms")).bind(facts.formId,facts.companyId).first<{ created_by: string; state: string; version: number }>(),
async approveForm(facts){return stage(await nativeGov.approveForm(facts));},
approvedForm:(facts:{formId:string;companyId:string;})=>db.prepare(legalStatePointSql("fields,sla_days","legal_intake_forms","company_id","approved")).bind(facts.formId,facts.companyId).first<{ fields: string; sla_days: number }>(),
escalationMember:(facts:{itemId:string;escalationOwner:string;})=>db.prepare(legalMembershipSql).bind(facts.itemId,facts.escalationOwner).first(),
async applyIntake(facts){return stage(await nativeGov.applyIntake(facts));},
authorityDocument:(facts:{documentId:string;itemId:string;})=>db.prepare(legalDocumentsItemPairSql).bind(facts.documentId,facts.itemId).first(),
signerAccess:(facts:{itemId:string;userId:string;itemId2:string;userId2:string;now:number;})=>db.prepare(legalSignerAccessPrefix+"user_id=?"+legalSignerAccessSuffix).bind(facts.itemId,facts.userId,facts.itemId2,facts.userId2,facts.now).first(),
async createAuthority(facts){return stage(await nativeGov.createAuthority(facts));},
authority:(facts:{authorityId:string;itemId:string;})=>db.prepare(legalByIdAndItemSql("legal_authorities")).bind(facts.authorityId,facts.itemId).first<{ created_by: string; state: string; version: number }>(),
async decideAuthority(facts){return stage(await nativeGov.decideAuthority(facts));},
async advanceRecord(facts){return stage(await nativeGov.advanceRecord(facts));},
requireFormCurrent:(key,values)=>stage(assertion(db,key,"form-current",`${legalExistsPointGuardHeadSql('legal_intake_forms','id')}version=? AND state='draft')`,values)),
requireAuthorityCurrent:(key,values)=>stage(assertion(db,key,"authority-current",legalVersionExistsSql("legal_authorities"),values)),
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
