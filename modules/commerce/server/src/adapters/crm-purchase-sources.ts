import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {COMMERCE_LOCK_ORDERS_SHARE,nativeCommerceLockContract} from "./native-commerce-lock";
/** Exact quote/sale source identity; the CRM owner still checks the original
 * customer, scope, state and captured document versions. */
export const crmCommerceOrderSources="SELECT id,company_id,branch_id,department_id,kind,party_id,currency,source_id FROM commerce_orders";
export function crmCommerceSourceReadLocks(database:SqlDatabase){return nativeCommerceLockContract(COMMERCE_LOCK_ORDERS_SHARE,database);}
