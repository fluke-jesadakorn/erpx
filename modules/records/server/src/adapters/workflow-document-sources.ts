import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {Row} from '@erpx/workflow-server/public/flow-routing-contract';
import {
  nativeRecordsReadAll,
  nativeRecordsReadFirst,
  RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_RECORD,
  RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_REQUEST,
  RECORDS_RD_WORKFLOW_DOCUMENT_RECORD,
  RECORDS_RD_WORKFLOW_DOCUMENT_REQUEST,
} from './native-records-read';
const kinds={
  request:{row:RECORDS_RD_WORKFLOW_DOCUMENT_REQUEST,page:RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_REQUEST},
  record:{row:RECORDS_RD_WORKFLOW_DOCUMENT_RECORD,page:RECORDS_RD_WORKFLOW_DOCUMENT_PAGE_RECORD},
} as const;
/** Native owner plans for the Records workflow-document reads. The kind selects
 * the exact fixed statement; the caller's unit and `[company_id,id]` bind are
 * unchanged, so the read observes the same snapshot. */
export function workflowDocument(db:SqlDatabase,kind:'request' | 'record',companyId:string,id:string){return nativeRecordsReadFirst<Row>(kinds[kind].row,[companyId,id],companyId,db);}
export function workflowDocumentPage(db:SqlDatabase,kind:'request' | 'record',companyId:string,after:string){return nativeRecordsReadAll<Row>(kinds[kind].page,[companyId,after],companyId,db);}
