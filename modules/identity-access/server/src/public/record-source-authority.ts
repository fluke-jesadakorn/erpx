import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import type { StaffActor } from '@erpx/operations-server/public/staff-policy';
import {
  IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY,
  IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR,
  IA_WORKFORCE_ACTOR_SCOPE_BASE,
  IA_WORKFORCE_ACTOR_SCOPE_HR,
  planIdentityControlRead,
} from '../adapters/native-control-read-plan';
import {
  assignmentReadSql,
  currentAssignmentReadScope,
} from '@erpx/identity-access-server/adapters/record-source-authority';

export { assignmentReadSql, currentAssignmentReadScope };

/** Closed current-workforce actor-scope kinds keyed by the scope helper's bind
 * count: base, active authority, HR appointment, or both. An unexpected shape
 * fails closed instead of composing caller SQL. */
const WORKFORCE_ACTOR_SCOPE_KINDS = new Map<number, string>([
  [16, IA_WORKFORCE_ACTOR_SCOPE_BASE],
  [22, IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY],
  [20, IA_WORKFORCE_ACTOR_SCOPE_HR],
  [26, IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR],
]);

/** Plan the byte-identical current workforce actor-scope witness on the caller's
 * open unit. The binds preserve Company-first order and the exact
 * `currentAssignmentReadScope` shape; the returned statement keeps `.first()`
 * semantics for private attachment and evidence readers. */
export async function identityAccessWorkforceActorScope(
  database: SqlDatabase,
  actor: StaffActor,
): Promise<SqlStatement> {
  const scope = currentAssignmentReadScope(actor, 'workforce_actor_scope');
  const kind = WORKFORCE_ACTOR_SCOPE_KINDS.get(scope.args.length);
  if (!kind)
    throw new ApiError(503, 'IDENTITY_ACTOR_SCOPE_UNAVAILABLE', 'The native identity actor-scope read is unavailable.');
  const plan = await planIdentityControlRead(kind, [
    actor.companyId,
    actor.branchId,
    actor.departmentId,
    ...scope.args,
  ]);
  return nativeStatement(database, plan);
}
