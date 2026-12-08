import { finalRootOwnerProjectionSources as collaborationProjectionSources } from "@erpx/collaboration-server/public/final-root-owner-projection-sources";
import { createValidateServiceScope, createRequireServiceOwner } from "@erpx/support-server/application/service-access";
export { inServiceWorkspace } from "@erpx/support-server/domain/service-access";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
// Database-only domain code shared by the Next.js server and jobs Worker.
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { RecordScope } from "@erpx/operations-server/public/staff-policy";
import { companyAuthority } from "@erpx/operations-server/public/staff-policy";
import { expenseAuthoritySnapshot } from "@erpx/people-payroll-server/public/expense-routing";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {assertionPlan} from "@erpx/workflow-server/public/command-assertions";
import { nativeSupportReadAll, nativeSupportReadFirst, nativeSupportGuardPlan, SUPPORT_RD_SERVICE_SCOPE_COMPANY, SUPPORT_RD_SERVICE_SCOPE_BRANCH, SUPPORT_RD_SERVICE_SCOPE_DEPARTMENT, SUPPORT_RD_SERVICE_MEMBER, SUPPORT_RD_COMPANY_MEMBER, SUPPORT_RD_SERVICE_TEAM_SNAPSHOT, SUPPORT_GD_SERVICE_TEAM_AUTHORITY } from "@erpx/support-server/adapters/native-support-read";
/** Scoped service-membership probe. The active-assignment read is planned by
 * the native owner as `support_rd_service_member`; only the four scope scalars
 * cross the wire and no TypeScript SQL remains. */
export async function serviceMember(db: SqlDatabase, scope: RecordScope, userId: string) {
    return Boolean((await nativeSupportReadAll(SUPPORT_RD_SERVICE_MEMBER, [scope.company_id, userId, scope.branch_id, scope.department_id], db)).results[0]);
}
/** Company-membership probe. The active-assignment read is planned by the
 * native owner as `support_rd_company_member`; only the Company and user ids
 * cross the wire and no TypeScript SQL remains. */
export async function companyMember(db: SqlDatabase, companyId: string, userId: string) {
    return Boolean((await nativeSupportReadAll(SUPPORT_RD_COMPANY_MEMBER, [companyId, userId], db)).results[0]);
}
/** Native active-organization-node scope probes. The company and branch kinds
 * carry the closed Organization node projection with the active/kind predicates
 * as fixed native SQL and two binds; the department kind adds the original
 * `branch_id IS NOT DISTINCT FROM ?` scope match as a third bind. Only scalar
 * node/company/branch ids cross the wire and the native service scope authority
 * remains. */
export function nativeValidateServiceScope(db: SqlDatabase) {
    const node = (kind: string, values: readonly unknown[]) =>
        nativeSupportReadAll<{ '1': number }>(kind, values, db).then(result => Boolean(result.results[0]));
    return createValidateServiceScope({ error: violation => new ApiError(violation.status, violation.code, violation.message), member: (scope, userId) => serviceMember(db, scope, userId),
        async company(companyId) { return node(SUPPORT_RD_SERVICE_SCOPE_COMPANY, [companyId, companyId]); },
        async branch(companyId, branchId) { return node(SUPPORT_RD_SERVICE_SCOPE_BRANCH, [branchId, companyId]); },
        async department(companyId, branchId, departmentId) { return node(SUPPORT_RD_SERVICE_SCOPE_DEPARTMENT, [departmentId, companyId, branchId]); },
    });
}
export async function validateServiceScope(db: SqlDatabase, actor: WorkContext, scope: RecordScope) { return nativeValidateServiceScope(db)(actor, scope); }
export async function serviceOwner(db: SqlDatabase, actor: WorkContext) {
    return companyAuthority(db, actor, ["holding_owner"]);
}
export async function requireServiceOwner(db: SqlDatabase, actor: WorkContext) { return createRequireServiceOwner({ owner: actor => serviceOwner(db, actor), error: violation => new ApiError(violation.status, violation.code, violation.message) })(actor); }
/** One parameterized team-set aggregate family: teams/members/coverage differ
 * only by table, projected fields and order. Rendering stays byte-identical and
 * the native service-team authority snapshot remains the authority. */
export async function serviceAuthoritySnapshot(db: SqlDatabase, companyId: string) {
    const authority = await expenseAuthoritySnapshot(db, companyId);
    const args = [companyId, companyId, companyId, companyId];
    const row = await nativeSupportReadFirst<{snapshot:string}>(SUPPORT_RD_SERVICE_TEAM_SNAPSHOT, args, db);
    const guard = await nativeSupportGuardPlan(SUPPORT_GD_SERVICE_TEAM_AUTHORITY, [...args, row!.snapshot]);
    return (key: string) => [
        authority.guard(key, "service-member-authority"),
        assertionPlan(db, key, "service-team-authority", guard),
    ];
}
