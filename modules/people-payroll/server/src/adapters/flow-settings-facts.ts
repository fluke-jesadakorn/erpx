import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_ACTIVE_LEAVE_POLICY, PEOPLE_PAYROLL_RD_LEAVE_POLICY_HISTORY } from "./native-people-payroll-read";

export function activeLeavePolicySettings(db: SqlDatabase, companyId: string) {
  return nativePeoplePayrollReadAll<{ name: string; version: number; status: string }>(PEOPLE_PAYROLL_RD_ACTIVE_LEAVE_POLICY, [companyId], db).then(result => result.results);
}
export function leavePolicySettingsHistory(db: SqlDatabase, companyId: string) {
  return nativePeoplePayrollReadAll<{ title: string; version: number; actor: string; at: number; kind: string }>(PEOPLE_PAYROLL_RD_LEAVE_POLICY_HISTORY, [companyId], db).then(result => result.results);
}
