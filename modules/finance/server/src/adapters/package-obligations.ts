import "server-only";
import {nativeFinanceLock,FINANCE_LOCK_COMMAND_RECEIPTS_SHARE,FINANCE_LOCK_MONEY_SNAPSHOTS_SHARE,FINANCE_LOCK_PACKAGE_OBLIGATIONS_SHARE} from './native-finance-lock';
import {nativeFieldFinanceSourceReadLocks} from "@erpx/field-service-server/public/finance-record-sources";
import {serviceNoChargeSchemaAvailable} from "@erpx/finance-server/adapters/service-no-charge-sources";
import {nativeFinanceReadAll,FINANCE_RD_PACKAGE_OBLIGATIONS_FULL_WITH_SERVICE_NO_CHARGE,FINANCE_RD_PACKAGE_OBLIGATIONS_FULL_WITHOUT_SERVICE_NO_CHARGE,FINANCE_RD_PACKAGE_OBLIGATIONS_ADVANCED} from './native-finance-read';
import { createHash } from "node:crypto";
import type { PostgresDatabase } from "@erpx/platform-runtime-server/public/runtime/postgres";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import { packageSettlementSource, type PackageSettlementSourceLock } from "@erpx/commercial-server/public/package-settlement-sources";

type Input = { companyId: string; packageId: string; packageVersion: number; moduleId: string; now: number };
const sources = new WeakMap<SqlDatabase, string>();

/** Acquire before any owner read/snapshot, including tables currently empty.
 * A naked transaction or an earlier serializable snapshot cannot mint this port. */
export async function lockFinancePackageObligationSources(owner: PostgresDatabase, lock: PackageSettlementSourceLock) {
  const { database, companyId } = packageSettlementSource(owner, lock);
  await database.batch(await nativeFinanceLock(FINANCE_LOCK_COMMAND_RECEIPTS_SHARE, [], database));
  await database.batch(nativeFieldFinanceSourceReadLocks(database));
  await database.batch(await nativeFinanceLock(FINANCE_LOCK_MONEY_SNAPSHOTS_SHARE, [], database));
  await database.batch(await nativeFinanceLock(FINANCE_LOCK_PACKAGE_OBLIGATIONS_SHARE, [], database));
  
  sources.set(database, companyId);
}

/** Both base and add-on withdrawal retain original financial/Legal/file history.
 * This port never cancels work, removes a source or changes an owner transaction. */
export async function financePackageObligations(owner: PostgresDatabase, database: SqlDatabase, input: Input) {
  owner.assertActiveTransaction(database);
  if (sources.get(database) !== input.companyId) throw new Error("FINANCE_PACKAGE_OBLIGATION_SOURCE_REQUIRED");
  if (input.moduleId !== "finance" || !["finance", "finance-advanced"].includes(input.packageId) || input.packageVersion !== 1 || !Number.isSafeInteger(input.now) || input.now < 0)
    throw new Error("FINANCE_PACKAGE_OBLIGATION_SCOPE_REQUIRED");
  const full = input.packageId === "finance";
  const kind = full
    ? (await serviceNoChargeSchemaAvailable(database)
      ? FINANCE_RD_PACKAGE_OBLIGATIONS_FULL_WITH_SERVICE_NO_CHARGE
      : FINANCE_RD_PACKAGE_OBLIGATIONS_FULL_WITHOUT_SERVICE_NO_CHARGE)
    : FINANCE_RD_PACKAGE_OBLIGATIONS_ADVANCED;
  const facts = (await nativeFinanceReadAll(kind, [input.companyId], database)).results;
  return { companyId: input.companyId, packageId: input.packageId, moduleId: "finance", observedAt: input.now,
    revision: createHash("sha256").update(JSON.stringify({ companyId: input.companyId, packageId: input.packageId, packageVersion: input.packageVersion, facts })).digest("hex"), outstanding: facts.length };
}
