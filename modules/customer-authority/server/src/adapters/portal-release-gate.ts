import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {CA_RD_PORTAL_RELEASE_ALLOWED,nativeOwnerReadFirst,nativePortalReadFirst} from './native-owner-read';

/** Execute the current owner release gate on the caller's open unit. The
 * owner plans the fixed read; callers supply only the Company and the Holding
 * scope and receive a boolean. No TypeScript gate SQL remains.
 *
 * The registered read is still the closed `TRUE` placeholder retired from the
 * TypeScript gate. It preserves today's behavior, not the production
 * `scheduledFeaturePredicate` engineering/rollout decision. That decision
 * needs the Platform Administration attested verification (run, source
 * fingerprint, software version, release manifest plus the native database
 * identity), which is not a fixed SQL kind; it stays recorded with the
 * customer-authority read-tail prerequisite until Platform Administration
 * publishes a caller-unit read. */
export async function portalReleaseAllowed(database:SqlDatabase,companyId:string,holdingSlug?:string){
  const row=holdingSlug
    ? await nativeOwnerReadFirst<boolean>(CA_RD_PORTAL_RELEASE_ALLOWED,[companyId],database,holdingSlug,'allowed')
    : await nativePortalReadFirst<boolean>(CA_RD_PORTAL_RELEASE_ALLOWED,[companyId],database,'allowed');
  return !!row;
}
