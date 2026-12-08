import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {nativeLegalGuard,nativeLegalReadFirst,LEGAL_GUARD_ATTACHMENT_OWNER_VERSION,LEGAL_RD_ATTACHMENT_FILE_PRESERVATIONS} from "./native-legal-read";
const allowedTargets = new Set<string>(["legal_item"]);
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const companyId = actor.companyId;
    const aliases: Record<string, {
        table: string;
        extra?: string;
    }> = { "legal_item": { "table": "legal_items" } };
    const item = aliases[targetType];
    if (!item)
        throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no atomic version guard.");
    return nativeLegalGuard(LEGAL_GUARD_ATTACHMENT_OWNER_VERSION, commandId, `attachment-owner-${index}`, [targetId, companyId, version], db);
}
function ownerVersionStep(db: SqlDatabase, targetType: string, targetId: string, expectedVersion: number, now: number) {
    if (!allowedTargets.has(targetType))
        return null;
    throw new ApiError(422, "RECORD_ATTACHMENT_BIND_UNSUPPORTED", "This record does not support standalone document binding.");
}
export function attachmentServiceLegalFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now),
        readLegalFilePreservations125: (facts: {
            attachmentId: string;
        }) => {
            return nativeLegalReadFirst<Record<string, unknown>>(LEGAL_RD_ATTACHMENT_FILE_PRESERVATIONS, [facts.attachmentId, facts.attachmentId], db);
        } };
}
