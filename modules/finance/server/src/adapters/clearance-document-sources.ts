import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeFinanceReadFirst,FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT,FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT} from './native-finance-read';
export function clearanceFinanceDocument(db:SqlDatabase,companyId:string,id:string,kind:'invoice'|'journal'){return nativeFinanceReadFirst<{status:string;label:string}>(kind==='invoice'?FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT:FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT,[id,companyId],db);}
