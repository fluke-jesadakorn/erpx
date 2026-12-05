import "server-only";
import type { SqlDatabase } from "@erpx/platform-runtime-server/public/runtime/types";
import {nativeOrgOne,nativeOrgUnboundAll} from './native-organization-owner-write';
import {nativeOrgLockStatement} from './native-organization-lock';

/** Provider listing, called only after Platform Commercial authorization. */
export async function commercialCompanies(db: SqlDatabase) {
  return nativeOrgUnboundAll<{ id: string; slug: string; name: string }>(db, 'org_read_system_commercial_companies');
}

/** Freeze hierarchy and HR appointments while a one-off legacy license review is applied. */
export async function lockLegacyOrganizationAccess(db: SqlDatabase) {
  await nativeOrgLockStatement(db, 'org_lock_legacy_authority').run();
}

/** A future HR appointment can change the published module ceiling by time alone. */
export async function nextLegacyOrganizationTransition(db: SqlDatabase, companyId: string, observedAt: number) {
  const row = await nativeOrgOne<{ deadline: number | null }>(db, companyId, 'org_read_hr_transition_deadline', [companyId, companyId, observedAt]);
  return row?.deadline === null || row?.deadline === undefined ? null : Number(row.deadline);
}
