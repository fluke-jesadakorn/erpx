import {salesServiceProducts,createSalesServiceProduct,salesServiceProductSchema} from '@erpx/commerce-server/public/sales-service-products';
import {oasisDemoStagingEnabled} from "@erpx/platform-contracts/holding-hosts";
import {canonicalDestinationLinks} from "@erpx/work-projection-ui/lib/destination-links";
import {commerceEntrypointFacts} from "@erpx/commerce-server/public/entrypoint-facts";
import {commerceEntrypointFinanceFacts} from "@erpx/finance-server/public/commerce-entrypoint-facts";
import {changeOrderReservation} from '@erpx/commerce-server/public/commerce';
import { assertProductionModuleEnabled } from "@erpx/pms-server/public/feature-availability";
import { holdingResources } from "../../../../../../../../../runtime/server/src/public/runtime";
import { requestPublicOrigin } from "@erpx/manage-erpx-server/public/public-origin";
import { z } from "zod";
import { requireWorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError,errorResponse } from "@erpx/platform-runtime-server/public/http";
import {commerceOverview,saveOrder,invoiceFulfillment,settleInvoice,saveMaster,requestCommerceReturn,decideCommerceReturn,completeCommerceReturn,orderSchema,fulfillmentSchema,invoiceFromDeliverySchema,settlementSchema,returnRequestSchema,returnDecisionSchema,returnCompleteSchema} from '@erpx/commerce-server/public/commerce';
import {nativeCommerceOrderSave,nativeCommerceOrderFulfill,nativeCommerceGoodsReceipt,nativeCommerceSalesDelivery} from '@erpx/sales-ui/public/native-commerce-orders-page';
import {nativeSalesPricingCommand} from '@erpx/sales-ui/public/native-sales-pricing';
import {pricingWorkspace} from "@erpx/sales-server/public/sales-pricing";
import {nativeQueueDeliveryNotification,nativeRetryCustomerNotification,nativeUpdateCustomerNotificationSettings} from "@erpx/sales-ui/public/native-sales-notification-commands";
import {nativeSalesNotificationReconcile,salesNotificationReconciliationInput} from "@erpx/sales-ui/public/native-sales-notification-reconciliation";
import { inventoryReorderPolicyActionSchema, inventoryReorderPolicySchema, } from "@erpx/inventory-server/public/inventory-reorder-policies";
import {nativeReorderCommand} from "@erpx/inventory-ui/lib/native-inventory-command";
import {commercePostingSetup,initializeCommercePostingSetup,commercePostingSetupSchema} from "@erpx/commerce-server/public/posting-setup";
import {Agent,request as httpRequest} from 'node:http';
import {Readable} from 'node:stream';
import {salesGoodsPostingSetup,initializeSalesGoodsPostingSetup,salesGoodsPostingSetupSchema} from "@erpx/commerce-server/public/sales-goods-posting-setup";
type Context={params:Promise<{holdingSlug:string;path:string[]}>};
async function nativePricing(...args:Parameters<typeof nativeSalesPricingCommand>){const data=await nativeSalesPricingCommand(...args);if(data===undefined)throw new ApiError(503,'NATIVE_SALES_PRICING_UNAVAILABLE','The native Sales pricing service is unavailable.');return data;}
type PostingNativeTarget={origin:string;holdingSlug:string;holdingId:string};
type PostingNativeSettings={privateBaseUrl:string;timeoutMs:number;holdings:PostingNativeTarget[]};
const postingNativeClosed=(status:number,code:string,message:string)=>Response.json({error:{code,message}},{status,headers:{'Cache-Control':'private, no-store'}});
const postingNativeObject=(value:unknown):value is Record<string,unknown>=>!!value&&typeof value==='object'&&!Array.isArray(value);
function postingNativeSettings(raw:string):PostingNativeSettings|undefined{
  let value:unknown;try{value=JSON.parse(raw);}catch{return undefined;}
  if(!postingNativeObject(value))return undefined;
  const record=value as Record<string,unknown>;
  if(typeof record.privateBaseUrl!=='string'||typeof record.timeoutMs!=='number'||!Number.isSafeInteger(record.timeoutMs)||record.timeoutMs<250||record.timeoutMs>30000||!Array.isArray(record.holdings)||!record.holdings.length||record.holdings.length>64)return undefined;
  let base:URL;try{base=new URL(record.privateBaseUrl);}catch{return undefined;}
  const reserved=new Set([3000,3001,3100,3101,3103,5432,5433,5435,8080]);const port=Number(base.port);
  if(base.protocol!=='http:'||!['127.0.0.1','[::1]'].includes(base.hostname)||!base.port||reserved.has(port)||(port>=3200&&port<=3299)||base.username||base.password||base.origin!==record.privateBaseUrl)return undefined;
  const hosts=new Set<string>(),slugs=new Set<string>();
  for(const entry of record.holdings){
    if(!postingNativeObject(entry))return undefined;
    const holding=entry as Record<string,unknown>;
    if(typeof holding.origin!=='string'||typeof holding.holdingSlug!=='string'||typeof holding.holdingId!=='string'||!/^[a-z0-9_-]{1,128}$/.test(holding.holdingSlug)||!holding.holdingId||new TextEncoder().encode(holding.holdingId).length>200)return undefined;
    let origin:URL;try{origin=new URL(holding.origin);}catch{return undefined;}
    if(origin.protocol!=='https:'||origin.origin!==holding.origin||origin.username||origin.password||!origin.hostname.includes('.')||hosts.has(origin.host)||slugs.has(holding.holdingSlug))return undefined;
    hosts.add(origin.host);slugs.add(holding.holdingSlug);
  }
  return record as unknown as PostingNativeSettings;
}
/** Forward one posting-prerequisites view/create to the mounted native router.
 * An absent config returns undefined so the route fails closed with 503; no
 * TypeScript writer is selected. */
async function nativePostingPrerequisites(request:Request,holdingSlug:string,path:string,input?:unknown):Promise<Response|undefined>{
  const raw=process.env.ERPX_NATIVE_FINANCE_SETUP_CONFIG;
  if(raw===undefined)return undefined;
  const settings=postingNativeSettings(raw);
  if(!settings)return postingNativeClosed(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');
  const host=request.headers.get('host');
  const target=settings.holdings.find((holding)=>holding.holdingSlug===holdingSlug&&new URL(holding.origin).host===host);
  if(!target)return postingNativeClosed(404,'NOT_FOUND','Not found.');
  const origin=request.headers.get('origin');
  if(origin!==null&&origin!==target.origin)return postingNativeClosed(403,'ORIGIN_FORBIDDEN','Use the application origin.');
  const isPost=input!==undefined;
  const headers=new Headers({host:host!,accept:'application/json'});
  for(const name of ['cookie','origin','x-erpx-context-company','x-erpx-context-revision','x-erpx-context-assignment','x-erpx-context-assignment-version','x-erpx-workspace-branch','x-erpx-workspace-department']){
    const headerValue=request.headers.get(name);if(headerValue!==null)headers.set(name,headerValue);
  }
  const cookie=headers.get('cookie');
  if(cookie&&new TextEncoder().encode(cookie).length>8192)return postingNativeClosed(413,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');
  if(isPost){const key=request.headers.get('idempotency-key');if(key)headers.set('idempotency-key',key);headers.set('content-type','application/json');}
  const url=new URL(`/api/v1/holdings/${encodeURIComponent(holdingSlug)}/${path}`,settings.privateBaseUrl);
  const controller=new AbortController();const cancel=()=>controller.abort();
  request.signal.addEventListener('abort',cancel,{once:true});if(request.signal.aborted)controller.abort();
  const timer=setTimeout(cancel,settings.timeoutMs);
  try{
    const response=await new Promise<Response>((resolve,reject)=>{
      const agent=new Agent({keepAlive:false,maxSockets:1,maxTotalSockets:1,proxyEnv:{} as import('node:http').ProxyEnv});
      const outgoing=httpRequest(url,{method:isPost?'POST':'GET',agent,maxHeaderSize:8192,headers:Object.fromEntries(headers),signal:controller.signal},(incoming)=>{
        incoming.once('close',()=>agent.destroy());
        try{const replyHeaders=new Headers();for(let i=0;i<incoming.rawHeaders.length;i+=2)replyHeaders.append(incoming.rawHeaders[i]!,incoming.rawHeaders[i+1]!);resolve(new Response(Readable.toWeb(incoming) as unknown as ReadableStream<Uint8Array>,{status:incoming.statusCode??502,headers:replyHeaders}));}
        catch(error){incoming.destroy();agent.destroy();reject(error);}
      });
      outgoing.once('error',(error)=>{agent.destroy();reject(error);});
      outgoing.end(isPost?JSON.stringify(input):undefined);
    });
    if(response.status>=300&&response.status<400){void response.body?.cancel();return postingNativeClosed(502,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');}
    if(response.headers.get('content-type')?.split(';')[0]?.trim()!=='application/json'){void response.body?.cancel();return postingNativeClosed(502,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');}
    const reader=response.body!.getReader();const chunks:Uint8Array[]=[];let size=0;
    try{for(;;){const part=await reader.read();if(part.done)break;size+=part.value.length;if(size>2*1024*1024){await reader.cancel();return postingNativeClosed(502,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');}chunks.push(part.value);}}
    finally{reader.releaseLock();}
    const bytes=new Uint8Array(size);let offset=0;for(const chunk of chunks){bytes.set(chunk,offset);offset+=chunk.length;}
    let value:unknown;try{value=JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes));}catch{return postingNativeClosed(502,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');}
    if((response.status===200||response.status===201)&&postingNativeObject(value)&&postingNativeObject(value.data))return Response.json(value,{status:response.status,headers:{'Cache-Control':'private, no-store'}});
    const error=postingNativeObject(value)&&postingNativeObject(value.error)?value.error:undefined;
    if(response.status<400||response.status>599||!error||typeof error.code!=='string'||typeof error.message!=='string')return postingNativeClosed(502,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');
    return postingNativeClosed(response.status,error.code,error.message);
  }catch{
    return postingNativeClosed(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');
  }finally{clearTimeout(timer);request.signal.removeEventListener('abort',cancel);}
}
async function assertPilotCommercePath(actor:Awaited<ReturnType<typeof requireWorkContext>>,path:string[],input:unknown){
  if(path[0]==='sales-service-products'&&path.length!==1)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');
  if(path[0]==='posting-setup'&&!(path.length===1||path.length===2&&['charts','accounts','periods','rates'].includes(path[1])))throw new ApiError(404,'NOT_FOUND','Workflow action not found.');
  if(path[0]==='sales-posting-setup'&&!(path.length===2&&['charts','accounts','periods','rates','defaults'].includes(path[1])||path.length===4&&path[1]==='defaults'&&path[3]==='decide'))throw new ApiError(404,'NOT_FOUND','Workflow action not found.');
  if(path[0]==='sales-goods-posting-setup'&&path.length!==1)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');
  if(process.env.NODE_ENV!=='production')return;
  const db=(await holdingResources(actor.holdingId)).write;
  const root=path[0];
  if(root==='posting-setup')return assertProductionModuleEnabled(db,actor.companyId,'procurement');
  if(root==='sales-service-products'||root==='sales-posting-setup'||root==='sales-goods-posting-setup')return assertProductionModuleEnabled(db,actor.companyId,'sales');
  if(root==='reorder-policies')return assertProductionModuleEnabled(db,actor.companyId,'inventory');
  if(root==='products'||root==='warehouses')return assertProductionModuleEnabled(db,actor.companyId,'inventory');
  if(root==='pricing'||root==='customer-notifications')return assertProductionModuleEnabled(db,actor.companyId,'sales');
  if(root==='parties'){
    const existing=path[1]?await commerceEntrypointFinanceFacts(db).partyKind(path[1],actor.companyId):null;
    const kind=existing?.kind??(input as {kind?:string})?.kind;
    return assertProductionModuleEnabled(db,actor.companyId,kind==='supplier'?'procurement':'sales');
  }
  let kind:string|undefined;
  if(root==='orders'){
    kind=path[1]&&path.length>2?(await commerceEntrypointFacts(db).orderKind(path[1],actor.companyId))?.kind:(input as {kind?:string})?.kind;
  }else if(root==='fulfillments'){
    kind=(await commerceEntrypointFacts(db).fulfillmentKind(path[1],actor.companyId))?.kind;
  }else if(root==='invoices'){
    kind=(await commerceEntrypointFacts(db).invoiceKind(path[1],actor.companyId))?.kind;
  }else if(root==='returns'){
    kind=(await commerceEntrypointFacts(db).returnKind(path[1],actor.companyId))?.kind;
  }
  return assertProductionModuleEnabled(db,actor.companyId,kind==='purchase'?'procurement':'sales');
}
export async function GET(_request:Request,context:Context) {
  if(oasisDemoStagingEnabled(process.env))return errorResponse(new ApiError(404,'NOT_FOUND','Not found.'));
  try{const {holdingSlug,path}=await context.params;if(path[0]==='sales-service-products'){if(path.length!==1||new URL(_request.url).search)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');const actor=await requireWorkContext(holdingSlug);return Response.json({data:await salesServiceProducts(actor)},{headers:{'Cache-Control':'private, no-store'}});}if(path[0]==='sales-goods-posting-setup'){const actor=await requireWorkContext(holdingSlug);if(path.length!==1)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');return Response.json({data:await salesGoodsPostingSetup(actor)},{headers:{'Cache-Control':'private, no-store'}});}if(path[0]==='sales-posting-setup'){await requireWorkContext(holdingSlug);if(path.length!==1)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');const native=await nativePostingPrerequisites(_request,holdingSlug,'commerce/sales-posting-setup');if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales posting setup service is unavailable.');return native;}if(path[0]==='posting-setup'){
    const actor=await requireWorkContext(holdingSlug);if(path.length===2&&path[1]==='prerequisites'){const native=await nativePostingPrerequisites(_request,holdingSlug,'commerce/posting-setup/prerequisites');if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance posting prerequisites service is unavailable.');return native;}if(path.length!==1)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');
    return Response.json({data:await commercePostingSetup(actor)},{headers:{'Cache-Control':'private, no-store'}});
  }}catch(e){return errorResponse(e);}
  try{const {holdingSlug,path}=await context.params;const actor=await requireWorkContext(holdingSlug);if(path[0]==='orders'&&path[1])throw new ApiError(404,'NOT_FOUND','Workflow action not found.');return Response.json(canonicalDestinationLinks({data:path[0]==='pricing'?await pricingWorkspace(actor):await commerceOverview(actor)}),{headers:{"Cache-Control":"private, no-store"}});}catch(e){return errorResponse(e);}
}
export async function POST(request:Request,context:Context) {
  try{
    if(oasisDemoStagingEnabled(process.env))throw new ApiError(404,'NOT_FOUND','Not found.');
    const origin=request.headers.get("origin");if(origin&&origin!==requestPublicOrigin(request))throw new ApiError(403,"ORIGIN_FORBIDDEN","Use the application origin for this action.");
    const {holdingSlug,path:p}=await context.params;const actor=await requireWorkContext(holdingSlug);const key=request.headers.get("Idempotency-Key");if(!key)throw new ApiError(422,"COMMAND_KEY_REQUIRED","Idempotency-Key is required.");
    const input=await request.json();await assertPilotCommercePath(actor,p,input);let data;
    if(p[0]==='sales-service-products'&&p.length===1){if(new URL(request.url).search)throw new ApiError(404,'NOT_FOUND','Workflow action not found.');data=await createSalesServiceProduct(actor,salesServiceProductSchema.parse(input),key);}
    else if(p[0]==='posting-setup'&&p.length===1)data=await initializeCommercePostingSetup(actor,commercePostingSetupSchema.parse(input),key);
    else if(p[0]==='posting-setup'&&p.length===2&&p[1]==='charts'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/posting-setup/charts',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance supply chart-create service is unavailable.');return native;}
    else if(p[0]==='posting-setup'&&p.length===2&&p[1]==='accounts'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/posting-setup/accounts',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance supply account-create service is unavailable.');return native;}
    else if(p[0]==='posting-setup'&&p.length===2&&p[1]==='periods'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/posting-setup/periods',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance supply period-create service is unavailable.');return native;}
    else if(p[0]==='posting-setup'&&p.length===2&&p[1]==='rates'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/posting-setup/rates',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance supply rate-create service is unavailable.');return native;}
    else if(p[0]==='sales-goods-posting-setup'&&p.length===1)data=await initializeSalesGoodsPostingSetup(actor,salesGoodsPostingSetupSchema.parse(input),key);
    else if(p[0]==='sales-posting-setup'&&p.length===2&&p[1]==='charts'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/sales-posting-setup/charts',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales chart-create service is unavailable.');return native;}
    else if(p[0]==='sales-posting-setup'&&p.length===2&&p[1]==='accounts'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/sales-posting-setup/accounts',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales account-create service is unavailable.');return native;}
    else if(p[0]==='sales-posting-setup'&&p.length===2&&p[1]==='periods'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/sales-posting-setup/periods',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales period-create service is unavailable.');return native;}
    else if(p[0]==='sales-posting-setup'&&p.length===2&&p[1]==='rates'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/sales-posting-setup/rates',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales rate-create service is unavailable.');return native;}
    else if(p[0]==='sales-posting-setup'&&p.length===2&&p[1]==='defaults'){const native=await nativePostingPrerequisites(request,holdingSlug,'commerce/sales-posting-setup/defaults',input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales defaults-prepare service is unavailable.');return native;}
    else if(p[0]==='sales-posting-setup'&&p.length===4&&p[1]==='defaults'&&p[3]==='decide'){const native=await nativePostingPrerequisites(request,holdingSlug,`commerce/sales-posting-setup/defaults/${p[2]}/decide`,input);if(!native)throw new ApiError(503,'NATIVE_FINANCE_UNAVAILABLE','The native Finance sales defaults-decide service is unavailable.');return native;}
    else if(p[0]==='reorder-policies'&&p.length===1){const native=await nativeReorderCommand(request,holdingSlug,undefined,undefined,inventoryReorderPolicySchema.parse(input));if(!native)throw new ApiError(503,'NATIVE_INVENTORY_REORDER_UNAVAILABLE','The native reorder command is unavailable.');return native;}
    else if(p[0]==='reorder-policies'&&p.length===3&&["approve","reject","withdraw","retire"].includes(p[2])){const native=await nativeReorderCommand(request,holdingSlug,p[1],p[2],inventoryReorderPolicyActionSchema.parse({...input,action:p[2]}));if(!native)throw new ApiError(503,'NATIVE_INVENTORY_REORDER_UNAVAILABLE','The native reorder command is unavailable.');return native;}
    else if(p[0]==='pricing'&&p.length===1)data=await nativePricing(actor,'create',null,input,key,request.headers);
    else if(p[0]==='pricing'&&p.length===3&&p[2]==='edit')data=await nativePricing(actor,'update',p[1],input,key,request.headers);
    else if(p[0]==='pricing'&&p.length===2)data=await nativePricing(actor,'decide',p[1],input,key,request.headers);
    else if(p[0]==="orders"&&p.length<=2){
      const order=orderSchema.parse(input),id=p[1]??null;
      if(order.kind==="purchase") data=await saveOrder(actor,id,order,key,undefined,request.headers.get("cookie"));
      else {
        data=await nativeCommerceOrderSave(actor,id,{...order,kind:order.kind},key);
        if(!data)throw new ApiError(503,"NATIVE_COMMERCE_ORDER_UNAVAILABLE",order.kind==="quote"?"The native quotation service is unavailable.":"The native Commerce order service is unavailable.");
      }
    }
    else if(p[0]==="orders"&&p[2]==="reservations")data=await changeOrderReservation(actor,p[1],input,key);
    else if(p[0]==="orders"&&p[2]==="fulfill"){const f=fulfillmentSchema.parse(input);const lines=(line:any)=>line.allocations?.length?{allocations:line.allocations.map((a:any)=>({...(a.lotId?{lotId:a.lotId}:{}),...(a.lotCode?{lotCode:a.lotCode}:{}),...(a.serialNumber?{serialNumber:a.serialNumber}:{}),quantity:a.quantity,...(a.disposition?{disposition:a.disposition}:{}),...(a.quarantineReason?{quarantineReason:a.quarantineReason}:{}),...(a.quarantineDueDate?{quarantineDueDate:a.quarantineDueDate}:{})}))}:{};if(f.completionMode==="service"){const native={expectedVersion:f.expectedVersion,date:f.date,evidenceNote:f.evidenceNote,lines:f.lines.map(l=>({lineId:l.lineId,quantity:l.quantity}))};data=await nativeCommerceOrderFulfill(actor,p[1],native,key);if(!data)throw new ApiError(503,'NATIVE_COMMERCE_ORDER_UNAVAILABLE','The native Commerce service completion is unavailable.');}else{const deliveryLines=f.lines.map((l:any)=>({lineId:l.lineId,quantity:l.quantity,...lines(l)}));const purchaseLines=f.lines.map((l:any)=>({lineId:l.lineId,quantity:l.quantity,...(l.allocations.length?{allocations:l.allocations.map((a:any)=>({...(a.lotCode?{lotCode:a.lotCode}:{}),...(a.serialNumber?{serialNumber:a.serialNumber}:{}),quantity:a.quantity,...(a.manufacturedDate?{manufacturedDate:a.manufacturedDate}:{}),...(a.expiryDate?{expiryDate:a.expiryDate}:{}),...(a.disposition?{disposition:a.disposition}:{}),...(a.quarantineReason?{quarantineReason:a.quarantineReason}:{}),...(a.quarantineDueDate?{quarantineDueDate:a.quarantineDueDate}:{})}))}:{})}));const receipt=f.completionMode==="goods"?await nativeCommerceGoodsReceipt(actor,p[1],{expectedVersion:f.expectedVersion,date:f.date,lines:purchaseLines},key):undefined;data=receipt??await nativeCommerceSalesDelivery(actor,p[1],{completionMode:f.completionMode==="mixed"?"mixed":"goods",expectedVersion:f.expectedVersion,date:f.date,lines:deliveryLines},key);}}
    else if(p[0]==="fulfillments"&&p[2]==="invoice")data=await invoiceFulfillment(actor,p[1],invoiceFromDeliverySchema.parse(input),key);
    else if(p[0]==='fulfillments'&&p[2]==='notify')data=await nativeQueueDeliveryNotification(actor,p[1],input,key,request.headers);
    else if(p[0]==='customer-notifications'&&p[1]==='settings')data=await nativeUpdateCustomerNotificationSettings(actor,input,key,request.headers);
    else if(p[0]==='customer-notifications'&&p[2]==='reconcile')data=await nativeSalesNotificationReconcile(actor,p[1],salesNotificationReconciliationInput(input),key,request.headers);
    else if(p[0]==='customer-notifications'&&p[2]==='retry')data=await nativeRetryCustomerNotification(actor,p[1],input,key,request.headers);
    else if(p[0]==="invoices"&&p[2]==="settle")data=await settleInvoice(actor,p[1],settlementSchema.parse(input),key);
    else if(p[0]==="fulfillments"&&p[2]==="returns")data=await requestCommerceReturn(actor,p[1],returnRequestSchema.parse(input),key);
    else if(p[0]==="returns"&&p[2]==="approve")data=await decideCommerceReturn(actor,p[1],"approve",returnDecisionSchema.parse(input),key);
    else if(p[0]==="returns"&&p[2]==="reject")data=await decideCommerceReturn(actor,p[1],"reject",returnDecisionSchema.parse(input),key);
    else if(p[0]==="returns"&&p[2]==="complete")data=await completeCommerceReturn(actor,p[1],returnCompleteSchema.parse(input),key);
    else if(["products","parties","warehouses"].includes(p[0])&&p.length<=2)data=await saveMaster(actor,p[0] as "products"|"parties"|"warehouses",p[1]??null,input,key);
    else throw new ApiError(404,"NOT_FOUND","Workflow action not found.");
    return Response.json(canonicalDestinationLinks({data}),{headers:['posting-setup','sales-posting-setup','sales-goods-posting-setup','sales-service-products'].includes(p[0])?{'Cache-Control':'private, no-store'}:undefined});
  }catch(e){if(e instanceof z.ZodError)return errorResponse(new ApiError(422,"VALIDATION_FAILED",e.issues[0]?.message??"Invalid input."));if(e instanceof SyntaxError)return errorResponse(new ApiError(422,"INVALID_JSON","Use valid JSON."));return errorResponse(e);}
}
