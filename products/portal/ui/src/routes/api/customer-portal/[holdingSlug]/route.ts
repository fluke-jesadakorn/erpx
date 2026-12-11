import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {boundedBody} from "@erpx/legal-server/public/legal/body";
import {ApiError,errorResponse} from "@erpx/platform-runtime-server/public/http";
import {nativeRequest} from "@erpx/platform-runtime-server/public/native-http";
import {requestPublicOrigin} from "@erpx/manage-erpx-server/public/public-origin";
export const dynamic='force-dynamic';
type Context={params:Promise<{holdingSlug:string}>};
const headers={'Cache-Control':'private, no-store'};
type Config={base:string;host:string;holdingSlug:string;timeoutMs:number};
/** Missing or invalid configuration fails closed; there is no TypeScript
 * fallback. acknowledge_support bodies forward unchanged to the native
 * customer-portal owner, which dispatches the portal-support acknowledgement. */
function configuration():Config{
 const raw=process.env.ERPX_NATIVE_CUSTOMER_PORTAL_CONFIG;
 if(raw===undefined)throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE','The native customer portal service is unavailable.');
 let value:Record<string,unknown>;
 try{value=JSON.parse(raw) as Record<string,unknown>;}catch{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');}
 let base:URL;
 try{base=new URL(String(value.privateBaseUrl));}catch{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');}
 const timeoutMs=value.timeoutMs;
 if(base.protocol!=='http:'||!['127.0.0.1','[::1]'].includes(base.hostname)||base.origin!==String(value.privateBaseUrl)||base.username||base.password||
  typeof value.host!=='string'||value.host.length===0||
  typeof value.holdingSlug!=='string'||!/^[a-z0-9_-]{1,128}$/.test(value.holdingSlug)||
  !Number.isInteger(timeoutMs)||(timeoutMs as number)<250||(timeoutMs as number)>30_000)
  throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');
 return{base:base.origin,host:value.host,holdingSlug:value.holdingSlug,timeoutMs:timeoutMs as number};
}
async function nativeCustomerPortal(request:Request,holdingSlug:string,method:'GET'|'POST',body?:string,key?:string){
 const config=configuration();
 if(holdingSlug!==config.holdingSlug)throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_CONFIGURATION_INVALID','The native customer portal transport is misconfigured.');
 const out:Record<string,string>={host:config.host,accept:'application/json','cache-control':'no-cache'};
 const origin=request.headers.get('origin');if(origin)out.origin=origin;
 const cookie=request.headers.get('cookie');if(cookie)out.cookie=cookie;
 if(key)out['idempotency-key']=key;
 if(body!==undefined)out['content-type']='application/json';
 let response:Response;
 try{response=await nativeRequest(new URL(`/api/v1/holdings/${encodeURIComponent(config.holdingSlug)}/customer-portal`,config.base),{method,headers:out,body},config.timeoutMs);}
 catch{throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE','The native customer portal service is unavailable.');}
 if(!response.ok){
  const value=await response.json().catch(()=>null) as {error?:{code?:string;message?:string}}|null;
  throw new ApiError(response.status,value?.error?.code??'NATIVE_CUSTOMER_PORTAL_FAILED',value?.error?.message??'The native customer portal service is unavailable.');
 }
 const value=await response.json().catch(()=>null) as {data?:unknown}|null;
 if(!value||typeof value!=='object'||Array.isArray(value)||!('data' in value))throw new ApiError(503,'NATIVE_CUSTOMER_PORTAL_RESPONSE_INVALID','The native customer portal reply was invalid.');
 return value.data;
}
export async function GET(request:Request,ctx:Context){try{return Response.json(canonicalDestinationLinks({data:await nativeCustomerPortal(request,(await ctx.params).holdingSlug,'GET')}),{headers});}catch(e){return errorResponse(e);}}
export async function POST(request:Request,ctx:Context){try{
 if(request.headers.get('origin')!==requestPublicOrigin(request))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the application origin.');
 const key=request.headers.get('Idempotency-Key');if(!key)throw new ApiError(422,'COMMAND_KEY_REQUIRED','A command key is required.');
 let raw:unknown;try{raw=JSON.parse(new TextDecoder().decode(await boundedBody(request,50000)));}catch(error){if(error instanceof SyntaxError)throw new ApiError(422,'INVALID_JSON','Invalid JSON.');throw error;}
 const {holdingSlug}=await ctx.params;
 return Response.json(canonicalDestinationLinks({data:await nativeCustomerPortal(request,holdingSlug,'POST',JSON.stringify(raw),key)}),{headers});
}catch(e){return errorResponse(e);}}
