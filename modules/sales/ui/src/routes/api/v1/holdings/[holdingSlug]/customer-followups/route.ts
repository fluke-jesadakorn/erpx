import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {requireWorkContext} from "@erpx/identity-access-server/public/authorization";
import {requestPublicOrigin} from "@erpx/manage-erpx-server/public/public-origin";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {headers} from "next/headers";
import {Agent,request as httpRequest} from 'node:http';
import {Readable} from 'node:stream';
import {nativeCreateCustomerFollowup,nativeChangeCustomerFollowup} from "@erpx/sales-ui/public/native-sales-followups";
type Context={params:Promise<{holdingSlug:string}>};const responseHeaders={'Cache-Control':'private, no-store'};
type FollowupNativeTarget={origin:string;holdingSlug:string;holdingId:string};
type FollowupNativeSettings={privateBaseUrl:string;timeoutMs:number;holdings:FollowupNativeTarget[]};
const followupNativeUnavailable=()=>new ApiError(503,'NATIVE_SALES_FOLLOWUPS_UNAVAILABLE','The native Sales follow-up service is unavailable.');
const followupNativeObject=(value:unknown):value is Record<string,unknown>=>!!value&&typeof value==='object'&&!Array.isArray(value);
function followupNativeSettings(raw:string):FollowupNativeSettings|undefined{
  let value:unknown;try{value=JSON.parse(raw);}catch{return undefined;}
  if(!followupNativeObject(value))return undefined;
  const record=value as Record<string,unknown>;
  if(typeof record.privateBaseUrl!=='string'||typeof record.timeoutMs!=='number'||!Number.isSafeInteger(record.timeoutMs)||record.timeoutMs<250||record.timeoutMs>30000||!Array.isArray(record.holdings)||!record.holdings.length||record.holdings.length>64)return undefined;
  let base:URL;try{base=new URL(record.privateBaseUrl);}catch{return undefined;}
  const reserved=new Set([3000,3001,3100,3101,3103,5432,5433,5435,8080]);const port=Number(base.port);
  if(base.protocol!=='http:'||!['127.0.0.1','[::1]'].includes(base.hostname)||!base.port||reserved.has(port)||(port>=3200&&port<=3299)||base.username||base.password||base.origin!==record.privateBaseUrl)return undefined;
  const hosts=new Set<string>();
  for(const entry of record.holdings){
    if(!followupNativeObject(entry))return undefined;
    const holding=entry as Record<string,unknown>;
    if(typeof holding.origin!=='string'||typeof holding.holdingSlug!=='string'||typeof holding.holdingId!=='string'||!/^[a-z0-9_-]{1,128}$/.test(holding.holdingSlug)||!holding.holdingId||new TextEncoder().encode(holding.holdingId).length>200)return undefined;
    let origin:URL;try{origin=new URL(holding.origin);}catch{return undefined;}
    if(origin.protocol!=='https:'||origin.origin!==holding.origin||origin.username||origin.password||origin.port||hosts.has(origin.host))return undefined;
    hosts.add(origin.host);
  }
  return record as unknown as FollowupNativeSettings;
}
/** Forward the workspace read to the mounted native follow-up workspace router.
 * Absent or invalid configuration fails closed with 503; no TypeScript reader
 * is selected. Native owner errors (valid code/message) pass through verbatim. */
async function nativeCustomerFollowupWorkspace(request:Request,actor:Awaited<ReturnType<typeof requireWorkContext>>,orderId:string|undefined):Promise<Record<string,unknown>>{
  const raw=process.env.ERPX_NATIVE_SALES_FOLLOWUPS_CONFIG;
  if(raw===undefined)throw followupNativeUnavailable();
  const settings=followupNativeSettings(raw);
  if(!settings)throw followupNativeUnavailable();
  const host=request.headers.get('host');
  const target=host?settings.holdings.find((holding)=>holding.holdingSlug===actor.holdingSlug&&new URL(holding.origin).host===host):undefined;
  if(!target)throw new ApiError(404,'NOT_FOUND','Not found.');
  const headers=new Headers({host:host!,accept:'application/json','cache-control':'no-cache','x-erpx-context-company':actor.companyId,'x-erpx-context-user':actor.userId});
  if(actor.branchId)headers.set('x-erpx-workspace-branch',actor.branchId);
  if(actor.departmentId)headers.set('x-erpx-workspace-department',actor.departmentId);
  const origin=request.headers.get('origin');if(origin!==null)headers.set('origin',origin);
  const cookie=request.headers.get('cookie');
  if(cookie){if(new TextEncoder().encode(cookie).length>8192)throw followupNativeUnavailable();headers.set('cookie',cookie);}
  const url=new URL(`/api/v1/holdings/${encodeURIComponent(actor.holdingSlug)}/customer-followups`,settings.privateBaseUrl);
  if(orderId!==undefined)url.searchParams.set('orderId',orderId);
  const controller=new AbortController();const cancel=()=>controller.abort();
  request.signal.addEventListener('abort',cancel,{once:true});if(request.signal.aborted)controller.abort();
  const timer=setTimeout(cancel,settings.timeoutMs);
  try{
    const response=await new Promise<Response>((resolve,reject)=>{
      const agent=new Agent({keepAlive:false,maxSockets:1,maxTotalSockets:1,proxyEnv:{} as import('node:http').ProxyEnv});
      const outgoing=httpRequest(url,{method:'GET',agent,maxHeaderSize:8192,headers:Object.fromEntries(headers),signal:controller.signal},(incoming)=>{
        incoming.once('close',()=>agent.destroy());
        try{const replyHeaders=new Headers();for(let i=0;i<incoming.rawHeaders.length;i+=2)replyHeaders.append(incoming.rawHeaders[i]!,incoming.rawHeaders[i+1]!);resolve(new Response(Readable.toWeb(incoming) as unknown as ReadableStream<Uint8Array>,{status:incoming.statusCode??502,headers:replyHeaders}));}
        catch(error){incoming.destroy();agent.destroy();reject(error);}
      });
      outgoing.once('error',(error)=>{agent.destroy();reject(error);});
      outgoing.end();
    });
    if(response.status>=300&&response.status<400){void response.body?.cancel();throw followupNativeUnavailable();}
    if(response.headers.get('content-type')?.split(';')[0]?.trim()!=='application/json'){void response.body?.cancel();throw followupNativeUnavailable();}
    const reader=response.body!.getReader();const chunks:Uint8Array[]=[];let size=0;
    try{for(;;){const part=await reader.read();if(part.done)break;size+=part.value.length;if(size>2*1024*1024){await reader.cancel();throw followupNativeUnavailable();}chunks.push(part.value);}}
    finally{reader.releaseLock();}
    const bytes=new Uint8Array(size);let offset=0;for(const chunk of chunks){bytes.set(chunk,offset);offset+=chunk.length;}
    let value:unknown;try{value=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes));}catch{throw followupNativeUnavailable();}
    if(response.status===200){
      if(!followupNativeObject(value)||Object.keys(value).length!==1||!followupNativeObject(value.data))throw followupNativeUnavailable();
      const data=value.data;
      const validKeys=['order','items','recipients','canCreate','canManage','userId','purchase'];
      if(Object.keys(data).some((key)=>!validKeys.includes(key))||['order','items','recipients','canCreate','canManage','userId'].some((key)=>!Object.hasOwn(data,key)))throw followupNativeUnavailable();
      if(!Array.isArray(data.items)||!Array.isArray(data.recipients)||typeof data.canCreate!=='boolean'||typeof data.canManage!=='boolean'||data.userId!==actor.userId||!(data.order===null||followupNativeObject(data.order)))throw followupNativeUnavailable();
      if(Object.hasOwn(data,'purchase')&&!followupNativeObject(data.purchase))throw followupNativeUnavailable();
      return data;
    }
    const error=followupNativeObject(value)&&followupNativeObject(value.error)?value.error:undefined;
    if(response.status<400||response.status>599||!error||typeof error.code!=='string'||typeof error.message!=='string')throw followupNativeUnavailable();
    throw new ApiError(response.status,error.code,error.message);
  }catch(error){
    if(error instanceof ApiError)throw error;
    throw followupNativeUnavailable();
  }finally{clearTimeout(timer);request.signal.removeEventListener('abort',cancel);}
}
export async function GET(r:Request,c:Context){try{const a=await requireWorkContext((await c.params).holdingSlug);return Response.json(canonicalDestinationLinks({data:await nativeCustomerFollowupWorkspace(r,a,new URL(r.url).searchParams.get('orderId')??undefined)}),{headers:responseHeaders});}catch(e){return errorResponse(e);}}
export async function POST(r:Request,c:Context){try{if(r.headers.get('origin')&&r.headers.get('origin')!==requestPublicOrigin(r))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the application origin.');const key=r.headers.get('Idempotency-Key');if(!key)throw new ApiError(422,'COMMAND_KEY_REQUIRED','Idempotency-Key is required.');const a=await requireWorkContext((await c.params).holdingSlug),input=await r.json();if(typeof input.id==='string'){const{id,...rest}=input;return Response.json(canonicalDestinationLinks({data:await nativeChangeCustomerFollowup(a,id,rest,key,await headers())}),{headers:responseHeaders});}return Response.json(canonicalDestinationLinks({data:await nativeCreateCustomerFollowup(a,input,key,await headers())}),{headers:responseHeaders});}catch(e){return errorResponse(e);}}
