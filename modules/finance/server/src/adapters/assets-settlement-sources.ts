import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeFinanceLockEffect,FINANCE_LOCK_ASSETS_ONLY_SHARE} from './native-finance-lock';
export const assetsSettlementFinancialAssets="SELECT id,company_id,status,currency,cost_minor,residual_minor,accumulated_depreciation_minor,activation_journal_id,version FROM finance_assets";
export function assetsSettlementFinancialAssetReadLocks(database:SqlDatabase){return [nativeFinanceLockEffect(FINANCE_LOCK_ASSETS_ONLY_SHARE,[],database)];}
