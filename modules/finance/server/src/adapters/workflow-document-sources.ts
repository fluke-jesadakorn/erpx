import {policyRead} from "@erpx/identity-access-server/public/iam-read-snapshot";
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import type {Row} from '@erpx/workflow-server/public/flow-routing-contract';
import {nativeFinanceReadAll,nativeFinanceReadFirst,FINANCE_RD_WORKFLOW_DOCUMENT_INVOICE,FINANCE_RD_WORKFLOW_DOCUMENT_JOURNAL,FINANCE_RD_WORKFLOW_PAGE_INVOICE,FINANCE_RD_WORKFLOW_PAGE_JOURNAL,FINANCE_RD_WORKFLOW_REFERENCE_INVOICE,FINANCE_RD_WORKFLOW_REFERENCE_JOURNAL} from './native-finance-read';
const tables={'invoice':'finance_invoices','journal':'finance_journals'};
export function workflowDocument(db:SqlDatabase,kind:'invoice' | 'journal',companyId:string,id:string){return nativeFinanceReadFirst<Row>(kind==='invoice'?FINANCE_RD_WORKFLOW_DOCUMENT_INVOICE:FINANCE_RD_WORKFLOW_DOCUMENT_JOURNAL,[id,companyId],db);}
export function workflowDocumentPage(db:SqlDatabase,kind:'invoice' | 'journal',companyId:string,after:string){return nativeFinanceReadAll<Row>(kind==='invoice'?FINANCE_RD_WORKFLOW_PAGE_INVOICE:FINANCE_RD_WORKFLOW_PAGE_JOURNAL,[companyId,after],db);}
export function workflowReferenceRows(db:SqlDatabase,kind:'invoice' | 'journal',companyId:string){return policyRead(db,JSON.stringify(["workflow-document-rows",companyId,kind]),()=>nativeFinanceReadAll<Row>(kind==='invoice'?FINANCE_RD_WORKFLOW_REFERENCE_INVOICE:FINANCE_RD_WORKFLOW_REFERENCE_JOURNAL,[companyId],db));}
