import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {nativeManufacturingGuard,MANUFACTURING_GUARD_ATTACHMENT_ORDER_VERSION} from "./native-manufacturing-read";
import {nativeManufacturingWrite,MANUFACTURING_WRITE_ORDER_VERSION_STEP} from "./native-manufacturing-plan";
const allowedTargets = new Set<string>(["production_run"]);
const recordVersionTables: Record<string, {
    table: string;
    extra?: string;
}> = { "production_run": { "table": "manufacturing_orders" } };
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const item = recordVersionTables[targetType];
    if (!item)
        throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no atomic version guard.");
    return nativeManufacturingGuard(db, commandId, `attachment-owner-${index}`, MANUFACTURING_GUARD_ATTACHMENT_ORDER_VERSION, {id:targetId,companyId:actor.companyId,version});
}
function ownerVersionStep(db: SqlDatabase, targetType: string, targetId: string, expectedVersion: number, now: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const descriptor = recordVersionTables[targetType];
    if (!descriptor)
        throw new ApiError(422, "RECORD_ATTACHMENT_BIND_UNSUPPORTED", "This record does not support standalone document binding.");
    return nativeManufacturingWrite(MANUFACTURING_WRITE_ORDER_VERSION_STEP, db, [now, targetId, expectedVersion]);
}
export function attachmentServiceManufacturingFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
