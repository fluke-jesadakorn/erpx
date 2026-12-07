import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFinanceLockEffect,FINANCE_LOCK_PARTIES_SHARE} from './native-finance-lock';
/** Sales customer reference retains Finance's actual independently reviewed
 * identity; it does not confer generic Finance management authority. */
export const crmFinanceCustomerSources="SELECT id,company_id,kind,status FROM finance_parties";
export function crmFinanceSourceReadLocks(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_PARTIES_SHARE,[],database)];}
