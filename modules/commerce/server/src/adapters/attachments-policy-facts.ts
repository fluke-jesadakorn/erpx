import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import { nativeCommerceReadFirst, RD_POLICY_COMMERCE_ORDER, RD_POLICY_COMMERCE_ORDER_DELIVERY, RD_POLICY_COMMERCE_RETURN, RD_POLICY_FULFILLMENT, RD_POLICY_PRODUCT, RD_POLICY_PURCHASE_ORDER, RD_POLICY_PURCHASE_ORDER_DESCRIPTOR, RD_POLICY_PURCHASE_RECEIPT, RD_POLICY_SALES_DELIVERY } from './native-commerce-read';
type Descriptor={company_id:string;branch_id:string|null;department_id:string|null;version:number};
/** Closed descriptor kinds; unknown targets fail closed before any SQL. */
export function policyCommerceFacts(db:SqlDatabase){return {readDescriptor:(facts:{targetId:string;companyId:string;targetType:string;}):Promise<Descriptor|null>=>{
 switch(facts.targetType){
  case "purchase_order":return nativeCommerceReadFirst<Descriptor>(RD_POLICY_PURCHASE_ORDER_DESCRIPTOR,[facts.targetId,facts.companyId],db);
  case "product":return nativeCommerceReadFirst<Descriptor>(RD_POLICY_PRODUCT,[facts.targetId,facts.companyId],db);
  case "commerce_order":return nativeCommerceReadFirst<Descriptor>(RD_POLICY_COMMERCE_ORDER,[facts.targetId,facts.companyId],db);
  case "commerce_order_delivery":return nativeCommerceReadFirst<Descriptor>(RD_POLICY_COMMERCE_ORDER_DELIVERY,[facts.targetId,facts.companyId],db);
  case "commerce_return":return nativeCommerceReadFirst<Descriptor>(RD_POLICY_COMMERCE_RETURN,[facts.targetId,facts.companyId],db);
  default:return Promise.resolve(null);
 }
},readSalesDelivery:(facts:{targetId:string;companyId:string;})=>{return nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(RD_POLICY_SALES_DELIVERY,[facts.targetId,facts.companyId],db);},readPurchaseReceipt:(facts:{targetId:string;companyId:string;})=>{return nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(RD_POLICY_PURCHASE_RECEIPT,[facts.targetId,facts.companyId],db);},readFulfillment:(facts:{targetId:string;companyId:string;})=>{return nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: null; kind: string; version: number; }>(RD_POLICY_FULFILLMENT,[facts.targetId,facts.companyId],db);},readPurchaseOrder:(facts:{targetId:string;companyId:string;})=>{return nativeCommerceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(RD_POLICY_PURCHASE_ORDER,[facts.targetId,facts.companyId],db);},readProduct:(facts:{targetId:string;companyId:string;})=>{return nativeCommerceReadFirst<{ company_id: string; branch_id: null; department_id: null; version: number; }>(RD_POLICY_PRODUCT,[facts.targetId,facts.companyId],db);}};}
