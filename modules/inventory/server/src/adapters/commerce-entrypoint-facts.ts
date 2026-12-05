import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeInventoryReadAll,INVENTORY_RD_COMMERCE_LOT_RECORDS} from './native-inventory-read';
export function commerceEntrypointInventoryFacts(db:SqlDatabase){return {
 lotRecords:(companyId:string,branchId:string|null)=>nativeInventoryReadAll<Record<string,unknown>>(INVENTORY_RD_COMMERCE_LOT_RECORDS,[companyId,branchId,branchId],db)
};}
