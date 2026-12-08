import {FINANCE_RD_JOURNAL_ACTIVE_ACCOUNT_IDS,FINANCE_GUARD_JOURNAL_OPEN_PERIOD,FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT,nativeFinanceGuard,nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_OPENING_JOURNAL_EXISTS,FINANCE_GUARD_POSTING_CHART_ACTIVE,FINANCE_GUARD_OPENING_JOURNAL_ABSENT,FINANCE_RD_ACTIVE_CHART_BASE_CURRENCY,FINANCE_RD_ENGINE_PERIOD} from './native-finance-read';
import {FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER} from './native-finance-read';


import type { JournalPlan } from '@erpx/finance-server/application/journal';
import { financeJournalPlanning } from '@erpx/collaboration-server/public/native/native-finance-journal-planning';
import type { JournalInput } from '@erpx/finance-server/domain/finance';

import { createJournalPreparation } from '@erpx/finance-server/application/journal';
import { createEnsurePeriod } from '@erpx/finance-server/application/period-policy';
import { createFunctionalFx } from '@erpx/finance-server/application/functional-fx';

import { createJournalSchema, type FinanceRow } from '@erpx/finance-server/domain/finance';

import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import { z } from "zod";
import {assertion} from "@erpx/workflow-server/public/command-assertions";

import type { WorkContext } from "@erpx/identity-access-server/public/authorization";

import { ApiError } from "@erpx/platform-runtime-server/public/http";

import {companyRates} from '@erpx/finance-server/public/company-money-rates';

import { requireFinanceMoneyScale } from "@erpx/finance-server/public/finance-money-policy";

export async function confirmedFunctionalFx(write: SqlDatabase, actor: WorkContext, currency: string, baseCurrency: string, date: string) { return createFunctionalFx({ rates: (companyId) => companyRates(write, companyId), error: (...args) => new ApiError(...args) })(actor, currency, baseCurrency, date); }
export async function ensurePeriod(write: SqlDatabase, actor: WorkContext, periodId: string, entryDate: string, allowClosing = false) { return createEnsurePeriod({ error: (...args) => new ApiError(...args), period: (companyId, periodId) => nativeFinanceReadFirst<FinanceRow>(FINANCE_RD_ENGINE_PERIOD,[periodId, companyId],write), coveredDate: async (companyId, date) => !!await nativeFinanceReadFirst(FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER,[companyId,date],write) })(actor, periodId, entryDate, allowClosing); }
export async function prepareJournal(write: SqlDatabase, actor: WorkContext, input: z.infer<typeof createJournalSchema>, key: string, status: "draft" | "posted" = "draft") { const plan = await journalPreparation(write)(actor, input, key, status); return journalStatements(write, actor, input, key, status, plan); }
export function journalPreparation(write: SqlDatabase) {
    return createJournalPreparation({ error: (...args) => new ApiError(...args), now: Date.now, chart: (companyId, chartId) => nativeFinanceReadFirst<{
            id: string;
            base_currency: string;
        }>(FINANCE_RD_ACTIVE_CHART_BASE_CURRENCY,[chartId, companyId],write), period: (actor, periodId, date) => ensurePeriod(write, actor, periodId, date), moneyScale: (companyId, currency) => requireFinanceMoneyScale(write, companyId, currency), functionalFx: (actor, currency, baseCurrency, date) => confirmedFunctionalFx(write, actor, currency, baseCurrency, date), accounts: async (companyId, chartId, accountIds) => (await nativeFinanceReadAll<{ id: string }>(FINANCE_RD_JOURNAL_ACTIVE_ACCOUNT_IDS,[companyId, chartId, accountIds.join(',')],write)).results, openingExists: async (companyId, chartId) => !!await nativeFinanceReadFirst(FINANCE_RD_OPENING_JOURNAL_EXISTS,[companyId,chartId],write) });
}
export async function journalStatements(write: SqlDatabase, actor: WorkContext, input: JournalInput, key: string, status: "draft" | "posted", plan: JournalPlan) {
    const { fx, accountIds, journalId, number, now, values, preparedFxEvidence } = plan;
    const guards: SqlStatement[] = [
        nativeFinanceGuard(FINANCE_GUARD_JOURNAL_OPEN_PERIOD, key, "posting-period", [input.periodId, actor.companyId, input.entryDate, input.entryDate]),
        nativeFinanceGuard(FINANCE_GUARD_POSTING_CHART_ACTIVE, key, "posting-chart", [input.chartId, actor.companyId]),
        ...(input.isOpening ? [nativeFinanceGuard(FINANCE_GUARD_OPENING_JOURNAL_ABSENT, key, "opening-balance", [actor.companyId, input.chartId])] : []),
        ...accountIds.map((accountId, index) => nativeFinanceGuard(FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT, key, `posting-account-${index}`, [accountId, actor.companyId, input.chartId])),
    ];
    const steps: SqlStatement[] = [...guards,
        await financeJournalPlanning(write, actor.companyId, actor.userId).journal({ journalId, companyId: actor.companyId, chartId: input.chartId, periodId: input.periodId, number, entryDate: input.entryDate, currency: input.currency, fx, sourceType: input.sourceType, sourceId: input.sourceId ?? null, memo: input.memo, isOpening: input.isOpening, status, now, userId: actor.userId }),
        ...await Promise.all(values.map(async (l, index) => await financeJournalPlanning(write, actor.companyId, actor.userId).line({ journalId, id: `${journalId}-${index}`, accountId: l.accountId, description: l.description ?? "", debit: l.debit, credit: l.credit, baseDebit: l.baseDebit, baseCredit: l.baseCredit, dimensions: l.dimensions ?? {}, ordinal: index }))),
    ];
    // Owner adapters consume these exact retained amounts; public journal results
    // and command receipts keep their existing shape.
    return { steps, guards, preparedLines: values, preparedFxEvidence, result: plan.result };
}
