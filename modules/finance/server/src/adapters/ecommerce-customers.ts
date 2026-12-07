import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from '@erpx/commerce-server/public/commerce';
import {nativeFinanceReadAll,FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES} from './native-finance-read';

export async function ecommerceCustomerCandidates(db: SqlDatabase, companyId: string) {
  return (await nativeFinanceReadAll<Row>(FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES,[companyId],db)).results;
}
