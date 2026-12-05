import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { nativePpGuard } from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativePeoplePayrollReadAll,
  nativePeoplePayrollReadPlan,
  PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CASES_HR,
  PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CASES_RESTRICTED,
  PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CLEARANCE_OWNERS,
  PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_LINKED_ACCOUNTS,
  PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_PREPARATION,
  PEOPLE_PAYROLL_RD_IAM_SERVICE_PEOPLE_SCOPE,
  PEOPLE_PAYROLL_RD_ORG_ACTIVE_RESERVATION_DEPARTMENT,
  PEOPLE_PAYROLL_RD_ORG_AUTHORITY_SEAT_OVERVIEW,
  PEOPLE_PAYROLL_RD_ORG_ENGAGEMENT_ACTIVE_LEVEL_ABSENT,
  PEOPLE_PAYROLL_RD_ORG_LEVEL_POLICY_VERSION,
  PEOPLE_PAYROLL_RD_ORG_MANAGER_LEVEL_COMPARE,
  PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGE_BY_POSITION,
  PEOPLE_PAYROLL_RD_ORG_ROSTER_NOTIFY_MANAGERS,
} from './native-people-payroll-read';

/** Organization and Identity Access producer ports (G4 read-tail r71). SQL
 * lives in the PP owner registries; wrappers plan a kind and run it on the
 * caller's open unit. */

export const PP_GUARD_ORG_FLOW_PUBLISHER = 'pp_guard_org_flow_publisher';
export const PP_GUARD_ORG_ENGAGEMENT_LEVEL_ACTIVE = 'pp_guard_org_engagement_level_active';
export const PP_GUARD_ORG_HR_SEAT_PERSON = 'pp_guard_org_hr_seat_person';

type RowClient = {
  query<T = Record<string, unknown>>(sql: string, values: readonly unknown[]): Promise<{ rows: T[] }>;
};

const all = <T>(kind: string, values: unknown[], db: SqlDatabase) => nativePeoplePayrollReadAll<T>(kind, values, db);
const rows = <T>(result: { results: T[] }) => ({ results: result.results });
const first = <T>(result: { results: T[] }) => result.results[0] ?? null;

export function organizationAuthoritySeatOverview<T = Record<string, unknown>>(db: SqlDatabase, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ORG_AUTHORITY_SEAT_OVERVIEW, [companyId], db).then(rows);
}
export function organizationFlowPublisherGuard(key: string, companyId: string, kind: string, scopeId: string, userId: string) {
  return nativePpGuard(PP_GUARD_ORG_FLOW_PUBLISHER, key, 'flow-publisher', [companyId, kind, scopeId, userId]);
}
export function organizationEngagementActiveLevelAbsent<T>(db: SqlDatabase, engagementId: string, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ORG_ENGAGEMENT_ACTIVE_LEVEL_ABSENT, [engagementId, companyId], db).then(rows);
}
export function organizationEngagementLevelActiveGuard(key: string, engagementId: string) {
  return nativePpGuard(PP_GUARD_ORG_ENGAGEMENT_LEVEL_ACTIVE, key, 'engagement-level-active', [engagementId]);
}
export function organizationPositionPackageByPosition<T>(db: SqlDatabase, companyId: string, positionId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGE_BY_POSITION, [companyId, positionId], db).then(first);
}
export async function organizationManagerLevelCompare<T = Record<string, unknown>>(client: RowClient, managerPersonId: string, companyId: string, levelId: string) {
  const plan = await nativePeoplePayrollReadPlan(PEOPLE_PAYROLL_RD_ORG_MANAGER_LEVEL_COMPARE, [managerPersonId, companyId, levelId]);
  if (!plan) throw new ApiError(503, 'PEOPLE_PAYROLL_NATIVE_READ_FAILED', 'The native People Payroll manager-level read is unavailable.');
  const { rows: result } = await executeNativeQuery<{ rows: T[] }>(client, plan);
  return result;
}
export function organizationLevelPolicyVersion<T>(db: SqlDatabase, companyId: string, levelId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ORG_LEVEL_POLICY_VERSION, [companyId, levelId], db).then(first);
}
export function organizationHrSeatPersonGuard(key: string, step: string, companyId: string, personId: string, userId: string) {
  return nativePpGuard(PP_GUARD_ORG_HR_SEAT_PERSON, key, step, [companyId, personId, userId]);
}
export function organizationRosterNotifyManagers<T>(db: SqlDatabase, departmentId: string, companyId: string, companyId2: string, companyId3: string, now: number, now2: number, branchId: string | null, personIds: string) {
  return all<T>(PEOPLE_PAYROLL_RD_ORG_ROSTER_NOTIFY_MANAGERS, [departmentId, companyId, companyId2, companyId3, now, now2, branchId, personIds], db).then(rows);
}
export function organizationActiveReservationDepartment(db: SqlDatabase, companyId: string, departmentId: string) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ORG_ACTIVE_RESERVATION_DEPARTMENT, [companyId, departmentId, departmentId], db)
    .then(result => result.results.length > 0);
}

export function identityServicePeopleScope<T>(db: SqlDatabase, companyId: string, allScope: boolean, scopeNodeId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_SERVICE_PEOPLE_SCOPE, [companyId, allScope, scopeNodeId, scopeNodeId], db).then(rows);
}
export function identityLifecycleCases<T>(db: SqlDatabase, companyId: string, branchId: string | null, branchId2: string | null, departmentId: string | null, departmentId2: string | null, hrView: boolean) {
  return all<T>(hrView ? PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CASES_HR : PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CASES_RESTRICTED,
    [companyId, branchId, branchId2, departmentId, departmentId2], db).then(rows);
}
export function identityLifecyclePreparation<T>(db: SqlDatabase, now: number, companyId: string) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_PREPARATION, [now, companyId], db).then(rows);
}
export function identityLifecycleClearanceOwners<T>(db: SqlDatabase, companyId: string, now: number) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CLEARANCE_OWNERS, [companyId, now], db).then(rows);
}
export function identityLifecycleLinkedAccounts<T>(db: SqlDatabase, companyId: string, personId: string, companyId2: string, personId2: string, companyId3: string, activeOnly: boolean, account: string | null, account2: string | null, connectionId: string | null) {
  return all<T>(PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_LINKED_ACCOUNTS,
    [companyId, personId, companyId2, personId2, companyId3, activeOnly, account, account2, connectionId], db).then(rows);
}
