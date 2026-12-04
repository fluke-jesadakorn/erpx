import 'server-only';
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
