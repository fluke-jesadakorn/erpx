import 'server-only';
import {z} from 'zod';
import { createCustomerTimeline } from '@erpx/customer-360-server/application/timeline';
import type { CustomerActivityItem } from '@erpx/customer-360-server/domain/timeline';
export type { CustomerTimelineItem, CustomerActivityItem } from '@erpx/customer-360-server/domain/timeline';
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {requirePermission} from "@erpx/identity-access-server/public/iam-permissions";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import { timelineScope, timelineSupportVisible, timelinePurchasedSupport } from "./customer-read-sources";
import { RD_TIMELINE_DIRECTORY, RD_TIMELINE_EVENTS, RD_TIMELINE_VISIBLE_CUSTOMER, nativeC360ReadStatement } from "./native-customer-360-read";
import {executeNativeAll,executeNativeFirst} from "@erpx/platform-runtime-server/public/native-plan";
/** r20/r21 directory/visible-customer/events native kinds come from native-customer-360-read. */
/** r21 events-page native kinds; index = legal_requester*16+service*8+finance*4+legal*2+supportVisible. */
const cursorSchema=z.object({at:z.number().int().nonnegative(),id:z.string().min(1).max(250)});
const querySchema=z.object({cursor:z.string().max(1000).optional(),limit:z.coerce.number().int().min(1).max(100).default(30)});
/** Bind values for the native timeline-events kinds. Rust owns the statement
 * text (byte-identical census in native_360_read_sql.rs); bind order is
 * unchanged: scope args, company, then support bindings when visible. */
async function timelineEventValues(a:WorkContext,purchasedSupport:boolean){
 const s=timelineScope(a),supportVisible=timelineSupportVisible(a,purchasedSupport),supportPolicy=s.supportPolicy;
 return [...s.args,a.companyId,...(supportVisible?supportPolicy.bindings:[])];
}
export async function customerDirectory(a:WorkContext){requirePermission(a,'commerce.read');const {write}=await holdingResources(a.holdingId),s=timelineScope(a);return (await executeNativeAll<{id:string;name:string;code:string}>(write,await nativeC360ReadStatement(RD_TIMELINE_DIRECTORY[(s.legalRequester?8:0)+(s.serviceVisible?4:0)+(s.financeVisible?2:0)+(s.legalVisible?1:0)],[...s.args,a.companyId]))).results;}
export async function customerTimeline(a:WorkContext,customerId:string,raw:unknown={}){
 let supportVisible=false;
 return createCustomerTimeline({
  requireRead:()=>requirePermission(a,'commerce.read'),parseQuery:raw=>querySchema.parse(raw),
  decodeCursor:value=>cursorSchema.parse(JSON.parse(Buffer.from(value,'base64url').toString('utf8'))),
  encodeCursor:value=>Buffer.from(JSON.stringify(value)).toString('base64url'),error:(status,code,message)=>new ApiError(status,code,message),
  coverage:()=>{const s=timelineScope(a);return ['Sales quotations/orders','Fulfillments and customer returns','Internal contact history','Customer follow-up history','Qualified CRM lead/opportunity history','CRM follow-up activities',...(supportVisible?['Support case history']:[]),...(s.serviceVisible?['Field Service agreements and visits']:[]),...(s.financeVisible?['Finance invoice status']:[]),...(s.legalVisible?['Legal records linked to orders']:[])];},
  repository:async()=>{
   const {write}=await holdingResources(a.holdingId),s=timelineScope(a);
   supportVisible=timelineSupportVisible(a,await timelinePurchasedSupport(a,write));
   return {visibleCustomer:async customerId=>executeNativeFirst<{id:string;name:string;code:string}>(write,await nativeC360ReadStatement(RD_TIMELINE_VISIBLE_CUSTOMER[(s.legalRequester?8:0)+(s.serviceVisible?4:0)+(s.financeVisible?2:0)+(s.legalVisible?1:0)],[...s.args,customerId,a.companyId])),events:async(customerId,cursor,limit)=>{const values=await timelineEventValues(a,supportVisible);return (await executeNativeAll<CustomerActivityItem>(write,await nativeC360ReadStatement(RD_TIMELINE_EVENTS[(s.legalRequester?16:0)+(s.serviceVisible?8:0)+(s.financeVisible?4:0)+(s.legalVisible?2:0)+(supportVisible?1:0)],[...values,customerId,cursor?.at??null,cursor?.at??null,cursor?.at??null,cursor?.id??null,limit]))).results;}};
  },
 })(customerId,raw);
}
