import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from "@erpx/commerce-server/public/commerce-contracts";
import {nativeSalesGuard,nativeSalesReadAll} from "./native-sales-read";
export function CommerceSalesFacts(db:SqlDatabase){return {
/** Owner-local active price-list reads and the active price-list guard. The
 * fixed SQL is owned by the native Sales contracts; no TS SQL mirror remains. */
readSalesPriceLists1:(facts:{companyId:string;})=>nativeSalesReadAll<Row>('sales_rd_price_list_active',[facts.companyId],db),
readSalesPriceListItems1:(facts:{companyId:string;})=>nativeSalesReadAll<Row>('sales_rd_price_list_items_active',[facts.companyId],db),
guardRule18:(facts:{key:string;guardId:string;values:(string | number | null)[];})=>nativeSalesGuard(db,facts.key,facts.guardId,'sales_guard_price_list_active',facts.values)
};}
