import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import { nativeCommerceGuard, RD_GUARD_FULFILLMENT_ORDER_VERSION, RD_GUARD_ATTACHMENT_PURCHASE_ORDER_VERSION, RD_GUARD_ATTACHMENT_PRODUCT_VERSION, RD_GUARD_ATTACHMENT_ORDER_VERSION, RD_GUARD_ATTACHMENT_RETURN_VERSION } from './native-commerce-read';
import { ApiError } from "@erpx/platform-runtime-server/public/http";
const allowedTargets = new Set<string>(["commerce_fulfillment","commerce_order", "commerce_order_delivery", "commerce_return", "product", "purchase_order", "purchase_receipt"]);
const recordVersionTables: Record<string, {
    table: string;
    extra?: string;
}> = { "purchase_order": { "table": "commerce_orders", "extra": "kind='purchase'" }, "product": { "table": "commerce_products" }, "commerce_order": { "table": "commerce_orders" }, "commerce_order_delivery": { "table": "commerce_orders" }, "commerce_return": { "table": "commerce_returns" } };
function ownerVersionGuard(db: SqlDatabase, commandId: string, targetType: string, targetId: string, actor: WorkContext, version: number, index: number) {
    if (!allowedTargets.has(targetType))
        return null;
    const companyId = actor.companyId;
  if(targetType==="commerce_fulfillment")return nativeCommerceGuard(db,commandId,`attachment-owner-${index}`,RD_GUARD_FULFILLMENT_ORDER_VERSION,[targetId,companyId,version]);
    const guardKinds: Record<string, string> = {
        purchase_receipt: RD_GUARD_ATTACHMENT_PURCHASE_ORDER_VERSION,
        purchase_order: RD_GUARD_ATTACHMENT_PURCHASE_ORDER_VERSION,
        product: RD_GUARD_ATTACHMENT_PRODUCT_VERSION,
        commerce_order: RD_GUARD_ATTACHMENT_ORDER_VERSION,
        commerce_order_delivery: RD_GUARD_ATTACHMENT_ORDER_VERSION,
        commerce_return: RD_GUARD_ATTACHMENT_RETURN_VERSION,
    };
    const kind = guardKinds[targetType];
    if (!kind)
        throw new ApiError(422, "ATTACHMENT_TARGET_UNSUPPORTED", "This file target has no atomic version guard.");
    return nativeCommerceGuard(db, commandId, `attachment-owner-${index}`, kind, [targetId, companyId, version]);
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
export function attachmentServiceCommerceFacts(db: SqlDatabase) {
    return { versionGuard: (...args: Parameters<typeof ownerVersionGuard> extends [
            SqlDatabase,
            ...infer Rest
        ] ? Rest : never) => ownerVersionGuard(db, ...args),
        versionStep: (targetType: string, targetId: string, expectedVersion: number, now: number) => ownerVersionStep(db, targetType, targetId, expectedVersion, now) };
}
