import "server-only";
import contract from "./operations-caller-unit-plans.json" with { type: "json" };
import { nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";

/**
 * Strict owner bridge for the native Operations caller-unit plan registry.
 *
 * Allow-listed lock and fixed-write kinds select one statement from
 * `operations-caller-unit-plans.json`, which Rust binds with `include_str!`.
 * The statement executes on the caller's already-open unit, so batch order and
 * transaction scope are unchanged. This bridge accepts no caller SQL and has
 * no TypeScript fallback.
 */
export const OPERATIONS_LOCK_LEGACY_ROUTINE_SOURCES = "operations_lock_legacy_routine_sources";
export const OPERATIONS_LOCK_PROJECT_TASK_SOURCE = "operations_lock_project_task_source";
export const OPERATIONS_LOCK_PROJECT_SETTLEMENT_SOURCES = "operations_lock_project_settlement_sources";
export const OPERATIONS_LOCK_WORK_SETTLEMENT_SOURCES = "operations_lock_work_settlement_sources";
export const OPERATIONS_LOCK_COMMAND_RECEIPTS = "operations_lock_command_receipts";
export const OPERATIONS_LOCK_TASK_ATTACHMENT_SOURCES = "operations_lock_task_attachment_sources";
export const OPERATIONS_LOCK_TASK_ATTACHMENT_READ_SOURCES = "operations_lock_task_attachment_read_sources";
export const OPERATIONS_LOCK_WORK_TASK_ALERT_SOURCES = "operations_lock_work_task_alert_sources";
export const OPERATIONS_LOCK_WORK_TASK_PURCHASE_SOURCES = "operations_lock_work_task_purchase_sources";
export const OPERATIONS_LOCK_EVALUATION_TASK_SOURCES = "operations_lock_evaluation_task_sources";
export const OPERATIONS_WRITE_STAFF_TASK_VERSION_STEP = "operations_write_staff_task_version_step";

type Group = "lock" | "write";
const plans = contract as Readonly<Record<Group, Readonly<Record<string, string>>>>;

function planned(group: Group, kind: string, database: SqlDatabase, values: readonly unknown[]): SqlStatement {
  if (!/^operations_(?:lock|write)_[a-z0-9_]{1,100}$/.test(kind) || !Object.hasOwn(plans[group], kind))
    throw new ApiError(503, "OPERATIONS_NATIVE_PLAN_UNAVAILABLE", "The native Operations plan is unavailable.");
  const sql = plans[group][kind]!;
  if (sql.split("?").length - 1 !== values.length)
    throw new ApiError(503, "OPERATIONS_NATIVE_PLAN_UNAVAILABLE", "The native Operations plan is unavailable.");
  return nativeStatement(database, { sql, values: [...values] });
}

/** Prepare one allow-listed caller-unit lock for a batch or open unit. */
export function nativeOperationsLock(kind: string, database: SqlDatabase, values: readonly unknown[] = []): SqlStatement {
  return planned("lock", kind, database, values);
}

/** Prepare one allow-listed fixed owner write for the caller's open unit. */
export function nativeOperationsWrite(kind: string, database: SqlDatabase, values: readonly unknown[]): SqlStatement {
  return planned("write", kind, database, values);
}
