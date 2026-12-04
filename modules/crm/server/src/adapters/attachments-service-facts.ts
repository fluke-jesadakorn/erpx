import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {nativeCrmGuard,CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION,CRM_GUARD_ATTACHMENT_OPPORTUNITY_VERSION} from './native-crm-read';
const allowedTargets = new Set<string>(["crm_account", "crm_opportunity"]);
const recordVersionTables: Record<string, {
    table: string;
    extra?: string;
}> = { "crm_account": { "table": "crm_accounts" }, "crm_opportunity": { "table": "crm_opportunities" } };
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const companyId = actor.companyId;
    if (targetType === "crm_opportunity")
        return nativeCrmGuard(CRM_GUARD_ATTACHMENT_OPPORTUNITY_VERSION, commandId, `attachment-owner-${index}`, [targetId, companyId, version, actor.userId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId], db, companyId);
    if (targetType === "crm_account")
        return nativeCrmGuard(CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION, commandId, `attachment-owner-${index}`, [targetId, companyId, version, actor.branchId, actor.userId, actor.branchId, actor.departmentId, actor.departmentId], db, companyId);
    throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no atomic version guard.");
}
function ownerVersionStep(db: SqlDatabase, targetType: string, targetId: string, expectedVersion: number, now: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const descriptor = recordVersionTables[targetType];
    if (!descriptor)
        throw new ApiError(422, "RECORD_ATTACHMENT_BIND_UNSUPPORTED", "This record does not support standalone document binding.");
    return db.prepare(`UPDATE ${descriptor.table} SET version=version+1${["inventory_lots", "commerce_products", "marketing_campaigns"].includes(descriptor.table) ? "" : ",updated_at=?"} WHERE id=? AND version=?${descriptor.extra ? ` AND ${descriptor.extra}` : ""}`)
        .bind(...(["inventory_lots", "commerce_products", "marketing_campaigns"].includes(descriptor.table) ? [targetId, expectedVersion] : [now, targetId, expectedVersion]));
}
export function attachmentServiceCrmFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
