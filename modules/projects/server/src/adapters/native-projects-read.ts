import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import { executeNativeAll, executeNativeFirst, executeNativeRun, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { assertion } from '@erpx/workflow-server/public/command-assertions';
import lockContract from './lock-plan-sources.json' with { type: 'json' };

/**
 * Strict owner transport for the native Projects `command-plan` read route.
 *
 * The axum owner plans the exact statement for a registered read, guard or
 * lock kind; this bridge emits no SQL, accepts no SQL from a caller, and
 * executes the returned statement on the caller's already-open unit so the
 * read observes uncommitted effects and the lock keeps the caller's order and
 * scope. Read kinds carry no receipt/audit/outbox ledger. Missing configuration
 * or any configured failure fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ host: string; origin: string; holdingSlug: string; holdingId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

/** Read-kind ids shared with the Rust read registry in `native_read_sql.rs`. */
export const PROJECTS_RD_TASK_ALERT_IMAGE = 'projects_rd_task_alert_image';
export const PROJECTS_RD_ALERT_RECIPIENT_ASSIGNMENTS = 'projects_rd_alert_recipient_assignments';
export const PROJECTS_RD_TASK_ALERT_AUTHORITY = 'projects_rd_task_alert_authority';
export const PROJECTS_RD_PURCHASE_SOURCE = 'projects_rd_purchase_source';
export const PROJECTS_RD_COMMAND_RECEIPT_OPERATION = 'projects_rd_command_receipt_operation';
export const PROJECTS_RD_PROJECT_MEMBER_ROWS = 'projects_rd_project_member_rows';
export const PROJECTS_RD_TASK_IMAGE = 'projects_rd_task_image';
export const PROJECTS_RD_ATTACHMENT_PROJECT_DESCRIPTOR = 'projects_rd_attachment_project_descriptor';
export const PROJECTS_RD_ATTACHMENT_PROJECT_OWNER = 'projects_rd_attachment_project_owner';
export const PROJECTS_RD_COLLABORATION_HOME_PROJECTS = 'projects_rd_collaboration_home_projects';
export const PROJECTS_RD_ASSIGNMENT_VERSION = 'projects_rd_assignment_version';
export const PROJECTS_RD_TASK_PROJECT_ID = 'projects_rd_task_project_id';
export const PROJECTS_RD_PURCHASE_TARGET_MILESTONE = 'projects_rd_purchase_target_milestone';
export const PROJECTS_RD_PURCHASE_TARGET_WORK_LOG = 'projects_rd_purchase_target_work_log';
export const PROJECTS_RD_PURCHASE_TARGET_WORK_DATE = 'projects_rd_purchase_target_work_date';
export const PROJECTS_RD_PURCHASE_TARGET_ALLOCATION = 'projects_rd_purchase_target_allocation';
export const PROJECTS_RD_PURCHASE_TARGET_COST_LINE = 'projects_rd_purchase_target_cost_line';
export const PROJECTS_RD_PURCHASE_TARGET_HANDOFF = 'projects_rd_purchase_target_handoff';
export const PROJECTS_RD_PURCHASE_ASSIGNMENT_AUTHORITY = 'projects_rd_purchase_assignment_authority';
export const PROJECTS_RD_METRIC_ASSIGNMENT_AUTHORITY = 'projects_rd_metric_assignment_authority';
export const PROJECTS_RD_TASK_SOURCE = 'projects_rd_task_source';
export const PROJECTS_RD_NATIVE_SOURCE_IDENTITY = 'projects_rd_native_source_identity';
export const PROJECTS_RD_OPTIONAL_PROJECT_REFERENCE = 'projects_rd_optional_project_reference';
export const PROJECTS_RD_TASK_PRODUCT_ENTRY = 'projects_rd_task_product_entry';
export const PROJECTS_RD_RECORD_SOURCE_VISIBILITY = 'projects_rd_record_source_visibility';

/** Lock-kind ids shared with the Rust lock registry in `native_lock_sql.rs`. */
export const PROJECTS_LOCK_ALERT_SOURCE = 'projects_lock_alert_source';
export const PROJECTS_LOCK_PROJECT_SHARE = 'projects_lock_project_share';
export const PROJECTS_LOCK_ASSIGNMENT_SHARE = 'projects_lock_assignment_share';
export const PROJECTS_LOCK_PROJECT_MEMBERS_SHARE = 'projects_lock_project_members_share';
export const PROJECTS_LOCK_PROJECT_MEMBERS_SHARE_EXCLUSIVE = 'projects_lock_project_members_share_exclusive';
export const PROJECTS_LOCK_PACKAGE_OBLIGATIONS = 'projects_lock_package_obligations';
export const PROJECTS_LOCK_TASK_SOURCE = 'projects_lock_task_source';

/** Guard-kind ids shared with the Rust guard registry in `native_guard_sql.rs`. */
export const PROJECTS_GUARD_ATTACHMENT_PROJECT_VERSION = 'projects_guard_attachment_project_version';

const unavailable = (): never => {
  throw new ApiError(503, 'PROJECTS_NATIVE_READ_UNAVAILABLE', 'The native Projects read service is unavailable.');
};
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, max = 4096): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= max;
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_PROJECTS_CONFIG;
  if (!raw) return unavailable();
  let value: unknown;
  try { value = JSON.parse(raw); } catch { return unavailable(); }
  if (!record(value) || typeof value.privateBaseUrl !== 'string' || !Array.isArray(value.holdings)) return unavailable();
  if (typeof value.timeoutMs !== 'number' || !Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 250 || value.timeoutMs > 30_000) return unavailable();
  let base: URL;
  try { base = new URL(value.privateBaseUrl); } catch { return unavailable(); }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname) || !base.port ||
    reservedPorts.has(port) || (port >= 3200 && port <= 3299) || base.username || base.password ||
    value.privateBaseUrl !== base.origin
  ) return unavailable();
  const holdings = value.holdings.map((item: unknown) => {
    if (!record(item) || typeof item.origin !== 'string' || typeof item.holdingSlug !== 'string' ||
        typeof item.holdingId !== 'string') return unavailable();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return unavailable(); }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password ||
        !/^[a-z0-9_-]+$/.test(item.holdingSlug) || !text(item.holdingId, 200)) return unavailable();
    const host = typeof item.host === 'string' && item.host.length > 0 ? item.host : origin.host;
    return { host, origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

type Planned = Readonly<{ sql: string; values: readonly unknown[] }>;

/** Ask the owner to plan one statement; only the typed kind and positional
 * values cross the wire. The reply is validated to carry exactly one owner
 * statement. */
async function plan(kind: string, values: readonly unknown[]): Promise<Planned> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'projects-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/projects/command-plan`, config.privateBaseUrl);
  let response: Response;
  try {
    response = await nativeRequest(url, {
      method: 'POST',
      headers: {
        host: holding.host,
        origin: holding.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
      },
      body: JSON.stringify({ kind, values, now: Date.now() }),
    }, config.timeoutMs);
  } catch { return unavailable(); }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(response.status, err?.code ?? 'PROJECTS_NATIVE_READ_FAILED', err?.message ?? 'The native Projects read was rejected.');
    }
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const statements = record(payload) ? (payload as { data?: { statements?: unknown } }).data?.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1) return unavailable();
  const statement = statements[0];
  if (!record(statement) || !text(statement.sql, 16384) || !Array.isArray(statement.values)) return unavailable();
  return { sql: statement.sql, values: statement.values };
}

/** Plan an owner read in Rust and run it on the caller's open unit. Pure read:
 * the kind selects the SQL; only routing-scoped values cross the wire. */
export async function nativeProjectReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  return executeNativeAll<T>(db, await plan(kind, values));
}

/** Run a single-row owner read and return its first row (or null). The retired
 * TypeScript `.first()` executed the same statement on the caller's unit and
 * took the first row; the native plan is executed the same way. */
export async function nativeProjectReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  return executeNativeFirst<T>(db, await plan(kind, values));
}

/** Plan a fixed caller-unit lock in Rust and prepare it on the caller's open
 * unit. The caller batches or runs the returned statement, preserving lock
 * order, transaction scope and result shape. */
export async function nativeProjectLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlStatement> {
  if (!/^projects_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  return nativeStatement(db, await plan(kind, values));
}

/** Prepare one allow-listed lock synchronously from the owner JSON contract.
 * Cross-owner callers batch these with their own statements and keep their
 * synchronous exports, lock order and transaction scope; Rust binds the same
 * bytes through `PROJECTS_LOCK_PLAN_SOURCES_JSON`. */
export function nativeProjectLockStatement(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): SqlStatement {
  if (!/^projects_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  const lockSql = (lockContract as Readonly<Record<string, string>>)[kind];
  if (!lockSql || (lockSql.match(/\?/g) ?? []).length !== values.length) return unavailable();
  return nativeStatement(db, { sql: lockSql, values });
}

/**
 * Plan one owner guard condition and hand it to the unchanged Workflow
 * assertion path on the caller's open unit. The condition is selected by the
 * Rust allow-list; this bridge accepts no SQL from a caller.
 */
export function nativeProjectGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId: string,
): SqlStatement {
  const bound = [...values];
  const context: { companyId?: string; now?: number } = {};
  const run = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await plan(kind, bound);
    const condition = planned.sql;
    const effect = assertion(db, key, step, condition, planned.values as (string | number | null)[]);
    return effect
      .withContext({ db, companyId: context.companyId ?? companyId, key, now: context.now ?? Date.now() })
      .run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    withContext(next: { companyId?: string; now?: number }) {
      Object.assign(context, next);
      return descriptor;
    },
    bind(...extra: unknown[]) {
      bound.push(...extra);
      return descriptor;
    },
    async run() { return run(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await run(); return null; },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      const result = await run();
      return result as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}

export const PROJECTS_RD_PACKAGE_OBLIGATIONS = 'projects_rd_package_obligations';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_IMAGE_OPEN = 'projects_rd_people_evaluation_project_image_open';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_IMAGE_RECORDS_FINANCE = 'projects_rd_people_evaluation_project_image_records_finance';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_IMAGE_RECORDS = 'projects_rd_people_evaluation_project_image_records';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_IMAGE_FINANCE = 'projects_rd_people_evaluation_project_image_finance';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_IMAGE_NONE = 'projects_rd_people_evaluation_project_image_none';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_ROWS_OPEN = 'projects_rd_people_evaluation_project_rows_open';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_ROWS_RECORDS_FINANCE = 'projects_rd_people_evaluation_project_rows_records_finance';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_ROWS_RECORDS = 'projects_rd_people_evaluation_project_rows_records';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_ROWS_FINANCE = 'projects_rd_people_evaluation_project_rows_finance';
export const PROJECTS_RD_PEOPLE_EVALUATION_PROJECT_ROWS_NONE = 'projects_rd_people_evaluation_project_rows_none';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN = 'projects_rd_exec_milestone_search_open';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_QUERY = 'projects_rd_exec_milestone_search_open_query';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_CURSOR = 'projects_rd_exec_milestone_search_open_cursor';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_OPEN_QUERY_CURSOR = 'projects_rd_exec_milestone_search_open_query_cursor';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED = 'projects_rd_exec_milestone_search_enforced';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_QUERY = 'projects_rd_exec_milestone_search_enforced_query';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_CURSOR = 'projects_rd_exec_milestone_search_enforced_cursor';
export const PROJECTS_RD_EXEC_MILESTONE_SEARCH_ENFORCED_QUERY_CURSOR = 'projects_rd_exec_milestone_search_enforced_query_cursor';
export const PROJECTS_RD_EXEC_MILESTONE_READ_OPEN = 'projects_rd_exec_milestone_read_open';
export const PROJECTS_RD_EXEC_MILESTONE_READ_ENFORCED = 'projects_rd_exec_milestone_read_enforced';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN = 'projects_rd_exec_dependency_search_open';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_QUERY = 'projects_rd_exec_dependency_search_open_query';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_CURSOR = 'projects_rd_exec_dependency_search_open_cursor';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_OPEN_QUERY_CURSOR = 'projects_rd_exec_dependency_search_open_query_cursor';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED = 'projects_rd_exec_dependency_search_enforced';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_QUERY = 'projects_rd_exec_dependency_search_enforced_query';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_CURSOR = 'projects_rd_exec_dependency_search_enforced_cursor';
export const PROJECTS_RD_EXEC_DEPENDENCY_SEARCH_ENFORCED_QUERY_CURSOR = 'projects_rd_exec_dependency_search_enforced_query_cursor';
export const PROJECTS_RD_EXEC_DEPENDENCY_READ_OPEN = 'projects_rd_exec_dependency_read_open';
export const PROJECTS_RD_EXEC_DEPENDENCY_READ_ENFORCED = 'projects_rd_exec_dependency_read_enforced';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_OPEN = 'projects_rd_exec_actual_hours_read_open';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_READ_ENFORCED = 'projects_rd_exec_actual_hours_read_enforced';
export const PROJECTS_RD_EXEC_POSTED_COST_READ_OPEN = 'projects_rd_exec_posted_cost_read_open';
export const PROJECTS_RD_EXEC_POSTED_COST_READ_ENFORCED = 'projects_rd_exec_posted_cost_read_enforced';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN = 'projects_rd_exec_actual_hours_search_open';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_QUERY = 'projects_rd_exec_actual_hours_search_open_query';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_CURSOR = 'projects_rd_exec_actual_hours_search_open_cursor';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_OPEN_QUERY_CURSOR = 'projects_rd_exec_actual_hours_search_open_query_cursor';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED = 'projects_rd_exec_actual_hours_search_enforced';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_QUERY = 'projects_rd_exec_actual_hours_search_enforced_query';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_CURSOR = 'projects_rd_exec_actual_hours_search_enforced_cursor';
export const PROJECTS_RD_EXEC_ACTUAL_HOURS_SEARCH_ENFORCED_QUERY_CURSOR = 'projects_rd_exec_actual_hours_search_enforced_query_cursor';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN = 'projects_rd_exec_posted_cost_search_open';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_QUERY = 'projects_rd_exec_posted_cost_search_open_query';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_CURSOR = 'projects_rd_exec_posted_cost_search_open_cursor';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_OPEN_QUERY_CURSOR = 'projects_rd_exec_posted_cost_search_open_query_cursor';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED = 'projects_rd_exec_posted_cost_search_enforced';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_QUERY = 'projects_rd_exec_posted_cost_search_enforced_query';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_CURSOR = 'projects_rd_exec_posted_cost_search_enforced_cursor';
export const PROJECTS_RD_EXEC_POSTED_COST_SEARCH_ENFORCED_QUERY_CURSOR = 'projects_rd_exec_posted_cost_search_enforced_query_cursor';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN = 'projects_rd_social_audience_options_open';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_HR = 'projects_rd_social_audience_options_open_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_AUTH = 'projects_rd_social_audience_options_open_auth';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_OPEN_AUTH_HR = 'projects_rd_social_audience_options_open_auth_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF = 'projects_rd_social_audience_options_enf';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR = 'projects_rd_social_audience_options_enf_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH = 'projects_rd_social_audience_options_enf_auth';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR = 'projects_rd_social_audience_options_enf_auth_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM = 'projects_rd_social_audience_options_enf_noperm';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR = 'projects_rd_social_audience_options_enf_noperm_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH = 'projects_rd_social_audience_options_enf_noperm_auth';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR = 'projects_rd_social_audience_options_enf_noperm_auth_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF = 'projects_rd_social_audience_source_enf';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR = 'projects_rd_social_audience_source_enf_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH = 'projects_rd_social_audience_source_enf_auth';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR = 'projects_rd_social_audience_source_enf_auth_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM = 'projects_rd_social_audience_source_enf_noperm';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR = 'projects_rd_social_audience_source_enf_noperm_hr';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH = 'projects_rd_social_audience_source_enf_noperm_auth';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR = 'projects_rd_social_audience_source_enf_noperm_auth_hr';
export const PROJECTS_RD_EXEC_METRIC_PROJECTS_OPEN = 'projects_rd_exec_metric_projects_open';
export const PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED = 'projects_rd_exec_metric_projects_enforced';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_DEFAULT = 'projects_rd_exec_metric_overdue_milestones_open_default';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_PROJECT = 'projects_rd_exec_metric_overdue_milestones_open_project';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_OWNER = 'projects_rd_exec_metric_overdue_milestones_open_owner';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_OTHER = 'projects_rd_exec_metric_overdue_milestones_open_other';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT = 'projects_rd_exec_metric_overdue_milestones_enforced_default';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT = 'projects_rd_exec_metric_overdue_milestones_enforced_project';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER = 'projects_rd_exec_metric_overdue_milestones_enforced_owner';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER = 'projects_rd_exec_metric_overdue_milestones_enforced_other';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_OPEN_DEFAULT = 'projects_rd_exec_metric_dependency_blockers_open_default';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_OPEN_PROJECT = 'projects_rd_exec_metric_dependency_blockers_open_project';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT = 'projects_rd_exec_metric_dependency_blockers_enforced_default';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT = 'projects_rd_exec_metric_dependency_blockers_enforced_project';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_DEFAULT = 'projects_rd_exec_metric_actual_hours_open_default';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_MONTH = 'projects_rd_exec_metric_actual_hours_open_month';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_OPEN_PROJECT = 'projects_rd_exec_metric_actual_hours_open_project';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT = 'projects_rd_exec_metric_actual_hours_enforced_default';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH = 'projects_rd_exec_metric_actual_hours_enforced_month';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT = 'projects_rd_exec_metric_actual_hours_enforced_project';
/** Plan one owner read and return its exact statement for callers that also
 * hand the statement to a derived-source reader (the executive metric
 * sources contract); the caller executes it on its own open unit. */
export async function nativeProjectReadPlan(kind: string, values: readonly unknown[]): Promise<Planned> {
  return plan(kind, values);
}

/** Attachment version-step write kind shared with the Rust write registry in
 * `native_read_sql.rs` (separate from the read registry). */
export const PROJECTS_WRITE_ATTACHMENT_VERSION_STEP = 'projects_write_attachment_version_step';

/** One owner-planned caller-unit write descriptor. Planning happens at
 * execution time (through the route's write branch) so a retained synchronous
 * repository contract can still hand the descriptor to its native effect
 * runner on the caller's open unit; no SQL is composed here and row counts
 * stay unchecked exactly as the retired literal's batch semantics. */
export function nativeProjectWriteStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!/^projects_write_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  let context: { db?: SqlDatabase; key?: string; companyId?: string; now?: number } | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await plan(kind, bound);
    return executeNativeRun<Record<string, unknown>>(context?.db ?? db, planned);
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    withContext(next: { db?: SqlDatabase; key?: string; companyId?: string; now?: number }) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      return ((await execute()).results[0] as T | undefined) ?? null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_DEFAULT = 'projects_rd_exec_metric_posted_cost_open_default';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_MONTH = 'projects_rd_exec_metric_posted_cost_open_month';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_OPEN_PROJECT = 'projects_rd_exec_metric_posted_cost_open_project';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT = 'projects_rd_exec_metric_posted_cost_enforced_default';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH = 'projects_rd_exec_metric_posted_cost_enforced_month';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT = 'projects_rd_exec_metric_posted_cost_enforced_project';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_OPEN_AGE_BAND = 'projects_rd_exec_metric_overdue_milestones_open_age_band';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND = 'projects_rd_exec_metric_overdue_milestones_enforced_age_band';
export const PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED_PROD = 'projects_rd_exec_metric_projects_enforced_prod';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT_PROD = 'projects_rd_exec_metric_overdue_milestones_enforced_default_prod';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT_PROD = 'projects_rd_exec_metric_overdue_milestones_enforced_project_prod';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER_PROD = 'projects_rd_exec_metric_overdue_milestones_enforced_owner_prod';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND_PROD = 'projects_rd_exec_metric_overdue_milestones_enforced_age_band_prod';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER_PROD = 'projects_rd_exec_metric_overdue_milestones_enforced_other_prod';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT_PROD = 'projects_rd_exec_metric_dependency_blockers_enforced_default_prod';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT_PROD = 'projects_rd_exec_metric_dependency_blockers_enforced_project_prod';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT_PROD = 'projects_rd_exec_metric_actual_hours_enforced_default_prod';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH_PROD = 'projects_rd_exec_metric_actual_hours_enforced_month_prod';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT_PROD = 'projects_rd_exec_metric_actual_hours_enforced_project_prod';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT_PROD = 'projects_rd_exec_metric_posted_cost_enforced_default_prod';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH_PROD = 'projects_rd_exec_metric_posted_cost_enforced_month_prod';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT_PROD = 'projects_rd_exec_metric_posted_cost_enforced_project_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_PROD = 'projects_rd_social_audience_options_enf_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR_PROD = 'projects_rd_social_audience_options_enf_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_PROD = 'projects_rd_social_audience_options_enf_auth_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR_PROD = 'projects_rd_social_audience_options_enf_auth_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_PROD = 'projects_rd_social_audience_options_enf_noperm_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR_PROD = 'projects_rd_social_audience_options_enf_noperm_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_PROD = 'projects_rd_social_audience_options_enf_noperm_auth_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR_PROD = 'projects_rd_social_audience_options_enf_noperm_auth_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_PROD = 'projects_rd_social_audience_source_enf_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR_PROD = 'projects_rd_social_audience_source_enf_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_PROD = 'projects_rd_social_audience_source_enf_auth_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR_PROD = 'projects_rd_social_audience_source_enf_auth_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_PROD = 'projects_rd_social_audience_source_enf_noperm_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR_PROD = 'projects_rd_social_audience_source_enf_noperm_hr_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_PROD = 'projects_rd_social_audience_source_enf_noperm_auth_prod';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR_PROD = 'projects_rd_social_audience_source_enf_noperm_auth_hr_prod';
export const PROJECTS_RD_EXEC_METRIC_PROJECTS_ENFORCED_ENG = 'projects_rd_exec_metric_projects_enforced_eng';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_DEFAULT_ENG = 'projects_rd_exec_metric_overdue_milestones_enforced_default_eng';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_PROJECT_ENG = 'projects_rd_exec_metric_overdue_milestones_enforced_project_eng';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OWNER_ENG = 'projects_rd_exec_metric_overdue_milestones_enforced_owner_eng';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_OTHER_ENG = 'projects_rd_exec_metric_overdue_milestones_enforced_other_eng';
export const PROJECTS_RD_EXEC_METRIC_OVERDUE_MILESTONES_ENFORCED_AGE_BAND_ENG = 'projects_rd_exec_metric_overdue_milestones_enforced_age_band_eng';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_DEFAULT_ENG = 'projects_rd_exec_metric_dependency_blockers_enforced_default_eng';
export const PROJECTS_RD_EXEC_METRIC_DEPENDENCY_BLOCKERS_ENFORCED_PROJECT_ENG = 'projects_rd_exec_metric_dependency_blockers_enforced_project_eng';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_DEFAULT_ENG = 'projects_rd_exec_metric_actual_hours_enforced_default_eng';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_MONTH_ENG = 'projects_rd_exec_metric_actual_hours_enforced_month_eng';
export const PROJECTS_RD_EXEC_METRIC_ACTUAL_HOURS_ENFORCED_PROJECT_ENG = 'projects_rd_exec_metric_actual_hours_enforced_project_eng';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_DEFAULT_ENG = 'projects_rd_exec_metric_posted_cost_enforced_default_eng';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_MONTH_ENG = 'projects_rd_exec_metric_posted_cost_enforced_month_eng';
export const PROJECTS_RD_EXEC_METRIC_POSTED_COST_ENFORCED_PROJECT_ENG = 'projects_rd_exec_metric_posted_cost_enforced_project_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_ENG = 'projects_rd_social_audience_options_enf_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_HR_ENG = 'projects_rd_social_audience_options_enf_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_ENG = 'projects_rd_social_audience_options_enf_auth_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_AUTH_HR_ENG = 'projects_rd_social_audience_options_enf_auth_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_ENG = 'projects_rd_social_audience_options_enf_noperm_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_HR_ENG = 'projects_rd_social_audience_options_enf_noperm_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_ENG = 'projects_rd_social_audience_options_enf_noperm_auth_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_OPTIONS_ENF_NOPERM_AUTH_HR_ENG = 'projects_rd_social_audience_options_enf_noperm_auth_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_ENG = 'projects_rd_social_audience_source_enf_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_HR_ENG = 'projects_rd_social_audience_source_enf_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_ENG = 'projects_rd_social_audience_source_enf_auth_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_AUTH_HR_ENG = 'projects_rd_social_audience_source_enf_auth_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_ENG = 'projects_rd_social_audience_source_enf_noperm_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_HR_ENG = 'projects_rd_social_audience_source_enf_noperm_hr_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_ENG = 'projects_rd_social_audience_source_enf_noperm_auth_eng';
export const PROJECTS_RD_SOCIAL_AUDIENCE_SOURCE_ENF_NOPERM_AUTH_HR_ENG = 'projects_rd_social_audience_source_enf_noperm_auth_hr_eng';
