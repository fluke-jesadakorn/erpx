import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {commerceQualityAttachmentReadSourceLocks} from '@erpx/commerce-server/public/quality-attachment-read-sources';
import {nativeQualityPlanFirst,RD_ATTACHMENT_IMAGE_HOLD,RD_ATTACHMENT_IMAGE_SPEC} from './native-quality-read';

export function isQualityAttachmentReadTarget(target:string){return target==='quality_hold'||target==='inventory_quality_hold'||target==='inventory_quality_spec';}
export function qualityAttachmentReadSourceLocks(database:SqlDatabase){return [
 ...commerceQualityAttachmentReadSourceLocks(database),
 database.prepare('LOCK TABLE inventory_quality_holds,inventory_quality_specs,inventory_quality_spec_metrics,inventory_quality_inspections,inventory_quality_measurements,inventory_quality_inspection_attachments,inventory_quality_cancellations,inventory_quality_disposition_events,inventory_counts,inventory_count_lines,inventory_count_lot_lines IN SHARE ROW EXCLUSIVE MODE'),
];}
/** Full current evidence and captured specification supplement the deliberately
 * stable purchase lineage. Optional legacy origin remains optional, without
 * upgrading a manual hold into an included Sales/Supply source. */
export function qualityAttachmentReadSourceImage(database:SqlDatabase,companyId:string,target:string,id:string){
 if(!isQualityAttachmentReadTarget(target))throw new Error('QUALITY_FILE_SOURCE_TARGET_REQUIRED');
 return nativeQualityPlanFirst<string>(target==='inventory_quality_spec'?RD_ATTACHMENT_IMAGE_SPEC:RD_ATTACHMENT_IMAGE_HOLD,[id,companyId],database,'image');
}
