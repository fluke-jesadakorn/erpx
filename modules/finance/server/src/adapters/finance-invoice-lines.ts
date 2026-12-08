import{currentInvoiceLines}from '@erpx/finance-server/public/invoice-line-read';
import "server-only";
import {nativeFinanceReadFirst,nativeFinanceGuard,FINANCE_RD_INVOICE_LINE_PARTY,FINANCE_RD_INVOICE_LINE_BILLING_CONTENT,FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION,FINANCE_GUARD_ACTIVE_PARTY_VERSION,FINANCE_GUARD_INVOICE_LINE_REVISION} from './native-finance-read';
import { financeInvoiceLines } from '@erpx/collaboration-server/public/native/native-finance-invoice-lines';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import {snapshotMoney} from '@erpx/finance-server/public/company-money';
import { createInvoiceLineRevision } from '@erpx/finance-server/application/invoice-line-revision';
import type { InvoiceHeader as Header, InvoiceAccount as Account } from '@erpx/finance-server/domain/invoice-line-revision';
export type { PersistedInvoiceLine } from '@erpx/finance-server/domain/invoice-line-revision';
export async function prepareInvoiceLineRevision(db: SqlDatabase, actor: WorkContext, input: Header, invoiceId: string, revision: number, amounts: {
    subtotal: number;
    tax: number;
}, commandId: string) {
    const plan = await invoiceLineService(db, actor).prepare(actor, input, revision, amounts), { accounts, party, rows, controlAccount, now } = plan, byId = new Map(accounts.map(account => [account.id, account]));
    const guards: SqlStatement[] = [
        ...accounts.map((account, index) => nativeFinanceGuard(FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION,commandId,`line-account-${index}`,[account.id, actor.companyId, account.version])),
        nativeFinanceGuard(FINANCE_GUARD_ACTIVE_PARTY_VERSION,commandId,"line-party",[input.partyId, actor.companyId, Number(party.version)]),
    ];
    const steps: SqlStatement[] = await Promise.all(rows.map(async (line, ordinal) => {
      const id = `${invoiceId}:v${revision}:${ordinal}`;
      const snapshot = { schema: "finance.invoice.line.v1", companyId: actor.companyId, invoiceDate: input.invoiceDate, invoiceNumber: input.invoiceNumber, kind: input.kind, taxCode: input.taxCode ?? null, party, netAccount: byId.get(line.accountId), taxAccount: line.taxAccountId ? byId.get(line.taxAccountId) : null, controlAccount: byId.get(controlAccount) };
      const values = [id, actor.companyId, invoiceId, revision, ordinal, line.description, line.quantityMillis, line.unitPriceMinor, line.taxBps, line.subtotalMinor, line.taxMinor, line.totalMinor, input.currency, line.accountId, line.taxAccountId, JSON.stringify(snapshot), plan.mode === "native_lines" ? "native_line" : "whole_document", actor.userId, now];
      return await financeInvoiceLines(db, actor.companyId).version(id, values);
    }));
    const snapshot = await snapshotMoney(db, actor, { sourceType: "finance_invoice", sourceId: invoiceId, amountKind: `draft:v${revision}`, transactionDate: input.invoiceDate, currency: input.currency, currencyScale: 2, amountUnits: String(amounts.subtotal + amounts.tax) });
    steps.push(snapshot.statement);
    return { guards, steps, mode: plan.mode, revision, count: rows.length };
}

export async function nativeInvoicePosting(db: SqlDatabase, actor: WorkContext, invoice: Record<string, string | number | null>, commandId: string) {
    const plan = await invoiceLineService(db, actor).posting(actor, invoice);
    if (!plan)
        return null;
    return { lines: plan.lines, guards: plan.guards.map(guard => guard.kind === 'revision' ? nativeFinanceGuard(FINANCE_GUARD_INVOICE_LINE_REVISION,commandId,guard.label,[guard.invoiceId, actor.companyId, guard.revision]) : guard.kind === 'account' ? nativeFinanceGuard(FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION,commandId,guard.label,[guard.id, actor.companyId, guard.version]) : nativeFinanceGuard(FINANCE_GUARD_ACTIVE_PARTY_VERSION,commandId,guard.label,[guard.id, actor.companyId, guard.version])) };
}
function invoiceLineService(db: SqlDatabase, actor: WorkContext) {
    return createInvoiceLineRevision({ error: (...args) => new ApiError(...args), now: Date.now, repository: { accounts: async (companyId, ids) => (await db.prepare(`SELECT id,chart_id,code,name,category,currency,version,status FROM finance_accounts WHERE company_id=? AND id IN (${ids.map(() => "?").join(",")})`).bind(companyId, ...ids).all<Account>()).results, party: async (companyId, partyId) => nativeFinanceReadFirst<Record<string, unknown>>(FINANCE_RD_INVOICE_LINE_PARTY,[partyId,companyId],db), current: (_companyId, invoiceId, revision) => currentInvoiceLines(db, actor, invoiceId, revision), billingContent: async (companyId, invoiceId) => (await nativeFinanceReadFirst<{content_json:string}>(FINANCE_RD_INVOICE_LINE_BILLING_CONTENT,[invoiceId,companyId],db))?.content_json ?? null } });
}
