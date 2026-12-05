import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeCommerceReadFirst,RD_SUPPORT_ORDER_SOURCE_IMAGE} from './native-commerce-read';
import {COMMERCE_LOCK_ORDERS_WRITER,nativeCommerceLock} from './native-commerce-lock';
/** The existing Helpdesk ticket's actual order FK, including its native
 * version and customer identity. This does not grant Commerce collection read. */
export function supportOrderAttachmentSourceLocks(database:SqlDatabase){return nativeCommerceLock(COMMERCE_LOCK_ORDERS_WRITER,database);}
export function supportOrderAttachmentSourceImage(database:SqlDatabase,companyId:string,id:string){return nativeCommerceReadFirst<string>(RD_SUPPORT_ORDER_SOURCE_IMAGE,[id,companyId],database);}
