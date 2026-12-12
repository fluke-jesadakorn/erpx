import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeQualityLockContract,QUALITY_LOCK_SALES_SETTLEMENT} from './native-quality-lock';
export function salesQualitySettlementSourceReadLocks(database:SqlDatabase){return nativeQualityLockContract(QUALITY_LOCK_SALES_SETTLEMENT,database);}
