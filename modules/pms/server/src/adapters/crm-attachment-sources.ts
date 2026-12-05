import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativePmsLockStatement,nativePmsReadFirst,PMS_LOCK_CRM_ATTACHMENT_SOURCES,PMS_RD_CRM_ATTACHMENT_IMAGE} from './native-pms-read';
/** CRM's actual guest/reservation relationship remains owned by Hotel. */
export function crmAttachmentHotelSourceLocks(database:SqlDatabase){return nativePmsLockStatement(PMS_LOCK_CRM_ATTACHMENT_SOURCES,[],database);}
export function crmAttachmentHotelSourceImage(database:SqlDatabase,companyId:string,id:string){return nativePmsReadFirst<{image:string}>(PMS_RD_CRM_ATTACHMENT_IMAGE,[id,companyId],database).then(row=>row?.image??null);}
