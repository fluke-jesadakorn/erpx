import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {nativeManufacturingGuard,MANUFACTURING_GUARD_ATTACHMENT_ORDER_VERSION} from "./native-manufacturing-read";
import {nativeManufacturingWrite,MANUFACTURING_WRITE_ORDER_VERSION_STEP} from "./native-manufacturing-plan";
export function attachmentServiceManufacturingFacts(db: SqlDatabase) {
    return { versionGuard: (commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) => targetType === "production_run" ? nativeManufacturingGuard(db, commandId, `attachment-owner-${index}`, MANUFACTURING_GUARD_ATTACHMENT_ORDER_VERSION, {id:targetId,companyId:actor.companyId,version}) : null,
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => targetType === "production_run" ? nativeManufacturingWrite(MANUFACTURING_WRITE_ORDER_VERSION_STEP, db, [now, targetId, expectedVersion]) : null };
}
