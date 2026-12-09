import {expenseCompanyHistoryScope} from '@erpx/people-payroll-server/public/expense-company-history-scope';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_FINANCE_AI_RECEIPT_CANDIDATES_OPEN,PEOPLE_PAYROLL_RD_FINANCE_AI_RECEIPT_CANDIDATES_ENFORCED} from './native-people-payroll-read';
export function financeAiReceiptCandidates(db:SqlDatabase,companyId:string){return (async()=>{const purchase=await expenseCompanyHistoryScope(db,companyId,"e");return (await nativePeoplePayrollReadAll<{id:string}>(purchase==='TRUE'?PEOPLE_PAYROLL_RD_FINANCE_AI_RECEIPT_CANDIDATES_OPEN:PEOPLE_PAYROLL_RD_FINANCE_AI_RECEIPT_CANDIDATES_ENFORCED,[companyId],db)).results;})();}
