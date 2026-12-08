import {nativeFinanceLockEffect} from './native-finance-read';
import {FINANCE_LOCK_COMMERCE_OWNER_REFS_SHARE,FINANCE_LOCK_COMMERCE_OWNER_DOCS_SRE,FINANCE_LOCK_COMMERCE_OWNER_INSTRUCTIONS_SHARE} from './native-finance-lock';
import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
/** Commerce's actual independent customer/supplier, chart, period, FX and book
 * references plus original posted invoice/payment/refund effects. This is a
 * source lease, with no generic Finance permission or purchase decision. */
export function commerceOwnerFinanceSourceReadLocks(database:SqlDatabase){return [
 nativeFinanceLockEffect(FINANCE_LOCK_COMMERCE_OWNER_REFS_SHARE,[],database),
 nativeFinanceLockEffect(FINANCE_LOCK_COMMERCE_OWNER_DOCS_SRE,[],database),
 nativeFinanceLockEffect(FINANCE_LOCK_COMMERCE_OWNER_INSTRUCTIONS_SHARE,[],database)
];}
