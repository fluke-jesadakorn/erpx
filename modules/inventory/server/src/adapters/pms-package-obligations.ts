import "server-only";
import { createHash } from "node:crypto";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { packageSettlementSource, type PackageSettlementSourceLock } from "@erpx/commercial-server/public/package-settlement-sources";
import { assertPmsPackageObligationSources } from "@erpx/pms-server/public/package-obligations";
import {INVENTORY_LOCK_PMS_PACKAGE_OBLIGATIONS,nativeInventoryLock,nativeInventoryReadAll,INVENTORY_RD_PMS_PACKAGE_OBLIGATIONS} from './native-inventory-read';
type Input = { companyId: string; packageId: string; packageVersion: number; moduleId: string; now: number };
const sources = new WeakMap<SqlDatabase, string>();
export async function lockPmsInventoryPackageObligationSources(owner: PostgresDatabase, lock: PackageSettlementSourceLock) {
  const { database, companyId } = packageSettlementSource(owner, lock);
  await database.batch(await nativeInventoryLock(INVENTORY_LOCK_PMS_PACKAGE_OBLIGATIONS,[],database));
  sources.set(database, companyId);
}
export async function pmsInventoryPackageObligations(owner: PostgresDatabase, database: SqlDatabase, input: Input) {
  owner.assertActiveTransaction(database);
  if (sources.get(database) !== input.companyId) throw new Error("PMS_INVENTORY_PACKAGE_OBLIGATION_SOURCE_REQUIRED");
  assertPmsPackageObligationSources(owner, database, input.companyId);
  if (input.moduleId !== "inventory" || input.packageId !== "pms" || input.packageVersion !== 1 || !Number.isSafeInteger(input.now) || input.now < 0)
    throw new Error("PMS_INVENTORY_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
  // Keep Company stock foundation work reachable, including work from another
  // owner using the same foundation. Shared attribution is conservative here.
  const facts = (await nativeInventoryReadAll<Record<string,unknown>>(INVENTORY_RD_PMS_PACKAGE_OBLIGATIONS,[input.companyId],database)).results;
  return { companyId: input.companyId, packageId: input.packageId, moduleId: "inventory", observedAt: input.now,
    revision: createHash("sha256").update(JSON.stringify({ companyId: input.companyId, packageVersion: input.packageVersion, facts })).digest("hex"), outstanding: facts.length };
}
