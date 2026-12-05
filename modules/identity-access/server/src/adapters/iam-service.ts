import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { executeNativeQuery, nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import { PC_EMERGENCY_MEMBER_PAIR, PC_INDEPENDENT_REVIEW_LOCK, PC_ROLE_ALLOWS_ALLOWED, PC_ROLE_LOCK, PC_SAME_PERSON_QUERY, PC_USER_ID_ATTRIBUTE, planIdentityControlRead } from "./native-control-read-plan";
import { grantTransaction } from '@erpx/identity-access-server/adapters/iam-grant-transaction';
import {preparePeopleLifecycleIamReview} from "@erpx/people-payroll-server/public/iam-purchases";
import {identitySnapshotSources as organizationSnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
const organizationSources=organizationSnapshotSources();
import { createIamServiceCommands, type IamServiceTransaction } from '@erpx/identity-access-server/application/iam-service-commands';
const extensionClients = new WeakMap<IamServiceTransaction, PoolClient>();
import { iamDb } from "@erpx/identity-access-server/public/iam-db";
import "server-only";
import { z } from "zod";
import type { PoolClient, QueryResult } from "pg";
import { iamCommand } from "@erpx/identity-access-server/public/iam-transactions";
import { type IamActor, iamPermission, assertCompanyScope } from "@erpx/identity-access-server/public/iam-context";
import { requirePermission } from "@erpx/identity-access-server/public/iam-permissions";
import { requireFreshMfa } from "@erpx/identity-access-server/public/iam-mfa";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { runtimeEnv } from "@erpx/platform-runtime-server/public/runtime";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
export { roleInput, grantInput, reviewInput } from '@erpx/identity-access-server/domain/iam-service';
import { grantInput, reviewInput } from '@erpx/identity-access-server/domain/iam-service';
import type { IamReviewFact, IamRoleFact } from '@erpx/identity-access-server/domain/iam-service';

async function review(client: PoolClient, actor: IamActor, kind: string, payload: unknown, reason: string) { return serviceCommands().review(serviceTransaction(client, actor), actor, kind, payload, reason); }
export async function grantIamAccess(db: PostgresDatabase, actor: IamActor, input: z.infer<typeof grantInput>, key: string) { return serviceCommands(db).grantIamAccess(actor, input, key); }
export async function revokeIamAssignment(db: PostgresDatabase, actor: IamActor, id: string, version: number, reason: string, key: string) { return serviceCommands(db).revokeIamAssignment(actor, id, version, reason, key); }
export async function applyIamRevocation(c: PoolClient, actor: IamActor, id: string, version: number, reason: string, approved = false) { return serviceCommands().applyIamRevocation(serviceTransaction(c, actor), actor, id, version, reason, approved); }
export async function decideIamReview(db: PostgresDatabase, actor: IamActor, id: string, input: z.infer<typeof reviewInput>, key: string, applyExtension?: (c: PoolClient, kind: string, payload: Record<string, unknown>) => Promise<void>, rejectExtension?: (c: PoolClient, kind: string, payload: Record<string, unknown>) => Promise<void>) { return serviceCommands(db,c=>preparePeopleLifecycleIamReview(c,actor,id,input.decision,key)).decideIamReview(actor, id, input, key, applyExtension ? async (tx, kind, payload) => applyExtension(extensionClients.get(tx)!, kind, payload) : undefined, rejectExtension ? async (tx, kind, payload) => rejectExtension(extensionClients.get(tx)!, kind, payload) : undefined); }
export { review as proposeIamReview };
function serviceTransaction(c: PoolClient, actor: IamActor): IamServiceTransaction {
    return { ...grantTransaction(c, actor),
insertIndependentReview: async (facts) => {
            const { id, kind, payload, observedNow, reason } = facts;
            return void await nativeIdentityWrite("w_79a0164b4d68", [
                id,
                actor.companyId,
                kind,
                JSON.stringify({
                    ...(payload as Record<string, unknown>),
                    authorizingAssignmentId: actor.assignmentId,
                }),
                actor.userId,
                actor.iam?.personId ?? actor.userId,
                observedNow,
                reason,
            ]);
        },
lockRevokedAssignment: async (facts) => {
            const { id } = facts;
            return (await c.query(`SELECT * FROM ${actor.platform ? "platform_assignments" : "assignments"} WHERE id=$1 ${actor.platform ? "" : "AND company_id=$2"} FOR UPDATE`, actor.platform ? [id] : [id, actor.companyId])).rows[0] ?? null;
        },
revokeSamePerson: async (facts) => {
            const { row } = facts;
            const plan = await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                row.user_id,
                actor.userId,
                actor.companyId,
            ]);
            return (await executeNativeQuery<QueryResult<{ same?: boolean; ok?: boolean; allowed?: boolean; active?: boolean }>>(c, plan)).rows[0]!;
        },
revokeRecoveryMember: async (facts) => {
            const { row } = facts;
            const plan = await planIdentityControlRead(PC_EMERGENCY_MEMBER_PAIR, [actor.companyId, row.user_id]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rowCount;
        },
otherRecoveryAdministrators: async (facts) => {
            const { row, observedNow } = facts;
            return (await c.query(`SELECT 1 FROM iam_members m JOIN ${actor.platform ? "platform_assignments" : "assignments"} a ON a.user_id=m.user_id WHERE m.company_id=$1 AND m.user_id!=$2 AND m.login_policy='emergency' AND m.status='active' AND a.role=$3 AND iam_assignment_active(a.id,$4) ${actor.platform ? "" : "AND a.company_id=m.company_id"}`, [
                actor.companyId,
                row.user_id,
                actor.platform ? "platform_admin" : "holding_owner",
                observedNow,
            ])).rowCount;
        },
otherAdministrators: async (facts) => {
            const { row, observedNow } = facts;
            return (await c.query(`SELECT id FROM ${actor.platform ? "platform_assignments" : "assignments"} WHERE role=$1 AND user_id!=$2 AND iam_assignment_active(id,$3) ${actor.platform ? "" : "AND company_id=$4"} FOR UPDATE`, actor.platform
                ? [row.role, row.user_id, observedNow]
                : [row.role, row.user_id, observedNow, actor.companyId])).rows;
        },
revokeAssignment: async (facts) => {
            const { observedNow, id } = facts;
            return void await c.query(`UPDATE ${actor.platform ? "platform_assignments" : "assignments"} SET revoked_at=$1,version=version+1 WHERE id=$2`, [observedNow, id]);
        },
clearRevokedWorkSelection: async (facts) => {
            const { id } = facts;
            return void await nativeIdentityWrite("w_c776f688394b", [actor.companyId, id]);
        },
lockIndependentReview: async (facts) => {
            const { id } = facts;
            const plan = await planIdentityControlRead(PC_INDEPENDENT_REVIEW_LOCK, [id, actor.companyId]);
            return (await executeNativeQuery<QueryResult<IamReviewFact>>(c, plan)).rows[0] ?? null;
        },
independentSamePerson: async (facts) => {
            const { r } = facts;
            const plan = await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                r.created_by,
                actor.userId,
                actor.companyId,
            ]);
            return (await executeNativeQuery<QueryResult<{ same?: boolean; ok?: boolean; allowed?: boolean; active?: boolean }>>(c, plan)).rows[0]!;
        },
branchCoversReview: async (facts) => {
            const { p } = facts;
            return (await c.query(`SELECT 1 ${organizationSources.iam_service_organization_nodes_from} WHERE id=$1 AND company_id=$2 AND branch_id=$3`, [p.scopeNodeId, actor.companyId, actor.scopeNodeId])).rowCount;
        },
proposerCurrentAuthority: async (facts) => {
            const { p, r, observedNow } = facts;
            return (await c.query(`SELECT a.role,v.grantable_json FROM ${actor.platform ? "platform_assignments" : "assignments"} a JOIN iam_roles r ON r.id=a.role AND r.company_id IN ('*',$2) AND r.status='active' JOIN iam_role_revisions v ON v.company_id=r.company_id AND v.role_id=r.id AND v.revision=r.published_revision WHERE a.id=$1 AND a.user_id=$3 AND iam_assignment_active(a.id,$4) AND iam_principal_active(a.user_id,$2,$4)`, [
                p.authorizingAssignmentId,
                actor.companyId,
                r.created_by,
                observedNow,
            ])).rows[0] ?? null;
        },
proposerHasPermission: async (facts) => {
            const { original, required } = facts;
            const plan = await planIdentityControlRead(PC_ROLE_ALLOWS_ALLOWED, [
                original.role,
                actor.companyId,
                iamPermission(actor, required),
            ]);
            return (await executeNativeQuery<QueryResult<{ same?: boolean; ok?: boolean; allowed?: boolean; active?: boolean }>>(c, plan)).rows[0]!;
        },
reviewerAffectedByRole: async (facts) => {
            const { p, observedNow } = facts;
            return (await c.query(`SELECT 1 FROM ${actor.platform ? "platform_assignments" : "assignments"} WHERE role=$1 AND iam_assignment_active(id,$2) AND iam_same_person(user_id,$3,$4) ${actor.platform ? "" : "AND company_id=$4"}`, [p.id, observedNow, actor.userId, actor.companyId])).rowCount;
        },
lockRolePublication: async (facts) => {
            const { p } = facts;
            const plan = await planIdentityControlRead(PC_ROLE_LOCK, [actor.companyId, p.id]);
            return (await executeNativeQuery<QueryResult<IamRoleFact>>(c, plan)).rows[0] ?? null;
        },
publishRoleRevision: async (facts) => {
            const { p } = facts;
            return void await nativeIdentityWrite("w_f8fd74c3cf17", [p.revision, p.name, actor.companyId, p.id]);
        },
invalidateRoleAssignments: async (facts) => {
            const { p } = facts;
            return void await c.query(`UPDATE ${actor.platform ? "platform_assignments" : "assignments"} SET version=version+1 WHERE role=$1 ${actor.platform ? "" : "AND company_id=$2"}`, actor.platform ? [p.id] : [p.id, actor.companyId]);
        },
clearPublishedWorkSelections: async (facts) => {
            const { p } = facts;
            return void await nativeIdentityWrite("w_ae6018c55c7e", [actor.companyId, p.id]);
        },
recordIndependentDecision: async (facts) => {
            const { input, observedNow, id } = facts;
            return void await nativeIdentityWrite("w_4d2ef3dd1ce6", [
                input.decision === "approve" ? "approved" : "rejected",
                actor.userId,
                observedNow,
                `\nReview: ${input.reason}`,
                id,
            ]);
        }};
}
function serviceCommands(db?: PostgresDatabase,prepareOwner?:import("@erpx/identity-access-server/public/iam-transactions").IamOwnerPreparation) {
    return createIamServiceCommands({ error: (...args) => new ApiError(...args), now: Date.now, id: () => crypto.randomUUID(), companyScope: assertCompanyScope, authorize: requirePermission, fresh: requireFreshMfa, userExists: async (userId) => { const env = await runtimeEnv(); const plan = await planIdentityControlRead(PC_USER_ID_ATTRIBUTE, [userId]); return !!await nativeStatement(env.CONTROL_DB, plan).first(); }, command: async (actor, key, operation, payload, permission, run) => iamCommand(iamDb(db!), actor, key, operation, payload, permission, async (c) => {
            const tx = serviceTransaction(c, actor);
            extensionClients.set(tx, c);
            try {
                return await run(tx);
            }
            finally {
                extensionClients.delete(tx);
            }
        },prepareOwner) });
}
