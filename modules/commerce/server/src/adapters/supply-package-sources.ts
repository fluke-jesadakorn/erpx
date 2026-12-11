import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import { COMMERCE_LOCK_SUPPLY_SETTLEMENT_SOURCES, nativeCommerceLockContract } from "./native-commerce-lock";
import { nativeCommerceReadPlan } from './native-commerce-read';
/** Raw native purchasing lineage for Supply withdrawal and its own source
 * witnesses. A source label does not grant access to a foreign Sales order.
 * The settlement sources are planned from the mounted native fragment kinds
 * (`commerce_rd_supply_package_*` in `native_commerce_read_sql.rs`); no SQL
 * text lives here. The settlement lines fragment is planned by the native
 * owner channel; it is not part of this map. */
const SUPPLY_PACKAGE_KINDS={
 orders:'commerce_rd_supply_package_orders',
 goodsValuations:'commerce_rd_supply_package_goods_valuations',
 invoiceCarrying:'commerce_rd_supply_package_invoice_carrying',
 receipts:'commerce_rd_supply_package_receipts',
 receiptLines:'commerce_rd_supply_package_receipt_lines',
 returns:'commerce_rd_supply_package_returns',
 returnLines:'commerce_rd_supply_package_return_lines',
 warehouses:'commerce_rd_supply_package_warehouses',
 products:'commerce_rd_supply_package_products',
} as const;
export type SupplyCommerceSettlementSources=Readonly<{[K in keyof typeof SUPPLY_PACKAGE_KINDS]:string}>;
export async function supplyCommerceSettlementSourcesAsync():Promise<SupplyCommerceSettlementSources>{
 const entries=await Promise.all((Object.entries(SUPPLY_PACKAGE_KINDS) as [keyof typeof SUPPLY_PACKAGE_KINDS,string][]).map(async([key,kind])=>[key,(await nativeCommerceReadPlan(kind,[])).sql] as const));
 return Object.fromEntries(entries) as SupplyCommerceSettlementSources;
}
export function supplyCommerceSettlementSourceReadLocks(database:SqlDatabase){return nativeCommerceLockContract(COMMERCE_LOCK_SUPPLY_SETTLEMENT_SOURCES,database);}
