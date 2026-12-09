import 'server-only';
import {portalContext} from '@erpx/legal-server/adapters/legal/portal';
import {legalPortalPurchasePredicate} from '@erpx/legal-server/adapters/portal-purchases';
import {scheduledFeaturePredicate} from "@erpx/pms-server/public/feature-availability";
import {engineeringVerificationPredicate,engineeringVerificationContext} from "@erpx/platform-administration-server/public/engineering-verification";
import {nativeLegalReadFirst,LEGAL_RD_ENROLLMENT_CONTINUATION_OPEN,LEGAL_RD_ENROLLMENT_CONTINUATION_ENF,LEGAL_RD_ENROLLMENT_CONTINUATION_PROD,LEGAL_RD_ENROLLMENT_CONTINUATION_ENG} from './native-legal-read';
import {ApiError,errorResponse} from '@erpx/platform-runtime-server/public/http';
import {configuredProductOrigin,configuredProductHandoff,productHostForHost} from '@erpx/platform-runtime-ui/lib/product-hosts';
import {legalEnrollmentReturnPath,publicSurfaceLaunchPath} from '@erpx/identity-access-server/public/rules/public-surface-entry';
/** Rechecks the actual verified central account against the retained original
 * share. This navigation neither accepts an invitation nor records consent. */
export async function legalEnrollmentContinuation(holdingSlug:string,shareId:string){
 const {write,actor}=await portalContext(holdingSlug);
 const purchase=await legalPortalPurchasePredicate('i');
 const scheduled=scheduledFeaturePredicate('i.company_id','legal');
 const engContext=engineeringVerificationContext();
 let kind:string|null=null;let extra:(string|number|null)[]=[];
 if(purchase==='TRUE')kind=LEGAL_RD_ENROLLMENT_CONTINUATION_OPEN;
 else if(scheduled==='TRUE')kind=LEGAL_RD_ENROLLMENT_CONTINUATION_ENF;
 else if(process.env.NODE_ENV==='production'&&engineeringVerificationPredicate('engineering_subject.company_id')==='FALSE'&&scheduled.startsWith('EXISTS(')&&scheduled.includes("FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal'")&&purchase.endsWith(`${scheduled})`))kind=LEGAL_RD_ENROLLMENT_CONTINUATION_PROD;
 else if(engContext&&scheduled.includes('engineering_verification_contexts')&&purchase.endsWith(`${scheduled})`)){kind=LEGAL_RD_ENROLLMENT_CONTINUATION_ENG;extra=['enf',scheduled];}
 if(!kind)throw new ApiError(500,'NATIVE_LEGAL_READ_PLAN_INVALID','The native Legal read plan was invalid.');
 const source=await nativeLegalReadFirst<{id:string}>(kind,[shareId,actor.email,actor.userId,...extra],write);
 if(!source)throw new ApiError(404,'LEGAL_SHARE_UNAVAILABLE','This share expired or is unavailable.');
 return `/legal-portal/${encodeURIComponent(holdingSlug)}?`+new URLSearchParams({share:source.id});
}
const headers={'Cache-Control':'private, no-store','Referrer-Policy':'no-referrer','X-Content-Type-Options':'nosniff'};
export async function legalEnrollmentContinueRequest(request:Request){
 const origin=configuredProductOrigin('account'),url=new URL(request.url);
 if(!origin||productHostForHost(request.headers.get('host'))!=='account'||url.origin!==origin||request.headers.get('host')!==url.host||url.pathname!=='/legal-portal/continue')return new Response('Not found',{status:404,headers});
 if(request.method!=='GET')return new Response('Method not allowed',{status:405,headers:{...headers,Allow:'GET'}});
 const continuation=legalEnrollmentReturnPath(url.pathname+url.search),holding=url.searchParams.get('holding'),share=url.searchParams.get('share');if(!continuation||!holding||!share)return new Response('Invalid invitation return',{status:422,headers});
 try{
  const target=await legalEnrollmentContinuation(holding,share),next=publicSurfaceLaunchPath(target),destination=next&&configuredProductHandoff('legal-portal',next);
  if(!destination)return new Response('Not found',{status:404,headers});
  return new Response(null,{status:303,headers:{...headers,Location:destination}});
 }catch(error){
  if(error instanceof Error&&error.message==='UNAUTHENTICATED'||error instanceof ApiError&&error.status===401){const login=new URL('/login',origin);login.searchParams.set('next',continuation);return new Response(null,{status:303,headers:{...headers,Location:login.href}});}
  const response=errorResponse(error);for(const [key,value] of Object.entries(headers))response.headers.set(key,value);return response;
 }
}
