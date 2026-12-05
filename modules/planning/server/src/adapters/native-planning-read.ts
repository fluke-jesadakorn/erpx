import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeAll, executeNativeFirst } from '@erpx/platform-runtime-server/public/native-plan';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { nativePlanningPlan } from './native-lane-36/client';

/** Closed caller-unit guard kinds owned by the native Planning read registry.
 * The mounted owner route returns the byte-exact registered predicate; this
 * transport never composes SQL. */
export const PLANNING_GUARD_ROUTING_RESOURCE = 'command-sources.guard-routing-resource';
export const PLANNING_GUARD_COMPARISON = 'command-sources.guard-comparison';
export const PLANNING_GUARD_UNRELEASED_SCENARIO = 'command-sources.guard-unreleased-scenario';
export const PLANNING_GUARD_INDEPENDENT_RECOMMENDATION = 'command-sources.guard-independent-recommendation';
export const PLANNING_GUARD_CAPACITY_RESERVATION = 'command-sources.guard-capacity-reservation';
export const PLANNING_GUARD_RESOURCE_VERSION = 'resources.guard-resource-version';
export const PLANNING_GUARD_NO_ACTIVE_ALLOCATION = 'resources.guard-no-active-allocation';
export const PLANNING_GUARD_ACTIVE_RESOURCE_VERSION = 'resources.guard-active-resource-version';
export const PLANNING_GUARD_CALENDAR_VERSION = 'resources.guard-calendar-version';
export const PLANNING_GUARD_RELEASED_CAPACITY = 'resources.guard-released-capacity';
export const PLANNING_GUARD_ALLOCATED_RESOURCE_VERSION = 'resources.guard-allocated-resource-version';
export const PLANNING_GUARD_ALLOCATED_CALENDAR_VERSION = 'resources.guard-allocated-calendar-version';

const GUARDS = new Set<string>([
  PLANNING_GUARD_ROUTING_RESOURCE,
  PLANNING_GUARD_COMPARISON,
  PLANNING_GUARD_UNRELEASED_SCENARIO,
  PLANNING_GUARD_INDEPENDENT_RECOMMENDATION,
  PLANNING_GUARD_CAPACITY_RESERVATION,
  PLANNING_GUARD_RESOURCE_VERSION,
  PLANNING_GUARD_NO_ACTIVE_ALLOCATION,
  PLANNING_GUARD_ACTIVE_RESOURCE_VERSION,
  PLANNING_GUARD_CALENDAR_VERSION,
  PLANNING_GUARD_RELEASED_CAPACITY,
  PLANNING_GUARD_ALLOCATED_RESOURCE_VERSION,
  PLANNING_GUARD_ALLOCATED_CALENDAR_VERSION,
]);

const closed = (kind: string): never => {
  throw new ApiError(422, 'PLANNING_READ_PLAN_INVALID', 'Review the Planning owner read plan.');
};

/** Planned owner read returning all rows, executed on the caller's unit. */
export async function nativePlanningReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T[]> {
  if (!GUARDS.has(kind)) return closed(kind);
  return (await executeNativeAll<T>(db, await nativePlanningPlan(kind, values))).results;
}

/** Planned owner read returning one row (retired `.first()` parity). */
export async function nativePlanningReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  if (!GUARDS.has(kind)) return closed(kind);
  return executeNativeFirst<T>(db, await nativePlanningPlan(kind, values));
}

type GuardContext = Readonly<{ companyId?: string; db?: SqlDatabase; now?: number; key?: string }>;

/** Plan one allow-listed Planning guard on the owner route and hand it to the
 * Workflow assertion writer on the caller's open unit. Planning stays deferred
 * until the descriptor runs, so retained synchronous guard lists keep shape;
 * no guard SQL is composed in TypeScript. */
export function nativePlanningGuard(
  db: SqlDatabase,
  key: string,
  step: string,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!GUARDS.has(kind)) return closed(kind);
  let context: GuardContext | undefined;
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await nativePlanningPlan(kind, values);
    const guard = assertionPlan(context?.db ?? db, context?.key ?? key, step, plan);
    return (context ? guard.withContext(context) : guard).run();
  };
  const descriptor = {
    __nativeWrite: true,
    kind,
    values,
    withContext(next: GuardContext) { context = next; return descriptor; },
    bind() { return descriptor; },
    run() { return execute(); },
    async first<T>() { await execute(); return null as T | null; },
    async all<T>() {
      await execute();
      return { results: [] as T[], success: true, meta: { changes: 0, duration: 0 } } as SqlResult<T>;
    },
    async raw<T>() { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}
