import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import {INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS,INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSFERS,INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSIT,INVENTORY_GUARD_ATTACHMENT_OWNER_LOTS,INVENTORY_GUARD_ATTACHMENT_OWNER_LANDED_COSTS,nativeInventoryGuard} from './native-inventory-read';
const attachmentOwnerKinds:Record<string,string>={"inventory_counts":INVENTORY_GUARD_ATTACHMENT_OWNER_COUNTS,"inventory_transfers":INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSFERS,"inventory_transit":INVENTORY_GUARD_ATTACHMENT_OWNER_TRANSIT,"inventory_lots":INVENTORY_GUARD_ATTACHMENT_OWNER_LOTS,"inventory_landed_costs":INVENTORY_GUARD_ATTACHMENT_OWNER_LANDED_COSTS};
const allowedTargets = new Set<string>(["inventory_lot", "inventory_stock_count", "inventory_transfer", "inventory_transit", "landed_cost", "stock_count", "stock_transfer"]);
const recordVersionTables: Record<string, {
    table: string;
    extra?: string;
}> = { "landed_cost": { "table": "inventory_landed_costs" }, "stock_count": { "table": "inventory_counts" }, "inventory_stock_count": { "table": "inventory_counts" }, "stock_transfer": { "table": "inventory_transfers" }, "inventory_transfer": { "table": "inventory_transfers" }, "inventory_lot": { "table": "inventory_lots" }, "inventory_transit": { "table": "inventory_transit" } };
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const companyId = actor.companyId;
    const aliases: Record<string, {
        table: string;
        extra?: string;
    }> = { "landed_cost": { "table": "inventory_landed_costs" }, "stock_count": { "table": "inventory_counts" }, "inventory_stock_count": { "table": "inventory_counts" }, "stock_transfer": { "table": "inventory_transfers" }, "inventory_transfer": { "table": "inventory_transfers" }, "inventory_transit": { "table": "inventory_transit" }, "inventory_lot": { "table": "inventory_lots" } };
    const item = aliases[targetType];
    if (!item)
        throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no atomic version guard.");
    const kind = attachmentOwnerKinds[item.table];
    if (!kind || item.extra)
        throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no fixed native version guard.");
    return nativeInventoryGuard(kind, commandId, `attachment-owner-${index}`, [targetId, companyId, version]);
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
export function attachmentServiceInventoryFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
