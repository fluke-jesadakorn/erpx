import 'server-only';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import { executeNativeAll, executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativeSystemNotificationPlan, type NativeOwnerPlan } from './native-system-notification';

export type { NativeOwnerPlan };

/** Already-computed owner-policy fragments a registered kind splices around
 * its fixed spans (the Work Social purchase CTE prefix and where clause).
 * The native owner validates the shape before splicing; binds stay ordered. */
export type NativeOwnerReadFragments = Readonly<{ ctePrefix?: string; runtimePredicate?: string }>;

/** Fetch the fixed statement the native Collaboration owner registered for one
 * closed read kind. No SQL crosses the wire from the caller. */
export function nativeOwnerReadPlan(
  companyId: string,
  kind: string,
  values: readonly unknown[] = [],
  fragments?: NativeOwnerReadFragments,
): Promise<NativeOwnerPlan> {
  return nativeSystemNotificationPlan(companyId,
    { userId: '', recordType: '', recordId: '', recordVersion: 0, message: '', kind, values_json: JSON.stringify(values), ...(fragments?.ctePrefix !== undefined ? { cte_prefix: fragments.ctePrefix } : {}), ...(fragments?.runtimePredicate !== undefined ? { runtime_predicate: fragments.runtimePredicate } : {}) }, '', 0);
}

/** Execute one owner-planned `all` read on the caller's open unit. */
export async function nativeOwnerReadAll<T = Record<string, unknown>>(
  db: SqlDatabase,
  companyId: string,
  kind: string,
  values: readonly unknown[] = [],
  fragments?: NativeOwnerReadFragments,
): Promise<SqlResult<T>> {
  return executeNativeAll<T>(db, await nativeOwnerReadPlan(companyId, kind, values, fragments));
}

/** Execute one owner-planned `first` read on the caller's open unit. */
export async function nativeOwnerReadFirst<T = Record<string, unknown>>(
  db: SqlDatabase,
  companyId: string,
  kind: string,
  values: readonly unknown[] = [],
  column?: string,
  fragments?: NativeOwnerReadFragments,
): Promise<T | null> {
  return executeNativeFirst<T>(db, await nativeOwnerReadPlan(companyId, kind, values, fragments), column);
}

type GuardContext = Readonly<{ companyId?: string; db?: SqlDatabase; key?: string; now?: number }>;

export type NativeCollaborationGuard = SqlStatement & {
  readonly __nativeGuard: true;
  withContext(context: GuardContext): NativeCollaborationGuard;
};

/** One owner-planned caller-unit guard descriptor. Planning and the unchanged
 * Workflow assertion run at batch time on the caller's own unit, so no guard SQL
 * is composed in TypeScript and caller locks stay in place. */
export function nativeCollaborationGuard(
  db: SqlDatabase,
  companyId: string,
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  fragments?: NativeOwnerReadFragments,
): NativeCollaborationGuard {
  let context: GuardContext | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await nativeOwnerReadPlan(context?.companyId ?? companyId, kind, bound, fragments);
    const guard = assertionPlan(context?.db ?? db, context?.key ?? key, step, plan);
    return (context ? guard.withContext(context) : guard).run();
  };
  const descriptor = {
    __nativeGuard: true as const,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await execute(); return null; },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> { return (await execute()) as unknown as SqlResult<T>; },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as NativeCollaborationGuard;
}
