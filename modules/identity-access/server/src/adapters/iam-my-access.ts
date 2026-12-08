import 'server-only';
import { activeHoldingBindings, holdingResources, runtimeEnv, type HoldingId } from '../../../../../platform/runtime/server/src/public/runtime';
import { iamDb } from '@erpx/identity-access-server/public/iam-db';
import { iamRole } from '@erpx/identity-access-server/public/iam-store';
import { createOwnIamAccess } from '@erpx/identity-access-server/application/my-access';
import { planIdentityStatement, PC_MY_ACCESS_ASSIGNMENTS, PC_PLATFORM_SELF_ASSIGNMENTS } from './native-control-read-plan';
export async function ownIamAccess(userId: string) {
    const databases = new Map<string, ReturnType<typeof iamDb>>();
    const database = async (holdingId: string | null) => { const key = holdingId ?? 'platform'; let db = databases.get(key); if (!db) {
        db = iamDb(holdingId ? (await holdingResources(holdingId as HoldingId)).write : (await runtimeEnv()).CONTROL_DB);
        databases.set(key, db);
    } return db; };
    return createOwnIamAccess({ holdings: activeHoldingBindings, now: Date.now, assignments: async (holdingId, userId, now) => {
            const db = await database(holdingId);
            return (await planIdentityStatement(db, PC_MY_ACCESS_ASSIGNMENTS, [now, userId])
                .all<Record<string, unknown>>()).results;
        }, platformAssignments: async (userId, now) => {
            const db = await database(null);
            return (await planIdentityStatement(db, PC_PLATFORM_SELF_ASSIGNMENTS, [now, userId])
                .all<Record<string, unknown>>()).results;
        }, role: async (holdingId, companyId, id) => iamRole(await database(holdingId), companyId, id) })(userId);
}
