import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {CA_RD_PORTAL_RELEASE_ALLOWED,nativeOwnerReadFirst,nativePortalReadFirst} from './native-owner-read';

/** Execute the canonical scheduled-release gate on the caller's open unit.
 * The owner plans the fixed read; callers supply only the Company and the
 * Holding scope and receive a boolean. No TypeScript gate SQL remains. */
export async function portalReleaseAllowed(database:SqlDatabase,companyId:string,holdingSlug?:string){
  const row=holdingSlug
    ? await nativeOwnerReadFirst<boolean>(CA_RD_PORTAL_RELEASE_ALLOWED,[companyId],database,holdingSlug,'allowed')
    : await nativePortalReadFirst<boolean>(CA_RD_PORTAL_RELEASE_ALLOWED,[companyId],database,'allowed');
  return !!row;
}
