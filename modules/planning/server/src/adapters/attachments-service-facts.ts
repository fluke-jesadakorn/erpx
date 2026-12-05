import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import {nativePlanningGuard,nativePlanningWrite,PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION,PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP} from "./native-planning-read";
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (targetType !== "planning_scenario")
        return null;
    return nativePlanningGuard(db, commandId, `attachment-owner-${index}`, PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION, [targetId, actor.companyId, version]);
}
function ownerVersionStep(db: SqlDatabase, targetType: string, targetId: string, expectedVersion: number, now: number) {
    if (targetType !== "planning_scenario")
        return null;
    return nativePlanningWrite(PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP, [now, targetId, expectedVersion], db);
}
export function attachmentServicePlanningFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
