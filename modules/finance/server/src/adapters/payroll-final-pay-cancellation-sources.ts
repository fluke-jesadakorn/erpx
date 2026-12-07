import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceReadFirst,FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY} from './native-finance-read';
import {nativeFinanceLockEffect,FINANCE_LOCK_PAYROLL_FINAL_PAY_JOURNALS_SHARE} from './native-finance-lock';
/** Fixed native lineage only, never a grant to read arbitrary Finance rows. */
export const payrollFinalPayCancellationJournalSources='SELECT id,company_id,source_type,source_id FROM finance_journals';
export function payrollFinalPayCancellationFinanceSourceLocks(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_PAYROLL_FINAL_PAY_JOURNALS_SHARE,[],database)];}
export async function payrollFinalPayCancellationMoneyImage(database:SqlDatabase,companyId:string,runId:string){
 const row=await nativeFinanceReadFirst<{present:boolean;image:string}>(FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY,[companyId,runId],database);
 if(!row)throw Error('PAYROLL_FINAL_PAY_CANCELLATION_MONEY_SOURCE_REQUIRED');return {hasMoneyEffects:row.present,image:row.image};
}
