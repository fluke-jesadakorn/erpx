import 'server-only';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativePeoplePayrollReadAll,
  PEOPLE_PAYROLL_RD_HR_ACTIVE_CALENDARS,
  PEOPLE_PAYROLL_RD_HR_ACTIVE_POLICIES,
  PEOPLE_PAYROLL_RD_HR_ASSIGNMENTS,
  PEOPLE_PAYROLL_RD_HR_FUTURE_LEAVES,
  PEOPLE_PAYROLL_RD_HR_HOLIDAYS,
  PEOPLE_PAYROLL_RD_IAM_CASE_GRANTS,
  PEOPLE_PAYROLL_RD_IAM_CASE_IMAGE,
  PEOPLE_PAYROLL_RD_IAM_PACKAGE_REVISIONS,
  PEOPLE_PAYROLL_RD_EXEC_PREVIEW_ASSIGNMENT,
  PEOPLE_PAYROLL_RD_EXEC_REPORT_ACCESS,
  PEOPLE_PAYROLL_RD_IAM_ACCESS_PACKAGE,
  PEOPLE_PAYROLL_RD_IAM_ASSIGNMENT_ACTIVE,
  PEOPLE_PAYROLL_RD_IAM_CASE_KIND_COMPANY,
  PEOPLE_PAYROLL_RD_IAM_CASE_KIND_ID,
  PEOPLE_PAYROLL_RD_IAM_ORG_POSITION,
  PEOPLE_PAYROLL_RD_IAM_POSITION_PACKAGE,
  PEOPLE_PAYROLL_RD_BENEFIT_ACTIVE_PERSON,
  PEOPLE_PAYROLL_RD_BENEFIT_READ_IMAGE,
  PEOPLE_PAYROLL_RD_BENEFIT_SOURCE_WITNESS,
  PEOPLE_PAYROLL_RD_ATTACH_ADVANCE_SCOPE,
  PEOPLE_PAYROLL_RD_ATTACH_CASE_SCOPE,
  PEOPLE_PAYROLL_RD_ATTACH_FINAL_PAY_SCOPE,
  PEOPLE_PAYROLL_RD_ATTACH_PERSON_BRANCH,
  PEOPLE_PAYROLL_RD_ATTACH_TASK_SCOPE,
  PEOPLE_PAYROLL_RD_PERSON_EMAIL_LINKED,
  PEOPLE_PAYROLL_RD_PERSON_LEGAL_NAME,
  PEOPLE_PAYROLL_RD_PROJECT_ACTIVE_SOURCES,
  PEOPLE_PAYROLL_RD_PROJECT_ENGAGEMENTS,
  PEOPLE_PAYROLL_RD_PROJECT_PEOPLE,
} from './native-people-payroll-read';

/** Owner-native fixed reads (G4 read-tail r69). Each wrapper plans the exact
 * statement in the Rust registry and runs it on the caller's open unit. */

export const PP_GUARD_EXPENSE_AI_EXISTS = 'pp_guard_expense_ai_exists';
export const PP_GUARD_EXPENSE_PAYMENT_CANCEL_PARENT = 'pp_guard_expense_payment_cancel_parent';
export const PP_GUARD_EXPENSE_PAYMENT_CANCEL_NATIVE_SOURCE = 'pp_guard_expense_payment_cancel_native_source';
export const PP_GUARD_EXPENSE_PAYMENT_CANCEL_TREASURY = 'pp_guard_expense_payment_cancel_treasury';
export const PP_GUARD_ATTACHMENT_SOURCE_PAYROLL_RUN = 'pp_guard_attachment_source_payroll_run';
export const PP_GUARD_ATTACHMENT_SOURCE_PAYROLL_ADVANCE = 'pp_guard_attachment_source_payroll_advance';
export const PP_GUARD_ATTACHMENT_SOURCE_PAYROLL_FINAL_PAY = 'pp_guard_attachment_source_payroll_final_pay';
export const PP_GUARD_ATTACHMENT_SOURCE_EXPENSE_CLAIM = 'pp_guard_attachment_source_expense_claim';
export const PP_GUARD_ATTACHMENT_SOURCE_EXPENSE_PAYMENT = 'pp_guard_attachment_source_expense_payment';
export const PP_GUARD_COMMERCE_EXPENSE_CLAIMANT = 'pp_guard_commerce_expense_claimant';
export const PP_GUARD_COMMERCE_EXPENSE_VERSION = 'pp_guard_commerce_expense_version';
export const PP_GUARD_COMMERCE_EXPENSE_UNCLAIMED = 'pp_guard_commerce_expense_unclaimed';
export const PP_GUARD_PAYROLL_DEDUCTION_SOURCE = 'pp_guard_payroll_deduction_source';
export const PP_GUARD_EVAL_ENGAGEMENT_COMPANY_VERSION = 'pp_guard_eval_engagement_company_version';
export const PP_GUARD_BASE_ATTACHMENT_ASSESSMENT_SCOPED = 'pp_guard_base_attachment_assessment_scoped';
export const PP_GUARD_BASE_ATTACHMENT_ASSESSMENT_UNSCOPED = 'pp_guard_base_attachment_assessment_unscoped';
export const PP_GUARD_BASE_ATTACHMENT_PERSON_SCOPED = 'pp_guard_base_attachment_person_scoped';
export const PP_GUARD_BASE_ATTACHMENT_PERSON_UNSCOPED = 'pp_guard_base_attachment_person_unscoped';
export const PP_GUARD_BASE_ATTACHMENT_LIFECYCLE_SCOPED = 'pp_guard_base_attachment_lifecycle_scoped';
export const PP_GUARD_BASE_ATTACHMENT_LIFECYCLE_UNSCOPED = 'pp_guard_base_attachment_lifecycle_unscoped';
export const PP_GUARD_BASE_ATTACHMENT_CLEARANCE_SCOPED = 'pp_guard_base_attachment_clearance_scoped';
export const PP_GUARD_BASE_ATTACHMENT_CLEARANCE_UNSCOPED = 'pp_guard_base_attachment_clearance_unscoped';
export const PP_GUARD_EXPENSE_PAYMENT_CANCEL_DRAFT = 'pp_guard_expense_payment_cancel_draft';

export const PP_LOCK_ROSTER_ASSIGNMENT_AUTHORITY = 'pp_lock_roster_assignment_authority';
export const PP_TX_CONSTRAINTS_IMMEDIATE = 'pp_tx_constraints_immediate';

const all = <T>(kind: string, values: unknown[], db: SqlDatabase) =>
  nativePeoplePayrollReadAll<T>(kind, values, db);

export function hrHolidays<T>(db: SqlDatabase, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_HR_HOLIDAYS, [companyId], db).then(r => ({ results: r.results }));
}
export function hrAssignments<T>(db: SqlDatabase, companyId: string, engagementId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_HR_ASSIGNMENTS, [companyId, engagementId], db).then(r => ({ results: r.results }));
}
export function hrFutureLeaves<T>(db: SqlDatabase, companyId: string, today: string, companyId2: string, encoded: string) {
  return all<T>(PEOPLE_PAYROLL_RD_HR_FUTURE_LEAVES, [companyId, today, companyId2, encoded], db).then(r => ({ results: r.results }));
}
export function hrActivePolicies<T>(db: SqlDatabase, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_HR_ACTIVE_POLICIES, [companyId], db).then(r => ({ results: r.results }));
}
export function hrActiveCalendars<T>(db: SqlDatabase, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_HR_ACTIVE_CALENDARS, [companyId], db).then(r => ({ results: r.results }));
}
export function projectPeople<T>(db: SqlDatabase, companyId: string, userId: string | null, email: string, personId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_PROJECT_PEOPLE, [companyId, userId, email, personId], db).then(r => ({ results: r.results }));
}
export function projectEngagements<T>(db: SqlDatabase, companyId: string, personId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_PROJECT_ENGAGEMENTS, [companyId, personId], db).then(r => ({ results: r.results }));
}
export function projectActiveSources<T>(db: SqlDatabase, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_PROJECT_ACTIVE_SOURCES, [companyId], db).then(r => ({ results: r.results }));
}
export function iamCaseImage<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_CASE_IMAGE, [companyId, id], db).then(r => r.results[0] ?? null);
}
export function iamCaseGrants<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_CASE_GRANTS, [companyId, id], db).then(r => ({ results: r.results }));
}
export function iamPackageRevisions<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_PACKAGE_REVISIONS, [companyId, id], db).then(r => ({ results: r.results }));
}
export function execReportAccess(db: SqlDatabase, companyId: string, userId: string) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_EXEC_REPORT_ACCESS, [companyId, userId], db).then(r => r.results.length > 0);
}
export function execPreviewAssignment(db: SqlDatabase, companyId: string, userId: string, now: number) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_EXEC_PREVIEW_ASSIGNMENT, [companyId, userId, now], db).then(r => r.results.length > 0);
}
export function iamAccessPackage<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_ACCESS_PACKAGE, [companyId, id], db).then(r => r.results[0] ?? null);
}
export function iamOrgPosition<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_ORG_POSITION, [companyId, id], db).then(r => r.results[0] ?? null);
}
export function iamPositionPackage<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_POSITION_PACKAGE, [companyId, id], db).then(r => r.results[0] ?? null);
}
export function iamCaseKindCompany<T>(db: SqlDatabase, companyId: string, id: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_CASE_KIND_COMPANY, [companyId, id], db).then(r => r.results[0] ?? null);
}
export function iamCaseKindId<T>(db: SqlDatabase, id: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_CASE_KIND_ID, [id, companyId], db).then(r => r.results[0] ?? null);
}
export function iamAssignmentActive(db: SqlDatabase, id: string, companyId: string, userId: string) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_IAM_ASSIGNMENT_ACTIVE, [id, companyId, userId], db)
    .then(r => r.results.length > 0);
}
export function benefitActivePerson<T>(db: SqlDatabase, companyId: string, userId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_BENEFIT_ACTIVE_PERSON, [companyId, userId], db).then(r => r.results[0] ?? null);
}
export function benefitSourceWitness(db: SqlDatabase, companyId: string, personId: string) {
  return all<{ image: string }>(PEOPLE_PAYROLL_RD_BENEFIT_SOURCE_WITNESS, [companyId, personId], db).then(r => r.results[0]?.image ?? null);
}
export function benefitReadImage(db: SqlDatabase, companyId: string, personId: string | null, userId: string) {
  return all<{ image: string }>(PEOPLE_PAYROLL_RD_BENEFIT_READ_IMAGE, [companyId, personId, userId], db).then(r => r.results[0]?.image ?? null);
}
export function attachPersonBranch<T>(db: SqlDatabase, userId: string, targetId: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ATTACH_PERSON_BRANCH, [userId, targetId, companyId], db).then(r => r.results[0] ?? null);
}
export function attachCaseScope<T>(db: SqlDatabase, targetId: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ATTACH_CASE_SCOPE, [targetId, companyId], db).then(r => r.results[0] ?? null);
}
export function attachTaskScope<T>(db: SqlDatabase, targetId: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ATTACH_TASK_SCOPE, [targetId, companyId], db).then(r => r.results[0] ?? null);
}
export function attachAdvanceScope<T>(db: SqlDatabase, userId: string, targetId: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ATTACH_ADVANCE_SCOPE, [userId, targetId, companyId], db).then(r => r.results[0] ?? null);
}
export function attachFinalPayScope<T>(db: SqlDatabase, targetId: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ATTACH_FINAL_PAY_SCOPE, [targetId, companyId], db).then(r => r.results[0] ?? null);
}
export function personLegalName<T>(db: SqlDatabase, id: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_PERSON_LEGAL_NAME, [id, companyId], db).then(r => r.results[0] ?? null);
}
export function personEmailLinked(db: SqlDatabase, companyId: string, email: string) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_PERSON_EMAIL_LINKED, [companyId, email], db)
    .then(r => r.results.length > 0);
}
