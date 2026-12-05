import "server-only";
import contract from "./lock-plan-sources.json" with { type: "json" };
import { executeNativeRun, nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import type { SqlDatabase, SqlResult, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";

/**
 * Strict owner bridge for the native lock-plan registry.
 *
 * The allow-listed kind selects one fixed `LOCK TABLE` or row-lock statement
 * from `lock-plan-sources.json` (also bound into Rust by
 * `native_lock_plan.rs`). The statement executes on the caller's already-open
 * unit, so the lock still covers the caller's transaction. This bridge accepts
 * no caller SQL and has no TypeScript fallback.
 */
export const PL_LOCK_SCHEDULED_RELEASE_SOURCES = "pl_lock_scheduled_release_sources";
export const PL_LOCK_RELEASE_ATTACHMENT_SOURCES = "pl_lock_release_attachment_sources";
export const PL_LOCK_RELEASE_ROW = "pl_lock_release_row";
export const PL_LOCK_RELEASE_REVISION_SHARE = "pl_lock_release_revision_share";
export const PL_LOCK_LEGAL_RELEASE_REVISION_SHARE = "pl_lock_legal_release_revision_share";
export const PL_LOCK_RELEASE_ACCEPTANCE_SHARE = "pl_lock_release_acceptance_share";
export const PL_LOCK_ENGINEERING_REPLY = "pl_lock_engineering_reply";

const LOCKS = contract as Readonly<Record<string, string>>;

/** Resolve one allow-listed lock kind to its exact native contract statement. */
export function lockPlanSql(kind: string): string {
  if (!Object.hasOwn(LOCKS, kind)) throw new Error("PLATFORM_LOCK_PLAN_INVALID");
  return LOCKS[kind]!;
}

function planned(kind: string, values: readonly unknown[]): Readonly<{ sql: string; values: readonly unknown[] }> {
  const sql = lockPlanSql(kind);
  if ((sql.match(/\?/g) ?? []).length !== values.length) throw new Error("PLATFORM_LOCK_PLAN_INVALID");
  return { sql, values };
}

/** Prepare one allow-listed lock for the caller's batch or open unit. */
export function nativePlatformLock(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[] = [],
): SqlStatement {
  return nativeStatement(database, planned(kind, values));
}

/** Execute one allow-listed lock on the caller's open unit. */
export async function runNativePlatformLock<T = Record<string, unknown>>(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[] = [],
): Promise<SqlResult<T>> {
  return executeNativeRun<T>(database, planned(kind, values));
}
