import 'server-only';
import type { CommandActor } from '@erpx/workflow-server/domain/commands';
import type { SqlDatabase, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { sha256 } from '@erpx/platform-runtime-server/public/crypto';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { assertion } from '@erpx/workflow-server/public/command-assertions';
import { clearWorkflowCommandAssertions } from '@erpx/workflow-server/public/command-assertion-effects';
import { workContextGuards, financialConstraintError } from '@erpx/workflow-server/public/command-guards';
import { prepareOwnerCommandStatements } from '@erpx/workflow-server/public/command-policies';
import { replayCommand } from '@erpx/workflow-server/public/commands';
import { iamMutationGuards } from '@erpx/identity-access-server/public/iam-store';
import { createWorkflowCommandGuards, workflowActiveContext, workflowActiveGrant } from '@erpx/identity-access-server/public/workflow-command-authority';
import {
  isNativeWorkflowWrite,
  type NativeWorkflowWrite,
} from './native-workflow-write';
import {
  nativeWorkflowCommand,
  type NativeWorkflowReceipt,
  type NativeWorkflowStatement,
} from './native-workflow-command';

const { workflowWorkContextGuards, workflowAssignmentGuard } = createWorkflowCommandGuards(assertion);
const errorCode = (error: unknown): string | undefined =>
  error && typeof error === 'object' ? (error as { code?: unknown }).code as string | undefined : undefined;

/**
 * Workflow-native commit boundary. Replay, work-context/IAM/assignment guards
 * and code-owned guard statements stay on the caller's serializable unit; the
 * owner statement family and the workflow receipt/audit/outbox ledger execute
 * together in one native Workflow command. No TypeScript `executeCommand`
 * fallback remains at any adapter that routes through here.
 */
export async function nativeWorkflowCommit<Result>(
  database: SqlDatabase,
  actor: CommandActor,
  key: string,
  operation: string,
  input: unknown,
  recordId: string,
  version: number,
  result: Result,
  effects: SqlStatement[],
  eventScope?: Pick<CommandActor, 'companyId' | 'branchId' | 'departmentId'>,
): Promise<Result> {
  if (!/^[a-zA-Z0-9:_.-]{8,180}$/.test(key))
    throw new BusinessRuleError(422, 'COMMAND_KEY_REQUIRED', 'Use a valid Idempotency-Key for this action.');

  const prior = await replayCommand<Result>(database, actor, key, operation, recordId, input);
  if (prior) return prior;

  const prepared = await prepareOwnerCommandStatements(
    database, actor, key, operation, input, recordId, version, effects,
  );
  const writes: NativeWorkflowStatement[] = [];
  const guards: SqlStatement[] = [];
  for (const effect of prepared) {
    if (isNativeWorkflowWrite(effect)) {
      const write = effect as NativeWorkflowWrite;
      writes.push({ kind: write.kind, values: [...write.values] });
    } else {
      guards.push(effect);
    }
  }
  if (!writes.length)
    throw new BusinessRuleError(422, 'WORKFLOW_NATIVE_WRITE_REQUIRED', 'The Workflow owner write is unavailable.');

  const requestHash = await sha256(JSON.stringify({
    actor: actor.userId,
    assignment: actor.assignmentId,
    role: actor.role,
    authority: actor.authority,
    company: actor.companyId,
    branch: actor.branchId,
    department: actor.departmentId,
    operation,
    recordId,
    input,
  }));
  const authority = {
    role: actor.role,
    assignmentId: actor.assignmentId,
    iam: actor.iam,
    ...actor.authority,
    companyId: (eventScope ?? actor).companyId,
    branchId: (eventScope ?? actor).branchId,
    departmentId: (eventScope ?? actor).departmentId,
  };
  const receipt: NativeWorkflowReceipt = {
    operation,
    recordId,
    requestHash,
    result,
    authority,
    version: Number.isSafeInteger(version) && version > 0 ? version : 1,
  };

  const primary = writes[0];
  const followups = writes.slice(1);
  try {
    await database.batch([
      ...workflowWorkContextGuards(database, actor, key),
      ...iamMutationGuards(database, actor, key),
      workflowAssignmentGuard(database, actor, key),
      ...guards,
    ]);
  } catch (error) {
    throw financialConstraintError(error) ?? error;
  }

  try {
    return await nativeWorkflowCommand<Result>(
      actor,
      primary.kind,
      primary.values,
      key,
      Date.now(),
      receipt,
      followups,
    );
  } catch (error) {
    const code = errorCode(error);
    if (code === '40001' || code === '40P01') throw error;
    try {
      if (actor.authority) {
        const active = await workflowActiveContext(database, actor);
        if (
          !active ||
          active.revision !== actor.authority.revision ||
          active.assignment_id !== actor.assignmentId ||
          active.assignment_version !== actor.authority.assignmentVersion
        )
          throw new BusinessRuleError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload and review before continuing.');
        if (!await workflowActiveGrant(database, actor, Date.now()))
          throw new BusinessRuleError(409, 'WORK_ROLE_UNAVAILABLE', 'Your selected assignment is no longer valid. Choose a work role again.');
      }
      const committed = await replayCommand<Result>(database, actor, key, operation, recordId, input);
      if (committed) return committed;
    } catch (inspection) {
      if (errorCode(inspection) !== '25P02') throw inspection;
    }
    const constraint = financialConstraintError(error);
    if (constraint) throw constraint;
    if (error instanceof ApiError && error.status >= 400 && error.status < 500) throw error;
    throw error;
  } finally {
    await clearWorkflowCommandAssertions(database, key).run().catch(() => undefined);
  }
}

/** Whether a native Workflow command transport is configured. */
export function nativeWorkflowCommitAvailable(): boolean {
  return process.env.ERPX_NATIVE_WORKFLOW_COMMAND_CONFIG !== undefined;
}
