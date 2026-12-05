import "server-only";
import contract from "./legal-lock-plan-sources.json" with { type: "json" };
import { executeNativeRun, nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import type { SqlDatabase, SqlResult, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";

/**
 * Strict owner bridge for the native Legal lock-plan registry.
 *
 * The allow-listed kind selects one fixed `LOCK TABLE`, row-lock or advisory
 * statement from `legal-lock-plan-sources.json` (also bound into Rust by
 * `native_lock_plan.rs`). The statement executes on the caller's already-open
 * unit, so the lock still covers the caller's transaction. This bridge accepts
 * no caller SQL and has no TypeScript fallback.
 */
export const LEGAL_LOCK_COMPANY_ADVISORY = "legal_lock_company_advisory";
export const LEGAL_LOCK_FILES_ADVISORY = "legal_lock_files_advisory";
export const LEGAL_LOCK_OWNER_SOURCES = "legal_lock_owner_sources";
export const LEGAL_LOCK_ATTACHMENT_OWNER = "legal_lock_attachment_owner";
export const LEGAL_LOCK_PORTAL_SOURCES = "legal_lock_portal_sources";
export const LEGAL_LOCK_PORTAL_PURCHASE = "legal_lock_portal_purchase";
export const LEGAL_LOCK_CANONICAL_ATTACHMENT = "legal_lock_canonical_attachment";
export const LEGAL_LOCK_QUEUED_AI = "legal_lock_queued_ai";
export const LEGAL_LOCK_QUEUED_PROCESSING = "legal_lock_queued_processing";
export const LEGAL_LOCK_RETENTION_EXECUTION = "legal_lock_retention_execution";
export const LEGAL_LOCK_PACKAGE_OBLIGATIONS = "legal_lock_package_obligations";
export const LEGAL_LOCK_DESTRUCTION_APPROVED = "legal_lock_destruction_approved";
export const LEGAL_LOCK_DESTRUCTION_EXECUTING = "legal_lock_destruction_executing";

const LOCKS = contract as Readonly<Record<string, string>>;

function planned(kind: string, values: readonly unknown[]): Readonly<{ sql: string; values: readonly unknown[] }> {
  if (!Object.hasOwn(LOCKS, kind)) throw new Error("LEGAL_LOCK_PLAN_INVALID");
  const sql = LOCKS[kind]!;
  if ((sql.match(/\?/g) ?? []).length !== values.length) throw new Error("LEGAL_LOCK_PLAN_INVALID");
  return { sql, values };
}

/** Prepare one allow-listed lock for the caller's batch or open unit. */
export function nativeLegalLock(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[] = [],
): SqlStatement {
  return nativeStatement(database, planned(kind, values));
}

/** Execute one allow-listed lock on the caller's open unit. */
export async function runNativeLegalLock<T = Record<string, unknown>>(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[] = [],
): Promise<SqlResult<T>> {
  return executeNativeRun<T>(database, planned(kind, values));
}
