import { PP_LOCK_TABLE_FINAL_PAY_TERMINAL, ppLockRows } from './pp-lock-tail-r68-native';
import 'server-only';
import {recordAttachmentVersionSourceReadLocks} from '@erpx/files-server/public/record-version-receipts';
import {payrollFinalPayCancellationFinanceSourceLocks} from '@erpx/finance-server/public/payroll-final-pay-cancellation-sources';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_FINAL_PAY_CANCELLATION_TERMINAL} from './native-people-payroll-read';
export async function finalPayCancellationTerminalSourceReadLocks(database:SqlDatabase){
 await ppLockRows(PP_LOCK_TABLE_FINAL_PAY_TERMINAL, [], database);
 await database.batch([...recordAttachmentVersionSourceReadLocks(database),...payrollFinalPayCancellationFinanceSourceLocks(database)]);
}
export async function finalPayCancellationTerminal(database:SqlDatabase,companyId:string,preparationId:string){return Boolean((await nativePeoplePayrollReadAll(PEOPLE_PAYROLL_RD_FINAL_PAY_CANCELLATION_TERMINAL,[companyId,preparationId,companyId],database)).results[0]);}
