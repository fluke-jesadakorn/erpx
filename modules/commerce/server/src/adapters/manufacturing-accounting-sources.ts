import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeCommerceGuard, RD_GUARD_MFG_FUNCTIONAL_CURRENCY, RD_GUARD_MFG_INVENTORY_MAPPING } from './native-commerce-read';
export function manufacturingAccountingSources(db: SqlDatabase) {
    return { guardInventoryMapping(key: string, value: "chart", companyId: string, chartId: string, inventoryAccountId: string) { return nativeCommerceGuard(db, key, value, RD_GUARD_MFG_INVENTORY_MAPPING, [companyId, chartId, inventoryAccountId]); },
        guardFunctionalCurrency(key: string, value: "production-currency", companyId: string, value2: string, value3: string) { return nativeCommerceGuard(db, key, value, RD_GUARD_MFG_FUNCTIONAL_CURRENCY, [companyId, value2, value3]); } };
}
