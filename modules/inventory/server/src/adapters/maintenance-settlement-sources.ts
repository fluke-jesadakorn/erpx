import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {inventoryLotMovesSql} from './inventory-read-projections';
import {stockSourceColumnsSql} from './read-tail-sql';
import {INVENTORY_LOCK_MAINTENANCE_SETTLEMENT_SOURCES,nativeInventoryLockContract} from './native-inventory-lock';
/** Raw immutable maintenance issues remain visible even if a foreign or
 * missing Work/financial relationship makes the owner source ambiguous. */
export const maintenanceSettlementConsumptions="SELECT * FROM operational_inventory_consumptions WHERE source_kind='maintenance'";
export const maintenanceSettlementLotAllocations="SELECT * FROM operational_inventory_consumption_lots";
export const maintenanceSettlementStockSources={products:stockSourceColumnsSql('tracking_mode','commerce_products'),warehouses:stockSourceColumnsSql('branch_id','commerce_warehouses'),lots:"SELECT id,company_id,product_id,tracking_mode FROM inventory_lots",moves:inventoryLotMovesSql} as const;
export function maintenanceSettlementInventoryReadLocks(database:SqlDatabase){return nativeInventoryLockContract(INVENTORY_LOCK_MAINTENANCE_SETTLEMENT_SOURCES,database);}
