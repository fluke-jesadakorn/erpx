import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePeoplePayrollReadAll,PEOPLE_PAYROLL_RD_RECORDS_REQUEST_LEGAL_NAMES_ANY} from './native-people-payroll-read';
export function groupReportingPersonNames(database:SqlDatabase,companyId:string,ids:string[]){return nativePeoplePayrollReadAll<{user_id:string;legal_name:string}>(PEOPLE_PAYROLL_RD_RECORDS_REQUEST_LEGAL_NAMES_ANY,[companyId,ids.join(',')],database);}
