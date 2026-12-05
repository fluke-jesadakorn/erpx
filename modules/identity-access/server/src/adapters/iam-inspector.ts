import "server-only";
import { z } from "zod";

import {iamOverview} from '@erpx/identity-access-server/public/iam-service-reads';
import type { IamActor } from "@erpx/identity-access-server/public/iam-context";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import { iamDb } from "@erpx/identity-access-server/public/iam-db";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import { requireFlowAccess } from "@erpx/workflow-server/public/flow-access";
import {resolveFlow} from '@erpx/workflow-server/public/flow-routing';
import {flowRecord} from '@erpx/workflow-server/public/flow-record';
import { createIamInspector } from '@erpx/identity-access-server/application/inspector';
import { inspectorInput } from '@erpx/identity-access-server/domain/inspector';
import { executeNativeAll, executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_INSPECTOR_MEMBER_ALIASES, PC_INSPECTOR_MEMBER_PERSON, planIdentityControlRead } from './native-control-read-plan';
export { inspectorInput } from '@erpx/identity-access-server/domain/inspector';
export async function inspectIamAccess(raw: PostgresDatabase, admin: IamActor, input: z.infer<typeof inspectorInput>) {
    const db = iamDb(raw);
    return createIamInspector({ error: (...args) => new ApiError(...args), apiError: (error) => error instanceof ApiError, overview: (admin) => iamOverview(db, admin), person: async (companyId, userId) => (await executeNativeFirst<{
            person_id: string | null;
        }>(db, await planIdentityControlRead(PC_INSPECTOR_MEMBER_PERSON, [companyId, userId])))?.person_id, aliases: async (companyId, person) => (await executeNativeAll<{
            user_id: string;
        }>(db, await planIdentityControlRead(PC_INSPECTOR_MEMBER_ALIASES, [companyId, person]))).results, access: requireFlowAccess, record: (companyId, kind, id) => flowRecord(raw, companyId, kind, id), flow: (actor, kind, id) => resolveFlow(raw, actor, kind, id) })(admin, input);
}
