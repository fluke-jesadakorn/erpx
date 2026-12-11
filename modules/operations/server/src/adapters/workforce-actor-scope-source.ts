import 'server-only';
import {packageClockSql,purchasedCapabilityPredicate} from '@erpx/commercial-server/public/purchased-capability-sql';
import {scheduledFeaturePredicate} from '@erpx/pms-server/public/feature-availability';
import {currentAssignmentReadScope} from '@erpx/identity-access-server/public/record-source-authority';
import type {StaffActor} from '@erpx/operations-server/domain/staff-policy';
import {ApiError} from '@erpx/platform-runtime-server/public/http';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeOperationsGuard,nativeOperationsReadFirst,OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_BASE,OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_HR,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_BASE,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_HR,OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_HR} from './native-operations-read';
/** Viewer-clock CTE/head rendering is Rust-owned (kind
 *  operations_rd_work_projection_viewer_clock_head); no TS twin remains. */
/** Canonical task scope projection shared by Operations owner reads. */
export const OPERATIONS_TASK_SCOPE_SQL = '(SELECT t.company_id,t.branch_id,t.department_id)';
/** Canonical bound actor-scope input projection shared by Operations owner reads. */
export const OPERATIONS_ACTOR_SCOPE_INPUT_SQL = '(SELECT ?::text company_id,?::text branch_id,?::text department_id)';

/** Closed current-workforce scope witness kinds keyed by the scope helper's
 *  bind count: base, authority, HR appointment, or both. */
const WORKFORCE_ACTOR_SCOPE_KINDS = new Map<number,string>([
  [16, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_BASE],
  [22, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY],
  [20, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_HR],
  [26, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR],
]);

/** Evaluate the current original workforce scope through the native owner plan
 *  on the caller's open unit. The authority/HR shape is closed and enumerated;
 *  an unexpected scope fails closed instead of composing caller SQL. */
export async function nativeWorkforceActorScopeExists(database:SqlDatabase,actor:StaffActor):Promise<boolean>{
  const scope=currentAssignmentReadScope(actor,'workforce_actor_scope'),kind=WORKFORCE_ACTOR_SCOPE_KINDS.get(scope.args.length);
  if(!kind)throw new ApiError(503,'OPERATIONS_NATIVE_PLAN_UNAVAILABLE','The native Operations plan is unavailable.');
  return !!(await nativeOperationsReadFirst(kind,[actor.companyId,actor.branchId,actor.departmentId,...scope.args],database));
}

const WORKFORCE_ACTOR_SCOPE_FEATURE_KINDS = new Map<number,string>([
  [16, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE],
  [22, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY],
  [20, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_HR],
  [26, OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR],
]);

/** Evaluate the current workforce scope with the fixed Operations feature
 *  predicate, matching the original Work task readiness probe. */
export async function nativeWorkforceActorScopeFeatureExists(database:SqlDatabase,actor:StaffActor):Promise<boolean>{
  const scope=currentAssignmentReadScope(actor,'workforce_actor_scope'),kind=WORKFORCE_ACTOR_SCOPE_FEATURE_KINDS.get(scope.args.length);
  if(!kind)throw new ApiError(503,'OPERATIONS_NATIVE_PLAN_UNAVAILABLE','The native Operations plan is unavailable.');
  return !!(await nativeOperationsReadFirst(kind,[actor.companyId,actor.branchId,actor.departmentId,...scope.args],database));
}

const WORKFORCE_ACTOR_SCOPE_GUARD_KINDS = new Map<number,string>([
  [16, OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_BASE],
  [22, OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY],
  [20, OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_HR],
  [26, OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR],
]);

/** Prepare the closed current-workforce guard (with the Operations feature
 *  predicate) for the caller's assertion writer. Retained synchronous command
 *  ports receive a lazy descriptor planned on their open unit. */
export function nativeWorkforceActorScopeGuard(database:SqlDatabase,key:string,step:string,actor:StaffActor){
  const scope=currentAssignmentReadScope(actor,'workforce_actor_scope'),kind=WORKFORCE_ACTOR_SCOPE_GUARD_KINDS.get(scope.args.length);
  if(!kind)throw new ApiError(503,'OPERATIONS_NATIVE_PLAN_UNAVAILABLE','The native Operations plan is unavailable.');
  return nativeOperationsGuard(database,key,step,kind,[actor.companyId,actor.branchId,actor.departmentId,...scope.args]);
}
/** Canonical actor-scope input projection with caller-supplied segments. Company,
 *  branch, department and clock segments are the only varying bytes; every
 *  rendering is byte-identical to the original inline literals. */
export const operationsActorScopeInput = (company: string, branch: string, department: string, clock = '') =>
  `(SELECT ${company},${branch},${department}${clock})`;
/** Canonical bound actor-scope existence clause preserving original spacing.
 *  The FROM and table separators and the predicate are the only varying bytes. */
export const operationsActorScopeInputExists = (where: string, fromSep = ' ', tableSep = ' ') =>
  `SELECT 1 FROM${fromSep}${OPERATIONS_ACTOR_SCOPE_INPUT_SQL}${tableSep}workforce_actor_scope WHERE ${where}`;
/** Canonical purchased Work actor-scope clock probe shared by the two record
 * workspace guards. The scope input segments and the current actor scope are
 * the only varying bytes; the purchased-history and feature clauses are fixed. */
export const operationsPurchasedActorScopeClockExists = (company: string, branch: string, department: string, where: string) =>
  `EXISTS(SELECT 1 FROM${operationsActorScopeInput(company, branch, department, `,${packageClockSql} now_ms`)}workforce_actor_scope WHERE ${where} AND ${purchasedCapabilityPredicate('workforce_actor_scope.company_id', 'work.actions', 'history', 'workforce_actor_scope.now_ms')} AND ${scheduledFeaturePredicate('workforce_actor_scope.company_id', 'operations')})`;
