import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {nativeRecordsReadFirst,RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE} from './native-records-read';
import {recordsCallerUnitStatement,RECORDS_PLAN_LEGAL_REQUEST_SOURCE_LOCK,RECORDS_PLAN_LEGAL_APPROVAL_SOURCE_LOCK} from './native-caller-unit';
/** Source leases only. Original employee request visibility, participation and
 * route authority remain in getEmployeeRequest and the full File policy. */
export function legalRequestAttachmentSourceLocks(database:SqlDatabase){return [recordsCallerUnitStatement(database,RECORDS_PLAN_LEGAL_REQUEST_SOURCE_LOCK),recordsCallerUnitStatement(database,RECORDS_PLAN_LEGAL_APPROVAL_SOURCE_LOCK)];}
/** Native owner-plan read. The Records registry owns the exact source-image
 * statement; the caller executes it on its already-open unit with the same
 * `[id, company_id]` bind, so request, children, events and approvals share one
 * snapshot. No TypeScript SQL or fallback remains for this family. */
export function legalRequestAttachmentSourceImage(database:SqlDatabase,companyId:string,id:string){
  return nativeRecordsReadFirst<string>(RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE,[id,companyId],companyId,database,'image');
}
