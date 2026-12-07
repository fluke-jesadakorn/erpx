import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceLockEffect,FINANCE_LOCK_PERFORMANCE_COMPENSATION_SHARE} from './native-finance-lock';
/** Original immutable capture only. Evaluation joins its own actual wage FK;
 * neither source labels nor this declaration grant Finance authority. */
export const performanceCompensationMoneySources=`SELECT money.*,to_jsonb(rate) rate_image FROM money_transaction_snapshots money LEFT JOIN company_fx_rates rate ON rate.id=money.fx_rate_id WHERE money.source_type='hr_compensation_revision'`;
export function performanceCompensationMoneySourceReadLocks(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_PERFORMANCE_COMPENSATION_SHARE,[],database)];}
