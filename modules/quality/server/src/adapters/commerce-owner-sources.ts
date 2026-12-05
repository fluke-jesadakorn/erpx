import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeQualityLockContract,QUALITY_LOCK_COMMERCE_HOLDS,QUALITY_LOCK_COMMERCE_SPECS} from "./native-quality-lock";
/** Basic protective receipt/return quarantine is an original Commerce effect,
 * including without advanced Quality purchase. Specifications stay read-only. */
export function commerceOwnerQualitySourceReadLocks(database:SqlDatabase){return [
 ...nativeQualityLockContract(QUALITY_LOCK_COMMERCE_HOLDS,database),
 ...nativeQualityLockContract(QUALITY_LOCK_COMMERCE_SPECS,database)
];}
