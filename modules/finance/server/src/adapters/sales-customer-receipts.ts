import 'server-only';
import { readPurchasedAccesses } from '@erpx/commercial-server/public/purchase-command-boundary';
import { packageClockSql, purchasedCapabilityPredicate } from '@erpx/commercial-server/public/purchased-capability-sql';
import { commerceFinanceSalesSources } from '@erpx/commerce-server/public/finance-sales-sources';
import { loadIamAuthority } from '@erpx/identity-access-server/public/iam-store';
import { assignmentReadSql } from '@erpx/identity-access-server/public/record-source-authority';
import { scheduledFeaturePredicate } from '@erpx/pms-server/public/feature-availability';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { financeSalesReceiptOriginalSources } from './sales-receipt-sources';
import { materializedClockCteSql } from './finance-read-tail-r19-sql';
import { ORIGINAL_PAYMENT_REVERSAL_GUARD } from './finance-read-tail-r41-sql';
import { FINANCE_SCOPE_BIND_SQL } from './finance-read-tail-r44-sql';
import type { SalesPostingSetupProductScope } from './sales-posting-setup';

const sales='finance.sales-posting';

/** Exact immutable customer-receipt page discovery; no collection or private
 * actor/snapshot is returned to the caller before Work context selection. */
export async function salesCustomerReceiptProductEntry(database:SqlDatabase,scope:SalesPostingSetupProductScope,receiptId:string){
 if(!scope.sessionId||!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1)return null;
 try{await loadIamAuthority(database,scope.companyId,scope.userId,scope.role,scope.sessionId);}catch(error){if(error instanceof ApiError&&(error.status===401||error.status===403))return null;throw error;}
 const access=(await readPurchasedAccesses(database,'enforced',scope.companyId,[sales]))[sales];if(!access.history)return null;
 const row=await database.prepare(`${materializedClockCteSql('receipt_entry_clock', packageClockSql)},receipt_scope AS MATERIALIZED(${FINANCE_SCOPE_BIND_SQL})
 SELECT receipt.id FROM finance_customer_receipts receipt CROSS JOIN receipt_scope CROSS JOIN receipt_entry_clock
 JOIN (${financeSalesReceiptOriginalSources}) original ON original.id=receipt.payment_id AND original.company_id=receipt.company_id
 JOIN (${commerceFinanceSalesSources.invoiceScope}) owned ON owned.invoice_id=original.invoice_id AND owned.company_id=original.company_id
 WHERE receipt.id=? AND receipt.company_id=receipt_scope.company_id AND (?::text IS NULL OR owned.branch_id=?) AND (?::text IS NULL OR owned.department_id=?)
 AND EXISTS(SELECT 1 FROM assignments WHERE id=? AND user_id=? AND company_id=receipt_scope.company_id AND role=? AND version=?)
 AND ${assignmentReadSql('receipt_scope','finance.read')}
 AND ${scheduledFeaturePredicate('receipt_scope.company_id','finance')} AND ${scheduledFeaturePredicate('receipt_scope.company_id','sales')}
 AND ${purchasedCapabilityPredicate('receipt_scope.company_id',sales,'history','receipt_entry_clock.now_ms')}
 ${ORIGINAL_PAYMENT_REVERSAL_GUARD}`)
 .bind(scope.companyId,scope.branchId,scope.departmentId,receiptId,scope.branchId,scope.branchId,scope.departmentId,scope.departmentId,scope.assignmentId,scope.userId,scope.role,scope.assignmentVersion,scope.assignmentId,scope.userId,scope.role).first();
 return row?{capability:sales,purchasePurpose:'history' as const}:null;
}
