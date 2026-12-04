import { versionStatusGuardSql } from './finance-read-tail-r52-sql';
import { PAYMENT_FULL_ROW_SQL } from './finance-read-tail-r40-sql';
import { withholdingRemittedGuardSql } from './finance-read-tail-r41-sql';
import { idCompanyStatusVersionGuard } from './finance-read-tail-r20-sql';
import {withFinancePurchasedCommand,withFinancePurchasedRead} from "@erpx/finance-server/adapters/purchase-boundary";
import { SUPPLIER_RESERVATION_GUARD_SQL } from './finance-read-tail-r17-sql';
import { FINANCE_ADVISORY_XACT_LOCK_SQL } from "./advisory-lock-dedupe-sql";
import { nativeFinanceWithholding } from '@erpx/collaboration-server/public/native/native-finance-withholding';
import { nativeFinanceReadAll, nativeFinanceReadFirst, nativeFinanceGuard, FINANCE_RD_WITHHOLDING_BANK_ACCOUNT, FINANCE_RD_WITHHOLDING_LIABILITY_ACCOUNT, FINANCE_RD_WITHHOLDING_INVOICE, FINANCE_RD_WITHHOLDING_CONFIGURED_OWNER, FINANCE_RD_WITHHOLDING_APPROVED_ASSESSMENT, FINANCE_RD_WITHHOLDING_CONSUMED_ASSESSMENT, FINANCE_RD_WITHHOLDING_PAYMENT_DOCUMENTS, FINANCE_RD_WITHHOLDING_WORKSPACE_IDENTITIES, FINANCE_RD_WITHHOLDING_PREVIOUS_INCOME, FINANCE_RD_WITHHOLDING_ASSESSMENT_ROW, FINANCE_RD_WITHHOLDING_CONFIGURED_SUPPLIER, FINANCE_RD_WITHHOLDING_WORKSPACE_INVOICES, FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT } from './native-finance-read';
import { createWithholding } from '@erpx/finance-server/application/withholding';
import { withholdingCreditGuard } from '@erpx/commerce-server/public/finance-withholding-source';
import { createWithholdingSource } from '@erpx/finance-server/application/withholding-source';
import "server-only";
import { z } from "zod";
import { thaiFinanceTaxPack } from "@erpx/finance-ui/lib/thai-finance-tax-pack";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativeFinanceCommit} from "@erpx/finance-ui/public/native/native-finance-owner-envelope";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import {currentInvoiceLines} from '@erpx/finance-server/public/invoice-line-read';
import { requireCompanyTaxAuthority, reviewedTaxIdentity, taxIdentityGuards, taxSourceDigest } from "@erpx/finance-server/public/finance-tax-identities";
import { prepareThaiDocumentIssue } from "@erpx/finance-server/public/finance-thai-documents";
export { withholdingAssessmentSchema, withholdingDecisionSchema } from '@erpx/finance-server/domain/withholding';
import { withholdingAssessmentSchema, withholdingDecisionSchema, type Row, type Assessment, type Allocation, type WorkspaceInvoice, type CapturedWithholding } from '@erpx/finance-server/domain/withholding';
/** Generic gross-bank adapters cannot bypass a configured statutory owner. */
export async function assertControlledThaiTaxPaymentOwner(db: SqlDatabase, actor: WorkContext, paymentDate: string) { return withholdingService(actor, db).assertControlledThaiTaxPaymentOwner(actor, paymentDate); }
async function captureSemantic(db: SqlDatabase, actor: WorkContext, payment: Row, input: z.infer<typeof withholdingAssessmentSchema>): Promise<CapturedWithholding> { const captured = await createWithholdingSource({ error: (...args) => new ApiError(...args), digest: taxSourceDigest, reviewedIdentity: async (actor, id, partyId, date) => reviewedTaxIdentity(db, actor, id, partyId, date), bank: async (actor, id) => nativeFinanceReadFirst<Row>(FINANCE_RD_WITHHOLDING_BANK_ACCOUNT, [id, actor.companyId], db), liability: async (actor, id) => nativeFinanceReadFirst<Row>(FINANCE_RD_WITHHOLDING_LIABILITY_ACCOUNT, [id, actor.companyId], db), invoice: async (actor, id) => nativeFinanceReadFirst<Row>(FINANCE_RD_WITHHOLDING_INVOICE, [id, actor.companyId], db), previousIncome: async (actor, id) => (await nativeFinanceReadAll<Row>(FINANCE_RD_WITHHOLDING_PREVIOUS_INCOME, [id, actor.companyId], db)).results, invoiceLines: async (companyId, id, revision) => currentInvoiceLines(db, actor, id, revision) }).captureSource(actor, payment, input); return captured; }
export async function prepareWithholdingAssessment(actor: WorkContext, paymentId: string, input: z.input<typeof withholdingAssessmentSchema>, commandId: string) { return withFinancePurchasedCommand(actor,{key:commandId,operation:"finance.withholding.prepare",purpose:"settle-existing",capability:"finance.tax"},tx=>withholdingService(actor, tx).prepareWithholdingAssessment(actor, paymentId, input, commandId)); }
export async function decideWithholdingAssessment(actor: WorkContext, id: string, input: z.input<typeof withholdingDecisionSchema>, commandId: string) { return withFinancePurchasedCommand(actor,{key:commandId,operation:`finance.withholding.${input.action}`,purpose:"settle-existing",capability:"finance.tax"},tx=>withholdingService(actor, tx).decideWithholdingAssessment(actor, id, input, commandId)); }
/** Optional only until a Company has installed a reviewed ordinary tax payer; never guesses a tax rate. */
export async function readyPaymentWithholding(db: SqlDatabase, actor: WorkContext, payment: Row, commandId: string, actualDate?: string, allocations?: Allocation[]) {
    const plan = await withholdingService(actor, db).readyPaymentWithholding(actor, payment, actualDate, allocations);
    if (!plan)
        return null;
    const { assessment, source, payer, payee, incomeMinor, taxMinor } = plan;
    return { assessment, source, payer, payee, incomeMinor, taxMinor, guards: [...capturedSourceGuards(db, actor, commandId, plan), ...taxIdentityGuards(db, actor, commandId, [payer, payee], 'withholding-identity'), assertion(db, commandId, 'approved-withholding', "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='approved' AND version=? AND source_fingerprint=?)", [assessment.id, actor.companyId, assessment.version, assessment.source_fingerprint])] };
}
export async function prepareWithholdingConsumption(db: SqlDatabase, actor: WorkContext, ready: NonNullable<Awaited<ReturnType<typeof readyPaymentWithholding>>>, input: {
    commandId: string;
    paymentId: string;
    bankTransactionId: string;
    bankDate: string;
    journalId: string;
}) {
    const { assessment } = ready, { documentInput, now } = withholdingService(actor, db).prepareWithholdingConsumption(ready, input), issue = documentInput ? await prepareThaiDocumentIssue(db, actor, documentInput) : null;
    return { documentId: issue?.id ?? null, steps: await Promise.all([db.prepare(FINANCE_ADVISORY_XACT_LOCK_SQL).bind(`finance-withholding-month:${actor.companyId}:${input.bankDate.slice(0, 7)}:${assessment.form_kind}`), writeConsumed(db, actor.companyId, assessment.id, now), ...(issue?.steps ?? [])]) };
}
function writeConsumed(db: SqlDatabase, companyId: string, id: string, now: number) { return nativeFinanceWithholding(db, companyId).consumed([now, now, id]); }
export async function prepareWithholdingReversal(db: SqlDatabase, actor: WorkContext, payment: Row, commandId: string, reversalJournalId: string, reason: string) {
    const plan = await withholdingService(actor, db).prepareWithholdingReversal(actor, payment);
    if (!plan)
        return [];
    const { assessment, docs, now } = plan;
    return await Promise.all([db.prepare(FINANCE_ADVISORY_XACT_LOCK_SQL).bind(`finance-withholding-month:${actor.companyId}:${String(payment.journal_entry_date ?? payment.payment_date).slice(0, 7)}:${assessment.form_kind}`), assertion(db, commandId, "withholding-not-remitted", `NOT EXISTS(${withholdingRemittedGuardSql('?')})`, [assessment.id]), assertion(db, commandId, "withholding-reversal", idCompanyStatusVersionGuard("finance_withholding_assessments", "consumed"), [assessment.id, actor.companyId, assessment.version]), nativeFinanceWithholding(db, actor.companyId).reversed([reversalJournalId, now, assessment.id]), ...docs.map((doc, index) => nativeFinanceWithholding(db, actor.companyId).thaiDocumentCancel([`thai-cancel-${commandId}-${index}`, doc.id, actor.companyId, reason, actor.userId, commandId, now]))]);
}
export async function withholdingWorkspace(actor: WorkContext, paymentId?: string) { return withFinancePurchasedRead(actor,db=>withholdingService(actor, db).withholdingWorkspace(actor, paymentId),"finance.tax"); }
function capturedSourceGuards(db: SqlDatabase, actor: WorkContext, commandId: string, captured: CapturedWithholding) { const { bank, liability, invoiceGuards } = captured; return [nativeFinanceGuard(FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT, commandId, 'withholding-bank-account', [bank.id, actor.companyId, bank.version]), assertion(db, commandId, 'withholding-liability-account', versionStatusGuardSql('finance_accounts', "'active'", " AND category='liability' AND control_kind='none' AND currency='THB'"), [liability.id, actor.companyId, liability.version]), ...invoiceGuards.flatMap(invoice => [assertion(db, commandId, `invoice-${invoice.invoiceId}`, "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status IN ('posted','partially_paid') AND j.status='posted')", [invoice.invoiceId, actor.companyId, invoice.version, invoice.outstandingMinor]), assertion(db, commandId, `supplier-${invoice.invoiceId}`, SUPPLIER_RESERVATION_GUARD_SQL, [invoice.invoiceId]), withholdingCreditGuard(db, actor, commandId, invoice.invoiceId)])]; }
function withholdingService(actor: WorkContext, provided?: SqlDatabase) {
    let pending: Promise<SqlDatabase> | undefined = provided ? Promise.resolve(provided) : undefined;
    const db = (actor: WorkContext) => pending ??= holdingResources(actor.holdingId).then(r => r.write);
    return createWithholding({ error: (...args) => new ApiError(...args), authorizeTax: requireCompanyTaxAuthority, ready: async (actor) => { await db(actor); }, now: Date.now, digest: taxSourceDigest, replay: async (actor, key, operation, id, input) => replayCommand(await db(actor), actor, key, operation, id, input), capture: async (actor, payment, input) => captureSemantic(await db(actor), actor, payment, input), payment: async (actor, id) => (await db(actor)).prepare(PAYMENT_FULL_ROW_SQL).bind(id, actor.companyId).first<Row>(), assessment: async (actor, id) => nativeFinanceReadFirst<Assessment>(FINANCE_RD_WITHHOLDING_ASSESSMENT_ROW, [id, actor.companyId], await db(actor)), configuredOwner: async (actor, date) => !!await nativeFinanceReadFirst(FINANCE_RD_WITHHOLDING_CONFIGURED_OWNER, [actor.companyId, date, date], await db(actor)), configuredSupplier: async (actor, payment, date) => !!await nativeFinanceReadFirst(FINANCE_RD_WITHHOLDING_CONFIGURED_SUPPLIER, [actor.companyId, date, date, payment.party_id, actor.companyId], await db(actor)), approvedAssessment: async (actor, payment) => nativeFinanceReadFirst<Assessment>(FINANCE_RD_WITHHOLDING_APPROVED_ASSESSMENT, [payment.withholding_assessment_id, actor.companyId, payment.id], await db(actor)), reviewedIdentity: async (actor, id, partyId, date) => reviewedTaxIdentity(await db(actor), actor, id, partyId, date), consumedAssessment: async (actor, payment) => nativeFinanceReadFirst<Row>(FINANCE_RD_WITHHOLDING_CONSUMED_ASSESSMENT, [payment.withholding_assessment_id, actor.companyId], await db(actor)), remitted: async (id) => !!await (await pending!).prepare(withholdingRemittedGuardSql('?')).bind(id).first(), paymentDocuments: async (actor, payment) => (await nativeFinanceReadAll<{ id: string }>(FINANCE_RD_WITHHOLDING_PAYMENT_DOCUMENTS, [payment.id, actor.companyId], await db(actor))).results, workspaceIdentities: async (actor) => (await nativeFinanceReadAll<Row>(FINANCE_RD_WITHHOLDING_WORKSPACE_IDENTITIES, [actor.companyId], await db(actor))).results, workspaceAssessments: async (actor, paymentId) => (await (await db(actor)).prepare(`SELECT a.*,p.payment_number,p.status payment_status FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id WHERE a.company_id=? ${paymentId ? 'AND a.payment_id=?' : ''} ORDER BY a.created_at DESC LIMIT 100`).bind(actor.companyId, ...(paymentId ? [paymentId] : [])).all<Row>()).results, workspaceDocuments: async (actor, paymentId) => (await (await db(actor)).prepare(`SELECT id,document_number,document_kind,payment_id,invoice_id,issue_date,edition,previous_document_id,export_sha256 FROM finance_issued_thai_documents WHERE company_id=? ${paymentId ? 'AND payment_id=?' : ''} ORDER BY created_at DESC LIMIT 100`).bind(actor.companyId, ...(paymentId ? [paymentId] : [])).all<Row>()).results, workspaceAccounts: async (actor) => (await (await db(actor)).prepare("SELECT a.id,a.code,a.name,a.chart_id FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND a.category='liability' AND a.control_kind='none' AND a.currency='THB' AND c.base_currency='THB' ORDER BY a.code").bind(actor.companyId).all<Row>()).results, workspaceInvoices: async (actor, payment) => (await nativeFinanceReadAll<WorkspaceInvoice>(FINANCE_RD_WITHHOLDING_WORKSPACE_INVOICES, [actor.companyId, payment.party_id], await db(actor))).results, invoiceLines: async (companyId, id, revision) => currentInvoiceLines(await pending!, actor, id, revision), commitPreparation: async ({ actor, paymentId, input, commandId, id, operation, payment, captured, formKind, now }) => {
            const write = await db(actor);
            const lines = captured.source.lines.map((line, ordinal) => [`${id}:line:${ordinal}`, id, actor.companyId, line.invoiceId, line.invoiceVersion, line.lineRevision, line.sourceLineId, line.description, line.category, line.contractRef, line.contractTotalMinor, line.allocatedGrossMinor, line.priorPaidGrossMinor, line.originalIncomeMinor, line.incomeMinor, line.priorWithheldMinor, line.rateBps, line.taxMinor, JSON.stringify(line.source), ordinal, now]);
            return nativeFinanceCommit(write, actor, commandId, operation, input, id, 1, { id, status: "draft", version: 1, incomeMinor: captured.incomeMinor, taxMinor: captured.taxMinor, netBankMinor: Number(payment.amount_minor) - captured.taxMinor }, 'collab_wh_assessment_insert', [
                id, actor.companyId, paymentId, input.expectedVersion, captured.payer.id, captured.payer.version, captured.payee.id, captured.payee.version, captured.source.liabilityAccountId, captured.source.liabilityAccountVersion, payment.payment_date, formKind, payment.amount_minor, captured.incomeMinor, captured.taxMinor, taxSourceDigest(captured.source), JSON.stringify(captured.source), thaiFinanceTaxPack.version, taxSourceDigest(thaiFinanceTaxPack), input.classificationEvidence, actor.userId, now, now,
                lines.length, ...lines.flat(),
            ], [
                assertion(write, commandId, "payment", versionStatusGuardSql('finance_payments', "'draft'", ' AND created_by=?'), [paymentId, actor.companyId, input.expectedVersion, actor.userId]),
                assertion(write, commandId, "one-assessment", "NOT EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE payment_id=? AND status IN ('draft','approved','consumed'))", [paymentId]),
                ...taxIdentityGuards(write, actor, commandId, [captured.payer, captured.payee]), ...capturedSourceGuards(write, actor, commandId, captured),
            ]);
        }, commitDecision: async ({ actor, id, input, commandId, operation, assessment, current, approvalPayment, status, now }) => {
            const write = await db(actor), guards: SqlStatement[] = [assertion(write, commandId, 'assessment', idCompanyStatusVersionGuard("finance_withholding_assessments", "draft"), [id, actor.companyId, input.expectedVersion])];
            const decision = [status, actor.userId, input.reason, now, now, id];
            if (current && approvalPayment) {
                guards.push(...capturedSourceGuards(write, actor, commandId, current), ...taxIdentityGuards(write, actor, commandId, [current.payer, current.payee]), assertion(write, commandId, "payment", idCompanyStatusVersionGuard("finance_payments", "draft"), [approvalPayment.id, actor.companyId, approvalPayment.version]));
            }
            const approve = Boolean(current && approvalPayment);
            return nativeFinanceCommit(write, actor, commandId, operation, input, id, input.expectedVersion + 1, { id, status, version: input.expectedVersion + 1 }, approve ? 'collab_wh_assessment_approve' : 'collab_wh_assessment_decision', approve ? [id, assessment.tax_minor, now, approvalPayment!.id, ...decision] : decision, guards);
        } });
}
