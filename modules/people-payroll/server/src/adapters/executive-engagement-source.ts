import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';import type {WorkContext} from '@erpx/identity-access-server/public/authorization';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_EXECUTIVE_ENGAGEMENT_SOURCE} from './native-people-payroll-read';
export async function executiveEngagementSource(db:SqlDatabase,a:WorkContext) {
  return Boolean((await nativePeoplePayrollReadAll(PEOPLE_PAYROLL_RD_EXECUTIVE_ENGAGEMENT_SOURCE,[a.companyId,a.userId],db)).results[0]);
}
