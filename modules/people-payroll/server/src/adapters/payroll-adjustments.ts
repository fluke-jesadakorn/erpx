import {ppRd38SinglePredTail} from './pp-read-tail-r38-sources';
import {ppRd54RunEvidenceGuard} from './pp-read-tail-r54-sources';
import {ppRd56EngagementGuard} from './pp-read-tail-r56-sources';
import {ppRd36TwoPredTail} from './pp-read-tail-r36-sources';
import {ppRd46ByIdCompanyStatusIn} from './pp-read-tail-r46-sources';
import { PP_RD22_ACTIVE_PERSON_VERSION_GUARD } from './pp-read-tail-r22-sources';
import { ppRd25ByIdCompany } from './pp-read-tail-r25-sources';
import { ppRd35PayrollItemsByRun } from './pp-read-tail-r35-sources';
import { ppRd27IdCompanyEngagementApprovedVersionGuard } from './pp-read-tail-r27-sources';
import { ppRd21IdCompanyStatusVersionGuard } from './pp-read-tail-r21-sources';
import { nativePpStatement } from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import {activePayee} from './pp-read-tail-r53-native';
import { withPayrollPurchasedCommand, withPayrollPurchasedRead } from "@erpx/people-payroll-server/adapters/payroll-purchases";
import "server-only";
import { z } from "zod";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {replayCommand} from "@erpx/workflow-server/public/commands";
import {nativePpCommit} from '@erpx/people-payroll-server/adapters/native-people-payroll-commit';
import { sha256 } from "@erpx/platform-runtime-server/public/crypto";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { holdingResources } from "../../../../../platform/runtime/server/src/public/runtime";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import {snapshotMoney} from '@erpx/finance-server/public/company-money';
import { assertProductionModuleEnabled, productionFeatureGuard } from "@erpx/pms-server/public/feature-availability";
import { thaiEvidenceForEmployee, thaiEvidenceGuards, thaiPackForRun, type PayrollStatutoryRun } from "@erpx/people-payroll-server/adapters/payroll-statutory";
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { type Row, payrollAdjustmentCreateSchema, payrollAdjustmentEditSchema } from '@erpx/people-payroll-server/domain/payroll-adjustments';
import { createPayrollAdjustmentApplication, type PayrollAdjustmentRepository } from '@erpx/people-payroll-server/application/payroll-adjustments';
export { payrollAdjustmentValuesSchema, payrollAdjustmentCreateSchema, payrollAdjustmentEditSchema } from '@erpx/people-payroll-server/domain/payroll-adjustments';
function application(provided?: SqlDatabase) {
    let database = provided!;
    const repository: PayrollAdjustmentRepository<SqlStatement> = { readOriginalSourceRun(runId: string, companyId: string) {
            return database.prepare("SELECT to_jsonb(r)::text source FROM hr_payroll_runs r WHERE id=? AND company_id=? AND status='posted' AND mode='production' AND adjustment_of_run_id IS NULL").bind(runId, companyId).first<{
                source: string;
            }>();
        },
        readOriginalSourceItem(itemId: string, runId: string) {
            return database.prepare("SELECT to_jsonb(i)::text source FROM hr_payroll_items i WHERE id=? AND run_id=? AND status='posted'").bind(itemId, runId).first<{
                source: string;
            }>();
        },
        readOriginalSourceSlips(runId: string, itemId: string) { return database.prepare(ppRd36TwoPredTail("id,source_digest,export_sha256", "hr_issued_payslips", "run_id", "item_id", " ORDER BY id")).bind(runId, itemId).all<Row>(); },
        readTimeSourcesEntries(engagement_id: unknown, company_id: unknown, ids: string[]) { return database.prepare(`SELECT id,version,work_date,regular_hours,overtime_hours,cost_assignment_id,cost_branch_id,cost_department_id FROM hr_time_entries WHERE engagement_id=? AND company_id=? AND status='approved' ${ids.length ? `AND id IN (${ids.map(() => "?").join(",")})` : "AND FALSE"} ORDER BY id`).bind(engagement_id, company_id, ...ids).all<Row>(); },
        stageRevisionStatementsEffect(id: string, runId: string, revision: number, taxableArrearsMinor: number, nonTaxableArrearsMinor: number, socialSecurityWageMinor: number, value: string, reason: string, evidenceRef: string, userId: string, key: string, now: number) { return nativePpStatement('pp_payroll_adjustments_stmt_1').bind(id, runId, revision, taxableArrearsMinor, nonTaxableArrearsMinor, socialSecurityWageMinor, value, reason, evidenceRef, userId, key, now); },
        stageRevisionStatementsEffect2(runId: string, revision: number, timeId: string) { return nativePpStatement('pp_payroll_adjustments_stmt_2').bind(runId, revision, timeId); },
        stageCreatePayrollAdjustmentEffect(value: string) { return database.prepare("SELECT pg_advisory_xact_lock(hashtextextended(?,0))").bind(value); },
        guard8(key: string, value: "adjustment-original", originalRunId: string, companyId: string, expectedVersion: number) { return assertion(database, key, value, ppRd21IdCompanyStatusVersionGuard('hr_payroll_runs', 'posted'), [originalRunId, companyId, expectedVersion]); },
        guard9(key: string, value: string, value2: string, companyId: string, value3: string, value4: number) { return assertion(database, key, value, ppRd27IdCompanyEngagementApprovedVersionGuard('hr_time_entries'), [value2, companyId, value3, value4]); },
        stageCreatePayrollAdjustmentEffect2(id: string, companyId: string, pay_group_id: string, countryPackId: string, engagement_id: unknown, period_start: string, period_end: string, payDate: string, originalRunId: string, userId: string, now: number, now2: number) { return nativePpStatement('pp_payroll_adjustments_stmt_3').bind(id, companyId, pay_group_id, countryPackId, engagement_id, period_start, period_end, payDate, originalRunId, userId, now, now2); },
        stageCreatePayrollAdjustmentEffect3(id: string, companyId: string, originalRunId: string, originalItemId: string, engagement_id: unknown, sourceRef: string, source: string, value: string, userId: string, now: number) { return nativePpStatement('pp_payroll_adjustments_stmt_4').bind(id, companyId, originalRunId, originalItemId, engagement_id, sourceRef, source, value, userId, now); },
        readEditPayrollAdjustmentRow(runId: string, companyId: string) { return database.prepare("SELECT a.*,r.status,r.submitted_by,r.created_by preparer,r.version,r.pay_date FROM hr_payroll_adjustments a JOIN hr_payroll_runs r ON r.id=a.run_id WHERE a.run_id=? AND a.company_id=?").bind(runId, companyId).first<Row>(); },
        stageEditPayrollAdjustmentEffect(runId: string) { return database.prepare("SELECT run_id FROM hr_payroll_adjustments WHERE run_id=? FOR UPDATE").bind(runId); },
        guard14(key: string, value: "adjustment-edit-version", runId: string, companyId: string, expectedVersion: number) { return assertion(database, key, value, ppRd54RunEvidenceGuard("version=? AND status IN ('draft','calculating','failed','preview') AND submitted_by", " IS NULL"), [runId, companyId, expectedVersion]); },
        stageEditPayrollAdjustmentEffect2(runId: string) { return nativePpStatement('pp_payroll_adjustments_stmt_5').bind(runId); },
        stageEditPayrollAdjustmentEffect3(runId: string) { return nativePpStatement('pp_payroll_adjustments_stmt_6').bind(runId); },
        stageEditPayrollAdjustmentEffect4(now: number, runId: string) { return nativePpStatement('pp_payroll_adjustments_stmt_7').bind(now, runId); },
        readPayrollAdjustmentInputsRow(id: string, company_id: string) { return database.prepare("SELECT a.*,v.id revision_id,v.taxable_arrears_minor,v.non_taxable_arrears_minor,v.social_security_wage_minor,v.time_entries_json,v.reason,v.evidence_ref FROM hr_payroll_adjustments a JOIN hr_payroll_adjustment_revisions v ON v.run_id=a.run_id AND v.revision=a.source_revision WHERE a.run_id=? AND a.company_id=? AND a.active").bind(id, company_id).first<Row>(); },
        readPayrollAdjustmentInputsEngagement(engagement_id: unknown, company_id: string) { return database.prepare(ppRd46ByIdCompanyStatusIn('id,version,person_id,worker_type,employment_type,start_date,end_date,job_title,branch_id,department_id','hr_engagements',"'active','ended'")).bind(engagement_id, company_id).first<Row>(); },
        readPayrollAdjustmentInputsPayee(value: unknown, company_id: string) { return activePayee<Row>(database, value, company_id); },
        readPayrollAdjustmentInputsPriorAdjustments(original_item_id: unknown, id: string) { return database.prepare("SELECT a.run_id,i.result_json,r.input_digest FROM hr_payroll_adjustments a JOIN hr_payroll_runs r ON r.id=a.run_id JOIN hr_payroll_items i ON i.run_id=r.id WHERE a.original_item_id=? AND r.status='posted' AND r.id<>? ORDER BY r.pay_date,r.id").bind(original_item_id, id).all<Row>(); },
        stageCalculatePayrollAdjustmentRunEffect(id: string) { return database.prepare("SELECT id FROM hr_payroll_runs WHERE id=? FOR UPDATE").bind(id); },
        guard23(key: string, value: "adjustment-run-version", id: string, companyId: string, version: number) { return assertion(database, key, value, ppRd54RunEvidenceGuard("version=? AND status IN ('draft','calculating','preview','failed') AND (submitted_by IS NULL OR status='calculating' AND approved_by IS NULL)", ""), [id, companyId, version]); },
        stageCalculatePayrollAdjustmentRunEffect2(id: string) { return nativePpStatement('pp_payroll_adjustments_stmt_8').bind(id); },
        stageCalculatePayrollAdjustmentRunEffect3(value: string, digest: string, now: number, id: string) { return nativePpStatement('pp_payroll_adjustments_stmt_9').bind(value, digest, now, id); },
        stageCalculatePayrollAdjustmentRunEffect4(value: string, id: string, engagementId: string, value2: string, value3: string, gross: number, deductions: number, employer: number, net: number, now: number) { return nativePpStatement('pp_payroll_adjustments_stmt_10').bind(value, id, engagementId, value2, value3, gross, deductions, employer, net, now); },
        readPayrollAdjustmentSourceFreshRow(id: string) {
            return database.prepare(ppRd35PayrollItemsByRun('input_snapshot_json')).bind(id).first<{
                input_snapshot_json: string;
            }>();
        },
        readPayrollAdjustmentPanelRun(runId: string, companyId: string) { return database.prepare(ppRd25ByIdCompany('hr_payroll_runs')).bind(runId, companyId).first<Row>(); },
        readPayrollAdjustmentPanelAdjustments(runId: string, companyId: string) { return database.prepare('SELECT r.id,r.status,r.pay_date,r.version,a.source_ref FROM hr_payroll_runs r JOIN hr_payroll_adjustments a ON a.run_id=r.id WHERE a.original_run_id=? AND a.company_id=? ORDER BY r.created_at,r.id').bind(runId, companyId).all<Row>(); },
        readPayrollAdjustmentPanelSource(runId: string, companyId: string) { return database.prepare('SELECT a.*,v.taxable_arrears_minor,v.non_taxable_arrears_minor,v.social_security_wage_minor,v.time_entries_json,v.reason,v.evidence_ref FROM hr_payroll_adjustments a JOIN hr_payroll_adjustment_revisions v ON v.run_id=a.run_id AND v.revision=a.source_revision WHERE a.run_id=? AND a.company_id=?').bind(runId, companyId).first<Row>(); },
        readPayrollAdjustmentPanelRevisions(runId: string) { return database.prepare(ppRd38SinglePredTail('revision,taxable_arrears_minor,non_taxable_arrears_minor,time_entries_json,reason,created_at', 'hr_payroll_adjustment_revisions', 'run_id', ' ORDER BY revision')).bind(runId).all<Row>(); },
        readPayrollAdjustmentPanelTimeOptions(runId: string, companyId: string, period_start: unknown, period_end: unknown) { return database.prepare("SELECT t.id,t.engagement_id,t.work_date,t.overtime_hours,p.legal_name FROM hr_time_entries t JOIN hr_engagements e ON e.id=t.engagement_id JOIN hr_people p ON p.id=e.person_id JOIN hr_payroll_items i ON i.engagement_id=e.id AND i.run_id=? WHERE t.company_id=? AND t.status='approved' AND t.regular_hours=0 AND t.overtime_hours>0 AND t.work_date BETWEEN ? AND ? AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(i.input_snapshot_json::jsonb->'hours'->'entries') old WHERE old->>'id'=t.id) AND NOT EXISTS(SELECT 1 FROM hr_payroll_adjustment_time_claims c WHERE c.time_entry_id=t.id AND c.active) ORDER BY t.work_date,t.id").bind(runId, companyId, period_start, period_end).all<Row>(); },
        stagePayrollAdjustmentGuardsEffect(id: string) { return database.prepare("SELECT run_id FROM hr_payroll_adjustments WHERE run_id=? FOR UPDATE").bind(id); },
        guard34(key: string, value: "adjustment-revision", id: string, company_id: string, sourceRevision: number, value2: string) { return assertion(database, key, value, "EXISTS(SELECT 1 FROM hr_payroll_adjustments WHERE run_id=? AND company_id=? AND source_revision=? AND source_digest=? AND active)", [id, company_id, sourceRevision, value2]); },
        guard35(key: string, value: "adjustment-current-payee", value2: string, company_id: string, value3: number) { return assertion(database, key, value, PP_RD22_ACTIVE_PERSON_VERSION_GUARD, [value2, company_id, value3]); },
        guard36(key: string, value: "adjustment-current-engagement", value2: string, company_id: string, value3: number) { return assertion(database, key, value, ppRd56EngagementGuard("version=? AND status IN ('active','ended')"), [value2, company_id, value3]); },
        guard37(key: string, value: "adjustment-prior-count", value2: string, id: string, length: number) { return assertion(database, key, value, "(SELECT COUNT(*) FROM hr_payroll_adjustments a JOIN hr_payroll_runs r ON r.id=a.run_id WHERE a.original_item_id=? AND r.status='posted' AND r.id<>?)=?", [value2, id, length]); },
        stagePayrollAdjustmentGuardsEffect2(id: unknown) { return database.prepare("SELECT id FROM hr_time_entries WHERE id=? FOR SHARE").bind(id); },
        guard39(key: string, value: string, value2: string, value3: number, id: string, sourceRevision: number) { return assertion(database, key, value, "EXISTS(SELECT 1 FROM hr_time_entries t JOIN hr_payroll_adjustment_time_claims c ON c.time_entry_id=t.id WHERE t.id=? AND t.version=? AND t.status='approved' AND c.run_id=? AND c.source_revision=? AND c.active)", [value2, value3, id, sourceRevision]); } };
    return createPayrollAdjustmentApplication({ repository, clock: { now: Date.now }, hash: sha256, authorize: requirePermission, prepare: async (holding) => { database = provided ?? (await holdingResources(holding)).write; }, commands: { replay: (...args) => replayCommand(database, ...args), commit: (...args) => nativePpCommit(database, ...args) }, money: (actor, input) => snapshotMoney(database, actor, input), pack: run => thaiPackForRun(database, run), evidence: (run, id) => thaiEvidenceForEmployee(database, run, id), evidenceGuards: (...args) => thaiEvidenceGuards(database, ...args), moduleEnabled: (company, module) => assertProductionModuleEnabled(database, company, module), featureGuards: (...args) => productionFeatureGuard(database, ...args) });
}
async function invoke<Result>(run: () => Promise<Result>) {
    try {
        return await run();
    }
    catch (error) {
        if (error instanceof BusinessRuleError)
            throw new ApiError(error.status, error.code, error.message);
        throw error;
    }
}
export async function originalSource(db: SqlDatabase, companyId: string, runId: string, itemId: string) { return invoke(() => application(db).originalSource(companyId, runId, itemId)); }
export async function createPayrollAdjustment(actor: WorkContext, originalRunId: string, input: z.infer<typeof payrollAdjustmentCreateSchema>, key: string) { return withPayrollPurchasedCommand(actor, { key: key, operation: "people.payroll.adjustment.create", purpose: "settle-existing" }, tx => invoke(() => application(tx).createPayrollAdjustment(actor, originalRunId, input, key))); }
export async function editPayrollAdjustment(actor: WorkContext, runId: string, input: z.infer<typeof payrollAdjustmentEditSchema>, key: string) { return withPayrollPurchasedCommand(actor, { key: key, operation: "people.payroll.adjustment.edit", purpose: "settle-existing" }, tx => invoke(() => application(tx).editPayrollAdjustment(actor, runId, input, key))); }
export async function payrollAdjustmentInputs(db: SqlDatabase, run: PayrollStatutoryRun) { return invoke(() => application(db).payrollAdjustmentInputs(run)); }
export async function calculatePayrollAdjustmentItem(db: SqlDatabase, run: PayrollStatutoryRun) { return invoke(() => application(db).calculatePayrollAdjustmentItem(run)); }
export async function calculatePayrollAdjustmentRun(db: SqlDatabase, actor: WorkContext, run: PayrollStatutoryRun & {
    version: number;
}, key: string) { return invoke(() => application(db).calculatePayrollAdjustmentRun(actor, run, key)); }
export async function payrollAdjustmentSourceFresh(db: SqlDatabase, run: PayrollStatutoryRun) { return invoke(() => application(db).payrollAdjustmentSourceFresh(run)); }
export async function payrollAdjustmentPanel(actor: WorkContext, runId: string) { return withPayrollPurchasedRead(actor, tx => invoke(() => application(tx).payrollAdjustmentPanel(actor, runId))); }
export async function payrollAdjustmentGuards(db: SqlDatabase, key: string, run: PayrollStatutoryRun, input: Awaited<ReturnType<typeof payrollAdjustmentInputs>>) { return invoke(() => application(db).payrollAdjustmentGuards(key, run, input)); }
