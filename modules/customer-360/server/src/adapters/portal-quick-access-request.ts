import {ssoAudienceForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import 'server-only';
import {currentSession} from '@erpx/identity-access-server/public/authorization';
import {customerPortalQuickAccess} from '@erpx/work-projection-server/public/portal-quick-access';
import {holdingBindingBySlug} from '../../../../../platform/runtime/server/src/public/runtime';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import {nativeRequest} from '@erpx/platform-runtime-server/public/native-http';
import {createCustomerPortalSessionApplication} from '@erpx/customer-360-server/application/portal-session';

type Change={pinnedIds:string[]|null;expectedVersion:number;requestKey:string};
type QuickAccessPreference={pinnedIds:string[]|null;version:number};
type PreferenceScope={surface:string;contextKey:string;availableIds:string[]};
type CommandConfiguration=Readonly<{base:string;host:string;holdingSlug:string;timeoutMs:number}>;

/** The same private loopback transport configuration the native Account
 * profile command already uses. Missing or invalid configuration fails closed;
 * there is no TypeScript SQL, transaction or business fallback. */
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

/** Byte-identical successor of the retired `quickAccessPreferenceSchema` pins. */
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

/** Run the whole personal picker command on the native owner route: one
 * transaction owns the session lock, the session authority, the CAS, the
 * preference and receipt writes, the deferred constraint flush and the second
 * authorization. Only the rendered payload comes back. */
async function nativeSessionPreference(host:string|null,origin:string|null,audience:string|null,
  actor:{userId:string;sessionId:string;email:string},scope:PreferenceScope,change?:Change){
  const config=commandConfiguration();
  const headers:Record<string,string>={host:config.host,accept:'application/json','content-type':'application/json','cache-control':'no-cache',
   'x-erpx-context-user':actor.userId,'x-erpx-context-session':actor.sessionId,'x-erpx-preference-host':host??'',
   'x-erpx-preference-verified-recipient':'1','x-erpx-preference-email':actor.email};
  if(origin)headers.origin=origin;
  if(audience!==null)headers['x-erpx-preference-audience']=audience;
  const payload=JSON.stringify(change===undefined?scope:{...scope,pinnedIds:change.pinnedIds,expectedVersion:change.expectedVersion,requestKey:change.requestKey});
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
  return{pinnedIds:ids,version:row.version as number} satisfies QuickAccessPreference;
}

/** Available document IDs come from the native customer-portal GET: the
 * verified session cookie is forwarded over the same private loopback
 * transport as the portal page/route, and the native owner performs the
 * session, binding and read-audit authority. Missing or invalid
 * configuration fails closed; there is no TypeScript projection fallback. */
async function nativeCustomerPortalItems(holdingSlug:string,requestHeaders:Headers){
  const raw=process.env.ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG;
  if(raw===undefined)throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE','The native customer portal service is unavailable.');
  let value:Record<string,unknown>;
  try{value=JSON.parse(raw) as Record<string,unknown>;}catch{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');}
  let base:URL;
  try{base=new URL(String(value.privateBaseUrl));}catch{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');}
  const timeoutMs=value.timeoutMs;
  function invalid():never{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');}
  if(base.protocol!=='http:'||!['127.0.0.1','[::1]'].includes(base.hostname)||base.origin!==String(value.privateBaseUrl)||base.username||base.password||
   !Number.isInteger(timeoutMs)||(timeoutMs as number)<250||(timeoutMs as number)>30_000)invalid();
  let holdings:{host:string;holdingSlug:string}[];
  if(value.holdings!==undefined){
   if(!Array.isArray(value.holdings)||!value.holdings.length||value.holdings.length>64)invalid();
   const hosts=new Set<string>(),slugs=new Set<string>();
   holdings=value.holdings.map(holding=>{
    if(!holding||typeof holding!=='object'||Array.isArray(holding))invalid();
    const entry=holding as Record<string,unknown>;let origin:URL;
    try{origin=new URL(String(entry.origin));}catch{invalid();}
    if(origin.protocol!=='https:'||origin.origin!==entry.origin||origin.username||origin.password||typeof entry.holdingSlug!=='string'||!/^[a-z0-9_-]{1,128}$/.test(entry.holdingSlug)||typeof entry.holdingId!=='string'||!entry.holdingId||hosts.has(origin.host)||slugs.has(entry.holdingSlug as string))invalid();
    hosts.add(origin.host);slugs.add(entry.holdingSlug as string);
    return{host:origin.host,holdingSlug:entry.holdingSlug as string};
   });
  }else{
   if(typeof value.host!=='string'||value.host.length===0||typeof value.holdingSlug!=='string'||!/^[a-z0-9_-]{1,128}$/.test(value.holdingSlug))invalid();
   holdings=[{host:value.host as string,holdingSlug:value.holdingSlug as string}];
  }
  const target=holdings.find(h=>h.holdingSlug===holdingSlug);
  if(!target)invalid();
  const out:Record<string,string>={host:target.host,accept:'application/json','cache-control':'no-cache'};
  const origin=requestHeaders.get('origin');if(origin)out.origin=origin;
  const cookie=requestHeaders.get('cookie');if(cookie)out.cookie=cookie;
  let response:Response;
  try{response=await nativeRequest(new URL(`/api/v1/holdings/${encodeURIComponent(target.holdingSlug)}/customer-portal`,base.origin),{method:'GET',headers:out},timeoutMs as number);}
  catch{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE','The native customer portal service is unavailable.');}
  if(!response.ok){
    const body=await response.json().catch(()=>null) as {error?:{code?:string;message?:string}}|null;
    throw new ApiError(response.status,body?.error?.code??'NATIVE_CUSTOMER_PORTAL_FAILED',body?.error?.message??'The native customer portal service is unavailable.');
  }
  const body=await response.json().catch(()=>null) as {data?:unknown}|null;
  const data=body?.data;
  if(!data||typeof data!=='object'||Array.isArray(data)||!Array.isArray((data as {items?:unknown}).items))
    throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_RESPONSE_INVALID','The native customer portal reply was invalid.');
  return data as {items:Array<{binding_id:string;number:string;kind:string;state:string;due_date:string}&Record<string,unknown>>};
}

/** Available document IDs come from the native customer-portal GET above and
 * the recipient email is verified before this command. Only personal
 * preference state commits in Control; pins never authorize a share. */
export async function customerPortalQuickAccessRequest(holdingSlug:string,change?:Change){
  const input=change?{pinnedIds:change.pinnedIds===null?null:[...change.pinnedIds],expectedVersion:change.expectedVersion,requestKey:change.requestKey}:undefined;
  const {session,requestHeaders}=await currentSession(),application=createCustomerPortalSessionApplication({error:(status,code,message)=>new ApiError(status,code,message)}),user=application.verify(session.user),binding=await holdingBindingBySlug(holdingSlug),availableIds=input?customerPortalQuickAccess(holdingSlug,(await nativeCustomerPortalItems(holdingSlug,requestHeaders)).items).map(item=>item.id):[];
  return nativeSessionPreference(requestHeaders.get('host'),requestHeaders.get('origin'),ssoAudienceForHost(requestHeaders.get('host')),
   {userId:user.userId,sessionId:session.session.id,email:user.email},{surface:'customer_portal',contextKey:binding.id,availableIds},input);
}