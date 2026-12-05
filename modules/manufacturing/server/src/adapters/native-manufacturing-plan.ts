import "server-only";
import contract from "./manufacturing-caller-unit-plans.json" with { type: "json" };
import { nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import { ApiError } from "@erpx/platform-runtime-server/public/http";
import type { SqlDatabase, SqlStatement } from "@erpx/platform-runtime-server/public/runtime/types";

/**
 * Strict owner bridge for the native Manufacturing caller-unit plan registry.
 *
 * Allow-listed fixed-write kinds select one statement from
 * `manufacturing-caller-unit-plans.json`, which Rust binds with `include_str!`.
 * The statement executes on the caller's already-open unit, so bind order and
 * transaction scope are unchanged. This bridge accepts no caller SQL and has
 * no TypeScript fallback.
 */
export const MANUFACTURING_WRITE_ORDER_VERSION_STEP = "manufacturing_write_order_version_step";
export const MANUFACTURING_WRITE_SPECIFICATION_VERSION_STEP = "manufacturing_write_specification_version_step";

const writes = (contract as Readonly<Record<string, Readonly<Record<string, string>>>>).write;

/** Prepare one allow-listed fixed owner write for the caller's open unit. */
export function nativeManufacturingWrite(kind: string, database: SqlDatabase, values: readonly unknown[]): SqlStatement {
  if (!/^manufacturing_write_[a-z0-9_]{1,100}$/.test(kind) || !Object.hasOwn(writes, kind))
    throw new ApiError(503, "MANUFACTURING_NATIVE_PLAN_UNAVAILABLE", "The native Manufacturing plan is unavailable.");
  const sql = writes[kind]!;
  if (sql.split("?").length - 1 !== values.length)
    throw new ApiError(503, "MANUFACTURING_NATIVE_PLAN_UNAVAILABLE", "The native Manufacturing plan is unavailable.");
  return nativeStatement(database, { sql, values: [...values] });
}
