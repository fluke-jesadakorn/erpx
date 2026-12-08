import {nativeFinanceReadAll,FINANCE_RD_OPEN_PERIOD_IDS} from './native-finance-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import {nativeFinanceGuard,nativeFinanceReadFirst,FINANCE_GUARD_COUNT_OPEN_PERIOD,FINANCE_RD_COUNT_FUNCTIONAL_CURRENCY,FINANCE_RD_COUNT_VARIANCE_CONFIG} from './native-finance-read';import type {CountRow} from '@erpx/inventory-server/public/count-contract';
export function inventoryCountSources(db:SqlDatabase){return {async functionalCurrency(companyId:string){return nativeFinanceReadFirst<{currency:string}>(FINANCE_RD_COUNT_FUNCTIONAL_CURRENCY,[companyId],db);},
async variancePostingConfig(companyId:string){return nativeFinanceReadFirst<CountRow>(FINANCE_RD_COUNT_VARIANCE_CONFIG,[companyId],db);},
async postingPeriods(companyId:string,count_date:string | number | null,count_date2:string | number | null){return nativeFinanceReadAll<CountRow>(FINANCE_RD_OPEN_PERIOD_IDS,[companyId,count_date,count_date2],db);},
guardOpenPeriod(key:string,value:"open-period",id:string | number | null){return nativeFinanceGuard(FINANCE_GUARD_COUNT_OPEN_PERIOD,key,value,[id]);}};}
