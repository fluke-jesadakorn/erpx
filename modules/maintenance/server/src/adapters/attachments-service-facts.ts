import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {
  MAINTENANCE_GD_ATTACHMENT_WORK,
  MAINTENANCE_WR_ATTACHMENT_WORK_VERSION,
  nativeMaintenanceGuard,
  nativeMaintenanceWrite,
} from "./native-maintenance-plan";
const allowedTargets = new Set<string>(["maintenance_work"]);
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    return nativeMaintenanceGuard(db, commandId, `attachment-owner-${index}`, MAINTENANCE_GD_ATTACHMENT_WORK, [targetId, actor.companyId, version], { companyId: actor.companyId });
}
function ownerVersionStep(db: SqlDatabase, targetType: string, targetId: string, expectedVersion: number, now: number) {
    if (!allowedTargets.has(targetType))
        return null;
    if (targetType !== "maintenance_work")
        throw new ApiError(422, "RECORD_ATTACHMENT_BIND_UNSUPPORTED", "This record does not support standalone document binding.");
    return nativeMaintenanceWrite(db, MAINTENANCE_WR_ATTACHMENT_WORK_VERSION, [now, targetId, expectedVersion]);
}
export function attachmentServiceMaintenanceFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
