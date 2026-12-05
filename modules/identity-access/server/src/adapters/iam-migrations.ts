import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { executeNativeFirst, executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_FRESH_REVIEWED_CONNECTION, PC_MEMBER_FOR_SHARE, PC_MIGRATION_BATCH_LOCK, PC_MIGRATION_IDENTITY_LOCK, PC_MIGRATION_MFA_PROBE, PC_MIGRATION_UNLINKED_IDENTITY, PC_PLATFORM_IDENTITY_PROBE, PC_PROTECTED_MIGRATION_IDENTITY, PC_RECOVERY_ADMINISTRATORS, PC_RECOVERY_OWNER_COMPANY, PC_RECOVERY_OWNER_PLATFORM, PC_SAME_PERSON_QUERY, planIdentityControlRead } from "./native-control-read-plan";
import { nativePrepare } from '@erpx/identity-access-server/public/native-identity-write';
import {linkMigratedPerson,linkMigratedEmployee} from "@erpx/people-payroll-server/public/identity-person-link-effects";
import {identityPersonCompanyUser} from "@erpx/people-payroll-server/public/organization-authority-people";
import {transactionDatabase} from "@erpx/platform-runtime-server/public/runtime/postgres";
import {identitySnapshotSources as peoplepayrollSnapshotSources} from '@erpx/people-payroll-server/public/identity-snapshot-sources';
const peoplepayrollSources=peoplepayrollSnapshotSources();
import { createMigrationService, type MigrationTransaction } from '@erpx/identity-access-server/application/migrations';
import type { ConnectionRow } from '@erpx/identity-access-server/domain/directories';
import type { MigrationIdentity, MigrationPerson } from '@erpx/identity-access-server/domain/migrations';
const clients = new WeakMap<MigrationTransaction, PoolClient>();
import { iamDb } from "@erpx/identity-access-server/public/iam-db";
import "server-only";
import { createHash } from "node:crypto";
import { z } from "zod";
import type { PoolClient, QueryResult } from "pg";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { runtimeEnv } from "../../../../../platform/runtime/server/src/public/runtime";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { assertCompanyScope, type IamActor } from "@erpx/identity-access-server/public/iam-context";
import { requireFreshMfa } from "@erpx/identity-access-server/public/iam-mfa";
import { iamCommand } from "@erpx/identity-access-server/public/iam-transactions";
import { proposeIamReview } from "@erpx/identity-access-server/public/iam-service";
import {insertIamGrant,validateIamGrant} from '@erpx/identity-access-server/public/iam-grants';
export { migrationInput } from '@erpx/identity-access-server/domain/migrations';
import { migrationInput } from '@erpx/identity-access-server/domain/migrations';
export async function prepareMigration(db: PostgresDatabase, actor: IamActor, input: z.infer<typeof migrationInput>, key: string) { return migrationService(db).prepareMigration(actor, input, key); }
export async function applyMigration(c: PoolClient, actor: IamActor, p: Record<string, unknown>) { return migrationService().applyMigration(migrationTx(c, actor), actor, p); }
async function localRecoveryReady(userId: string) {
    const db = (await runtimeEnv()).CONTROL_DB;
    const plan = await planIdentityControlRead(PC_MIGRATION_MFA_PROBE, [userId]);
    return !!await executeNativeFirst(db, plan);
}
export async function proposeEmergency(db: PostgresDatabase, actor: IamActor, userId: string, key: string) { return migrationService(db).proposeEmergency(actor, userId, key); }
export async function applyEmergency(c: PoolClient, actor: IamActor, p: Record<string, unknown>) { return migrationService().applyEmergency(migrationTx(c, actor), actor, p); }
function migrationTx(c: PoolClient, actor: IamActor): MigrationTransaction {
    const tx: MigrationTransaction = { freshMigrationConnection: async (facts) => {
            const { input, observedNow } = facts;
            const plan = await planIdentityControlRead(PC_FRESH_REVIEWED_CONNECTION, [input.connectionId, actor.companyId, observedNow - 300000]);
            return (await executeNativeQuery<QueryResult<ConnectionRow>>(c, plan)).rows[0] ?? null;
        },
        linkedMigrationPerson: async (facts) => {
            const { user } = facts;
            const id = await identityPersonCompanyUser(transactionDatabase(c), user.personId, actor.companyId, user.localUserId);
            return id ? { id } as MigrationPerson : null;
        },
        unlinkedMigrationIdentity: async (facts) => {
            const { user, input } = facts;
            const plan = await planIdentityControlRead(PC_MIGRATION_UNLINKED_IDENTITY, [user.identityId, actor.companyId, input.connectionId]);
            return (await executeNativeQuery<QueryResult<MigrationIdentity>>(c, plan)).rows[0] ?? null;
        },
        migrationSamePerson: async (facts) => {
            const { user } = facts;
            const plan = await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                user.localUserId,
                actor.userId,
                actor.companyId,
            ]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows[0] as never;
        },
        protectedMigrationIdentity: async (facts) => {
            const { user } = facts;
            const plan = await planIdentityControlRead(PC_PROTECTED_MIGRATION_IDENTITY, [actor.companyId, user.localUserId]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rowCount;
        },
        insertMigrationBatch: async (facts) => {
            const { id, input, observedNow } = facts;
            return void await nativeIdentityWrite("w_ec0f720aa686", [
                id,
                actor.companyId,
                input.connectionId,
                JSON.stringify(input.users),
                actor.userId,
                observedNow,
            ]);
        },
        lockMigrationBatch: async (facts) => {
            const { p } = facts;
            const plan = await planIdentityControlRead(PC_MIGRATION_BATCH_LOCK, [p.id, actor.companyId]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows[0] as never;
        },
        freshReviewedConnection: async (facts) => {
            const { batch, observedNow } = facts;
            const plan = await planIdentityControlRead(PC_FRESH_REVIEWED_CONNECTION, [batch.connection_id, actor.companyId, observedNow - 300000]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows[0] as never;
        },
        recoveryAdministrators: async (facts) => {
            const { observedNow } = facts;
            const plan = await planIdentityControlRead(PC_RECOVERY_ADMINISTRATORS, [actor.companyId, observedNow]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows as never;
        },
        migrationReviewerSamePerson: async (facts) => {
            const { u } = facts;
            const plan = await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                u.localUserId,
                actor.userId,
                actor.companyId,
            ]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows[0] as never;
        },
        lockMigrationPerson: async (facts) => {
            const { u } = facts;
            return (await c.query(`SELECT * ${peoplepayrollSources.iam_migrations_hr_people_from} WHERE id=$1 AND company_id=$2 AND user_id=$3 FOR UPDATE`, [u.personId, actor.companyId, u.localUserId])).rows[0] ?? null;
        },
        lockMigrationIdentity: async (facts) => {
            const { u, connection } = facts;
            const plan = await planIdentityControlRead(PC_MIGRATION_IDENTITY_LOCK, [u.identityId, actor.companyId, connection.id]);
            return (await executeNativeQuery<QueryResult<MigrationIdentity>>(c, plan)).rows[0] ?? null;
        },
        protectReviewedMigrationIdentity: async (facts) => {
            const { u } = facts;
            const plan = await planIdentityControlRead(PC_PROTECTED_MIGRATION_IDENTITY, [actor.companyId, u.localUserId]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rowCount;
        },
        supersedeLocalIdentity: async (facts) => {
            const { u } = facts;
            return void await nativeIdentityWrite("w_ea3bd27b980b", [actor.companyId, u.localUserId, `local:${u.localUserId}`, u.personId]);
        },
        activateDirectoryIdentity: async (facts) => {
            const { userId, digest, u, connection, identity } = facts;
            return void await nativeIdentityWrite("w_b2fa6734a05b", [
                actor.companyId,
                userId,
                `directory:${digest}`,
                u.personId,
                connection.id,
                identity.id,
            ]);
        },
        linkMigratedIdentity: async (facts) => {
            const { userId, u, identity } = facts;
            return void await nativeIdentityWrite("w_5b2a2aefb278", [userId, u.personId, identity.id]);
        },
        linkMigratedPerson: async (facts) => {
            const { userId, u } = facts;
            return linkMigratedPerson(c,userId,u.personId,actor.companyId);
        },
        linkMigratedEmployee: async (facts) => {
            const { userId, u } = facts;
            return linkMigratedEmployee(c,userId,u.localUserId,actor.companyId);
        },
        revokeMigratedLocalGrants: async (facts) => {
            const { now, u } = facts;
            return void await nativeIdentityWrite("w_e64cd0fcfd71", [now, u.localUserId, actor.companyId]);
        },
        clearMigratedWorkSelection: async (facts) => {
            const { u } = facts;
            return void await nativeIdentityWrite("w_8774a0e28e6e", [actor.companyId, u.localUserId]);
        },
        completeMigrationBatch: async (facts) => {
            const { batch } = facts;
            return void await nativeIdentityWrite("w_35a97c23eda2", [batch.id]);
        },
        currentRecoveryOwner: async (facts) => {
            const { userId, owner, observedNow } = facts;
            const plan = await planIdentityControlRead(actor.platform ? PC_RECOVERY_OWNER_PLATFORM : PC_RECOVERY_OWNER_COMPANY, actor.platform
                ? [userId, owner, observedNow]
                : [userId, owner, observedNow, actor.companyId]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rowCount;
        },
        currentRecoveryIdentity: async (facts) => {
            const { userId } = facts;
            const plan = await planIdentityControlRead(PC_MEMBER_FOR_SHARE, [actor.companyId, userId]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows[0] as never;
        },
        emergencySamePerson: async (facts) => {
            const { userId } = facts;
            const plan = await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                userId,
                actor.userId,
                actor.companyId,
            ]);
            return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, plan)).rows[0] as never;
        },
        designateRecoveryIdentity: async (facts) => {
            const { userId } = facts;
            return void await nativeIdentityWrite("w_bb125e66f021", [actor.companyId, userId, `local:${userId}`]);
        } };
    clients.set(tx, c);
    return tx;
}
function migrationService(raw?: PostgresDatabase) {
    const db = raw ? iamDb(raw) : undefined;
    let environment: Awaited<ReturnType<typeof runtimeEnv>>;
    const control = async () => environment ??= await runtimeEnv();
    return createMigrationService({ error: (...args) => new ApiError(...args), now: Date.now, id: () => crypto.randomUUID(), digest: (value) => createHash('sha256').update(value).digest('hex'), companyScope: assertCompanyScope, fresh: requireFreshMfa, platformIdentity: async (userId) => { const plan = await planIdentityControlRead(PC_PLATFORM_IDENTITY_PROBE, [userId]); return !!await executeNativeFirst((await control()).CONTROL_DB, plan); }, readyControl: async () => { await control(); }, localRecoveryReady, controlIdentity: async (connection, identity, userId, email, now) => {
            const env = await control();
            await nativePrepare("w_bccf47b0a2b9")
                .bind(userId, identity.name, email, now, now)
                .run();
            await nativePrepare("w_9e7d979fc417")
                .bind(`principal-${userId}`, userId, identity.name, now)
                .run();
            if (connection.config.mode === 'oidc')
                await nativePrepare("w_3b27f567191b")
                    .bind(`directory-${connection.id}-${userId}`, identity.external_id, `directory-${connection.id}`, userId, now, now, connection.config.issuer)
                    .run();
        }, command: async (actor, key, operation, payload, permission, run) => iamCommand(db!, actor, key, operation, payload, permission, async (c) => run(migrationTx(c, actor))), validateGrant: (tx, actor, input, parentId) => validateIamGrant(clients.get(tx)!, actor, input, parentId), insertGrant: (tx, actor, input, parentId) => insertIamGrant(clients.get(tx)!, actor, input, parentId), review: (tx, actor, kind, payload, reason) => proposeIamReview(clients.get(tx)!, actor, kind, payload, reason) });
}
