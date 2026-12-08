import "server-only";
import { executeNativeAll } from '@erpx/platform-runtime-server/public/native-plan';
import { PC_PMS_SOURCE_RECIPIENTS, planIdentityControlRead } from './native-control-read-plan';
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
export async function pmsSourceRecipients(db: SqlDatabase, actor: WorkContext, now: number) {
    return (await executeNativeAll<{ id: string; name: string }>(db, await planIdentityControlRead(PC_PMS_SOURCE_RECIPIENTS, [actor.companyId, actor.userId, now, now, now, now, actor.branchId, actor.branchId]))).results;
}
