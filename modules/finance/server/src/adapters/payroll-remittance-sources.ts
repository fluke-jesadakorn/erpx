import {FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH,FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT,FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION,FINANCE_RD_PAYROLL_REMITTANCE_CREDITS,nativeFinanceGuard,nativeFinanceReadAll,nativeFinanceReadFirst} from './native-finance-read';
import {financeOwnedSnapshotSources as peoplepayrollSnapshotSources} from "@erpx/people-payroll-server/public/finance-owned-snapshot-sources";
import { OPEN_PERIOD_IDS_SQL } from './finance-read-tail-r16-sql';
import { financePayrollRemittance } from '@erpx/collaboration-server/public/native/native-finance-payroll-remittance';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import {assertion} from "@erpx/workflow-server/public/command-assertions";import type {PostedRun} from '@erpx/people-payroll-server/public/payroll-remittance-contract';export function payrollRemittanceSources(database:SqlDatabase){return {postedRun(runId:string,companyId:string){return database.prepare(`SELECT r.id,r.version,r.currency,r.period_end,j.chart_id,p.journal_id
    ${peoplepayrollSnapshotSources().payroll_remittance_sources_hr_payroll_runs_r_from} ${peoplepayrollSnapshotSources().payroll_remittance_sources_hr_payroll_postings_p_join} ON p.run_id=r.id
    JOIN finance_journals j ON j.id=p.journal_id AND j.status='posted'
    WHERE r.id=? AND r.company_id=? AND r.status='posted'`).bind(runId,companyId).first<PostedRun>();},
credits(journal_id:string,value:string){return nativeFinanceReadAll<{account_id:string;amount_minor:number}>(FINANCE_RD_PAYROLL_REMITTANCE_CREDITS, [journal_id,value], database);},
bankTransaction(bankTransactionId:string,companyId:string){return nativeFinanceReadFirst<{
    id:string;version:number;transaction_date:string;external_id:string;amount_minor:number;currency:string;match_status:string;bank_account:string;
  }>(FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION, [bankTransactionId,companyId], database);},
bankAccount(bankAccountId:string,companyId:string,chart_id:string,currency:string){return nativeFinanceReadFirst<Record<string, unknown>>(FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT, [bankAccountId,companyId,chart_id,currency], database);},
periods(companyId:string,transaction_date:string,transaction_date2:string){return database.prepare(OPEN_PERIOD_IDS_SQL).bind(companyId,transaction_date,transaction_date2).all<{id:string}>();},
guard9(key:string,value:"liability-balance",journal_id:string,value2:string,amountMinor:number,runId:string,kind:"withholding_tax" | "social_security"){return assertion(database,key,value,`(SELECT COALESCE(SUM(credit_minor-debit_minor),0) FROM finance_journal_lines WHERE journal_id=? AND description=?)
      >= ? + (SELECT COALESCE(SUM(amount_minor),0) ${peoplepayrollSnapshotSources().payroll_remittance_sources_hr_payroll_statutory_remittances_from} WHERE run_id=? AND kind=?)`,
      [journal_id,value2,amountMinor,runId,kind]);},
guard10(key:string,value:"bank-match",bankTransactionId:string,companyId:string,bankVersion:number,value2:number,currency:string,bankReference:string,period_end:string,bankAccountId:string){return nativeFinanceGuard(FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH, key, value, [bankTransactionId,companyId,bankVersion,value2,currency,bankReference,period_end,bankAccountId]);},
matchBank(remittanceId:string,bankTransactionId:string,bankVersion:number,companyId:string){return financePayrollRemittance(database,companyId).matchBank({remittanceId,bankTransactionId,bankVersion});}};}
