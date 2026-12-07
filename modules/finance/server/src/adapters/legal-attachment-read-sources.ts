import 'server-only';
import type {SqlDatabase} from '@erpx/platform-runtime-server/public/runtime/types';
import {financeSourceDocumentReadLeases} from '@erpx/finance-server/adapters/document-purchases';
import {nativeFinanceReadFirst,FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE} from './native-finance-read';
import {nativeFinanceLockEffect,FINANCE_LOCK_LEGAL_INVOICE_ATTACHMENT_SRE} from './native-finance-lock';
/** Retain the actual payable and its original source joins under Legal's
 * complete parent. No generic Finance or included-source mutation is granted. */
export function legalInvoiceAttachmentSourceLocks(database:SqlDatabase,companyId:string){return [...financeSourceDocumentReadLeases(database,companyId),nativeFinanceLockEffect(FINANCE_LOCK_LEGAL_INVOICE_ATTACHMENT_SRE,[],database)];}
export function legalInvoiceAttachmentSourceImage(database:SqlDatabase,companyId:string,id:string){return nativeFinanceReadFirst<string>(FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE,[id,companyId],database);}
