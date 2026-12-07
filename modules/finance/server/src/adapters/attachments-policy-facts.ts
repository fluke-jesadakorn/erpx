import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFinanceReadFirst,FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR} from './native-finance-read';
export function policyFinanceFacts(db:SqlDatabase){return {readDescriptor:(facts:{targetId:string;companyId:string;targetType:string;})=>{if(facts.targetType!=="supplier_bill")return Promise.resolve(null);return nativeFinanceReadFirst<{ company_id: string; branch_id: string | null; department_id: string | null; version: number; }>(FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR,[facts.targetId,facts.companyId],db);}};}
