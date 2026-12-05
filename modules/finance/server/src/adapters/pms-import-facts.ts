import "server-only";
import {nativeFinanceLockEffect,FINANCE_LOCK_PARTIES_ROWS,FINANCE_LOCK_JOURNALS_ROWS,FINANCE_LOCK_INVOICES_ROWS} from './native-finance-lock';
import { financePmsImport } from '@erpx/collaboration-server/public/native/native-finance-pms-import';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
export function pmsImportFinanceFacts(db: SqlDatabase) {
    return {
        customer: (facts: {
            partyId: string | undefined;
            companyId: string;
        }) => nativeFinanceLockEffect(FINANCE_LOCK_PARTIES_ROWS, [facts.partyId,facts.companyId], db).first(),
        openingJournal: (facts: {
            journalId: string;
            companyId: string;
            chartId: string;
            businessDate: string;
        }) => nativeFinanceLockEffect(FINANCE_LOCK_JOURNALS_ROWS, [facts.journalId,facts.companyId,facts.chartId,facts.businessDate], db).first(),
        openingInvoice: (facts: {
            openingInvoiceId: string;
            companyId: string;
            journalId: string;
            due: number;
            due2: number;
            receivable: string;
            partyId: string;
        }) => nativeFinanceLockEffect(FINANCE_LOCK_INVOICES_ROWS, [facts.openingInvoiceId,facts.companyId,facts.journalId,facts.due,facts.due2,facts.receivable,facts.partyId], db).first(),
        receivableSchedules: (facts: {
            companyId: string;
            journalId: string;
        }) => db.prepare("SELECT count(*) count FROM finance_invoices WHERE company_id=? AND journal_id=? AND kind='receivable' AND outstanding_minor>0").bind(facts.companyId, facts.journalId).first<number>("count"),
        accountBalance: (facts: {
            journalId: string;
            account: string;
        }) => db.prepare("SELECT COALESCE(sum(debit_minor-credit_minor),0) value FROM finance_journal_lines WHERE journal_id=? AND account_id=?").bind(facts.journalId, facts.account).first<number>("value"),
        party: (facts: {
            partyId: string;
            companyId: string;
            fact2: string;
            name: string;
            now: number;
            now2: number;
        }) => financePmsImport(db, facts.companyId).party({ partyId: facts.partyId, companyId: facts.companyId, code: facts.fact2, name: facts.name, now: facts.now, now2: facts.now2 }).then(s => s.run()),
        payment: (facts: {
            paymentId: string;
            companyId: string;
            partyId: string;
            fact3: string;
            cutoverDate: string;
            total: number;
            opening_journal_id: string | null;
            created_by: string;
            approved_by: string;
            now: number;
            now2: number;
        }) => financePmsImport(db, facts.companyId).payment({ paymentId: facts.paymentId, companyId: facts.companyId, partyId: facts.partyId, paymentNumber: facts.fact3, cutoverDate: facts.cutoverDate, total: facts.total, journalId: facts.opening_journal_id, createdBy: facts.created_by, approvedBy: facts.approved_by, now: facts.now, now2: facts.now2 }).then(s => s.run())
    };
}
