import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from "@erpx/commerce-server/public/commerce-contracts";
import {nativeSalesGuard,SALES_GUARD_PRICE_LIST_ACTIVE,nativeSalesReadAll,SALES_RD_PRICE_LIST_ACTIVE,SALES_RD_PRICE_LIST_ITEMS_ACTIVE} from "./native-sales-read";
export function CommerceSalesFacts(db:SqlDatabase){return {
/** Owner-local active price-list reads and the active price-list guard. The
 * fixed SQL is owned by the native Sales contracts; no TS SQL mirror remains. */
readSalesPriceLists1:(facts:{companyId:string;})=>nativeSalesReadAll<Row>(SALES_RD_PRICE_LIST_ACTIVE,[facts.companyId],db),
readSalesPriceListItems1:(facts:{companyId:string;})=>nativeSalesReadAll<Row>(SALES_RD_PRICE_LIST_ITEMS_ACTIVE,[facts.companyId],db),
guardRule18:(facts:{key:string;guardId:string;values:(string | number | null)[];})=>nativeSalesGuard(db,facts.key,facts.guardId,SALES_GUARD_PRICE_LIST_ACTIVE,facts.values)
};}
