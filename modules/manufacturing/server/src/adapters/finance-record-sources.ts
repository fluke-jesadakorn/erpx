import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {manufacturingLockStatement,nativeManufacturingPlan} from './native-manufacturing-read';
/** Native owner journal source statement (kind `finance-journal-sources`,
 * zero binds), planned by the owner registry and spliced by the Finance
 * consumer. The former TS journal text and its private emitters were
 * deleted after the W206 consumer repoint; nothing is cached or executed
 * here and it stays outside the RD_* read registry. */
export function manufacturingFinanceJournalSourceStatement(){
 return nativeManufacturingPlan("finance-journal-sources");
}
/** Named relation leases precede the first source snapshot in the complete
 * Finance/Files transaction, including an initially absent posting relation. */
export function manufacturingFinanceSourceReadLocks(database:SqlDatabase){return [manufacturingLockStatement("manufacturing_lock_planning_sources",[],database),manufacturingLockStatement("manufacturing_lock_sources",[],database)];}
