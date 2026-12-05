import 'server-only';
import { nativePpLock } from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativePeoplePayrollReadAll,
  PEOPLE_PAYROLL_RD_RECOVERY_REQUEST_EMPLOYEE,
  PEOPLE_PAYROLL_RD_RECOVERY_REQUEST_PAID,
  PEOPLE_PAYROLL_RD_RECOVERY_CONSENT_NAME,
  PEOPLE_PAYROLL_RD_RECOVERY_RECOGNIZE_MAPPING,
  PEOPLE_PAYROLL_RD_DRAIN_SCHEDULED_ENGAGEMENTS,
  PEOPLE_PAYROLL_RD_DRAIN_SCHEDULED_INCOMPLETE,
  PEOPLE_PAYROLL_RD_LIFECYCLE_PREPARATION_TASKS,
  PEOPLE_PAYROLL_RD_LIFECYCLE_PREPARATION_TASKS_DIRECTORY,
  PEOPLE_PAYROLL_RD_LIFECYCLE_PUBLISHED_PACKAGE,
  PEOPLE_PAYROLL_RD_LIFECYCLE_POSITION_ENGAGEMENTS,
  PEOPLE_PAYROLL_RD_LIFECYCLE_REVISION_BY_KEY,
  PEOPLE_PAYROLL_RD_RECOVERY_ROW,
  PEOPLE_PAYROLL_RD_LIFECYCLE_GRANT_UNASSIGNED,
  PEOPLE_PAYROLL_RD_EVALUATION_DEFINITION_HISTORY,
  PEOPLE_PAYROLL_RD_EVALUATION_DEFINITION_CURRENT,
  PEOPLE_PAYROLL_RD_EVALUATION_ASSESSMENT,
  PEOPLE_PAYROLL_RD_HOLDING_TEMPLATES_ADOPTED,
  PEOPLE_PAYROLL_RD_HOLDING_TEMPLATE,
  PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_SOURCE_IMAGE,
  PEOPLE_PAYROLL_RD_HIRE_MATCHES,
  PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON,
  PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON,
} from './native-people-payroll-read';

/** Owner-native point-read family (G4 read-tail r67). Each wrapper plans the
 * exact statement in the Rust owner registry and runs it on the caller's open
 * unit; this module carries no SQL. */

export const PP_GUARD_RECOVERY_SOURCE_BOUND = 'pp_guard_recovery_source_bound';
export const PP_GUARD_RECOVERY_OWN_CONSENT = 'pp_guard_recovery_own_consent';
export const PP_GUARD_RECOVERY_RECOGNITION_VERSION = 'pp_guard_recovery_recognition_version';
export const PP_GUARD_EXPENSE_DRAFT_REJECTED = 'pp_guard_expense_draft_rejected';
export const PP_GUARD_EXPENSE_REVIEW_VERSION = 'pp_guard_expense_review_version';
export const PP_GUARD_EXPENSE_APPROVED_VERSION = 'pp_guard_expense_approved_version';
export const PP_GUARD_EXPENSE_POSTED_VERSION = 'pp_guard_expense_posted_version';
export const PP_GUARD_EXPENSE_CANCEL_VERSION = 'pp_guard_expense_cancel_version';
export const PP_GUARD_EXPENSE_ACCOUNTING_VERSION = 'pp_guard_expense_accounting_version';
export const PP_GUARD_EXPENSE_PAYMENT_DRAFT_VERSION = 'pp_guard_expense_payment_draft_version';
export const PP_GUARD_EXPENSE_PAYMENT_DRAFT_COMPANY_VERSION = 'pp_guard_expense_payment_draft_company_version';
export const PP_GUARD_EXPENSE_PAYMENT_CLAIM_VERSION = 'pp_guard_expense_payment_claim_version';
export const PP_GUARD_EXPENSE_GL_RETURN_VERSION = 'pp_guard_expense_gl_return_version';
export const PP_GUARD_EXPENSE_ACCOUNTING_APPROVAL_VERSION = 'pp_guard_expense_accounting_approval_version';
export const PP_GUARD_EXPENSE_DECISION_VERSION = 'pp_guard_expense_decision_version';
export const PP_GUARD_RECOVERY_REVIEW_VERSION = 'pp_guard_recovery_review_version';
export const PP_GUARD_RECOVERY_CURRENT_MAPPING = 'pp_guard_recovery_current_mapping';
export const PP_GUARD_READINESS_PAY_GROUP_VERSION = 'pp_guard_readiness_pay_group_version';
export const PP_GUARD_READINESS_ENGAGEMENT_VERSION = 'pp_guard_readiness_engagement_version';
export const PP_GUARD_READINESS_TIME_ENTRY_ROW = 'pp_guard_readiness_time_entry_row';
export const PP_GUARD_READINESS_ADVANCE_REPAYMENT = 'pp_guard_readiness_advance_repayment';
export const PP_GUARD_READINESS_RUN_PREVIEW = 'pp_guard_readiness_run_preview';

export const PP_LOCK_ADVISORY = 'pp_lock_advisory';
export const PP_LOCK_LIFECYCLE_WORKER_TRY = 'pp_lock_lifecycle_worker_try';
export const PP_LOCK_LIFECYCLE_SCHEDULED_CLAIM = 'pp_lock_lifecycle_scheduled_claim';
export const PP_LOCK_LIFECYCLE_PERSON_ROW = 'pp_lock_lifecycle_person_row';
export const PP_LOCK_LIFECYCLE_ENGAGEMENT_ROW = 'pp_lock_lifecycle_engagement_row';
export const PP_LOCK_LIFECYCLE_CASE_CLAIM = 'pp_lock_lifecycle_case_claim';
export const PP_LOCK_PAY_GROUP_IMAGE_SCHEDULE = 'pp_lock_pay_group_image_schedule';
export const PP_LOCK_PAY_GROUP_IMAGE_RUN = 'pp_lock_pay_group_image_run';
export const PP_LOCK_PAYROLL_PREVIEW_RUN = 'pp_lock_payroll_preview_run';
export const PP_LOCK_RECOVERY_ROW = 'pp_lock_recovery_row';
export const PP_LOCK_LIFECYCLE_PACKAGE_ROW = 'pp_lock_lifecycle_package_row';
export const PP_LOCK_LIFECYCLE_CASE_ROW = 'pp_lock_lifecycle_case_row';
export const PP_LOCK_LIFECYCLE_CASE_PENDING_REVIEW = 'pp_lock_lifecycle_case_pending_review';
export const PP_LOCK_LIFECYCLE_GRANT_ROW = 'pp_lock_lifecycle_grant_row';
export const PP_LOCK_HOLDING_TEMPLATE_ROW = 'pp_lock_holding_template_row';
export const PP_LOCK_LIFECYCLE_SETTINGS_ROW = 'pp_lock_lifecycle_settings_row';

/** QueryResult-compatible caller-unit lock helper. */
export function ppLockRows<T>(
  kind: string, values: readonly unknown[], db: SqlDatabase, companyId = '',
): Promise<{ rows: T[]; rowCount: number | null }> {
  return nativePpLock(kind, values).withContext({ db, companyId }).all<T>()
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

/** First-row caller-unit lock helper with optional column projection. */
export function ppLockFirst<T>(
  kind: string, values: readonly unknown[], db: SqlDatabase, companyId = '', column?: string,
): Promise<T | null> {
  return nativePpLock(kind, values).withContext({ db, companyId }).first<T>(column);
}

export function recoveryRequestEmployee<T>(db: SqlDatabase, engagementId: unknown, companyId: string) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_RECOVERY_REQUEST_EMPLOYEE, [engagementId, companyId], db)
    .then(result => result.results[0] ?? null);
}

export function recoveryRequestPaid<T>(db: SqlDatabase, companyId: string, runId: string, personId: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_RECOVERY_REQUEST_PAID, [companyId, runId, personId], db);
}

export function recoveryConsentName(db: SqlDatabase, personId: unknown, companyId: string, userId: string) {
  return nativePeoplePayrollReadAll<{ legal_name: string }>(PEOPLE_PAYROLL_RD_RECOVERY_CONSENT_NAME, [personId, companyId, userId], db)
    .then(result => result.results[0]?.legal_name ?? null);
}

export function recoveryRecognizeMapping<T>(db: SqlDatabase, companyId: string, payGroupId: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_RECOVERY_RECOGNIZE_MAPPING, [companyId, payGroupId], db)
    .then(result => result.results[0] ?? null);
}

export function drainScheduledEngagements<T>(
  db: SqlDatabase, companyId: string, payGroupId: string, currency: string, periodEnd: string, periodStart: string,
): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_DRAIN_SCHEDULED_ENGAGEMENTS, [
    companyId, payGroupId, currency, periodEnd, periodStart,
  ], db);
}

export function drainScheduledIncomplete(
  db: SqlDatabase, companyId: string, payGroupId: string, currency: string, periodEnd: string,
  periodStart: string, currency2: string, periodStart2: string, periodEnd2: string,
) {
  return nativePeoplePayrollReadAll<{ count: number }>(PEOPLE_PAYROLL_RD_DRAIN_SCHEDULED_INCOMPLETE, [
    companyId, payGroupId, currency, periodEnd, periodStart, currency2, periodStart2, periodEnd2,
  ], db).then(result => result.results[0] ?? null);
}

export function lifecyclePreparationTasks<T>(db: SqlDatabase, companyId: string, hrView: boolean): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(
    hrView ? PEOPLE_PAYROLL_RD_LIFECYCLE_PREPARATION_TASKS : PEOPLE_PAYROLL_RD_LIFECYCLE_PREPARATION_TASKS_DIRECTORY,
    [companyId],
    db,
  );
}

export function lifecyclePublishedPackage<T>(db: SqlDatabase, companyId: unknown, packageId: unknown, revision: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_PUBLISHED_PACKAGE, [companyId, packageId, revision], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function lifecyclePositionEngagements<T>(db: SqlDatabase, companyId: unknown, positionId: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_POSITION_ENGAGEMENTS, [companyId, positionId], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function lifecycleRevisionByKey<T>(db: SqlDatabase, companyId: unknown, packageId: unknown, revision: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_REVISION_BY_KEY, [companyId, packageId, revision], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function recoveryRow<T>(db: SqlDatabase, id: string, companyId: string) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_RECOVERY_ROW, [id, companyId], db)
    .then(result => result.results[0] ?? null);
}

export function lifecycleGrantUnassigned<T>(db: SqlDatabase, id: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_GRANT_UNASSIGNED, [id], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function lifecyclePersonUserSame<T>(db: SqlDatabase, companyId: unknown, personId: unknown, userId: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON, [companyId, personId, userId], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function lifecyclePersonUserOk<T>(db: SqlDatabase, companyId: unknown, personId: unknown, userId: unknown) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON, [companyId, personId, userId], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function evaluationDefinitionRow<T>(
  db: SqlDatabase, id: string, kind: string, companyId: string, value: readonly unknown[], version: number | undefined,
) {
  return nativePeoplePayrollReadAll<T>(
    version ? PEOPLE_PAYROLL_RD_EVALUATION_DEFINITION_HISTORY : PEOPLE_PAYROLL_RD_EVALUATION_DEFINITION_CURRENT,
    version ? [id, kind, companyId, ...value] : [id, kind, companyId],
    db,
  ).then(result => result.results[0] ?? null);
}

export function evaluationAssessmentRow<T>(db: SqlDatabase, assessmentId: string, companyId: string) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EVALUATION_ASSESSMENT, [assessmentId, companyId], db)
    .then(result => result.results[0] ?? null);
}

export function holdingTemplatesAdopted<T>(db: SqlDatabase, companyId: string, holdingId: string | null) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_HOLDING_TEMPLATES_ADOPTED, [companyId, holdingId], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function holdingTemplate<T>(db: SqlDatabase, id: string, holdingId: string | null) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_HOLDING_TEMPLATE, [id, holdingId], db)
    .then(result => ({ rows: result.results, rowCount: result.results.length }));
}

export function lifecycleCaseSourceImage(db: SqlDatabase, id: string) {
  return nativePeoplePayrollReadAll<{ image: string }>(PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_SOURCE_IMAGE, [id], db)
    .then(result => result.results[0]?.image ?? null);
}

export function hireMatches<T>(db: SqlDatabase, companyId: string, email: string) {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_HIRE_MATCHES, [companyId, email], db)
    .then(result => ({ results: result.results }));
}
