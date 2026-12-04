import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {Row} from "@erpx/commerce-server/public/commerce-contracts";
import {
  nativeFinanceGuard, nativeFinanceReadAll, nativeFinanceReadFirst,
  FINANCE_RD_COMMERCE_SETTINGS_IMAGE, FINANCE_RD_COMMERCE_SALES_DEFAULTS,
  FINANCE_RD_COMMERCE_ORDER_ROW, FINANCE_RD_COMMERCE_ORDER_LIST, FINANCE_RD_COMMERCE_ORDER_WORK_LIST,
  FINANCE_RD_COMMERCE_FULFILLMENT_LIST, FINANCE_RD_COMMERCE_RETURN_LIST,
  FINANCE_RD_COMMERCE_FULFILLMENT_ROW, FINANCE_RD_COMMERCE_RETURN_ROW,
  FINANCE_RD_COMMERCE_FULFILLMENT_JOURNAL, FINANCE_RD_COMMERCE_RETURN_INVOICE,
  FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED, FINANCE_GUARD_COMMERCE_RETURN_POSTED, FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL,
} from './native-finance-read';
export function commerceFinanceJoinedFacts(db:SqlDatabase){return {
readCommerceSettings1: async (facts: {
            companyId: string;
        }) => await nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_SETTINGS_IMAGE, [facts.companyId], db) ?? await nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_SALES_DEFAULTS, [facts.companyId], db),
readCommerceOrders1: (facts: {
            id: string;
            fact1: Array<string | null>;
        }) => nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_ORDER_ROW, [facts.id, ...facts.fact1], db),
readCommerceOrders2: (facts: {
            fact0: Array<string | null>;
        }) => nativeFinanceReadAll<Row>(FINANCE_RD_COMMERCE_ORDER_LIST, facts.fact0, db),
readCommerceOrders3: (facts: {
            fact0: Array<string | null>;
        }) => nativeFinanceReadAll<Row>(FINANCE_RD_COMMERCE_ORDER_WORK_LIST, facts.fact0, db),
readCommerceFulfillments1: (facts: {
            id: string;
        }) => nativeFinanceReadAll<Row>(FINANCE_RD_COMMERCE_FULFILLMENT_LIST, [facts.id], db),
readCommerceReturns1: (facts: {
            id: string;
        }) => nativeFinanceReadAll<Row>(FINANCE_RD_COMMERCE_RETURN_LIST, [facts.id], db),
readCommerceFulfillments2: (facts: {
            fulfillmentId: string;
        }) => nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_FULFILLMENT_ROW, [facts.fulfillmentId], db),
readCommerceReturns2: (facts: {
            returnId: string;
            companyId: string;
        }) => nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_RETURN_ROW, [facts.returnId, facts.companyId], db),
readCommerceFulfillments3: (facts: {
            fulfillment_id: string | number | null;
            companyId: string;
        }) => nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_FULFILLMENT_JOURNAL, [facts.fulfillment_id, facts.companyId], db),
readCommerceReturns3: (facts: {
            returnId: string;
            companyId: string;
        }) => nativeFinanceReadFirst<Row>(FINANCE_RD_COMMERCE_RETURN_INVOICE, [facts.returnId, facts.companyId], db),
guardRule4: (facts: {
            key: string;
            guardId: string;
            values: (string | number)[];
        }) => nativeFinanceGuard(FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED, facts.key, facts.guardId, facts.values),
guardRule14: (facts: {
            key: string;
            guardId: string;
            values: (string | number | null)[];
        }) => nativeFinanceGuard(FINANCE_GUARD_COMMERCE_RETURN_POSTED, facts.key, facts.guardId, facts.values),
guardRule16: (facts: {
            key: string;
            guardId: string;
            values: string[];
        }) => nativeFinanceGuard(FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL, facts.key, facts.guardId, facts.values)
};}
