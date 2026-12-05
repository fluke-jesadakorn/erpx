import {ssoAudienceForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import 'server-only';
import {currentSession} from '@erpx/identity-access-server/public/authorization';
import {legalPortalQuickAccess} from '@erpx/work-projection-server/public/portal-quick-access';
import {holdingBindingBySlug} from '../../../../../platform/runtime/server/src/public/runtime';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {nativeRequest} from '@erpx/platform-runtime-server/public/native-http';
import {legalPortalActor} from '@erpx/legal-server/domain/portal';
import {legalPortalListRequest} from '@erpx/legal-server/adapters/portal-snapshot-request';

type Change={pinnedIds:string[]|null;expectedVersion:number;requestKey:string};
type CommandConfiguration=Readonly<{base:string;host:string;holdingSlug:string;timeoutMs:number}>;

/** The same private loopback transport the Account profile and Front picker
 * commands already use. Missing or invalid configuration fails closed; there is
 * no TypeScript SQL, transaction or business fallback. */
function commandConfiguration():CommandConfiguration{
 const raw=process.env.ERPX_NATIVE_ACCOUNT_PROFILE_CONFIG;
 if(raw===undefined)throw new ApiError(503,'SESSION_PREFERENCE_UNAVAILABLE','Personal preferences require their native session transaction.');
 let value:Record<string,unknown>;
 try{value=JSON.parse(raw) as Record<string,unknown>;}catch{throw new ApiError(503,'SESSION_PREFERENCE_CONFIGURATION_INVALID','The native personal preference transport is misconfigured.');}
 let base:URL;
 try{base=new URL(String(value.privateBaseUrl));}catch{throw new ApiError(503,'SESSION_PREFERENCE_CONFIGURATION_INVALID','The native personal preference transport is misconfigured.');}
 const timeoutMs=value.timeoutMs;
 if(base.protocol!=='http:'||!['127.0.0.1','[::1]'].includes(base.hostname)||
  typeof value.host!=='string'||value.host.length===0||
  typeof value.holdingSlug!=='string'||!/^[a-z0-9_-]{1,128}$/.test(value.holdingSlug)||
  !Number.isInteger(timeoutMs)||(timeoutMs as number)<250||(timeoutMs as number)>30_000)
  throw new ApiError(503,'SESSION_PREFERENCE_CONFIGURATION_INVALID','The native personal preference transport is misconfigured.');
 return{base:base.origin,host:value.host,holdingSlug:value.holdingSlug,timeoutMs:timeoutMs as number};
}

function pinned(value:unknown):string[]|null|undefined{
 if(value===null)return null;
 if(!Array.isArray(value)||value.length>6)return undefined;
 const ids:string[]=[];
 for(const item of value){
  if(typeof item!=='string'||!item||item.length>200||ids.includes(item))return undefined;
  ids.push(item);
 }
 return ids;
}

/** Run the whole Legal portal picker command on the native owner route: one
 * transaction owns the session lock, the verified-recipient authority, the CAS,
 * the preference and receipt writes, the deferred constraint flush and the
 * second authorization. Only the rendered payload comes back. */
async function nativeSessionPreference(host:string|null,origin:string|null,audience:string|null,
 actor:{userId:string;sessionId:string;email:string},surface:string,contextKey:string,availableIds:string[],change?:Change){
 const config=commandConfiguration();
 const headers:Record<string,string>={host:config.host,accept:'application/json','content-type':'application/json','cache-control':'no-cache',
  'x-erpx-context-user':actor.userId,'x-erpx-context-session':actor.sessionId,'x-erpx-preference-host':host??'',
  'x-erpx-preference-verified-recipient':'1','x-erpx-preference-email':actor.email};
 if(origin)headers.origin=origin;
 if(audience!==null)headers['x-erpx-preference-audience']=audience;
 const payload=JSON.stringify(change===undefined?{surface,contextKey,availableIds}:{surface,contextKey,availableIds,pinnedIds:change.pinnedIds,expectedVersion:change.expectedVersion,requestKey:change.requestKey});
 if(new TextEncoder().encode(payload).length>8192)throw new ApiError(413,'REQUEST_TOO_LARGE','This request is too large.');
 const path=`/api/v1/holdings/${encodeURIComponent(config.holdingSlug)}/account/session-preferences${change===undefined?'/read':''}`;
 let response:Response;
 try{
  response=await nativeRequest(new URL(path,config.base),{method:change===undefined?'POST':'PATCH',headers,body:payload},config.timeoutMs);
 }catch{throw new ApiError(503,'SESSION_PREFERENCE_UNAVAILABLE','Personal preferences require their native session transaction.');}
 if(!response.ok){
  const value=await response.json().catch(()=>null) as {error?:{code?:string;message?:string}}|null;
  throw new ApiError(response.status,value?.error?.code??'SESSION_PREFERENCE_FAILED',value?.error?.message??'Your personal shortcuts could not be saved.');
 }
 const value=await response.json().catch(()=>null) as {data?:unknown}|null;
 const data=value?.data;
 if(!data||typeof data!=='object'||Array.isArray(data))throw new ApiError(503,'SESSION_PREFERENCE_UNAVAILABLE','The native personal preference reply was invalid.');
 const row=data as {pinnedIds?:unknown;version?:unknown},ids=pinned(row.pinnedIds);
 if(ids===undefined||!Number.isSafeInteger(row.version)||(row.version as number)<0)
  throw new ApiError(503,'SESSION_PREFERENCE_UNAVAILABLE','The native personal preference reply was invalid.');
 return{pinnedIds:ids,version:row.version as number};
}

/** Available document IDs come from an earlier authorized Holding read. Only
 * personal preference state commits in Control; pins never authorize a share. */
export async function legalPortalQuickAccessRequest(holdingSlug:string,change?:Change){
 const input=change?{pinnedIds:change.pinnedIds===null?null:[...change.pinnedIds],expectedVersion:change.expectedVersion,requestKey:change.requestKey}:undefined;
 const {session,requestHeaders}=await currentSession(),actor=legalPortalActor(session.user,session.session.id,(status,code,message)=>new ApiError(status,code,message)),binding=await holdingBindingBySlug(holdingSlug),availableIds=input?legalPortalQuickAccess(holdingSlug,await legalPortalListRequest(holdingSlug)).map(item=>item.id):[];
 return nativeSessionPreference(requestHeaders.get('host'),requestHeaders.get('origin'),ssoAudienceForHost(requestHeaders.get('host')),
  {userId:actor.userId,sessionId:actor.sessionId,email:actor.email},'legal_portal',binding.id,availableIds,input);
}