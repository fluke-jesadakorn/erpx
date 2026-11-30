import 'server-only';
import { sha256 } from '@erpx/platform-runtime-server/public/crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { BusinessRuleError } from '@erpx/platform-shared-server/index';
import { assertion } from '@erpx/workflow-server/public/command-assertions';
import { clearWorkflowCommandAssertions } from '@erpx/workflow-server/public/command-assertion-effects';
import { iamMutationGuards } from '@erpx/identity-access-server/public/iam-store';
import { createWorkflowCommandGuards } from '@erpx/identity-access-server/public/workflow-command-authority';
import { financialConstraintError, workContextGuards } from '@erpx/workflow-server/public/command-guards';
import { replayCommand } from '@erpx/workflow-server/public/commands';
import { INVENTORY_NATIVECommand } from '@erpx/inventory-ui/adapters/server/native-inventory-command';

const { workflowAssignmentGuard } = createWorkflowCommandGuards(assertion);

type Scope = { companyId: string; branchId: string | null; departmentId: string | null };

async function runEffects(db: SqlDatabase, effects: readonly unknown[]): Promise<SqlResult[]> {
  const results: SqlResult[] = [];
  const sql: SqlStatement[] = [];
  for (const item of effects) {
    const effect = (item && typeof (item as { then?: unknown }).then === 'function' ? await item : item) as SqlStatement;
    if (!effect) continue;
    const candidate = effect as SqlStatement & { sql?: unknown };
    if (typeof candidate.run === 'function' && typeof candidate.sql !== 'string') {
      await candidate.run();
      continue;
    }
    sql.push(effect);
  }
  if (sql.length) results.push(...await db.batch(sql));
  return results;
}

async function fingerprint(actor: WorkContext, operation: string, recordId: string, input: unknown): Promise<string> {
  return sha256(JSON.stringify({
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
}

/**
 * Native Inventory commit. Replay and caller guards stay in TypeScript; the
 * business effects are owner-native statements, and the workflow receipt /
 * audit / outbox executes in Rust under the caller Idempotency-Key. There is
 * no TypeScript `executeCommand` fallback.
 */
export async function nativeInventoryCommandCommit<Result>(
  db: SqlDatabase,
  actor: WorkContext,
  key: string,
  operation: string,
  input: unknown,
  recordId: string,
  version: number,
  result: Result,
  effects: readonly SqlStatement[],
  scope?: Scope,
): Promise<Result> {
  if (!/^[a-zA-Z0-9:_.-]{8,180}$/.test(key))
    throw new BusinessRuleError(422, 'COMMAND_KEY_REQUIRED', 'Use a valid Idempotency-Key for this action.');
  const prior = await replayCommand<Result>(db, actor, key, operation, recordId, input);
  if (prior) return prior;
  const requestHash = await fingerprint(actor, operation, recordId, input);
  const authority = {
    role: actor.role,
    assignmentId: actor.assignmentId,
    iam: actor.iam,
    ...actor.authority,
    companyId: scope?.companyId ?? actor.companyId,
    branchId: scope?.branchId ?? actor.branchId,
    departmentId: scope?.departmentId ?? actor.departmentId,
  };
  try {
    await runEffects(db, [
      ...workContextGuards(db, actor, key),
      ...iamMutationGuards(db, actor, key),
      workflowAssignmentGuard(db, actor, key),
      ...effects,
    ]);
    await INVENTORY_NATIVECommand(
      actor,
      'inventory_command_receipt',
      [operation, recordId, requestHash, JSON.stringify(result), JSON.stringify(authority), String(version), actor.userId, key],
      key,
      Date.now(),
      { operation, recordId, requestHash, result: result as Record<string, unknown>, authority },
    );
  } catch (error) {
    const finance = financialConstraintError(error);
    if (finance) throw finance;
    if (error instanceof BusinessRuleError) throw new ApiError(error.status, error.code, error.message);
    throw error;
  }
  await clearWorkflowCommandAssertions(db, key).run();
  return result;
}
