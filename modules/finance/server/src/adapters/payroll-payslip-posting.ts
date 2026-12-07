import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceReadFirst,FINANCE_RD_PAYROLL_PAYSLIP_POSTING} from './native-finance-read';
export function postingSource(database:SqlDatabase){return {posting(runId:string,companyId:string,expectedVersion:number){return nativeFinanceReadFirst<{journal_id:string;version:number}>(FINANCE_RD_PAYROLL_PAYSLIP_POSTING,[runId,companyId,expectedVersion],database);}};}
