import "server-only";
import { commerceOrdersReadSql } from "./read-tail-r21-dedupe-sql";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import { COMMERCE_WAREHOUSE_IDENTITY_SQL } from "./guarded-source-dedupe-sql";
import { commerceSettlementLineSql } from "./read-tail-r25-dedupe-sql";
import { COMMERCE_LOCK_SUPPLY_SETTLEMENT_SOURCES, nativeCommerceLockContract } from "./native-commerce-lock";
/** Raw native purchasing lineage for Supply withdrawal and its own source
 * witnesses. A source label does not grant access to a foreign Sales order.
 * The settlement lines fragment is planned by the native owner channel (see
 * `supplyCommerceSettlementSourcesAsync`); it is not part of this sync map. */
export const supplyCommerceSettlementSources={
 orders:commerceOrdersReadSql('*', "kind='purchase'"),
 goodsValuations:"SELECT * FROM commerce_goods_valuations",
 invoiceCarrying:"SELECT * FROM commerce_invoice_goods_carrying",
 receipts:"SELECT receipt.* FROM commerce_fulfillments receipt JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase'",
 receiptLines:"SELECT line.* FROM commerce_fulfillment_lines line JOIN commerce_fulfillments receipt ON receipt.id=line.fulfillment_id JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase'",
 returns:"SELECT returned.* FROM commerce_returns returned JOIN commerce_orders parent ON parent.id=returned.order_id AND parent.company_id=returned.company_id WHERE parent.kind='purchase' AND returned.kind='supplier_return'",
 returnLines:"SELECT line.* FROM commerce_return_lines line JOIN commerce_returns returned ON returned.id=line.return_id JOIN commerce_orders parent ON parent.id=returned.order_id AND parent.company_id=returned.company_id WHERE parent.kind='purchase' AND returned.kind='supplier_return'",
 warehouses:COMMERCE_WAREHOUSE_IDENTITY_SQL,
 products:"SELECT id,company_id,status,item_type,tracking_mode FROM commerce_products",
} as const;
/** Supply settlement sources with the lines fragment resolved through the
 * native `SOURCE_FRAGMENTS` channel. Async consumers await this factory and
 * embed the returned lines text in their own composite statements. */
export async function supplyCommerceSettlementSourcesAsync(){
 return {...supplyCommerceSettlementSources,lines:await commerceSettlementLineSql('supply')} as const;
}
export function supplyCommerceSettlementSourceReadLocks(database:SqlDatabase){return nativeCommerceLockContract(COMMERCE_LOCK_SUPPLY_SETTLEMENT_SOURCES,database);}
