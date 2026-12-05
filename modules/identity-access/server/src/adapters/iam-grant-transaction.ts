import 'server-only';
import { assignmentValidUntilSql } from "./read-tail-family-r27";
import { nativeIdentityWrite } from '@erpx/identity-access-server/public/native-identity-write';
import { executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_ASSIGNMENT_ACTIVE_QUERY, PC_GRANT_MODULE_PERMISSIONS, PC_GRANT_PARENT_GRANTABLE, PC_GRANT_TARGET_MEMBER, PC_PUBLISHED_ROLE_GRANT, PC_SAME_PERSON_QUERY, planIdentityControlRead } from './native-control-read-plan';
import type {PoolClient, QueryResult} from 'pg';
import type {IamActor} from '@erpx/identity-access-server/domain/iam-actor';
import type {IamGrantTransaction} from '@erpx/identity-access-server/application/iam-grants';
import type {IamMemberFact, IamRoleFact} from '@erpx/identity-access-server/domain/iam-service';
import {identitySnapshotSources} from '@erpx/organization-server/public/identity-snapshot-sources';
const organizationSources=identitySnapshotSources();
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
lockGrantParent: async (facts) => { const { parentId } = facts; return (await c.query(`SELECT * FROM ${actor.platform ? "platform_assignments" : "assignments"} WHERE id=$1 FOR SHARE`, [parentId])).rows[0] ?? null; },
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
            return (await c.query(assignmentValidUntilSql(actor.platform ? "platform_assignments" : "assignments"), [
                actor.assignmentId,
            ])).rows[0] ?? null;
        },
grantParentPermissions: async (facts) => {
            const { parent } = facts;
            const plan = await planIdentityControlRead(PC_GRANT_PARENT_GRANTABLE, [parent.role, actor.companyId]);
            return (await executeNativeQuery<QueryResult<{grantable_json: string[]}>>(c, plan)).rows[0] ?? null;
        },
grantTargetMember: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_GRANT_TARGET_MEMBER, [actor.companyId, input.userId]);
            return (await executeNativeQuery<QueryResult<IamMemberFact>>(c, plan)).rows[0] ?? null;
        },
grantPublishedRole: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_PUBLISHED_ROLE_GRANT, [actor.companyId, input.roleId]);
            return (await executeNativeQuery<QueryResult<IamRoleFact>>(c, plan)).rows[0] ?? null;
        },
grantScopeNode: async (facts) => {
            const { input } = facts;
            return (await c.query(`SELECT * ${organizationSources.iam_service_organization_nodes_from} WHERE id=$1 AND company_id=$2 AND kind=$3 AND status='active'`, [input.scopeNodeId, actor.companyId, input.scopeKind])).rows[0] ?? null;
        },
grantModulePermissions: async (facts) => {
            const { input } = facts;
            const plan = await planIdentityControlRead(PC_GRANT_MODULE_PERMISSIONS, [input.roleId, actor.companyId]);
            return (await executeNativeQuery<QueryResult<{permissions_json: string[]}>>(c, plan)).rows;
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
