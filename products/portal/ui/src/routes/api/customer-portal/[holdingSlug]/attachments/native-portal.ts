import 'server-only';
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {nativeRequest} from "@erpx/platform-runtime-server/public/native-http";
// Strict fail-closed transport for the customer-portal attachment routes
// (customer_portal_attachments_http_router in the private API, mounted from
// the same ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG transport as the sibling
// customer-portal route). The native owner verifies the customer session,
// resolves the Holding binding scope and source locks, and performs every
// files-owned read/write; this bridge emits no SQL and has no TypeScript
// fallback: missing/invalid config, an unmatched Holding, a transport
// failure or a drifted reply all fail closed. Preview GETs return the
// native sanitized bytes; the upload PUT forwards the bounded raw bytes
// and the caller's Content-Type unchanged.
type Holding={host:string;holdingSlug:string};
type Settings={privateBaseUrl:string;timeoutMs:number;holdings:Holding[]};
const unavailable=()=>new ApiError(503,'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE','The native customer portal service is unavailable.');
const invalidConfig=()=>new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');
const invalidReply=()=>new ApiError(503,'NATIVE_CUSTOMER_PORTAL_RESPONSE_INVALID','The native customer portal reply was invalid.');
function settings():Settings{
 const raw=process.env.ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG;
 if(raw===undefined)throw unavailable();
 let value:Record<string,unknown>;
 try{value=JSON.parse(raw) as Record<string,unknown>;}catch{throw invalidConfig();}
 if(!value||typeof value!=='object'||Array.isArray(value))throw invalidConfig();
 let base:URL;try{base=new URL(String(value.privateBaseUrl));}catch{throw invalidConfig();}
 const timeoutMs=value.timeoutMs;
 if(base.protocol!=='http:'||!['127.0.0.1','[::1]'].includes(base.hostname)||!base.port||base.username||base.password||base.origin!==String(value.privateBaseUrl)||!Number.isInteger(timeoutMs)||(timeoutMs as number)<250||(timeoutMs as number)>30_000)throw invalidConfig();
 let holdings:Holding[];
 if(value.holdings!==undefined){
  if(!Array.isArray(value.holdings)||!value.holdings.length||value.holdings.length>64)throw invalidConfig();
  const hosts=new Set<string>(),slugs=new Set<string>();
  holdings=value.holdings.map(holding=>{
   if(!holding||typeof holding!=='object'||Array.isArray(holding))throw invalidConfig();
   const entry=holding as Record<string,unknown>;let origin:URL;
   try{origin=new URL(String(entry.origin));}catch{throw invalidConfig();}
   if(origin.protocol!=='https:'||origin.origin!==entry.origin||origin.username||origin.password||typeof entry.holdingSlug!=='string'||!/^[a-z0-9_-]{1,128}$/.test(entry.holdingSlug)||typeof entry.holdingId!=='string'||!entry.holdingId||hosts.has(origin.host)||slugs.has(entry.holdingSlug as string))throw invalidConfig();
   hosts.add(origin.host);slugs.add(entry.holdingSlug as string);
   return{host:origin.host,holdingSlug:entry.holdingSlug as string};
  });
 }else{
  if(typeof value.host!=='string'||value.host.length===0||typeof value.holdingSlug!=='string'||!/^[a-z0-9_-]{1,128}$/.test(value.holdingSlug))throw invalidConfig();
  holdings=[{host:value.host as string,holdingSlug:value.holdingSlug as string}];
 }
 return{privateBaseUrl:base.origin,timeoutMs:timeoutMs as number,holdings};
}
function target(request:Request,holdingSlug:string):Holding{
 const config=settings();
 const found=config.holdings.find(h=>h.holdingSlug===holdingSlug);
 if(!found)throw new ApiError(404,'NOT_FOUND','Not found.');
 return found;
}
async function failure(response:Response):Promise<never>{
 const value=await response.json().catch(()=>null) as {error?:{code?:unknown;message?:unknown}}|null;
 const code=typeof value?.error?.code==='string'&&value.error.code?value.error.code:'NATIVE_CUSTOMER_PORTAL_FAILED';
 const message=typeof value?.error?.message==='string'&&value.error.message?value.error.message:'The native customer portal service is unavailable.';
 throw new ApiError(response.status,code,message);
}
async function call(request:Request,holdingSlug:string,suffix:string,method:'GET'|'POST'|'PUT',body?:string|Uint8Array,key?:string,contentType?:string|null):Promise<unknown>{
 const config=settings();
 const found=target(request,holdingSlug);
 const out:Record<string,string>={host:found.host,accept:'application/json','cache-control':'no-cache'};
 const origin=request.headers.get('origin');if(origin)out.origin=origin;
 const cookie=request.headers.get('cookie');if(cookie)out.cookie=cookie;
 if(key)out['idempotency-key']=key;
 if(contentType!==undefined&&contentType!==null)out['content-type']=contentType;
 else if(typeof body==='string')out['content-type']='application/json';
 let response:Response;
 try{response=await nativeRequest(new URL(`/api/customer-portal/${encodeURIComponent(holdingSlug)}/attachments${suffix}`,config.privateBaseUrl),{method,headers:out,body},config.timeoutMs);}
 catch{throw unavailable();}
 if(!response.ok)await failure(response);
 let value:unknown;
 try{value=await response.json();}catch{throw invalidReply();}
 if(!value||typeof value!=='object'||Array.isArray(value)||!('data' in value))throw invalidReply();
 return (value as {data:unknown}).data;
}
async function callBytes(request:Request,holdingSlug:string,suffix:string):Promise<Response>{
 const config=settings();
 const found=target(request,holdingSlug);
 const out:Record<string,string>={host:found.host,accept:'*/*','cache-control':'no-cache'};
 const cookie=request.headers.get('cookie');if(cookie)out.cookie=cookie;
 let response:Response;
 try{response=await nativeRequest(new URL(`/api/customer-portal/${encodeURIComponent(holdingSlug)}/attachments${suffix}`,config.privateBaseUrl),{method:'GET',headers:out},config.timeoutMs);}
 catch{throw unavailable();}
 if(!response.ok)await failure(response);
 const mediaType=response.headers.get('content-type');
 if(!mediaType)throw invalidReply();
 const bytes=await response.arrayBuffer().catch(()=>{throw invalidReply();});
 return new Response(bytes,{headers:{
  'Content-Type':mediaType,
  'Content-Disposition':'inline',
  'Cache-Control':'private, no-store',
  'X-Content-Type-Options':'nosniff',
  'Content-Security-Policy':"sandbox; default-src 'none'",
  'Accept-Ranges':'none',
 }});
}
/** Sanitized preview bytes (shared preview or evidence content) with the
 * native media type; denials map to the native {code,message} error. */
export function nativeCustomerPortalAttachmentPreview(request:Request,holdingSlug:string,suffix:string){
 return callBytes(request,holdingSlug,suffix);
}
/** Attachment-set metadata for the verified Holding actor; the caller's
 * original query string (target/purpose/version) forwards unchanged. */
export function nativeCustomerPortalAttachmentsSets(request:Request,holdingSlug:string,search:string){
 return call(request,holdingSlug,`/attachment-sets${search}`,'GET');
}
export function nativeCustomerPortalAttachmentStatus(request:Request,holdingSlug:string,linkId:string){
 return call(request,holdingSlug,`/attachment-links/${encodeURIComponent(linkId)}/status`,'GET');
}
export function nativeCustomerPortalAttachmentCreate(request:Request,holdingSlug:string,body:string,key:string){
 return call(request,holdingSlug,'/attachment-sets','POST',body,key);
}
/** The native reply already carries uploadUrl derived from uploadIntentId. */
export function nativeCustomerPortalAttachmentReserve(request:Request,holdingSlug:string,setId:string,body:string,key:string){
 return call(request,holdingSlug,`/attachment-sets/${encodeURIComponent(setId)}/files`,'POST',body,key);
}
export function nativeCustomerPortalAttachmentWithdraw(request:Request,holdingSlug:string,linkId:string,body:string,key:string){
 return call(request,holdingSlug,`/attachment-links/${encodeURIComponent(linkId)}/withdraw`,'POST',body,key);
}
/** Bounded raw upload bytes with the caller's Content-Type forwarded; the
 * native owner checks the reservation type and exact declared size. */
export function nativeCustomerPortalAttachmentUpload(request:Request,holdingSlug:string,uploadId:string,bytes:Uint8Array,contentType:string|null){
 return call(request,holdingSlug,`/uploads/${encodeURIComponent(uploadId)}/content`,'PUT',bytes,undefined,contentType);
}
