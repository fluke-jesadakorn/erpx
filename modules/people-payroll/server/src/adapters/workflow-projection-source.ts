import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {ProjectionSource} from '@erpx/workflow-server/public/job-projector-contract';
import { nativePeoplePayrollReadAll, PEOPLE_PAYROLL_RD_WORKFLOW_PROJECTION_LEAVE, PEOPLE_PAYROLL_RD_WORKFLOW_PROJECTION_OVERTIME, PEOPLE_PAYROLL_RD_WORKFLOW_PROJECTION_PAYROLL } from './native-people-payroll-read';
/** Native owner read: the state/version/scope projection per record kind,
 * planned by the People Payroll read registry and executed on the caller's
 * unit with the same single id bind as the retired `.first()` read. */
export function peopleProjectionSource(db:SqlDatabase,kind:'overtime'|'leave'|'payroll',id:string){
  const planned = kind==='overtime' ? PEOPLE_PAYROLL_RD_WORKFLOW_PROJECTION_OVERTIME : kind==='leave' ? PEOPLE_PAYROLL_RD_WORKFLOW_PROJECTION_LEAVE : PEOPLE_PAYROLL_RD_WORKFLOW_PROJECTION_PAYROLL;
  return nativePeoplePayrollReadAll<ProjectionSource>(planned,[id],db).then(r=>r.results[0]??null);
}
