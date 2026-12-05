import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import { COMMERCE_WAREHOUSE_IDENTITY_SQL } from "./guarded-source-dedupe-sql";
import {COMMERCE_LOCK_WAREHOUSE_PRODUCT_SHARE,nativeCommerceLockContract} from "./native-commerce-lock";
/** Only existing owner product/warehouse identity; shared Stock commands do not
 * acquire a Manufacturing purchase requirement. */
export const manufacturingWarehouseSources=COMMERCE_WAREHOUSE_IDENTITY_SQL;
export const manufacturingProductSources=`SELECT id,company_id,status,item_type FROM commerce_products`;
export function manufacturingCommerceSourceReadLocks(database:SqlDatabase){return nativeCommerceLockContract(COMMERCE_LOCK_WAREHOUSE_PRODUCT_SHARE,database);}
