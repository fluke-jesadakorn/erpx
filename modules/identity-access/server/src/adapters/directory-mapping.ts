import 'server-only';
import { iamGroupProbeSql } from './read-tail-family-r28';
import { executeNativeQuery } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_DIRECTORY_MAPPING_PREVIEW, planIdentityControlRead } from './native-control-read-plan';
import { z } from 'zod';
import type { PoolClient, QueryResult } from 'pg';
import type { PostgresDatabase } from '@erpx/platform-runtime-server/public/runtime/postgres';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { iamDb } from '@erpx/identity-access-server/public/iam-db';
import { iamCommand } from '@erpx/identity-access-server/public/iam-transactions';
import type { IamActor } from '@erpx/identity-access-server/public/iam-context';
import { proposeIamReview } from '@erpx/identity-access-server/public/iam-service';
import { grantInput } from '@erpx/identity-access-server/public/iam-service';
import { validateIamGrant } from '@erpx/identity-access-server/public/iam-grants';
import { mappingInput } from '@erpx/identity-access-server/domain/directories';

export { mappingInput } from '@erpx/identity-access-server/domain/directories';

async function knownGroup(c: PoolClient, actor: IamActor, input: z.infer<typeof mappingInput>) {
  return (await c.query(
    iamGroupProbeSql('g JOIN iam_connections c ON c.id=g.connection_id WHERE c.company_id=$1 AND c.id=$2 AND g.external_id=$3'),
    [actor.companyId, input.connectionId, input.groupId],
  )).rowCount;
}

async function previewGroups(c: PoolClient, actor: IamActor, input: z.infer<typeof mappingInput>) {
  return (await executeNativeQuery<QueryResult<Record<string, unknown>>>(c, await planIdentityControlRead(PC_DIRECTORY_MAPPING_PREVIEW, [input.connectionId, actor.companyId]))).rows[0] ?? null;
}

/** Propose one reviewed Directory group-to-role mapping. */
export async function proposeMapping(
  db: PostgresDatabase,
  actor: IamActor,
  input: z.infer<typeof mappingInput>,
  key: string,
) {
  const database = iamDb(db);
  return iamCommand(database, actor, key, 'mapping.propose', input, 'iam.manage', async (c) => {
    if (!(await knownGroup(c, actor, input))) {
      const preview = await previewGroups(c, actor, input);
      const groups = (preview?.snapshot_json as { groups?: { externalId?: string }[] } | undefined)?.groups ?? [];
      if (!groups.some((group) => group.externalId === input.groupId))
        throw new ApiError(404, 'GROUP_NOT_FOUND', 'Test and preview the selected group first.');
    }
    const grant = grantInput.parse({ ...input, userId: 'directory-mapping-target' });
    await validateIamGrant(c, actor, grant);
    return proposeIamReview(
      c,
      actor,
      'mapping.activate',
      {
        ...input,
        expectedRoleRevision: grant.expectedRoleRevision,
        parentId: actor.assignmentId,
      },
      input.reason,
    );
  });
}
