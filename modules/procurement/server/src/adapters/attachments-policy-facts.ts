import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeProcurementReadFirst,PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR} from './native-procurement-read';
type Descriptor={targetId:string;companyId:string;targetType:string;};
type OwnerRow={company_id:string;branch_id:string|null;department_id:string|null;version:number;};
export function policyProcurementFacts(db:SqlDatabase){return {readDescriptor:(facts:Descriptor)=>{
 if(facts.targetType!=="procurement_rfq")return Promise.resolve(null);
 return nativeProcurementReadFirst<OwnerRow>(PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,[facts.targetId,facts.companyId],db);
}};}
