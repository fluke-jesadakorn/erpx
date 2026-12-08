import {assertion} from "@erpx/workflow-server/public/command-assertions";
import {identitySnapshotSources as peoplepayrollSnapshotSources} from '@erpx/people-payroll-server/public/identity-snapshot-sources';
import {identityVerifiedContextProjections as organizationFinalOwnerProjections} from "@erpx/organization-server/public/identity-access-verified-context-projections";
const peoplepayrollSources=peoplepayrollSnapshotSources();
const organizationFinalSources=organizationFinalOwnerProjections();
import { createIamAuthority, type IamAuthorityMember } from "@erpx/identity-access-server/application/authority";
import { iamDb } from "@erpx/identity-access-server/public/iam-db";
import { executeNativeAll, executeNativeFirst } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_IAM_AUTHORITY_COMPANY, PC_IAM_AUTHORITY_PLATFORM, PC_IAM_PUBLISHED_ROLE, PC_IAM_ROLES_JSON, planIdentityControlRead, planIdentityStatement } from "./native-control-read-plan";
import { iamMemberVersionProbeSql } from "./read-tail-family-r34";
import { revokedSessionHeadSql } from "./read-tail-family-r36";
import "server-only";
import type { PermissionActor, RoleRevision } from "@erpx/identity-access-ui/lib/iam";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
export async function iamRole(db: SqlDatabase, companyId: string, id: string): Promise<RoleRevision | null> {
    db = iamDb(db);
    const r = await executeNativeFirst<{
        id: string;
        name: string;
        company_id: string;
        published_revision: number;
        built_in: boolean;
        permissions_json: string[];
        grantable_json: string[];
        scopes_json: string[];
        status: string;
    }>(db, await planIdentityControlRead(PC_IAM_PUBLISHED_ROLE, [companyId, id]));
    return r
        ? {
            id: r.id,
            name: r.name,
            companyId: r.company_id,
            revision: r.published_revision,
            builtIn: r.built_in,
            permissions: r.permissions_json,
            grantablePermissions: r.grantable_json,
            scopes: r.scopes_json,
            status: r.status,
        }
        : null;
}
/** Published definitions for a set of assignments, read afresh for this request. */
export async function iamRoles(db: SqlDatabase, companyId: string, ids: readonly string[]): Promise<Map<string, RoleRevision>> {
    const unique = [...new Set(ids)];
    if (!unique.length)
        return new Map();
    const rows = (await executeNativeAll<{
        id: string;
        name: string;
        company_id: string;
        published_revision: number;
        built_in: boolean;
        status: string;
        permissions_json: string[];
        grantable_json: string[];
        scopes_json: string[];
    }>(iamDb(db), await planIdentityControlRead(PC_IAM_ROLES_JSON, [companyId, JSON.stringify(unique)]))).results;
    const roles = new Map<string, RoleRevision>();
    for (const r of rows)
        if (!roles.has(r.id))
            roles.set(r.id, {
                id: r.id, name: r.name, companyId: r.company_id, revision: r.published_revision, builtIn: r.built_in,
                permissions: r.permissions_json, grantablePermissions: r.grantable_json, scopes: r.scopes_json, status: r.status,
            });
    return roles;
}
export async function readIamAuthorityFacts(db: SqlDatabase, companyId: string, userId: string, roleId: string, sessionId?: string) {
    db = iamDb(db);
    // One authoritative snapshot per invocation, never reused across requests or transactions.
    // Keep policy decisions in the application service and mutation guards in the write transaction.
    // PostgreSQL resolves every referenced relation before evaluating CASE.
    // Control has no Holding HR projections; omit those relations for Platform.
    const row = await planIdentityStatement(db, companyId === 'platform' ? PC_IAM_AUTHORITY_PLATFORM : PC_IAM_AUTHORITY_COMPANY, [companyId, userId, roleId, sessionId ?? '', Date.now()]).first<{
            role: RoleRevision | string | null;
            member: IamAuthorityMember | string | null;
            person_id: string | null;
            aliases: string[] | string;
            emergency: { expires_at: number } | null | string;
            hr_appointment: { version: number } | null | string;
        }>();
    if (!row)
        throw new ApiError(500, 'IAM_AUTHORITY_UNAVAILABLE', 'Unable to read current authority.');
    // The legacy SQL driver serializes JSON columns; decode only these declared facts.
    const decode = <T>(value: T | string): T => typeof value === 'string' ? JSON.parse(value) as T : value;
    const facts = {
        role: decode<RoleRevision | null>(row.role),
        member: decode<IamAuthorityMember | null>(row.member),
        person_id: row.person_id,
        aliases: decode<string[]>(row.aliases),
        emergency: decode<{ expires_at: number } | null>(row.emergency),
        hr_appointment: decode<{ version: number } | null>(row.hr_appointment),
    };
    return facts;
}
export async function loadIamAuthority(db: SqlDatabase, companyId: string, userId: string, roleId: string, sessionId?: string): Promise<NonNullable<PermissionActor['iam']>> {
    const facts = await readIamAuthorityFacts(db, companyId, userId, roleId, sessionId);
    return createIamAuthority({
        role: async () => facts.role,
        member: async () => facts.member,
        person: async () => facts.person_id,
        aliases: async () => facts.aliases,
        emergency: async (_companyId, _userId, _sessionId, now) =>
            facts.emergency && Number(facts.emergency.expires_at) > now ? facts.emergency : null,
        hrAppointment: async () => facts.hr_appointment,
        now: Date.now,
        error: (status, code, message) => new ApiError(status, code, message),
    })(companyId, userId, roleId, sessionId);
}
/** Rechecked in the same transaction as the business mutation. */
export function iamMutationGuards(db: SqlDatabase, actor: PermissionActor & {
    userId: string;
    assignmentId: string;
    companyId: string;
    authority?: {
        sessionId: string;
    };
}, key: string): SqlStatement[] {
    db = iamDb(db);
    const iam = actor.iam;
    return [
        assertion(db,key,"iam-current-authority",`
 NOT EXISTS(${revokedSessionHeadSql('?::text','?::text','?::text','unaliased-session-first')})
 AND (?::integer IS NULL OR EXISTS(SELECT 1 FROM assignments WHERE id=?::text AND version=?::bigint))
 AND iam_assignment_active(?::text,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
 AND NOT EXISTS(SELECT 1 FROM iam_members m LEFT JOIN iam_identities i ON i.id=m.identity_id LEFT JOIN iam_connections c ON c.id=m.connection_id WHERE m.company_id=?::text AND m.user_id=?::text AND (m.status!='active' OR (?::integer IS NOT NULL AND m.version!=?::bigint) OR (m.login_policy='directory' AND (i.enabled IS DISTINCT FROM true OR c.status IS DISTINCT FROM 'active' OR i.observed_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint-300000))))
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
 AND (?::integer IS NULL OR COALESCE((${iamMemberVersionProbeSql('cast')}),0)=?::bigint)
 AND EXISTS(SELECT 1 FROM iam_roles WHERE id=?::text AND company_id IN ('*',?::text) AND status='active' AND (?::integer IS NULL OR published_revision=?::bigint))
`,[actor.authority?.sessionId ?? null,actor.companyId,actor.userId,iam?.queuedAssignmentVersion ?? null,actor.assignmentId,iam?.queuedAssignmentVersion ?? null,actor.assignmentId,actor.companyId,actor.userId,iam?.identityVersion ?? null,iam?.identityVersion ?? null,iam?.emergencyUntil ?? null,iam?.emergencyUntil ?? null,iam?.identityVersion ?? null,actor.companyId,actor.userId,iam?.identityVersion ?? null,actor.role,actor.companyId,iam?.roleRevision ?? null,iam?.roleRevision ?? null]),
        ...(iam?.hrAppointmentVersion === undefined ? [] : [assertion(db,key,"hr-appointment-current",` EXISTS(
      SELECT 1 ${organizationFinalSources.iam_store_authority_seats_s_from} ${peoplepayrollSources.iam_store_hr_people_p_join} ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL
      ${peoplepayrollSources.iam_store_hr_engagements_e_join} ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active'
      WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint
      AND iam_same_person(p.user_id,?,s.company_id))`,[actor.companyId,actor.companyId,iam.hrAppointmentVersion,actor.userId])]),
    ];
}
