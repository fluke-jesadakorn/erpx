import {FINANCE_RD_TRANSIT_LOSS_ACCOUNTS,FINANCE_RD_TRANSIT_OPEN_PERIODS,nativeFinanceReadAll} from './native-finance-read';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {TransferRow as Row} from '@erpx/inventory-server/public/transfer-contract';

export function inventoryTransitSources(db:SqlDatabase){
  return {
    postingPeriods(companyId:string){
      return nativeFinanceReadAll<Row>(FINANCE_RD_TRANSIT_OPEN_PERIODS, [companyId], db);
    },
    lossAccounts(companyId:string,chartId:string | number | null){
      return nativeFinanceReadAll<Row>(FINANCE_RD_TRANSIT_LOSS_ACCOUNTS, [companyId,chartId], db);
    },
  };
}
