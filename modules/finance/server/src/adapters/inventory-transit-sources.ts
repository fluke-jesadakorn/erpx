import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {TransferRow as Row} from '@erpx/inventory-server/public/transfer-contract';

export function inventoryTransitSources(db:SqlDatabase){
  return {
    postingPeriods(companyId:string){
      return db.prepare("SELECT id,name FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date").bind(companyId).all<Row>();
    },
    lossAccounts(companyId:string,chartId:string | number | null){
      return db.prepare("SELECT id,code,name FROM finance_accounts WHERE company_id=? AND chart_id=? AND category='expense' AND status='active' ORDER BY code").bind(companyId,chartId).all<Row>();
    },
  };
}
