import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_COMMERCIAL_SEAT_CUTOFF_DEPENDENCY } from './native-people-payroll-read';
export function commercialSeatCutoffDependency(db:SqlDatabase,start:number,end:number){return nativePeoplePayrollReadAll<{dependency:boolean}>(PEOPLE_PAYROLL_RD_COMMERCIAL_SEAT_CUTOFF_DEPENDENCY,[end,start,start],db).then(result=>result.results[0]??null);}
