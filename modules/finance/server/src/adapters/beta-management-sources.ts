import {nativeFinanceReadFirst,FINANCE_RD_BETA_AI_USAGE_COUNT} from './native-finance-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
export function betaManagementFinanceSources(db:SqlDatabase){return {
 aiUsageSource:'SELECT company_id,month,input_tokens,output_tokens FROM finance_ai_usage',
 async requests(companyId:string,month:string){return nativeFinanceReadFirst<{count:number}>(FINANCE_RD_BETA_AI_USAGE_COUNT,[companyId,month],db);},
};}
