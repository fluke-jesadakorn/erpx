import {commerceProductionCommandSourcesStockEffects} from '@erpx/inventory-server/public/commerce-stock-owner-effects';
import { commercialOwnerProjectionSources as inventoryProjectionSources } from "@erpx/inventory-server/public/commercial-owner-projection-sources";
import { COMMERCE_STOCK_BY_WAREHOUSE_PRODUCT_SQL, COMMERCE_STOCK_WAREHOUSE_FOR_UPDATE_SQL } from "./stock-source-dedupe-sql";
import { COMMERCE_PRODUCT_COMPANY_ACTIVE_GUARD_SQL } from "./guarded-source-dedupe-sql";
import { nativeCommerceReadAll, nativeCommerceReadFirst, RD_PRODUCTION_DEMAND_SOURCE, RD_PRODUCTION_DEMAND_SOURCES, RD_PRODUCTION_INCOMING_SUPPLY, RD_PRODUCTION_PRODUCTS, RD_WAREHOUSE_ACTIVE, RD_WAREHOUSES_ACTIVE } from './native-commerce-read';
import { productionReadProjection as productioninventoryProjection } from '@erpx/inventory-server/public/production-read-projections';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import type {Row} from '@erpx/commerce-server/public/commerce';
import {assertion} from "@erpx/workflow-server/public/command-assertions";
export function productionCommandSources(db: SqlDatabase) {
    return { async availableStock(warehouseId: string, product_id: string | number | null) {
            return db.prepare(`SELECT s.version, GREATEST(0,quantity_milli-${productioninventoryProjection.quarantinedStock}
        -${productioninventoryProjection.reservedStock}) available
        FROM (${inventoryProjectionSources.commerce_stock}) s WHERE warehouse_id=? AND product_id=?`).bind(warehouseId, product_id).first<{
                available: number;
                version: number;
            }>();
        }, async products(companyId: string) {
            const results = await nativeCommerceReadAll<Row>(RD_PRODUCTION_PRODUCTS, [companyId], db);
            return { results };
        },
        async warehouses(companyId: string, branchId: string | null, branchId2: string | null) {
            const results = await nativeCommerceReadAll<Row>(RD_WAREHOUSES_ACTIVE, [companyId, branchId, branchId2], db);
            return { results };
        },
        async demandSources(companyId: string, branchId: string | null, branchId2: string | null) {
            const results = await nativeCommerceReadAll<Row>(RD_PRODUCTION_DEMAND_SOURCES, [companyId, branchId, branchId2], db);
            return { results };
        },
        guardOutputProduct(key: string, value: "output", outputProductId: string, companyId: string) {
            return assertion(db, key, value, COMMERCE_PRODUCT_COMPANY_ACTIVE_GUARD_SQL, [outputProductId, companyId]);
        },
        guardMaterialProduct(key: string, value: string, productId: string, companyId: string) {
            return assertion(db, key, value, COMMERCE_PRODUCT_COMPANY_ACTIVE_GUARD_SQL, [productId, companyId]);
        },
        async activeWarehouse(warehouseId: string, companyId: string, branchId: string | null, branchId2: string | null) {
            return nativeCommerceReadFirst<Row>(RD_WAREHOUSE_ACTIVE, [warehouseId, companyId, branchId, branchId2], db);
        },
        async demandSource(salesOrderId: string, companyId: string, warehouseId: string, value: number, output_product_id: string | number | null) {
            return nativeCommerceReadFirst<Row>(RD_PRODUCTION_DEMAND_SOURCE, [salesOrderId, companyId, warehouseId, value, output_product_id], db);
        },
        async incomingSupply(companyId: string, warehouseId: string, dueDate: string, product_id: string | number | null) {
            const results = await nativeCommerceReadAll<Row>(RD_PRODUCTION_INCOMING_SUPPLY, [companyId, warehouseId, dueDate, product_id], db);
            return { results };
        },
        lockReserveStock(warehouse_id: string | number | null, product_id: string | number | null) { return db.prepare(COMMERCE_STOCK_WAREHOUSE_FOR_UPDATE_SQL).bind(warehouse_id, product_id); },
        guardReserveAvailability(key: string, value: string, warehouse_id: string | number | null, product_id: string | number | null, warehouse_id2: string | number | null, product_id2: string | number | null, required: number) {
            return assertion(db, key, value, `COALESCE((SELECT quantity_milli FROM (${inventoryProjectionSources.commerce_stock}) commerce_stock WHERE warehouse_id=? AND product_id=?),0)-${productioninventoryProjection.reservedAvailability}>=?`, [
                warehouse_id,
                product_id,
                warehouse_id2,
                product_id2,
                required,
            ]);
        },
        async materialStock(warehouse_id: string | number | null, product_id: string | number | null) {
            return db
                .prepare(COMMERCE_STOCK_BY_WAREHOUSE_PRODUCT_SQL)
                .bind(warehouse_id, product_id)
                .first<Row>();
        },
        lockIssueStock(warehouse_id: string | number | null, product_id: string | number | null) { return db.prepare(COMMERCE_STOCK_WAREHOUSE_FOR_UPDATE_SQL).bind(warehouse_id, product_id); },
        guardIssueStock(key: string, value: string, warehouse_id: string | number | null, product_id: string | number | null, value2: number, amount: number, value3: number) { return assertion(db, key, value, `EXISTS(SELECT 1 FROM (${inventoryProjectionSources.commerce_stock}) commerce_stock WHERE warehouse_id=? AND product_id=? AND version=? AND quantity_milli>=? AND value_minor>=?)`, [warehouse_id, product_id, value2, amount, value3]); },
        prepareStockIssue(amount: number, value: number, warehouse_id: string | number | null, product_id: string | number | null) {
            return commerceProductionCommandSourcesStockEffects(db).prepareStockIssue(amount, value, warehouse_id, product_id);
        },
        prepareOutputStock(warehouse_id: string | number | null, output_product_id: string | number | null, output: number, total: number) {
            return commerceProductionCommandSourcesStockEffects(db).prepareOutputStock(warehouse_id, output_product_id, output, total);
        } };
}
