import {ssoAudienceForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import {requestProductOrigin} from '@erpx/platform-runtime-ui/lib/product-hosts';
import 'server-only';
import {headers} from 'next/headers';
import {NextResponse} from 'next/server';
import {z} from 'zod';
import {productHostForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import {requestPublicOrigin} from '@erpx/manage-erpx-server/public/public-origin';
import {ApiError,errorResponse} from '@erpx/platform-runtime-server/public/http';
import {sessionFromRequest} from '@erpx/identity-access-server/public/account-session';
import {currentSession} from '@erpx/identity-access-server/adapters/authorization';
import {cookieValue} from '@erpx/identity-access-server/domain/authorization';
import {nativeProviderContextRead,nativeProviderContextSelect} from '@erpx/identity-access-server/adapters/provider-context-native';
import type {ProviderContextSeed} from '@erpx/identity-access-ui/lib/provider-context';

const responseHeaders={'Cache-Control':'private, no-store','Referrer-Policy':'no-referrer','X-Content-Type-Options':'nosniff'};
const selection=z.object({accountKey:z.string().regex(/^[a-f0-9]{64}$/),expectedContext:z.string().regex(/^[a-f0-9]{64}$/),expectedRevision:z.number().int().nonnegative().safe(),assignmentId:z.string().min(1).max(128),choiceVersion:z.string().regex(/^[a-f0-9]{64}$/)}).strict();
function requireAdmin(requestHeaders:Headers){if(!requestProductOrigin('admin',requestHeaders)||productHostForHost(requestHeaders.get('host'))!=='admin')throw new ApiError(404,'NOT_FOUND','Not found.');}
/** Minimal Server seed; no actor, modules, policy, session or grant snapshot. */
export async function currentProviderContext():Promise<ProviderContextSeed>{
 const requestHeaders=await headers();requireAdmin(requestHeaders);const {session}=await currentSession(),host=requestHeaders.get('host');
 return nativeProviderContextRead({userId:session.user.id,sessionId:session.session.id,publicHost:host??undefined,selectedCookie:cookieValue(requestHeaders.get('cookie'),'erpx_assignment_platform'),audience:ssoAudienceForHost(host)??undefined});
}
export async function providerContextRequest(request:Request){
 try{
  requireAdmin(request.headers);const origin=requestProductOrigin('admin',request.headers)!;
  if(requestPublicOrigin(request)!==origin)throw new ApiError(404,'NOT_FOUND','Not found.');
  if(!['GET','POST'].includes(request.method))return new Response('Method not allowed',{status:405,headers:{...responseHeaders,Allow:'GET, POST'}});
  if(request.method==='POST'&&request.headers.get('origin')!==origin)throw new ApiError(403,'ORIGIN_FORBIDDEN','Choose a Platform role from the current Administration application.');
  const session=await sessionFromRequest(request);if(!session)throw new ApiError(401,'SIGN_IN_REQUIRED','Sign in to Administration.');
  const actor={userId:session.user.id,sessionId:session.session.id,publicHost:request.headers.get('host')??undefined,origin,selectedCookie:cookieValue(request.headers.get('cookie'),'erpx_assignment_platform'),audience:ssoAudienceForHost(request.headers.get('host'))??undefined};
  if(request.method==='GET'){
   const seed=await nativeProviderContextRead(actor),accountKey=new URL(request.url).searchParams.get('accountKey');if(accountKey!==null&&accountKey!==seed.accountKey)throw new ApiError(409,'PROVIDER_CONTEXT_CHANGED','Your account changed. Reload Administration.');return NextResponse.json({data:seed},{headers:responseHeaders});
  }
  if(request.headers.get('content-type')?.split(';')[0].trim().toLowerCase()!=='application/json')throw new ApiError(415,'JSON_REQUIRED','Submit a Platform selection as JSON.');
  const key=request.headers.get('Idempotency-Key');if(!key||!/^[A-Za-z0-9_.:-]{8,128}$/.test(key))throw new ApiError(422,'IDEMPOTENCY_KEY_REQUIRED','Use a captured request key for this selection.');
  const body=await request.text();if(new TextEncoder().encode(body).length>4096)throw new ApiError(413,'REQUEST_TOO_LARGE','This request is too large.');let raw:unknown;try{raw=JSON.parse(body);}catch{throw new ApiError(422,'INVALID_JSON','Submit a valid Platform selection.');}
  const parsed=selection.safeParse(raw);if(!parsed.success)throw new ApiError(422,'VALIDATION_FAILED','Choose the current assigned Platform role.');
  const seed=await nativeProviderContextSelect(actor,parsed.data,key),response=NextResponse.json({data:seed},{headers:responseHeaders});response.cookies.set('erpx_assignment_platform',seed.selectedId,{httpOnly:true,sameSite:'lax',secure:true,path:'/',maxAge:12*60*60,priority:'high'});return response;
 }catch(error){const response=errorResponse(error);for(const [key,value]of Object.entries(responseHeaders))response.headers.set(key,value);return response;}
}
