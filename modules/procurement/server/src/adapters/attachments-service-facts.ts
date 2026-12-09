import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {nativeProcurementGuard,nativeProcurementWriteStatement,PROCUREMENT_RD_ATTACHMENT_SERVICE_RFQ_VERSION_GUARD,PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ} from './native-procurement-read';
const allowedTargets = new Set<string>(["procurement_rfq"]);
const recordVersionTables: Record<string, {
    table: string;
    extra?: string;
}> = { "procurement_rfq": { "table": "procurement_rfqs" } };
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const companyId = actor.companyId;
    const aliases: Record<string, {
        table: string;
        extra?: string;
    }> = { "procurement_rfq": { "table": "procurement_rfqs" } };
    const item = aliases[targetType];
    if (!item)
        throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no atomic version guard.");
    return nativeProcurementGuard(db, commandId, `attachment-owner-${index}`, PROCUREMENT_RD_ATTACHMENT_SERVICE_RFQ_VERSION_GUARD, [targetId, companyId, version]);
}
function ownerVersionStep(db: SqlDatabase, targetType: string, targetId: string, expectedVersion: number, now: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const descriptor = recordVersionTables[targetType];
    if (!descriptor)
        throw new ApiError(422, "RECORD_ATTACHMENT_BIND_UNSUPPORTED", "This record does not support standalone document binding.");
    return nativeProcurementWriteStatement(db, PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ, [now, targetId, expectedVersion]);
}
export function attachmentServiceProcurementFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
