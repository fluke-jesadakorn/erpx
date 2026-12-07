import { payrollPostPeriodSql } from './finance-read-tail-r42-sql';
import { OPEN_PERIOD_GUARD_SQL, OPEN_PERIOD_IDS_SQL } from './finance-read-tail-r16-sql';
import { ACTIVE_CHART_BASE_CURRENCY_BY_ID_SQL } from './finance-read-tail-r32-sql';
import { OPEN_PERIOD_LIST_SQL } from './finance-read-tail-r15-sql';
import { financePayrollOwner } from '@erpx/collaboration-server/public/native/native-finance-payroll-owner';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceReadAll,nativeFinanceReadFirst,nativeFinanceGuard,FINANCE_RD_BOOK_ACTIVE_CHARTS,FINANCE_RD_PAYROLL_PAYMENT_BATCH_INVOICE,FINANCE_RD_PAYROLL_PAYABLES,FINANCE_RD_PAYROLL_PAYMENT_BATCH_TRANSACTION,FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION,FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION,FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS,FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS,FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS,FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT,FINANCE_RD_PAYROLL_BATCH_POSTING,FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT} from './native-finance-read';
export function payrollFinanceFacts(database: SqlDatabase) {
    return { readPayrollPostingOptionsChartsperiodsmappingsgroups(companyId: string) { return nativeFinanceReadAll<Record<string, unknown>>(FINANCE_RD_BOOK_ACTIVE_CHARTS,[companyId],database); },
        readPayrollPostingOptionsChartsperiodsmappingsgroups2(companyId: string) { return database.prepare(OPEN_PERIOD_LIST_SQL).bind(companyId).all(); },
        readPayrollPostingOptionsAccounts(companyId: string, chartIds: string[]) { return nativeFinanceReadAll<Record<string, unknown>>(FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS,[companyId,JSON.stringify(chartIds)],database); },
        readResolvePayrollPostPeriods(companyId: string, dateHint: string, dateHint2: string) {
            return database.prepare(payrollPostPeriodSql(' AND start_date<=? AND end_date>=? ORDER BY start_date')).bind(companyId, dateHint, dateHint2).all<{
                id: string;
                start_date: string;
            }>();
        },
        readResolvePayrollPostNext(companyId: string, period_end: string) {
            return database.prepare(payrollPostPeriodSql(' AND start_date>? ORDER BY start_date LIMIT 1')).bind(companyId, period_end).all<{
                id: string;
                start_date: string;
            }>();
        },
        readResolvePayrollPostEffect(companyId: string, entryDate: string, entryDate2: string) {
            return database.prepare(payrollPostPeriodSql(' AND start_date<=? AND end_date>=?')).bind(companyId, entryDate, entryDate2).all<{
                id: string;
                start_date: string;
            }>();
        },
        readSavePayrollAccountMappingChart(chartId: string, companyId: string) {
            return database.prepare(ACTIVE_CHART_BASE_CURRENCY_BY_ID_SQL).bind(chartId, companyId).first<{
                id: string;
                base_currency: string;
            }>();
        },
        readSavePayrollAccountMappingAccounts(companyId: string, chartId: string, ids: string[]) {
            return nativeFinanceReadAll<{
                id: string;
                currency: string;
                category: string;
            }>(FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS,[companyId,chartId,JSON.stringify(ids)],database);
        },
        readPreparePayrollAccrualValid(companyId: string, chartId: string, ids: string[]) {
            return nativeFinanceReadAll<{
                id: string;
                category: string;
                currency: string;
            }>(FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS,[companyId,chartId,JSON.stringify(ids)],database);
        },
        readCreatePaymentBatchInvoice(sourceId: string, companyId: string) {
            return nativeFinanceReadFirst<{
                id: string;
                status: string;
                currency: string;
                total_minor: number;
                legal_name: string;
            }>(FINANCE_RD_PAYROLL_PAYMENT_BATCH_INVOICE,[sourceId, companyId], database);
        },
        readCreatePaymentBatchBank(bankAccountId: string, companyId: string, currency: string) { return nativeFinanceReadFirst<Record<string, unknown>>(FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT,[bankAccountId,companyId,currency],database); },
        guard185(commandId: string, value: "supplier-payment-reservation", sourceId: string) { return nativeFinanceGuard(FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION, commandId, value, [sourceId]); },
        stageCreatePaymentBatchEffect(now: number, sourceId: string, companyId: string) { return financePayrollOwner(database, companyId).invoiceVersion({ now, sourceId, companyId }); },
        readConfirmPaymentBatchPosting(source_id: string, companyId: string) {
            return nativeFinanceReadFirst<{
                journal_id: string;
                chart_id: string;
                pay_date: string;
            }>(FINANCE_RD_PAYROLL_BATCH_POSTING,[source_id,companyId],database);
        },
        readConfirmPaymentBatchPayables(journal_id: string) {
            return nativeFinanceReadAll<{
                account_id: string;
            }>(FINANCE_RD_PAYROLL_PAYABLES,[journal_id], database);
        },
        readConfirmPaymentBatchBankAccount(bank_account_id: string | null, companyId: string, chart_id: string, currency: string) { return nativeFinanceReadFirst<Record<string, unknown>>(FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT,[bank_account_id,companyId,chart_id,currency],database); },
        readConfirmPaymentBatchTransaction(bankTransactionId: string, companyId: string) {
            return nativeFinanceReadFirst<{
                id: string;
                version: number;
                amount_minor: number;
                currency: string;
                match_status: string;
                transaction_date: string;
                external_id: string;
                bank_account: string;
            }>(FINANCE_RD_PAYROLL_PAYMENT_BATCH_TRANSACTION,[bankTransactionId, companyId], database);
        },
        readConfirmPaymentBatchPeriods(companyId: string, transaction_date: string, transaction_date2: string) {
            return database.prepare(OPEN_PERIOD_IDS_SQL).bind(companyId, transaction_date, transaction_date2).all<{
                id: string;
            }>();
        },
        guard216(commandId: string, value: string, id: string, companyId: string, bankVersion: number, bank_account_id: string, currency: string, value2: number, confirmationRef: string) { return nativeFinanceGuard(FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION, commandId, value, [id, companyId, bankVersion, bank_account_id, currency, value2, confirmationRef]); },
        stageConfirmPaymentBatchEffect2(id: string, id2: string, bankVersion: number, companyId: string) { return financePayrollOwner(database, companyId).bankMatch({ id, id2, bankVersion }); } };
}
