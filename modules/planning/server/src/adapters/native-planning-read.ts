import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeAll, executeNativeFirst, executeNativeRun } from '@erpx/platform-runtime-server/public/native-plan';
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

/** Closed fixed tail reads and the one optimistic version step retired in r3. */
export const PLANNING_RD_ATTACHMENT_SCENARIO_DESCRIPTOR = 'attachments.planning-scenario-descriptor';
export const PLANNING_RD_ATTACHMENT_SCENARIO_OPERATIONAL = 'attachments.planning-scenario-operational';
export const PLANNING_RD_CAPACITY_OPERATIONS = 'capacity.operations';
export const PLANNING_RD_CAPACITY_CALENDAR = 'capacity.calendar';
export const PLANNING_RD_CAPACITY_ALLOCATED_MINUTES = 'capacity.allocated-minutes';
export const PLANNING_RD_PACKAGE_OBLIGATIONS = 'package.obligations';
export const PLANNING_RD_SCENARIOS = 'command-sources.scenarios';
export const PLANNING_RD_SCENARIO = 'command-sources.scenario';
/** Bindless snapshot source fragments: registered plan text embedded by
 * callers as a subquery (attachment image rows, purchase witness rows). */
export const PLANNING_RD_ATTACHMENT_SCENARIO_SOURCE = 'attachments.planning-scenario-source-rows';
export const PLANNING_RD_ATTACHMENT_RECOMMENDATION_SOURCE = 'attachments.planning-recommendation-source-rows';
export const PLANNING_RD_PURCHASE_SCENARIO_SOURCE = 'purchases.planning-scenario-rows';
export const PLANNING_RD_PURCHASE_RECOMMENDATION_SOURCE = 'purchases.planning-recommendation-rows';
export const PLANNING_RD_PURCHASE_RESOURCE_SOURCE = 'purchases.planning-resource-rows';
export const PLANNING_RD_SCOPED_RECOMMENDATION = 'command-sources.scoped-recommendation';
export const PLANNING_RD_RECOMMENDATIONS = 'command-sources.recommendations';
export const PLANNING_RD_COMPARISON = 'command-sources.comparison';
export const PLANNING_RD_RESOURCES = 'command-sources.resources';
export const PLANNING_RD_CALENDAR = 'command-sources.calendar';
export const PLANNING_RD_EXECUTIVE_SHORTAGE = 'command-sources.executive-shortage';
export const PLANNING_RD_EXECUTIVE_RECOMMENDATION_PROPOSED = 'command-sources.executive-recommendation-proposed';
export const PLANNING_RD_EXECUTIVE_RECOMMENDATION_CAPACITY = 'command-sources.executive-recommendation-capacity';
/** Executive metric projections: fixed variants census-registered in the
 * Planning read registry (id x breakdown shape x source mode). */
export const PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_MONTH = 'executive-metrics.planning-shortage-scenarios.open.month';
export const PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_STATUS = 'executive-metrics.planning-shortage-scenarios.open.status';
export const PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_BRANCH = 'executive-metrics.planning-shortage-scenarios.open.branch';
export const PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_MONTH = 'executive-metrics.proposed-planning-recommendations.open.month';
export const PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_STATUS = 'executive-metrics.proposed-planning-recommendations.open.status';
export const PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_BRANCH = 'executive-metrics.proposed-planning-recommendations.open.branch';
export const PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_MONTH = 'executive-metrics.capacity-feasible-recommendations.open.month';
export const PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_STATUS = 'executive-metrics.capacity-feasible-recommendations.open.status';
export const PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_BRANCH = 'executive-metrics.capacity-feasible-recommendations.open.branch';
export const PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_MONTH = 'executive-metrics.planning-shortage-scenarios.enforced.month';
export const PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_STATUS = 'executive-metrics.planning-shortage-scenarios.enforced.status';
export const PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_BRANCH = 'executive-metrics.planning-shortage-scenarios.enforced.branch';
export const PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_MONTH = 'executive-metrics.proposed-planning-recommendations.enforced.month';
export const PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_STATUS = 'executive-metrics.proposed-planning-recommendations.enforced.status';
export const PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_BRANCH = 'executive-metrics.proposed-planning-recommendations.enforced.branch';
export const PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_MONTH = 'executive-metrics.capacity-feasible-recommendations.enforced.month';
export const PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_STATUS = 'executive-metrics.capacity-feasible-recommendations.enforced.status';
export const PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_BRANCH = 'executive-metrics.capacity-feasible-recommendations.enforced.branch';
export const PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION = 'attachments.planning-scenario-version-guard';
export const PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP = 'attachments.planning-scenario-version-step';

const READS = new Set<string>([
  PLANNING_RD_ATTACHMENT_SCENARIO_DESCRIPTOR,
  PLANNING_RD_ATTACHMENT_SCENARIO_OPERATIONAL,
  PLANNING_RD_CAPACITY_OPERATIONS,
  PLANNING_RD_CAPACITY_CALENDAR,
  PLANNING_RD_CAPACITY_ALLOCATED_MINUTES,
  PLANNING_RD_PACKAGE_OBLIGATIONS,
  PLANNING_RD_SCENARIOS,
  PLANNING_RD_SCENARIO,
  PLANNING_RD_ATTACHMENT_SCENARIO_SOURCE,
  PLANNING_RD_ATTACHMENT_RECOMMENDATION_SOURCE,
  PLANNING_RD_PURCHASE_SCENARIO_SOURCE,
  PLANNING_RD_PURCHASE_RECOMMENDATION_SOURCE,
  PLANNING_RD_PURCHASE_RESOURCE_SOURCE,
  PLANNING_RD_SCOPED_RECOMMENDATION,
  PLANNING_RD_RECOMMENDATIONS,
  PLANNING_RD_COMPARISON,
  PLANNING_RD_RESOURCES,
  PLANNING_RD_CALENDAR,
  PLANNING_RD_EXECUTIVE_SHORTAGE,
  PLANNING_RD_EXECUTIVE_RECOMMENDATION_PROPOSED,
  PLANNING_RD_EXECUTIVE_RECOMMENDATION_CAPACITY,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_MONTH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_STATUS,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_OPEN_BRANCH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_MONTH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_STATUS,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_OPEN_BRANCH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_MONTH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_STATUS,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_OPEN_BRANCH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_MONTH,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_STATUS,
  PLANNING_RD_EXEC_METRIC_SHORTAGE_ENFORCED_BRANCH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_MONTH,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_STATUS,
  PLANNING_RD_EXEC_METRIC_PROPOSED_RECOMMENDATIONS_ENFORCED_BRANCH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_MONTH,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_STATUS,
  PLANNING_RD_EXEC_METRIC_CAPACITY_FEASIBLE_RECOMMENDATIONS_ENFORCED_BRANCH,
]);

const WRITES = new Set<string>([
  PLANNING_WRITE_ATTACHMENT_SCENARIO_VERSION_STEP,
]);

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
  PLANNING_GUARD_ATTACHMENT_SCENARIO_VERSION,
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
  if (!READS.has(kind)) return closed(kind);
  return (await executeNativeAll<T>(db, await nativePlanningPlan(kind, values))).results;
}

/** Planned owner read returning one row (retired `.first()` parity). */
export async function nativePlanningReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  if (!READS.has(kind)) return closed(kind);
  return executeNativeFirst<T>(db, await nativePlanningPlan(kind, values));
}

/** Plan text for a bindless source fragment embedded as a subquery in a
 * larger owner statement; the SQL still comes only from the Rust registry. */
const SOURCE_PLANS = new Set<string>([
  PLANNING_RD_ATTACHMENT_SCENARIO_SOURCE,
  PLANNING_RD_ATTACHMENT_RECOMMENDATION_SOURCE,
  PLANNING_RD_PURCHASE_SCENARIO_SOURCE,
  PLANNING_RD_PURCHASE_RECOMMENDATION_SOURCE,
  PLANNING_RD_PURCHASE_RESOURCE_SOURCE,
]);
export async function nativePlanningSourceSql(kind: string): Promise<string> {
  if (!SOURCE_PLANS.has(kind)) return closed(kind);
  return (await nativePlanningPlan(kind, [])).sql;
}

type GuardContext = Readonly<{ holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number }>;

/** Plan one allow-listed Planning guard on the owner route and hand it to the
 * Workflow assertion writer on the caller's open unit. Planning stays deferred
 * until the descriptor runs, so retained synchronous guard lists keep shape;
 * no guard SQL is composed in TypeScript. Caller-unit flushes supply
 * `{holdingId, companyId, db, key, now}` through withContext; forward it
 * merged with the creation defaults to the Workflow assertion so it executes
 * on that unit. Without a caller context the inner descriptor is left
 * untouched, preserving the prior fallback exactly. */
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
    if (!context) return guard.run();
    return guard.withContext({
      ...context,
      db: context.db ?? db,
      key: context.key ?? key,
      now: context.now ?? Date.now(),
    }).run();
  };
  const descriptor = {
    __nativeWrite: true,
    kind,
    values,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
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

/** Plan one allow-listed fixed version step and execute it on the caller's
 * open unit. The descriptor is synchronous so retained effect arrays keep
 * their shape; SQL still comes only from the owner plan route. Caller-unit
 * flushes supply their context through withContext (spread-merged); the step
 * executes on `context.db` when supplied, else the creation db. */
export function nativePlanningWrite(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): SqlStatement {
  if (!WRITES.has(kind)) return closed(kind);
  let context: GuardContext | undefined;
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await nativePlanningPlan(kind, values);
    return executeNativeRun(context?.db ?? db, plan);
  };
  const descriptor = {
    __nativeWrite: true,
    kind,
    values,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind() { return descriptor; },
    run() { return execute(); },
    async first<T>() { await execute(); return null as T | null; },
    async all<T>() { return await execute() as SqlResult<T>; },
    async raw<T>() { await execute(); return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}
