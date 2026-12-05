import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeCommerceReadFirst,RD_CRM_ORDER_SOURCE_IMAGE} from './native-commerce-read';
import {COMMERCE_LOCK_ORDERS_WRITER,nativeCommerceLock} from './native-commerce-lock';
/** Fixed original quote/sale identity, never a caller-supplied source label. */
export function crmAttachmentOrderSourceLocks(database:SqlDatabase){return nativeCommerceLock(COMMERCE_LOCK_ORDERS_WRITER,database);}
export function crmAttachmentOrderSourceImage(database:SqlDatabase,companyId:string,id:string){return nativeCommerceReadFirst<string>(RD_CRM_ORDER_SOURCE_IMAGE,[id,companyId],database);}
