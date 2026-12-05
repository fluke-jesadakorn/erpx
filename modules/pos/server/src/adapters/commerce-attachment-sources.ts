import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePosCommerceAttachmentImageStatement} from './native-pos-core-statement';
import {nativePosLock,POS_LOCK_COMMERCE_ATTACHMENT_SOURCES} from './native-pos-lock';
/** Original generic product-image fallback remains POS-owned. This private
 * witness exposes no catalog or register-management permission. */
export function commerceAttachmentPosSourceLocks(database:SqlDatabase){return nativePosLock(POS_LOCK_COMMERCE_ATTACHMENT_SOURCES,database);}
export function commerceAttachmentPosSourceImage(database:SqlDatabase,companyId:string,productId:string){return nativePosCommerceAttachmentImageStatement<{image:string}>(database,companyId,productId).then(row=>row?.image??null);}
