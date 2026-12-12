import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativePeoplePayrollReadAll } from "./native-people-payroll-read";

export function activeLeavePolicySettings(db: SqlDatabase, companyId: string) {
  return nativePeoplePayrollReadAll<{ name: string; version: number; status: string }>('people_payroll_rd_active_leave_policy', [companyId], db).then(result => result.results);
}
export function leavePolicySettingsHistory(db: SqlDatabase, companyId: string) {
  return nativePeoplePayrollReadAll<{ title: string; version: number; actor: string; at: number; kind: string }>('people_payroll_rd_leave_policy_history', [companyId], db).then(result => result.results);
}
