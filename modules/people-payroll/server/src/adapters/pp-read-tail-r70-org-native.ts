import 'server-only';
import { nativePpGuard } from '@erpx/people-payroll-server/adapters/native-people-payroll-command';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativePeoplePayrollReadAll,
  PEOPLE_PAYROLL_RD_IAM_PERSON_COMPANY_USER,
  PEOPLE_PAYROLL_RD_TECH_VERIFIED_USERS,
  PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY,
  PEOPLE_PAYROLL_RD_ORG_ACTIVE_ENGAGEMENT_COUNT_SCOPE,
  PEOPLE_PAYROLL_RD_ORG_ACTIVE_ENGAGEMENT_DEPARTMENT,
  PEOPLE_PAYROLL_RD_ORG_AUTHORITY_PEOPLE,
  PEOPLE_PAYROLL_RD_ORG_CHANNEL_MEMBER,
  PEOPLE_PAYROLL_RD_ORG_DEPARTMENT_POWER_KINDS,
  PEOPLE_PAYROLL_RD_ORG_DIRECTORY_PERSON,
  PEOPLE_PAYROLL_RD_ORG_LEAVE_DEFAULT_CATALOG,
  PEOPLE_PAYROLL_RD_ORG_LEVEL_POLICY,
  PEOPLE_PAYROLL_RD_ORG_MANAGER_LEVEL_PROBE,
  PEOPLE_PAYROLL_RD_ORG_PAYROLL_PEOPLE_ROWS,
  PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGES_BY_PACKAGE,
  PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGES_BY_POSITION,
  PEOPLE_PAYROLL_RD_ORG_ROSTER_ESCALATION_DEPARTMENTS,
  PEOPLE_PAYROLL_RD_PAYROLL_RECOMMENDED_LEAVE,
} from './native-people-payroll-read';

/** Organization/Identity Access producer ports (G4 read-tail r70). SQL lives
 * in the owner Rust registries; wrappers plan a kind and run it on the caller's
 * open unit. */

export const PP_GUARD_ORG_AUTHORITY_HOLDER = 'pp_guard_org_authority_holder';
export const PP_GUARD_ORG_HR_APPOINTMENT_USER = 'pp_guard_org_hr_appointment_user';
export const PP_GUARD_ORG_ACTIVE_LEVEL_ENGAGEMENT = 'pp_guard_org_active_level_engagement';
export const PP_GUARD_ORG_PERSON_ACTIVE_LEVEL = 'pp_guard_org_person_active_level';

const all = <T>(kind: string, values: unknown[], db: SqlDatabase) => nativePeoplePayrollReadAll<T>(kind, values, db);
const rows = <T>(result: SqlResult<T>) => ({ results: result.results });

export function organizationDepartmentPowerKinds(db: SqlDatabase, companyId: string, scopeId: string, personId: string, now: number) {
  return all<{ kind: string }>(PEOPLE_PAYROLL_RD_ORG_DEPARTMENT_POWER_KINDS, [companyId, scopeId, personId, now], db)
    .then(result => rows(result).results.map(row => row.kind));
}
export function organizationAuthorityPeople(db: SqlDatabase, companyId: string, userId: string) {
  return all<{ id: string }>(PEOPLE_PAYROLL_RD_ORG_AUTHORITY_PEOPLE, [companyId, userId], db).then(result => result.results[0]?.id ?? null);
}
export function organizationChannelMemberIds(db: SqlDatabase, companyId: string, userId: string) {
  return all<{ id: string }>(PEOPLE_PAYROLL_RD_ORG_CHANNEL_MEMBER, [companyId, userId], db).then(result => result.results.map(row => row.id));
}
export function organizationActiveEngagementDepartment(db: SqlDatabase, companyId: string, departmentId: string) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ORG_ACTIVE_ENGAGEMENT_DEPARTMENT, [companyId, departmentId], db).then(rows);
}
export function organizationActiveEngagementCountScope(db: SqlDatabase, companyId: string, branchId: string | null, departmentId: string | null) {
  return all<{ count: number }>(PEOPLE_PAYROLL_RD_ORG_ACTIVE_ENGAGEMENT_COUNT_SCOPE, [companyId, branchId, departmentId], db).then(result => Number(result.results[0]?.count ?? 0));
}
export function organizationPayrollPeopleRows(db: SqlDatabase, companyId: string, branchId: string | null, branchId2: string | null, departmentId: string | null, departmentId2: string | null, value: string | null, value2: string | null, value3: string | null, value4: string | null, value5: string | null) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ORG_PAYROLL_PEOPLE_ROWS, [companyId, branchId, branchId2, departmentId, departmentId2, value, value2, value3, value4, value5], db).then(rows);
}
export function organizationDirectoryPerson(db: SqlDatabase, value: string | null, value2: string | null, personId: string, companyId: string, value3: string | null, value4: string | null, branchId: string | null, branchId2: string | null, departmentId: string | null, departmentId2: string | null) {
  return all<Record<string, string | number | null>>(PEOPLE_PAYROLL_RD_ORG_DIRECTORY_PERSON, [value, value2, personId, companyId, value3, value4, branchId, branchId2, departmentId, departmentId2], db).then(result => result.results[0] ?? null);
}
export function organizationPositionPackagesByPackage(db: SqlDatabase, companyId: string, packageId: string) {
  return all<{ id: string; title: string; version: number }>(PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGES_BY_PACKAGE, [companyId, packageId], db).then(rows);
}
export function organizationPositionPackagesByPosition(db: SqlDatabase, companyId: string) {
  return all<Record<string, unknown>>(PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGES_BY_POSITION, [companyId], db).then(rows);
}
export function organizationManagerLevelProbe(db: SqlDatabase, id: string, companyId: string) {
  return all<{ level_number: number }>(PEOPLE_PAYROLL_RD_ORG_MANAGER_LEVEL_PROBE, [id, companyId], db).then(result => result.results[0]?.level_number ?? null);
}
export function organizationLevelPolicy(db: SqlDatabase, companyId: string, levelId: string) {
  return all<{ level_name: string; annual_days: number; sick_days: number }>(PEOPLE_PAYROLL_RD_ORG_LEVEL_POLICY, [companyId, levelId], db).then(result => result.results[0] ?? null);
}
export function organizationRosterEscalationDepartments(db: SqlDatabase) {
  return all<{ company_id: string; department_id: string; branch_id: string | null }>(PEOPLE_PAYROLL_RD_ORG_ROSTER_ESCALATION_DEPARTMENTS, [], db).then(rows);
}
export function organizationLeaveDefaultCatalog(db: SqlDatabase, companyId: string) {
  return all<{ level_id: string; version: number; policy_version_id: string; name: string; effective_from: string; annual_days: number; sick_days: number }>(PEOPLE_PAYROLL_RD_ORG_LEAVE_DEFAULT_CATALOG, [companyId], db).then(rows);
}
export function organizationPayrollRecommendedLeave(db: SqlDatabase, companyId: string, levelId: string) {
  return all<{ name: string; version: number; annual_days: number; sick_days: number }>(PEOPLE_PAYROLL_RD_PAYROLL_RECOMMENDED_LEAVE, [companyId, levelId], db).then(result => result.results[0] ?? null);
}
export function organizationLifecyclePriorPolicy(db: SqlDatabase, companyId: string, engagementId: string, date: string) {
  return all<{ id: string; effective_from: string; effective_to: string | null; policy_key: string }>(PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY, [companyId, engagementId, date], db).then(result => result.results[0] ?? null);
}
export function identityPersonCompanyUser(db: SqlDatabase, id: string, companyId: string, userId: string) {
  return all<{ id: string }>(PEOPLE_PAYROLL_RD_IAM_PERSON_COMPANY_USER, [id, companyId, userId], db).then(result => result.results[0]?.id ?? null);
}
export function verifiedProvisioningUsers(db: SqlDatabase, companyId: string, personId: string, account: string, connectionId: string) {
  return all<{ user_id: string }>(PEOPLE_PAYROLL_RD_TECH_VERIFIED_USERS, [companyId, personId, companyId, personId, companyId, account, connectionId], db)
    .then(result => result.results.map(row => row.user_id));
}

export function organizationAuthorityHolderGuard(key: string, companyId: string, scopeId: string, kind: string, userId: string) {
  return nativePpGuard(PP_GUARD_ORG_AUTHORITY_HOLDER, key, 'authority-holder', [companyId, scopeId, kind, userId]);
}
export function organizationHrAppointmentUserGuard(key: string, companyId: string, scopeId: string, version: number, userId: string) {
  return nativePpGuard(PP_GUARD_ORG_HR_APPOINTMENT_USER, key, 'hr-appointment-user', [companyId, scopeId, version, userId]);
}
export function organizationActiveLevelEngagementGuard(key: string, engagementId: string) {
  return nativePpGuard(PP_GUARD_ORG_ACTIVE_LEVEL_ENGAGEMENT, key, 'active-level', [engagementId]);
}
export function organizationPersonActiveLevelGuard(key: string, personId: string) {
  return nativePpGuard(PP_GUARD_ORG_PERSON_ACTIVE_LEVEL, key, 'active-level', [personId]);
}
