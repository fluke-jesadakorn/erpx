import "server-only";
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeMaintenanceLockEffect,nativeMaintenancePlan} from "./native-maintenance-plan";
/** Owner-local fixed journal lineage statement, planned by the native
 * Maintenance registry (kind `maintenance_rd_finance_journal_sources`, zero
 * binds) and executed on the caller's own unit. The debit and credit sums
 * share the one native definition; no owner statement is composed here and
 * an unregistered kind fails closed in the bridge. Exact part consumption,
 * its real Work/physical Asset and original draft/post journal establish
 * ownership. A source label alone grants nothing. */
export function maintenanceFinanceJournalSourceStatement(route?: Parameters<typeof nativeMaintenancePlan>[2]) {
  return nativeMaintenancePlan("maintenance_rd_finance_journal_sources", [], route);
}
export function maintenanceFinanceSourceReadLocks(database:SqlDatabase){return [nativeMaintenanceLockEffect(database,"maintenance_lk_finance_sources",[])];}
