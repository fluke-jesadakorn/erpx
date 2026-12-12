/**
 * TEST ORACLE — lane 341 retired the commerce `final-root-owner-projection-sources`
 * adapter/public pair. The customer-authority r40/r46 suites still compose
 * their STAFF/ORDERS fragments from these closed projections; this copy is
 * the adapter object verbatim (relative import path adjusted).
 */
import {
  COMMERCE_FULFILLMENTS_SQL,
  COMMERCE_ORDERS_SQL,
  COMMERCE_PRODUCTS_SQL,
  COMMERCE_RETURNS_SQL,
} from "../../modules/commerce/server/src/adapters/projection-source-dedupe-sql";

export const finalRootOwnerProjectionSources = {
  commerce_fulfillments: COMMERCE_FULFILLMENTS_SQL,
  commerce_orders: COMMERCE_ORDERS_SQL,
  commerce_products: COMMERCE_PRODUCTS_SQL,
  commerce_returns: COMMERCE_RETURNS_SQL,
} as const;
