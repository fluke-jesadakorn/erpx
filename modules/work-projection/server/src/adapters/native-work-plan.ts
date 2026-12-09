import 'server-only';
import { randomUUID } from 'node:crypto';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import {
  executeNativeAll,
  executeNativeFirst,
  nativeStatement,
} from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeOwnerWriteRow } from './native-owner-write';

/** Fixed caller-unit read kinds shared with `domain/native_read_registry.rs`.
 * The owner resolves the SQL by kind; callers pass positional values only. */
export const WP_RD_WORK_CACHE_REVISIONS = 'wp_rd_work_cache_revisions';
export const WP_RD_WORK_CACHE_REVISIONS_FILTERED = 'wp_rd_work_cache_revisions_filtered';
export const WP_RD_WORK_CACHE_FENCE = 'wp_rd_work_cache_fence';
export const WP_RD_CALENDAR_ANNOUNCEMENT_AUTHORITY = 'wp_rd_calendar_announcement_authority';
export const WP_RD_CALENDAR_APPOINTMENT_AUTHORITY = 'wp_rd_calendar_appointment_authority';
export const WP_RD_CALENDAR_APPOINTMENT_EXISTS = 'wp_rd_calendar_appointment_exists';
export const WP_RD_CALENDAR_APPOINTMENT_VERSION = 'wp_rd_calendar_appointment_version';
export const WP_RD_CALENDAR_ANNOUNCEMENT_VERSION = 'wp_rd_calendar_announcement_version';
export const WP_RD_CALENDAR_ANNOUNCEMENT_IMAGE = 'wp_rd_calendar_announcement_image';
export const WP_RD_CALENDAR_APPOINTMENT_IMAGE = 'wp_rd_calendar_appointment_image';
export const WP_RD_CALENDAR_ROLE_PUBLISH = 'wp_rd_calendar_role_publish';
export const WP_RD_CALENDAR_ACTOR_SCOPE = 'wp_rd_calendar_actor_scope';
export const WP_RD_CALENDAR_ACTOR_SCOPE_CONTEXT = 'wp_rd_calendar_actor_scope_context';
export const WP_RD_CALENDAR_MANUAL_RELEASE = 'wp_rd_calendar_manual_release';
export const WP_RD_CALENDAR_ROLE_MANAGE = 'wp_rd_calendar_role_manage';
export const WP_RD_CALENDAR_INVITED_ATTENDEE = 'wp_rd_calendar_invited_attendee';
export const WP_RD_CALENDAR_COMMAND_RECEIPT = 'wp_rd_calendar_command_receipt';
export const WP_RD_CALENDAR_REMINDER_CONFIGURATION = 'wp_rd_calendar_reminder_configuration';
export const WP_RD_CALENDAR_REMINDER_RECIPIENTS = 'wp_rd_calendar_reminder_recipients';
export const WP_RD_CALENDAR_REMINDER_RECIPIENT = 'wp_rd_calendar_reminder_recipient';
export const WP_RD_CALENDAR_REMINDER_SOURCE = 'wp_rd_calendar_reminder_source';
export const WP_RD_CALENDAR_OCCURRENCE_EXCEPTION = 'wp_rd_calendar_occurrence_exception';
export const WP_RD_CALENDAR_ORGANIZER_PERSON = 'wp_rd_calendar_organizer_person';
export const WP_RD_COLLABORATION_CALENDAR_APPOINTMENT = 'wp_rd_collaboration_calendar_appointment';
export const WP_RD_COLLABORATION_CALENDAR_RECIPIENT = 'wp_rd_collaboration_calendar_recipient';
export const WP_RD_PAGE_LAYOUT = 'wp_rd_page_layout';
export const WP_RD_PAGE_LAYOUT_RECEIPT = 'wp_rd_page_layout_receipt';
export const WP_LOCK_CALENDAR_MANUAL_SOURCES = 'wp_lock_calendar_manual_sources';
export const WP_LOCK_CALENDAR_SETTLEMENT_SOURCES = 'wp_lock_calendar_settlement_sources';
export const WP_LOCK_PAGE_LAYOUT = 'wp_lock_page_layout';
export const WP_RD_CALENDAR_REMINDER_CANDIDATES = 'wp_rd_calendar_reminder_candidates';
export const WP_RD_CALENDAR_REMINDER_CANDIDATES_ENFORCED = 'wp_rd_calendar_reminder_candidates_enforced';
export const WP_RD_CALENDAR_REMINDER_CANDIDATES_ENFORCED_PROD = 'wp_rd_calendar_reminder_candidates_enforced_prod';

export type NativeWorkPlan = Readonly<{ sql: string; values: unknown[] }>;

const unavailable = (): never => {
  throw new ApiError(503, 'NATIVE_WORK_PLAN_UNAVAILABLE', 'The native Work plan is unavailable.');
};

async function plan(
  kind: string,
  values: readonly unknown[],
  companyId?: string,
): Promise<NativeWorkPlan> {
  if (!/^wp_(?:rd|lock)_[a-z0-9_]{1,100}$/.test(kind) || values.length > 64) return unavailable();
  const result = await nativeOwnerWriteRow<NativeWorkPlan>(
    kind,
    values,
    `wp-plan:${kind}:${randomUUID()}`,
    companyId ? { companyId } : {},
  );
  if (
    !result ||
    typeof result.sql !== 'string' ||
    !result.sql.trim() ||
    result.sql.length > 16 * 1024 ||
    !Array.isArray(result.values) ||
    result.values.length > 64
  )
    return unavailable();
  return { sql: result.sql, values: result.values };
}

/** Plan one fixed owner read and execute it on the caller's open unit. */
export async function nativeWorkAll<T = Record<string, unknown>>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId?: string,
): Promise<SqlResult<T>> {
  return executeNativeAll<T>(db, await plan(kind, values, companyId));
}

/** Plan one fixed owner read and take the first row on the caller's open unit. */
export async function nativeWorkFirst<T = Record<string, unknown>>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId?: string,
  column?: string,
): Promise<T | null> {
  return executeNativeFirst<T>(db, await plan(kind, values, companyId), column);
}

/** Plan one fixed caller-unit lock statement for the caller to batch in order. */
export async function nativeWorkLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId?: string,
): Promise<SqlStatement[]> {
  if (!kind.startsWith('wp_lock_')) return unavailable();
  return [nativeStatement(db, await plan(kind, values, companyId))];
}

/** Plan one fixed caller-unit guard and record it through the Workflow
 * assertion writer so it executes on the caller's own transaction. */
export async function nativeWorkGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId?: string,
): Promise<SqlResult<Record<string, unknown>>> {
  const planned = await plan(kind, values, companyId);
  return assertionPlan(db, key, step, planned)
    .withContext({ db, companyId, key, now: Date.now() })
    .run();
}
