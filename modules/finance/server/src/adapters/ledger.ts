import {materializedClockCteSql} from './finance-read-tail-r19-sql';
import {nativeFinanceReadStatement,FINANCE_RD_LEDGER_JOURNALS_PAGED,FINANCE_RD_LEDGER_JOURNALS,FINANCE_RD_LEDGER_ACCOUNT_REFERENCES,FINANCE_RD_LEDGER_PERIOD_REFERENCES,nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_LEDGER_DIMENSIONS,FINANCE_RD_LEDGER_DIMENSION_VALUES,FINANCE_RD_LEDGER_JOURNAL,FINANCE_RD_LEDGER_JOURNAL_LINES,FINANCE_RD_LEDGER_DRAFT_HISTORY} from './native-finance-read';
import {withManufacturingInitialStockJournalRead} from '@erpx/finance-server/adapters/manufacturing-initial-stock-journal-read';
import {requireQueuedCommandAuthority} from '@erpx/identity-access-server/public/queued-command-authority';
import {initialPhysicalStockFinanceJournalFilter} from '@erpx/finance-server/adapters/document-purchases';
import {packageClockSql} from '@erpx/commercial-server/public/purchased-capability-sql';
import {requireFinanceDocumentHistory} from "@erpx/finance-server/adapters/document-purchases";
import { requireFinancePurchasedRead } from "@erpx/finance-server/adapters/purchase-boundary";
import {workflowReferenceRows} from "@erpx/finance-server/adapters/workflow-document-sources";
import { readListPage } from "@erpx/work-projection-server/public/list-page";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import { accountingProfiles } from "@erpx/finance-server/public/accounting-profiles";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {financeChartListNative,statements,type ReportDates} from '@erpx/finance-server/public/finance';
import { createLedgerService } from '@erpx/finance-server/application/ledger';
import type { LedgerRow } from '@erpx/finance-server/domain/ledger';
export type { LedgerRow } from '@erpx/finance-server/domain/ledger';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
export async function ledgerWorkspace(actor: WorkContext, chartId?: string, query?: {
    status?: string;
    cursor?: string;
    print?: string;
    reportDates?: ReportDates;
    periodId?: string;
}) { return ledgerService(actor).ledgerWorkspace(chartId, query); }
export async function workJournalRows(actor: WorkContext, provided?:SqlDatabase) { try { return await ledgerService(actor,provided).workJournalRows(); } catch (error) { if (error instanceof ApiError && error.code === "PACKAGE_REQUIRED") return []; throw error; } }
export async function journalDetail(actor: WorkContext, id: string, provided?:SqlDatabase) { return withManufacturingInitialStockJournalRead(actor,id,database=>ledgerService(actor,database,id).journalDetail(id),provided); }
function ledgerService(actor: WorkContext,provided?:SqlDatabase,documentId?:string) {
    let store: Promise<SqlDatabase> | undefined;
    const db = () => store ??= (provided ? Promise.resolve(provided) : holdingResources(actor.holdingId).then(resources => resources.write)).then(async write => { if(documentId)await requireFinanceDocumentHistory(write,actor,"journal",documentId);else await requireFinancePurchasedRead(write,actor); return write; });
    return createLedgerService({ error: (...args) => new ApiError(...args), charts: async () => await financeChartListNative(actor) as unknown as LedgerRow[], profiles: () => accountingProfiles(actor), accounts: async (chartId) => (await nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_ACCOUNT_REFERENCES,[chartId, actor.companyId],await db())).results, periods: async () => (await nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_PERIOD_REFERENCES,[actor.companyId],await db())).results, journals: async (chartId, query, paginated) => {
            const write = await db();
            let initialReader=true;try{await requireQueuedCommandAuthority(write,actor,'finance.read');}catch(error){if(error instanceof ApiError&&(error.status===401||error.status===403))initialReader=false;else throw error;}
            const status = query?.status ?? '';
            if (paginated) {
                const statement = await nativeFinanceReadStatement(FINANCE_RD_LEDGER_JOURNALS_PAGED, [chartId, actor.companyId, status, status, initialReader]);
                return readListPage<LedgerRow & {
                    id: string;
                    page_key: string;
                }>(write, { sql: statement.sql, args: [...statement.values], cursor: query?.cursor, descending: true, scope: [actor.companyId, chartId, status] }).then(page => ({ results: page.items, page }));
            }
            return nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_JOURNALS,[chartId, actor.companyId, initialReader],write).then(result => ({ ...result, page: null }));
        }, statements: (periodId, chartId, dates) => statements(actor, periodId, chartId, dates), dimensions: async () => (await nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_DIMENSIONS,[actor.companyId],await db())).results, dimensionValues: async () => (await nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_DIMENSION_VALUES,[actor.companyId],await db())).results, workJournals: async () => (await workflowReferenceRows(await db(),"journal",actor.companyId)).results, journal: async (id) => nativeFinanceReadFirst<LedgerRow>(FINANCE_RD_LEDGER_JOURNAL,[id, actor.companyId],await db()), journalLines: async (id) => (await nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_JOURNAL_LINES,[id],await db())).results, draftHistory: async (id) => (await nativeFinanceReadAll<LedgerRow>(FINANCE_RD_LEDGER_DRAFT_HISTORY,[id, actor.companyId],await db())).results });
}
