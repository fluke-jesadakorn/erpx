import 'server-only';
import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_ASSIGNMENT_ACTIVE_QUERY, PC_GRANT_MODULE_PERMISSIONS, PC_GRANT_PARENT_GRANTABLE, PC_GRANT_PARENT_LOCK_COMPANY, PC_GRANT_PARENT_LOCK_PLATFORM, PC_GRANT_REVIEWER_EXPIRY_COMPANY, PC_GRANT_REVIEWER_EXPIRY_PLATFORM, PC_GRANT_SCOPE_NODE, PC_GRANT_TARGET_MEMBER, PC_PUBLISHED_ROLE_GRANT, PC_SAME_PERSON_QUERY, planIdentityControlRead } from './native-control-read-plan';
import type {PoolClient, QueryResult} from 'pg';
import type {IamActor} from '@erpx/identity-access-server/domain/iam-actor';
import type {IamGrantTransaction} from '@erpx/identity-access-server/application/iam-grants';
import type {IamAssignmentFact, IamMemberFact, IamRoleFact, IamScopeNodeFact} from '@erpx/identity-access-server/domain/iam-service';
const iamJsonField = (row: Record<string, unknown>, key: string): Record<string, unknown> => typeof row[key] === "string" ? { ...row, [key]: JSON.parse(row[key] as string) } : row;
const iamJsonFields = (row: Record<string, unknown>, keys: readonly string[]): Record<string, unknown> => keys.reduce<Record<string, unknown>>((r, key) => iamJsonField(r, key), row);
export function grantTransaction(c: PoolClient, actor: IamActor): IamGrantTransaction {
return {grantSamePerson: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_SAME_PERSON_QUERY, [
                input.userId,
                actor.userId,
                actor.companyId,
            ]);
            return (await executeNativeQuery<QueryResult<{ same?: boolean; ok?: boolean; allowed?: boolean; active?: boolean }>>(c, plan)).rows[0]!;
        },
lockGrantParent: async (facts) => { const { parentId } = facts; const plan = await planIdentityControlRead(actor.platform ? PC_GRANT_PARENT_LOCK_PLATFORM : PC_GRANT_PARENT_LOCK_COMPANY, [parentId]); return (await executeNativeQuery<QueryResult<IamAssignmentFact>>(c, plan)).rows[0] ?? null; },
grantParentActive: async (facts) => {
            const { parentId, observedNow } = facts;
            const plan = await planIdentityControlRead(PC_ASSIGNMENT_ACTIVE_QUERY, [
                parentId,
                observedNow,
            ]);
            return (await executeNativeQuery<QueryResult<{ same?: boolean; ok?: boolean; allowed?: boolean; active?: boolean }>>(c, plan)).rows[0]!;
        },
grantReviewerExpiry: async (facts) => {
            const {} = facts;
            const plan = await planIdentityControlRead(actor.platform ? PC_GRANT_REVIEWER_EXPIRY_PLATFORM : PC_GRANT_REVIEWER_EXPIRY_COMPANY, [
                actor.assignmentId,
            ]);
            return (await executeNativeQuery<QueryResult<{ valid_until: number }>>(c, plan)).rows[0] ?? null;
        },
grantParentPermissions: async (facts) => {
            const { parent } = facts;
            const plan = await planIdentityControlRead(PC_GRANT_PARENT_GRANTABLE, [parent.role, actor.companyId]);
            const row = (await executeNativeQuery<QueryResult<{grantable_json: string[]}>>(c, plan)).rows[0] ?? null;
            return row ? iamJsonField(row as Record<string, unknown>, "grantable_json") as {grantable_json: string[]} : null;
        },
grantTargetMember: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_GRANT_TARGET_MEMBER, [actor.companyId, input.userId]);
            return (await executeNativeQuery<QueryResult<IamMemberFact>>(c, plan)).rows[0] ?? null;
        },
grantPublishedRole: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_PUBLISHED_ROLE_GRANT, [actor.companyId, input.roleId]);
            const row = (await executeNativeQuery<QueryResult<IamRoleFact>>(c, plan)).rows[0] ?? null;
            return row ? iamJsonFields(row as unknown as Record<string, unknown>, ["permissions_json", "grantable_json", "scopes_json"]) as unknown as IamRoleFact : null;
        },
grantScopeNode: async (facts) => {
            const { input } = facts;
            const plan=await planIdentityControlRead(PC_GRANT_SCOPE_NODE,[input.scopeNodeId,actor.companyId,input.scopeKind]);return (await executeNativeQuery<QueryResult<IamScopeNodeFact>>(c, plan)).rows[0] ?? null;
        },
grantModulePermissions: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_GRANT_MODULE_PERMISSIONS, [input.roleId, actor.companyId]);
            return (await executeNativeQuery<QueryResult<{permissions_json: string[]}>>(c, plan)).rows.map(r => iamJsonField(r as Record<string, unknown>, "permissions_json") as {permissions_json: string[]});
        },
insertPlatformGrant: async (facts) => {
            const { id, input, modules, observedNow, parentId, source, sourceId } = facts;
            return void await nativeIdentityWrite("w_4c188dafc6ad", [
                id,
                input.userId,
                input.roleId,
                JSON.stringify(modules),
                observedNow,
                input.validUntil,
                parentId,
                source,
                sourceId,
            ]);
        },
insertCompanyGrant: async (facts) => {
            const { id, input, modules, observedNow, parentId, source, sourceId } = facts;
            return void await nativeIdentityWrite("w_iam_grant_insert_nodes", [
                id,
                input.userId,
                input.roleId,
                JSON.stringify(modules),
                actor.companyId,
                input.scopeNodeId,
                observedNow,
                input.validUntil,
                input.scopeKind,
                parentId,
                source,
                sourceId,
            ]);
        }};
}
