import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {CountRow} from '@erpx/inventory-server/public/count-contract';
import {nativeCommerceReadFirst,RD_SERVICE_INITIAL_STOCK_SOURCE} from './native-commerce-read';
export {initialPhysicalStockMasterChoices,initialPhysicalStockMasterSource,initialPhysicalStockCommerceSourceLocks as serviceInitialPhysicalStockCommerceLocks} from '@erpx/commerce-server/adapters/initial-physical-stock-count-sources';
/** Only the unchanged real Service mapping and its immutable native receipt.
 * Existing-table proof remains safe when1062 has not been installed. */
export async function serviceInitialPhysicalStockCommerceSource(database:SqlDatabase,companyId:string){
 return nativeCommerceReadFirst<CountRow>(RD_SERVICE_INITIAL_STOCK_SOURCE,[companyId],database);
}
