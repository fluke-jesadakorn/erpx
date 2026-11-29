import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeRecordsReadFirst,RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE} from './native-records-read';
/** Source leases only. Original employee request visibility, participation and
 * route authority remain in getEmployeeRequest and the full File policy. */
export function legalRequestAttachmentSourceLocks(database:SqlDatabase){return [database.prepare('LOCK TABLE employee_requests,employee_request_events IN SHARE ROW EXCLUSIVE MODE'),database.prepare('LOCK TABLE approval_instances,approval_steps,approval_decisions IN SHARE ROW EXCLUSIVE MODE')];}
/** Native owner-plan read. The Records registry owns the exact source-image
 * statement; the caller executes it on its already-open unit with the same
 * `[id, company_id]` bind, so request, children, events and approvals share one
 * snapshot. No TypeScript SQL or fallback remains for this family. */
export function legalRequestAttachmentSourceImage(database:SqlDatabase,companyId:string,id:string){
  return nativeRecordsReadFirst<string>(RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,[id,companyId],companyId,database,'image');
}
