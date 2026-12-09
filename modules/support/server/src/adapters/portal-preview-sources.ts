import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeSupportLock, nativeSupportReadAll, SUPPORT_LOCK_PORTAL_PREVIEW_SOURCE, SUPPORT_RD_TICKET_SOURCE_IMAGE} from './native-support-read';
/** Public customer sharing uses its own verified Portal binding. This port
 * witnesses the actual existing case; it grants no Helpdesk collection read. */
export function portalPreviewSupportSourceReadLocks(database:SqlDatabase){return nativeSupportLock(SUPPORT_LOCK_PORTAL_PREVIEW_SOURCE,[],database);}
/** Owner-native read: the statement is planned by the Support native read
 * port (`RD_TICKET_SOURCE_IMAGE`) and executed on the caller's open unit.
 * This module carries no SQL for this read. */
export function portalPreviewSupportSourceImage(database:SqlDatabase,companyId:string,id:string){return nativeSupportReadAll<{image:string}>(SUPPORT_RD_TICKET_SOURCE_IMAGE,[id,companyId],database).then(result => result.results[0]?.image ?? null);}
