import {commerceInventoryConsumptionSourcesStockEffects} from '@erpx/inventory-server/public/commerce-stock-owner-effects';
import { COMMERCE_LOCK_STOCK_PRODUCT_UPDATE, nativeCommerceLock } from "./native-commerce-lock";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeCommerceGuard, nativeCommerceReadAll, nativeCommerceReadFirst, RD_GUARD_STOCK_AVAILABLE, RD_GUARD_STOCK_VERSION, RD_STOCK_AVAILABLE_ROWS, RD_STOCK_SERVICE_ROW } from './native-commerce-read';
export function inventoryConsumptionSources(db: SqlDatabase) {
    return { async availableStock(companyId: string, branchId: string) {
            return nativeCommerceReadAll<{
                warehouse_id: string;
                warehouse_name: string;
                product_id: string;
                sku: string;
                product_name: string;
                unit: string;
                tracking_mode: string;
                available_milli: number;
            }>(RD_STOCK_AVAILABLE_ROWS,[companyId, branchId],db);
        },
        async serviceStock(companyId: string, warehouseId: string, productId: string, branchId: string) {
            return nativeCommerceReadFirst<{
                quantity_milli: number;
                value_minor: number;
                version: number;
                tracking_mode: string;
                branch_id: string;
            }>(RD_STOCK_SERVICE_ROW,[companyId, warehouseId, productId, branchId],db);
        },
        lockStock(warehouseId: string, productId: string) { return nativeCommerceLock(COMMERCE_LOCK_STOCK_PRODUCT_UPDATE,db,[warehouseId,productId]); },
        guardStockVersion(key: string, value: "part-stock-version", warehouseId: string, productId: string, version: number) { return nativeCommerceGuard(db, key, value, RD_GUARD_STOCK_VERSION, [warehouseId, productId, version]); },
        guardAvailableStock(key: string, value: "part-source-availability", warehouseId: string, productId: string, value2: number, quantityMilli: number) {
            return nativeCommerceGuard(db, key, value, RD_GUARD_STOCK_AVAILABLE, [warehouseId, productId, value2, quantityMilli]);
        },
        prepareStockConsumption(quantityMilli: number, value: number, warehouseId: string, productId: string) {
            return commerceInventoryConsumptionSourcesStockEffects(db).prepareStockConsumption(quantityMilli, value, warehouseId, productId);
        } };
}
