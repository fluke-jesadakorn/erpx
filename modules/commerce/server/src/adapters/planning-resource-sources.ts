import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeCommerceGuard, RD_GUARD_ORDER_CONFIRMED_VERSION } from './native-commerce-read';
export function planningResourceSources(db: SqlDatabase) {
    return { lockSourceOrder(id: string) { return db.prepare("SELECT id FROM commerce_orders WHERE id=? FOR SHARE").bind(id); },
        guardSourceOrderVersion(key: string, value: string, id: string, companyId: string, version: number) { return nativeCommerceGuard(db, key, value, RD_GUARD_ORDER_CONFIRMED_VERSION, [id, companyId, version]); } };
}
