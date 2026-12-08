import { commercialOwnerProjectionSources as financeProjectionSources } from "@erpx/finance-server/public/commercial-owner-projection-sources";
import { commercialOwnerProjectionSources as salesProjectionSources } from "@erpx/sales-server/public/commercial-owner-projection-sources";
import 'server-only';
import {nativeCommerceReadAll,nativeCommerceReadFirst,RD_CURRENCY_BY_COMPANY,RD_SALES_NOTIFICATION_LINES,RD_SALES_ORDER_WORK_ROWS,RD_SALES_DELIVERY_NOTIFICATION_FACTS} from './native-commerce-read';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import type {Row} from '@erpx/commerce-server/public/commerce';
import {
  nativeSalesCustomerOpenOrders,
  nativeSalesOrderCounts,
  nativeSalesPricingProduct,
  nativeSalesPricingProducts,
  nativeSalesSupportOrderSource,
} from './native-lane-14/sales-client';
function orderScope(actor: WorkContext, alias = 'o') { return { sql: `${alias}.company_id=? AND (?::text IS NULL OR ${alias}.branch_id=?) AND (?::text IS NULL OR ${alias}.department_id=?)`, args: [actor.companyId, actor.branchId, actor.branchId, actor.departmentId, actor.departmentId] }; }
export function salesPricingCurrency(write: SqlDatabase, actor: WorkContext) { return nativeCommerceReadFirst<Row>(RD_CURRENCY_BY_COMPANY, [actor.companyId], write); }
/** Native Sales reads: `write` stays in each signature for call-site
 * compatibility only. No SQL is issued on it for this family. */
export function salesPricingProducts(_write: SqlDatabase, actor: WorkContext): Promise<SqlResult<Row>> {
    return nativeSalesPricingProducts(actor);
}
export function salesPricingProduct(_write: SqlDatabase, actor: WorkContext, id: string): Promise<Row | null> {
    return nativeSalesPricingProduct(actor, id);
}
export async function salesOrderCounts(_write: SqlDatabase, actor: WorkContext, ids: string[]): Promise<{
    party_id: string;
    count: number;
}[]> {
    return (await nativeSalesOrderCounts(actor, ids)) as { party_id: string; count: number }[];
}
export async function salesCustomerOpenOrders(_write: SqlDatabase, actor: WorkContext, id: string): Promise<Row[]> {
    return nativeSalesCustomerOpenOrders(actor, id);
}
export async function salesSupportOrderSource(_write: SqlDatabase, actor: WorkContext, id: string): Promise<{ id: string } | null> {
    return nativeSalesSupportOrderSource(actor, id);
}
export async function salesOrderWorkRows(write: SqlDatabase, actor: WorkContext) { const s = orderScope(actor); return nativeCommerceReadAll<Row>(RD_SALES_ORDER_WORK_ROWS,s.args,write); }
export async function salesDeliveryNotificationFacts(write: SqlDatabase, actor: WorkContext, fulfillmentId: string) { const s = orderScope(actor); return await nativeCommerceReadFirst<Row>(RD_SALES_DELIVERY_NOTIFICATION_FACTS,[fulfillmentId,...s.args],write); }
export async function salesDeliveryNotificationLines(write: SqlDatabase, actor: WorkContext, fulfillmentId: string) { return nativeCommerceReadAll<Row>(RD_SALES_NOTIFICATION_LINES,[fulfillmentId],write); }
