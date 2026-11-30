import 'server-only';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import {
  nativePeoplePayrollReadAll,
  PEOPLE_PAYROLL_RD_COUNTRY_PACKS,
  PEOPLE_PAYROLL_RD_PAYROLL_POSTING_ACCOUNT_MAPPINGS,
  PEOPLE_PAYROLL_RD_THAI_STATUTORY_EMPLOYEES,
} from './native-people-payroll-read';

/** Owner-native payroll-settings read family (G4 read-tail r65). Each wrapper
 * plans the exact statement in the Rust owner registry and runs it on the
 * caller's open unit; this module carries no SQL. */
export function countryPacks<T>(db: SqlDatabase): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_COUNTRY_PACKS, [], db);
}

export function thaiStatutoryEmployees<T>(db: SqlDatabase, companyId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_THAI_STATUTORY_EMPLOYEES, [companyId], db);
}

export function payrollPostingAccountMappings<T>(db: SqlDatabase, companyId: string): Promise<SqlResult<T>> {
  return nativePeoplePayrollReadAll<T>(PEOPLE_PAYROLL_RD_PAYROLL_POSTING_ACCOUNT_MAPPINGS, [companyId], db);
}
