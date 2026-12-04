import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {commercePackageEnforcementMode} from '@erpx/commercial-server/public/purchase-command-boundary';
import {purchasedCapabilityPredicate,packageClockSql} from '@erpx/commercial-server/public/purchased-capability-sql';
import type {CapabilityPurpose} from '@erpx/commercial-server/public/rules/packages';
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {selectOneProbe} from './customer-authority-read-sql';
import {portalReleaseAllowed} from './portal-release-gate';
import {CA_RD_PORTAL_PURCHASE_HISTORY,CA_RD_PORTAL_PURCHASE_NEW_WORK,CA_RD_PORTAL_PURCHASE_SETTLE_EXISTING,nativePortalReadFirst} from './native-owner-read';

/**
 * Fixed portal purchase port. Callers no longer construct or interpolate a
 * purchase predicate: they call this function on their already-open unit with
 * the Company that owns the binding/order row and the required purpose.
 *
 * Contract:
 * - `disabled` enforcement allows every read without a query.
 * - `shadow` enforcement keeps the scheduled release gate only.
 * - `enforced` requires the release gate AND the owner-planned
 *   `sales.portal` capability read for `history`, `settle-existing` or
 *   `new-work`.
 * - The capability statement is a fixed Rust owner read; the caller only binds
 *   `[companyId]`. Missing native configuration fails closed with no SQL
 *   fallback. Use the same unit as the surrounding command/read so the result
 *   observes uncommitted rows.
 */
export async function customerPortalPurchaseAllowed(database:SqlDatabase,companyId:string,purpose:CapabilityPurpose='history'){
  const mode=await commercePackageEnforcementMode();
  if(mode==='disabled')return true;
  if(!await portalReleaseAllowed(database,companyId))return false;
  if(mode==='shadow')return true;
  const kind=purpose==='new-work'?CA_RD_PORTAL_PURCHASE_NEW_WORK:purpose==='settle-existing'?CA_RD_PORTAL_PURCHASE_SETTLE_EXISTING:CA_RD_PORTAL_PURCHASE_HISTORY;
  return !!(await nativePortalReadFirst<boolean>(kind,[companyId],database,'allowed'));
}

/** @deprecated Dynamic SQL-fragment form retained only until the Files callers
 * and the wave3 grant-audit ingress switch to {@link customerPortalPurchaseAllowed}.
 * New code must not interpolate this predicate. The alias and purpose remain
 * code-owned; readers keep original verified identity, approved binding,
 * expiry, actual order and private file policy. */
export async function customerPortalPurchaseScope(_database:SqlDatabase,alias:'b'|'binding',purpose:CapabilityPurpose='history'){
  const mode=await commercePackageEnforcementMode();if(mode==='disabled')return 'TRUE';
  const release=scheduledFeaturePredicate(`${alias}.company_id`,'customer_authority');return mode==='shadow'?release:`(EXISTS(WITH portal_purchase_clock AS MATERIALIZED(SELECT ${packageClockSql} now_ms) ${selectOneProbe(`FROM portal_purchase_clock WHERE ${purchasedCapabilityPredicate(`${alias}.company_id`,'sales.portal',purpose,'portal_purchase_clock.now_ms')}`)}) AND ${release})`;
}
