import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { readLegacyPeopleTransition, type Lane7Actor } from "./native-lane-7/client";
import { PP_LOCK_TABLE_LEGACY_ACCESS, ppLockRows } from "./pp-lock-tail-r68-native";

export async function lockLegacyPeopleAccess(db: SqlDatabase) {
  await ppLockRows(PP_LOCK_TABLE_LEGACY_ACCESS, [], db);
}

/**
 * The clocks consumed by IAM's existing lifecycle/provisioning predicates are
 * now owned by the native lane-7 axum reader. The owner executes the SQL, keeps
 * the Company predicate on every UNION arm and projects the deadline; this
 * function is transport only and fails closed when the native service is
 * unavailable. There is no TypeScript SQL fallback.
 */
export async function nextLegacyPeopleTransition(_db: SqlDatabase, companyId: string, observedAt: number, actor?: Lane7Actor) {
  return readLegacyPeopleTransition(companyId, observedAt, actor);
}
