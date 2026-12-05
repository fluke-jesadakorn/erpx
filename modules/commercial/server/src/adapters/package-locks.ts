import "server-only";
import { nativeStatement } from "@erpx/platform-runtime-server/public/native-plan";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import plans from "./commercial-native-plans.json" with { type: "json" };

/** Acquire before Company advisory locks or owner row/table locks. Ordinary
 * writers coexist; a settlement snapshot excludes them before reading sources.
 * LOCK establishes no SERIALIZABLE data snapshot, including when it must wait.
 * The exact bytes live in the owner JSON contract included by the native
 * Commercial registry; this adapter emits no SQL literal. */
export function packageWriterFence(database: SqlDatabase) {
  return nativeStatement(database, { sql: plans.locks.writerFence, values: [] });
}
export async function lockPackageSettlementSources(database: SqlDatabase) {
  await nativeStatement(database, { sql: plans.locks.settlementSources, values: [] }).run();
}
