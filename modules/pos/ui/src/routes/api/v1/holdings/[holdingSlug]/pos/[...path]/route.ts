import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import { adminCompanyHandoff } from "@erpx/platform-runtime-ui/lib/application-origins";
import { z } from 'zod';
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import { ApiError, errorResponse } from "@erpx/platform-runtime-server/public/http";
import { holdingResources } from "../../../../../../../../../../../platform/runtime/server/src/public/runtime";
import { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import {posCommand} from '@erpx/pos-server/public/pos-core';
import {requirePosPurchased} from '@erpx/pos-server/public/purchase-boundary';
import {nativePosStripeWebhook,NATIVE_POS_COMMANDS,NATIVE_POS_DAY_COMMANDS,nativePosCashActor,nativePosCashAvailable,nativePosCommandScope,nativePosDayCommandScope,nativePosWorkflowOperation,nativePosCashConfiguration,createNativePosCashClient,nativePosCashFailure} from '@erpx/pos-ui/adapters/server/native-pos-cash';
import {finishPosOAuth,oauthUrl} from '@erpx/pos-server/public/pos-stripe';
import {nativePosDayReport} from '@erpx/pos-ui/public/native-pos-workspace';
import { posProductImage,uploadPosProductImage } from "@erpx/pos-server/public/pos-images";
type Context={params:Promise<{holdingSlug:string;path:string[]}>};
export async function POST(request:Request,{params}:Context){
 try{
  const providerPath=await params;
  if(providerPath.path.join('/')==='stripe/webhook'){
   const reader=request.body?.getReader(),chunks:Uint8Array[]=[];let size=0;
   if(!reader)throw new ApiError(403,'POS_STRIPE_SIGNATURE_INVALID','The Stripe webhook could not be authenticated.');
   for(;;){const part=await reader.read();if(part.done)break;size+=part.value.length;if(size>256*1024){await reader.cancel();throw new ApiError(413,'PAYLOAD_TOO_LARGE','Payload too large.');}chunks.push(part.value);}
   const bytes=new Uint8Array(size);let offset=0;for(const chunk of chunks){bytes.set(chunk,offset);offset+=chunk.length;}
   let raw:string;try{raw=new TextDecoder('utf-8',{fatal:true}).decode(bytes);}catch{throw new ApiError(403,'POS_STRIPE_SIGNATURE_INVALID','The Stripe webhook could not be authenticated.');}
   try{return await nativePosStripeWebhook(request.headers,providerPath.holdingSlug,raw,request.signal);}
   catch(error){const failure=nativePosCashFailure(error);if(failure)throw new ApiError(failure.status,failure.code,failure.message);throw error;}
  }
  if(request.headers.get('origin')!==requestPublicOrigin(request))throw new ApiError(403,'ORIGIN_FORBIDDEN','Use the application origin.');
  const {holdingSlug,path}=await params,actor=await requireWorkContext(holdingSlug),key=request.headers.get('Idempotency-Key');if(!key)throw new ApiError(422,'COMMAND_KEY_REQUIRED','Idempotency-Key is required.');
  if(path.length!==2)throw new ApiError(404,'NOT_FOUND','Unknown POS action.');
  if(path.join('/')==='images/upload')return Response.json(canonicalDestinationLinks({data:await uploadPosProductImage(request,actor)}),{headers:{'Cache-Control':'private, no-store'}});
  const operation=path.join(".");
  if(actor.holdingId==='h004'&&operation==='connection.oauth')throw new ApiError(503,'POS_NATIVE_PROVIDER_REQUIRED','Use native sandbox setup from POS settings.');
  const raw=await request.text(),db=(await holdingResources(actor.holdingId)).write as PostgresDatabase;
  if((NATIVE_POS_COMMANDS.has(operation)||NATIVE_POS_DAY_COMMANDS.has(operation)||operation==='cash.create')&&!nativePosCashAvailable())
   throw new ApiError(503,'NATIVE_POS_COMMAND_REQUIRED','This POS operation requires the native owner service.');
  if(NATIVE_POS_DAY_COMMANDS.has(operation)){
   try{
    const dayScope=nativePosDayCommandScope(operation)!;
    await requirePosPurchased(db,actor,dayScope.capability,dayScope.purpose);
    const native=createNativePosCashClient(nativePosCashConfiguration(process.env.ERPX_NATIVE_POS_CASH_CONFIG!));
    const data=await native.day(request.headers,nativePosCashActor(actor),operation,key,raw);
    return Response.json(canonicalDestinationLinks({data}),{headers:{'Cache-Control':'private, no-store'}});
   }catch(error){
    const failure=nativePosCashFailure(error);
    if(failure)throw new ApiError(failure.status,failure.code,failure.message);
    throw error;
   }
  }
  if(operation==='cash.create'){
   try{
    // Retained package preflight; the composition backend must repeat this
    // purchase admission inside the native owner transaction.
    await requirePosPurchased(db,actor,'pos.shifts','settle-existing');
    const native=createNativePosCashClient(nativePosCashConfiguration(process.env.ERPX_NATIVE_POS_CASH_CONFIG!));
    const data=await native.cash(request.headers,nativePosCashActor(actor),key,raw);
    return Response.json(canonicalDestinationLinks({data}),{headers:{'Cache-Control':'private, no-store'}});
   }catch(error){
    const failure=nativePosCashFailure(error);
    if(failure)throw new ApiError(failure.status,failure.code,failure.message);
    throw error;
   }
  }
  const nativeScope=nativePosCommandScope(operation);
  if(nativePosCashAvailable()&&!nativeScope&&nativePosWorkflowOperation(operation))
   throw new ApiError(503,'NATIVE_POS_COMMAND_UNAVAILABLE','This POS operation has no native port yet. Use an unconfigured retained environment or mount the owner port.');
  if(nativeScope){
   try{
    // Retained package preflight; the composition backend must repeat every
    // purchase scope and current authority check inside the native owner unit.
    await requirePosPurchased(db,actor,nativeScope.capability,nativeScope.purpose);
    const native=createNativePosCashClient(nativePosCashConfiguration(process.env.ERPX_NATIVE_POS_CASH_CONFIG!));
    const data=await native.command(request.headers,nativePosCashActor(actor),operation,key,raw);
    return Response.json(canonicalDestinationLinks({data}),{headers:{'Cache-Control':'private, no-store'}});
   }catch(error){
    const failure=nativePosCashFailure(error);
    if(failure)throw new ApiError(failure.status,failure.code,failure.message);
    throw error;
   }
  }
  const input=JSON.parse(raw);
  const data=await posCommand(db,actor,operation,input,key);
  if(operation==='connection.oauth')data.url=oauthUrl(String(data.id),holdingSlug,Boolean(data.livemode));
  return Response.json(canonicalDestinationLinks({data}),{headers:{'Cache-Control':'private, no-store'}});
 }catch(error){if(error instanceof z.ZodError)return errorResponse(new ApiError(422,'VALIDATION_FAILED',error.issues[0]?.message??'Invalid input.'));if(error instanceof SyntaxError)return errorResponse(new ApiError(422,'INVALID_JSON','Invalid JSON.'));return errorResponse(error);}
}
export async function GET(request:Request,{params}:Context){
 try{
  const {holdingSlug,path}=await params;
  if(path.join('/')==='checkout/return'){
   // Presentation only. No query string, callback flag or customer identity
   // establishes payment; the cashier polls the actual native provider source.
   return new Response('<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Payment update</title><body><main><h1>Payment update</h1><p>You can return to your cashier. They will confirm the payment with Stripe and give you a receipt.</p><p>If you cancelled checkout, tell your cashier before trying another payment.</p></main></body></html>',{headers:{'Content-Type':'text/html; charset=utf-8','Cache-Control':'no-store','Content-Security-Policy':"default-src 'none'; frame-ancestors 'none'; base-uri 'none'",'X-Content-Type-Options':'nosniff'}});
  }
  if(path[0]==='images'&&path.length===2)return posProductImage(await requireWorkContext(holdingSlug),path[1],new URL(request.url).searchParams.get('original')==='1');
  if(path.join('/')==='day/report'){
   const actor=await requireWorkContext(holdingSlug),url=new URL(request.url);
   const query=new URLSearchParams({branch:z.string().min(1).parse(actor.branchId??url.searchParams.get('branch')),date:z.iso.date().parse(url.searchParams.get('date'))});
   const data=await nativePosDayReport(actor,request.headers,query,request.signal);
   return Response.json(canonicalDestinationLinks({data}),{headers:{'Cache-Control':'private, no-store'}});
  }
  if(path.join('/')!=='connect/callback')throw new ApiError(404,'NOT_FOUND','Not found.');
  const actor=await requireWorkContext(holdingSlug),url=new URL(request.url);
  if(actor.holdingId==='h004')throw new ApiError(503,'POS_NATIVE_PROVIDER_REQUIRED','Use native sandbox setup from POS settings.');
  if(url.searchParams.has('error'))throw new ApiError(422,'STRIPE_CONNECT_CANCELLED','Connection was cancelled. Start again from POS settings.');
  await finishPosOAuth(actor,z.string().uuid().parse(url.searchParams.get('state')),z.string().min(1).parse(url.searchParams.get('code')));
  return Response.redirect(adminCompanyHandoff(actor.companyId, `/holdings/${holdingSlug}/settings/stripe`,requestPublicOrigin(request)),303);
 }catch(error){return errorResponse(error);}
}
