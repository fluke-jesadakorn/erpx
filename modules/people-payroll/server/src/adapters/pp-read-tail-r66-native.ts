import 'server-only';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativePeoplePayrollReadAll,
  PEOPLE_PAYROLL_RD_EXPENSE_DECISIONS,
  PEOPLE_PAYROLL_RD_EXPENSE_PEOPLE_OPTIONS,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSALS,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_EXISTING,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSAL_ROW,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_LEASE,
  PEOPLE_PAYROLL_RD_EXPENSE_AI_QUEUED,
  PEOPLE_PAYROLL_RD_TECH_APPLICATIONS,
  PEOPLE_PAYROLL_RD_TECH_ACTIVE_APPLICATIONS,
  PEOPLE_PAYROLL_RD_TECH_ENGAGEMENT,
  PEOPLE_PAYROLL_RD_TECH_RESTORATION_PLACEMENT,
  PEOPLE_PAYROLL_RD_TECH_POSITION_PACKAGE,
  PEOPLE_PAYROLL_RD_TECH_PACKAGE_REVISION,
  PEOPLE_PAYROLL_RD_TECH_PERSON_IN_PROGRESS,
  PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON,
  PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON,
  PEOPLE_PAYROLL_RD_TECH_DUE_OPERATIONS,
  PEOPLE_PAYROLL_RD_TECH_RESTORED_PLACEMENT,
  PEOPLE_PAYROLL_RD_LIFECYCLE_JOB_SAVED,
  PEOPLE_PAYROLL_RD_LIFECYCLE_COMPENSATION_EXISTS,
  PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY,
  PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ACTIVE,
} from './native-people-payroll-read';

/** Owner-native point-read family (G4 read-tail r66). Each wrapper plans the
 * exact statement in the Rust owner registry and runs it on the caller's open
 * unit; this module carries no SQL. */
export function expenseDecisions<T>(db: SqlDatabase, companyId: string, expenseId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_DECISIONS, [companyId, expenseId], db);
}

export function expensePeopleOptions<T>(
  db: SqlDatabase, companyId: string, userId: string,
  branchId: string | null, departmentId: string | null, manage: number,
): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_PEOPLE_OPTIONS, [
    companyId, userId, branchId, branchId, departmentId, departmentId, manage,
  ], db);
}

export function expenseAiProposals<T>(db: SqlDatabase, expenseId: string, companyId: string, paymentDraftId: string | null): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSALS, [expenseId, companyId, paymentDraftId], db);
}

export function expenseAiExisting<T>(
  db: SqlDatabase, companyId: string, expenseId: string, paymentDraftId: string | null,
  stage: string, sourceVersion: number, digest: string, providerJson: string, actorJson: string,
): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_AI_EXISTING, [
    companyId, expenseId, paymentDraftId, stage, sourceVersion, digest, providerJson, actorJson,
  ], db);
}

export function expenseAiProposalRow<T>(db: SqlDatabase, id: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSAL_ROW, [id], db);
}

export function expenseAiLease<T>(db: SqlDatabase, id: string, lease: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_AI_LEASE, [id, lease], db);
}

export function expenseAiQueued<T>(db: SqlDatabase, now: number, expenseId: string | null): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_EXPENSE_AI_QUEUED, [now, expenseId, expenseId], db);
}

export function techApplications<T>(db: SqlDatabase, companyId: string, observedNow: number): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_APPLICATIONS, [observedNow, companyId], db);
}

export function techActiveApplications<T>(db: SqlDatabase, companyId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_ACTIVE_APPLICATIONS, [companyId], db);
}

export function techEngagement<T>(db: SqlDatabase, engagementId: string, companyId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_ENGAGEMENT, [engagementId, companyId], db);
}

export function techRestorationPlacement<T>(db: SqlDatabase, companyId: string, engagementId: string, personId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_RESTORATION_PLACEMENT, [companyId, engagementId, companyId, personId], db);
}

export function techPositionPackage<T>(db: SqlDatabase, companyId: string, positionId: string | null): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_POSITION_PACKAGE, [companyId, positionId], db);
}

export function techPackageRevision<T>(db: SqlDatabase, companyId: string, packageId: string, revision: number | null): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_PACKAGE_REVISION, [companyId, packageId, revision], db);
}

export function techPersonInProgress<T>(db: SqlDatabase, companyId: string, personId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_PERSON_IN_PROGRESS, [companyId, personId], db);
}

export function techReviewerIsPerson<T>(db: SqlDatabase, companyId: string, personId: string, userId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON, [companyId, personId, userId], db);
}

export function techGrantUserIsPerson<T>(db: SqlDatabase, companyId: string, personId: string, userId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON, [companyId, personId, userId], db);
}

export function techDueOperations<T>(db: SqlDatabase): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_DUE_OPERATIONS, [], db);
}

export function techRestoredPlacement<T>(db: SqlDatabase, companyId: string, engagementId: string, cutoff: number): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_TECH_RESTORED_PLACEMENT, [companyId, engagementId, cutoff], db);
}

export function lifecycleJobSaved<T>(db: SqlDatabase, id: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_JOB_SAVED, [id], db);
}

export function lifecycleCompensationExists<T>(db: SqlDatabase, engagementId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_COMPENSATION_EXISTS, [engagementId], db);
}

export function lifecyclePriorPolicy<T>(db: SqlDatabase, companyId: string, engagementId: string, date: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY, [companyId, engagementId, date], db);
}

export function lifecycleCaseActive<T>(db: SqlDatabase, id: string, now: number): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ACTIVE, [id, now], db);
}
