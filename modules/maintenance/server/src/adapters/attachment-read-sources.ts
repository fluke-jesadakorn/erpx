import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeMaintenanceReadFirst,MAINTENANCE_RD_ATTACHMENT_IMAGE} from './native-maintenance-plan';
/** The original Files policy may read a retained legacy Work row without a
 * current physical Asset. Observe optional lineage without inventing a join
 * requirement or acquiring the full People/Finance management capability. The
 * fixed image is planned by the native Maintenance registry and executed on the
 * caller's own unit. */
export function maintenanceAttachmentReadSourceImage(database:SqlDatabase,companyId:string,id:string){
 return nativeMaintenanceReadFirst<string>(MAINTENANCE_RD_ATTACHMENT_IMAGE,[id,companyId],database,{companyId},'image');
}
