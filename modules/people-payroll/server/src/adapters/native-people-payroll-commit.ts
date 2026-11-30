import 'server-only';
import { sha256 } from '@erpx/platform-runtime-server/public/crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import type { SqlDatabase, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { iamMutationGuards } from '@erpx/identity-access-server/public/iam-store';
import { createWorkflowCommandGuards, workflowActiveContext, workflowActiveGrant } from '@erpx/identity-access-server/public/workflow-command-authority';
import { assertion } from '@erpx/workflow-server/public/command-assertions';
import { clearWorkflowCommandAssertions } from '@erpx/workflow-server/public/command-assertion-effects';
import { workContextGuards, financialConstraintError } from '@erpx/workflow-server/public/command-guards';
import { prepareOwnerCommandStatements } from '@erpx/workflow-server/public/command-policies';
import { replayCommand } from '@erpx/workflow-server/public/commands';
import { nativePpCommand, nativePpWriteOf, type NativePpWrite } from './native-people-payroll-command';

const { workflowAssignmentGuard } = createWorkflowCommandGuards(assertion);

/**
 * Ledger-preserving native commit for owner-authored people-payroll writes.
 * Replay and every caller-unit guard stay in TypeScript. The fixed owner
 * statements (a single statement or a bounded ordered family) and the
 * receipt/audit/outbox ledger run in Rust on the caller's serializable unit.
 * No TypeScript writer and no fallback remain at the call site.
 */
export async function nativePpCommit<Result>(
  database: SqlDatabase,
  actor: WorkContext,
  key: string,
  operation: string,
  input: unknown,
  id: string,
  version: number,
  result: Result,
  effects: SqlStatement[],
  scope?: Pick<WorkContext, 'companyId' | 'branchId' | 'departmentId'>,
): Promise<Result> {
  if (!/^[a-zA-Z0-9:_.-]{8,180}$/.test(key))
    throw new BusinessRuleError(422, 'COMMAND_KEY_REQUIRED', 'Use a valid Idempotency-Key for this action.');
  const prior = await replayCommand<Result>(database, actor, key, operation, id, input);
  if (prior) return prior;
  const prepared = await prepareOwnerCommandStatements(database, actor, key, operation, input, id, version, effects);
  const first = prepared.findIndex(effect => nativePpWriteOf(effect) !== null);
  if (first < 0)
    throw new ApiError(503, 'NATIVE_PEOPLE_PAYROLL_WRITE_REQUIRED', 'One native payroll write is required for this command.');
  const last = prepared.reduce((found, effect, index) => nativePpWriteOf(effect) !== null ? index : found, -1);
  const family = prepared.slice(first, last + 1).map(nativePpWriteOf);
  if (family.some(write => write === null))
    throw new ApiError(503, 'NATIVE_PEOPLE_PAYROLL_WRITE_ORDER_INVALID', 'Native payroll writes must be contiguous in the command family.');
  const writes = family as NativePpWrite[];
  const before = prepared.slice(0, first);
  const after = prepared.slice(last + 1);
  const requestHash = await sha256(JSON.stringify({
    actor: actor.userId,
    assignment: actor.assignmentId,
    role: actor.role,
    authority: actor.authority,
    company: actor.companyId,
    branch: actor.branchId,
    department: actor.departmentId,
    operation,
    recordId: id,
    input,
  }));
  const authority = {
    role: actor.role,
    assignmentId: actor.assignmentId,
    iam: actor.iam,
    ...actor.authority,
    companyId: actor.companyId,
    branchId: actor.branchId,
    departmentId: actor.departmentId,
    ...scope,
  };
  try {
    await database.batch([
      ...workContextGuards(database, actor, key),
      ...iamMutationGuards(database, actor, key),
      workflowAssignmentGuard(database, actor, key),
      ...before,
    ]);
  } catch (error) {
    throw financialConstraintError(error) ?? error;
  }
  try {
    await nativePpCommand(
      actor,
      writes[0]!.kind,
      writes[0]!.values.slice(),
      key,
      Date.now(),
      { operation, recordId: id, requestHash, result, authority },
      writes.slice(1),
    );
  } catch (error) {
    if (['40001', '40P01'].includes((error as { code?: unknown }).code as string)) throw error;
    try {
      if (actor.authority) {
        const active = await workflowActiveContext(database, actor);
        if (
          !active ||
          active.revision !== actor.authority.revision ||
          active.assignment_id !== actor.assignmentId ||
          active.assignment_version !== actor.authority.assignmentVersion
        )
          throw new BusinessRuleError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before submitting.');
        if (!(await workflowActiveGrant(database, actor, Date.now())))
          throw new BusinessRuleError(409, 'WORK_ROLE_UNAVAILABLE', 'Your selected assignment is no longer valid. Choose a work role again.');
      }
      const committed = await replayCommand<Result>(database, actor, key, operation, id, input);
      if (committed) return committed;
    } catch (inspection) {
      if ((inspection as { code?: unknown }).code !== '25P02') throw inspection;
    }
    throw financialConstraintError(error) ?? error;
  }
  if (after.length) await database.batch(after);
  await clearWorkflowCommandAssertions(database, key).run();
  return result;
}
