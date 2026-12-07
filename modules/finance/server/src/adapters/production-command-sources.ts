import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {Row} from '@erpx/commerce-server/public/commerce';
import {nativeFinanceReadAll,FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS} from './native-finance-read';
export function productionCommandSources(db:SqlDatabase){return {async accounts(companyId:string,companyId2:string){return nativeFinanceReadAll<Row>(FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS,[companyId,companyId2],db);}};}
