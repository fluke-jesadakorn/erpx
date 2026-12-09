import 'server-only';import type {SqlDatabase,SqlStatement} from '@erpx/platform-runtime-server/public/runtime/types';import type {WorkContext} from '@erpx/identity-access-server/public/authorization';import { PC_PAYROLL_CANCELLATION_GRANT, PC_PAYROLL_CANCELLATION_GRANT_GUARD, PC_PAYROLL_CANCELLATION_LOCK, planIdentityAssertion, planIdentityStatement } from "./native-control-read-plan";
export async function payrollCancellationGrant(db: SqlDatabase, actor: WorkContext) {
  const grant = await planIdentityStatement(db, PC_PAYROLL_CANCELLATION_GRANT, [actor.assignmentId, actor.companyId, actor.userId, actor.role]).first();
  return !!grant;
}
export function payrollCancellationGrantLock(db:SqlDatabase,actor:WorkContext):SqlStatement{return planIdentityStatement(db, PC_PAYROLL_CANCELLATION_LOCK, [actor.assignmentId]);}
export function payrollCancellationGrantGuard(db:SqlDatabase,key:string,actor:WorkContext):SqlStatement{return planIdentityAssertion(db,key,'payroll-cancellation-current-grant',PC_PAYROLL_CANCELLATION_GRANT_GUARD,[actor.assignmentId,actor.companyId,actor.userId,actor.role]);}
