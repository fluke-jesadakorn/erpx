import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {inventoryCountSources} from '@erpx/finance-server/adapters/inventory-counts-sources';
import {nativeFinanceLockEffect,nativeFinanceReadScalarFirst,FINANCE_RD_INITIAL_STOCK_COUNT_IMAGE} from './native-finance-read';
import {FINANCE_LOCK_CHARTS_SETTINGS_SHARE,FINANCE_LOCK_INVENTORY_JOURNALS_EFFECTS_SRE} from './native-finance-lock';
/** Same original Count posting configuration and exactly-one open period rule.
 * No accounts, period or quote is created by this source reader. */
export async function initialPhysicalStockCountFinanceSource(database:SqlDatabase,companyId:string,date:string){
 const owner=inventoryCountSources(database),config=await owner.variancePostingConfig(companyId),periods=await owner.postingPeriods(companyId,date,date);
 if(!config)return {config:null,period:periods.results.length===1?periods.results[0]:null,image:JSON.stringify([null,periods.results])};
 const rows=await nativeFinanceReadScalarFirst<string>(FINANCE_RD_INITIAL_STOCK_COUNT_IMAGE,[date,date,config.inventory_account_id,config.variance_account_id,config.chart_id,companyId],database,'image');
 return {config:rows?config:null,period:periods.results.length===1?periods.results[0]:null,image:rows??JSON.stringify([null,periods.results])};
}
export function initialPhysicalStockCountFinanceLeases(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_CHARTS_SETTINGS_SHARE,[],database),nativeFinanceLockEffect(FINANCE_LOCK_INVENTORY_JOURNALS_EFFECTS_SRE,[],database)];}
