import { FINANCE_SCOPE_BIND_SQL } from './finance-read-tail-r44-sql';
import { clockProbeSql } from './finance-read-tail-r50-sql';
import {rootOwnerExistsSql, materializedClockCteSql} from './finance-read-tail-r19-sql';
import { JOURNAL_SELECT_PREFIX } from './finance-read-tail-r30-sql';
import {FINANCE_RD_DOCUMENT_COMMAND_RECEIPT_EXISTS,FINANCE_RD_DOCUMENT_LEGACY_FIELD_JOURNAL,FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL,FINANCE_RD_DOCUMENT_SOURCE_TYPE,nativeFinanceReadFirst,FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED,FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD,FINANCE_RD_DOCUMENT_POS_STOCK_GUARD,FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD,FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD,FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_SALES,FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_INVENTORY,FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_SERVICE,FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SALES_DEFAULT,FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SALES_ORDINARY,FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_ASSETS,FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SERVICE,FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_SALES_DEFAULT,FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_SALES_ORDINARY,FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_POST_SOURCE_REFUND_SALES,FINANCE_RD_DOCUMENT_POST_SOURCE_REFUND_INVENTORY,FINANCE_RD_DOCUMENT_POST_SOURCE_SUPPLIER_BATCH_SALES,FINANCE_RD_DOCUMENT_POST_SOURCE_SUPPLIER_BATCH_INVENTORY,nativeFinanceReadStatement,FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_POS,FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_HOTEL,FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_FALSE,FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_SALES,FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_INVENTORY,FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_SERVICE,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_POS,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_HOTEL,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSET_RECOGNITION,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSET_DISPOSAL,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_PAYROLL,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SALES_DEFAULT,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SALES_ORDINARY,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSETS,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SERVICE,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_POS,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_HOTEL,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_FALSE,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SALES_DEFAULT,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SALES_ORDINARY,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SERVICE,FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_FALSE,FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_SALES,FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_INVENTORY,FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_FALSE,FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_SALES,FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_INVENTORY,FINANCE_RD_DOCUMENT_HISTORY_INVOICE_POS,FINANCE_RD_DOCUMENT_HISTORY_INVOICE_HOTEL,FINANCE_RD_DOCUMENT_HISTORY_INVOICE_FALSE,FINANCE_RD_DOCUMENT_HISTORY_INVOICE_SALES,FINANCE_RD_DOCUMENT_HISTORY_INVOICE_INVENTORY,FINANCE_RD_DOCUMENT_HISTORY_INVOICE_SERVICE,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_POS,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_HOTEL,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSET_RECOGNITION,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSET_DISPOSAL,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_PAYROLL,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SALES_ORDINARY,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SALES_DEFAULT,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSETS,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SERVICE,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_POS,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_HOTEL,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_FALSE,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SALES_ORDINARY,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SALES_DEFAULT,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SERVICE,FINANCE_RD_DOCUMENT_HISTORY_REFUND_FALSE,FINANCE_RD_DOCUMENT_HISTORY_REFUND_SALES,FINANCE_RD_DOCUMENT_HISTORY_REFUND_INVENTORY,FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_FALSE,FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_SALES,FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_INVENTORY,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_ACCOUNTING,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_POS,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_HOTEL,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_FALSE,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_PAYROLL,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_SALES,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_INVENTORY,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_ASSETS,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_SERVICE,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ACCOUNTING,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_POS,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_HOTEL,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSET_RECOGNITION,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSET_DISPOSAL,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PAYROLL,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_ORDINARY,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_DEFAULT,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSETS,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SERVICE,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_BANKING,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_POS,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_HOTEL,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_FALSE,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_PAYROLL,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SALES_ORDINARY,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SALES_DEFAULT,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_INVENTORY_ORDINARY,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_INVENTORY_DEFAULT,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_ASSETS,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SERVICE,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_BANKING,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_POS,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_HOTEL,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_FALSE,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_PAYROLL,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_SALES,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_INVENTORY,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_ASSETS,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_PRODUCT_REFUND_SERVICE,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_BANKING,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_POS,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_HOTEL,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_FALSE,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_PAYROLL,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_SALES,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_INVENTORY,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_ASSETS,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_PRODUCTION_COSTING,FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_SERVICE,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SERVICE_INITIAL,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_POS_INITIAL,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PRODUCTION_COSTING_INITIAL,FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_INITIAL} from './native-finance-read';
import {serviceInitialStockJournalCapabilities,serviceInitialStockJournalMarked,serviceInitialStockJournalMarkedPredicate,serviceInitialStockJournalPredicate,serviceInitialStockJournalReadPredicate} from '@erpx/finance-server/adapters/service-initial-stock-journal-sources';
import {posInitialStockJournalCapabilities,posInitialStockJournalMarked,posInitialStockJournalMarkedPredicate,posInitialStockJournalPredicate,posInitialStockJournalReadPredicate} from '@erpx/finance-server/adapters/pos-initial-stock-journal-sources';
import {manufacturingInitialStockJournalCapabilities,manufacturingInitialStockJournalMarked,manufacturingInitialStockJournalMarkedPredicate,manufacturingInitialStockJournalPredicate,manufacturingInitialStockJournalReadPredicate} from '@erpx/finance-server/adapters/manufacturing-initial-stock-journal-sources';
import {manufacturingFinanceRecordSources,manufacturingFinanceSourceReadLocks} from "@erpx/manufacturing-server/public/finance-record-sources";
import {nativeFieldFinanceLineage,nativeFieldFinanceSourceReadLocks} from "@erpx/field-service-server/public/finance-record-sources";
import "server-only";
import {nativeFinanceLockEffect} from './native-finance-read';
import {nativeFinanceLock,FINANCE_LOCK_SOURCE_PAYMENT_WRITER_SRE,FINANCE_LOCK_SOURCE_SUPPLIER_CORRECTION_JOURNALS_SRE,FINANCE_LOCK_SOURCE_SUPPLIER_CORRECTION_CHARTS_SHARE,FINANCE_LOCK_DOCUMENT_INVOICE_ROWS,FINANCE_LOCK_DOCUMENT_JOURNAL_ROWS,FINANCE_LOCK_DOCUMENT_PAYMENT_ROWS,FINANCE_LOCK_DOCUMENT_REFUND_ROWS,FINANCE_LOCK_DOCUMENT_SUPPLIER_BATCH_ROWS,FINANCE_LOCK_SALES_INVOICE_PREPARE_ROWS} from './native-finance-lock';
import type {SqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import type {WorkContext} from "@erpx/identity-access-server/public/authorization";
import { scheduledFeaturePredicate } from "@erpx/pms-server/public/feature-availability";
import {assignmentReadSql} from "@erpx/identity-access-server/public/record-source-authority";
import {assertionPlan} from "@erpx/workflow-server/public/command-assertions";
import {financePackageEnforcementMode,readPurchasedAccesses,checkPurchasedCapability,companyPurchaseReadLocks} from "@erpx/commercial-server/public/purchase-command-boundary";
import {purchasedCapabilityPredicate,packageClockSql} from "@erpx/commercial-server/public/purchased-capability-sql";
import {posFinanceRecordSources} from "@erpx/pos-server/public/finance-record-sources";
import {pmsFinanceRecordSources} from "@erpx/pms-server/public/finance-record-sources";
import {payrollFinanceRecordSources} from "@erpx/people-payroll-server/public/finance-record-sources";
import {commerceFinanceRecordSources,commerceSalesFinanceOrdinaryRecordSources,commercePurchaseFinanceOrdinaryRecordSources,commerceFinanceSourceReadLocks} from "@erpx/commerce-server/public/finance-record-sources";
import {inventoryFinanceRecordSources,inventoryFinanceSourceReadLocks} from "@erpx/inventory-server/public/finance-record-sources";
import {maintenanceFinanceRecordSources,maintenanceFinanceSourceReadLocks} from "@erpx/maintenance-server/public/finance-record-sources";
import {holdingResources} from "../../../../../platform/runtime/server/src/public/runtime";
import {isTransactionalSqlDatabase} from "@erpx/platform-runtime-server/public/runtime/types";
import {ApiError} from "@erpx/platform-runtime-server/public/http";
import {requireFinanceCurrentAuthority,requireFinancePurchasedRead,withFinancePurchasedCommand} from "@erpx/finance-server/adapters/purchase-boundary";
import type {CapabilityPurpose} from "@erpx/commercial-server/public/rules/packages";
import {financeSourceAccess} from "@erpx/finance-server/adapters/source-purchases";
import {standaloneSalesCompletionReceiptQuery} from "@erpx/finance-server/adapters/sales-completion-proof";
import { clearWorkflowCommandAssertions } from "@erpx/workflow-server/public/command-assertion-effects";
import {executeWithNativeEffects} from "@erpx/workflow-server/public/native-workflow-evidence";

export type FinanceDocumentKind="invoice"|"journal"|"payment"|"refund"|"supplier-batch";
const tables={invoice:"finance_invoices",journal:"finance_journals",payment:"finance_payments",refund:"finance_refund_obligations","supplier-batch":"finance_supplier_batches"} as const;
const foundations=["finance.pos-posting","finance.hotel-posting","finance.asset-recognition","finance.asset-disposal","people.payroll","finance.sales-posting","finance.inventory-valuation","assets.parts-costs","finance.production-costing","finance.service-invoice"] as const;
const base=(kind:FinanceDocumentKind)=>kind==="payment"||kind==="refund"||kind==="supplier-batch"?"finance.banking":"finance.accounting";
function roots(kind:FinanceDocumentKind,alias="d"){
  // A projected book journal retains the identity of its actual primary. A
  // free-form source_type/source_id cannot manufacture this book relationship.
  return kind==="journal"?`SELECT ${alias}.id,${alias}.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=${alias}.company_id WHERE b.secondary_journal_id=${alias}.id`:`SELECT ${alias}.id,${alias}.company_id`;
}
type CommerceProof="ordinary"|"retained";
const commerceProofs=(kind:FinanceDocumentKind,capability:string):readonly (CommerceProof|undefined)[]=>(capability==="finance.sales-posting"||capability==="finance.inventory-valuation")&&(kind==="journal"||kind==="payment")?["ordinary","retained"]:[undefined];
function commerceOwnerPredicate(kind:FinanceDocumentKind,capability:string,commerceProof?:CommerceProof){
  const commerce=capability==="finance.sales-posting"?(commerceProof==="ordinary"?commerceSalesFinanceOrdinaryRecordSources:commerceFinanceRecordSources.sales):capability==="finance.inventory-valuation"?(commerceProof==="ordinary"?commercePurchaseFinanceOrdinaryRecordSources:commerceFinanceRecordSources.purchase):null;
  if(!commerce)return "FALSE";
  const linked=`${rootOwnerExistsSql(roots(kind), commerce[kind], 'owner_source')}`;
  if(capability!=="finance.sales-posting"||kind!=="invoice")return linked;
  // Standalone service invoices are born from Sales' exact completion command,
  // even though they have no Commerce fulfillment FK. Tie the included Finance
  // history/posting right to that committed command receipt and its normal
  // audit/outbox evidence; source labels and a caller-supplied invoice ID alone
  // never establish Sales ownership.
  const standalone=`(d.kind='receivable' AND d.source_type='standalone' AND d.source_id IS NULL AND EXISTS(${standaloneSalesCompletionReceiptQuery("d")}))`;
  return `(${linked} OR ${standalone})`;
}
function ownerPredicate(kind:FinanceDocumentKind,capability:string,commerceProof?:CommerceProof){
  if(capability==="finance.service-invoice"){const original=kind==="invoice"||kind==="journal"||kind==="payment"?`${rootOwnerExistsSql(roots(kind), nativeFieldFinanceLineage[kind], 'owner_source')}`:"FALSE";return kind==="journal"?`(${original} OR ${serviceInitialStockJournalPredicate("d")})`:original;}
  if(capability==="finance.sales-posting"||capability==="finance.inventory-valuation"){
    const commerce=commerceOwnerPredicate(kind,capability,commerceProof);
    const inventory=capability==="finance.inventory-valuation"?inventoryFinanceRecordSources.journal:inventoryFinanceRecordSources.salesCountJournal;
    return kind==="journal"?`(${commerce} OR ${rootOwnerExistsSql(roots(kind), inventory, 'owner_source')})`:commerce;
  }
  if(capability==="assets.parts-costs")return kind==="journal"?`${rootOwnerExistsSql(roots(kind), maintenanceFinanceRecordSources.journal, 'owner_source')}`:"FALSE";
  if(capability==="finance.production-costing")return kind==="journal"?`(${rootOwnerExistsSql(roots(kind), manufacturingFinanceRecordSources.journal, 'owner_source')} OR ${manufacturingInitialStockJournalPredicate("d")})`:"FALSE";
  if(kind==="refund"||kind==="supplier-batch")return "FALSE";
  const source=capability==="finance.pos-posting"?posFinanceRecordSources[kind]:capability==="finance.hotel-posting"?pmsFinanceRecordSources[kind]:null;
  if(source){
    const direct=`${rootOwnerExistsSql(roots(kind), source, 'owner_source')}`;
    if(kind!=="payment")return kind==='journal'&&capability==='finance.pos-posting'?`(${direct} OR ${posInitialStockJournalPredicate('d')})`:direct;
    const journals=capability==="finance.pos-posting"?posFinanceRecordSources.journal:pmsFinanceRecordSources.journal;
    return `(${direct} OR EXISTS(SELECT 1 FROM (${journals}) owner_journal WHERE owner_journal.company_id=d.company_id AND owner_journal.id=d.journal_id))`;
  }
  if(kind==="journal"&&capability==="finance.asset-recognition")return `EXISTS(SELECT 1 FROM (${roots(kind)}) root JOIN finance_assets a ON a.activation_journal_id=root.id AND a.company_id=root.company_id)`;
  if(kind==="journal"&&capability==="finance.asset-disposal")return `EXISTS(SELECT 1 FROM (${roots(kind)}) root JOIN finance_asset_disposals a ON a.journal_id=root.id AND a.company_id=root.company_id AND a.status='posted')`;
  if(kind==="journal"&&capability==="people.payroll")return `${rootOwnerExistsSql(roots(kind), payrollFinanceRecordSources.journal, 'owner_source')}`;
  return "FALSE";
}
function servicePartsPredicate(kind:FinanceDocumentKind){return kind==="journal"?`${rootOwnerExistsSql(roots(kind), nativeFieldFinanceLineage.partsJournal, 'owner_source')}`:"FALSE";}
/** Known private initial sources never fall back to an unrelated purchase or
 * legacy disabled mode. The fixed owner proof is checked separately below. */
export async function initialPhysicalStockJournalMarked(database:SqlDatabase,companyId:string,id:string){return !!(await nativeFinanceReadFirst<Record<string,unknown>>(FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED,[id,companyId],database));}
const initialStockJournalPredicate=`${rootOwnerExistsSql(roots('journal'), inventoryFinanceRecordSources.salesInitialPhysicalCountJournal, 'source')}`;
/** Row-specific filter for this source; ordinary Finance visibility is left to
 * its original collection, notification and record policies. */
export function initialPhysicalStockFinanceJournalFilter(alias:string,clock:string,current=true){
 const rootsSql=roots('journal','initial_finance_document');
 const marked=`EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=${alias}.id AND initial_finance_document.company_id=${alias}.company_id AND (${rootOwnerExistsSql(rootsSql, inventoryFinanceRecordSources.initialPhysicalCountMarkedJournal, 'marker')} OR ${manufacturingInitialStockJournalMarkedPredicate('initial_finance_document')} OR ${posInitialStockJournalMarkedPredicate('initial_finance_document')} OR ${serviceInitialStockJournalMarkedPredicate('initial_finance_document')}))`;
 const valid=`EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=${alias}.id AND initial_finance_document.company_id=${alias}.company_id AND ${rootOwnerExistsSql(rootsSql, inventoryFinanceRecordSources.salesInitialPhysicalCountJournal, 'source')} AND ${['sales.orders','inventory.stock-core','finance.sales-posting'].map(cap=>purchasedCapabilityPredicate('initial_finance_document.company_id',cap,'history',clock)).join(' AND ')} AND ${['sales','inventory','finance'].map(module=>scheduledFeaturePredicate('initial_finance_document.company_id',module)).join(' AND ')})`;
 return `(NOT (${marked}) OR (${current?'TRUE':'FALSE'} AND (CASE WHEN ${serviceInitialStockJournalMarkedPredicate(alias)} THEN ${serviceInitialStockJournalReadPredicate(alias,clock)} WHEN ${posInitialStockJournalMarkedPredicate(alias)} THEN ${posInitialStockJournalReadPredicate(alias,clock)} WHEN ${manufacturingInitialStockJournalMarkedPredicate(alias)} THEN ${manufacturingInitialStockJournalReadPredicate(alias,clock)} ELSE ${valid} END)))`;
}

async function additionalCapabilities(database:SqlDatabase,actor:Pick<WorkContext,"companyId">,kind:FinanceDocumentKind,id:string,capability:string){if(kind==='journal'&&await initialPhysicalStockJournalMarked(database,actor.companyId,id))return await serviceInitialStockJournalMarked(database,actor.companyId,id)?serviceInitialStockJournalCapabilities.filter(cap=>cap!=='finance.service-invoice'):await posInitialStockJournalMarked(database,actor.companyId,id)?posInitialStockJournalCapabilities.filter(cap=>cap!=='finance.pos-posting'):await manufacturingInitialStockJournalMarked(database,actor.companyId,id)?manufacturingInitialStockJournalCapabilities.filter(cap=>'finance.production-costing'!==cap):['sales.orders','inventory.stock-core'];return capability==="finance.service-invoice"&&kind==="journal"&&await nativeFinanceReadFirst(FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL, [id,actor.companyId], database)?["service.parts-assets"]:[];}
function documentHistoryKind(kind:FinanceDocumentKind,capability:string,commerceProof?:CommerceProof){
 if(capability==="finance.service-invoice")return kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_SERVICE:kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SERVICE:kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SERVICE:kind==="refund"?FINANCE_RD_DOCUMENT_HISTORY_REFUND_FALSE:FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_FALSE;
 if(capability==="finance.sales-posting")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SALES_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SALES_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_SALES:kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SALES_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SALES_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_HISTORY_REFUND_SALES:FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_SALES;
 if(capability==="finance.inventory-valuation")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_INVENTORY_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_INVENTORY_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_INVENTORY:kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_INVENTORY_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_INVENTORY_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_HISTORY_REFUND_INVENTORY:FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_INVENTORY;
 if(capability==="assets.parts-costs")return kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSETS:kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_FALSE:kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_FALSE:kind==="refund"?FINANCE_RD_DOCUMENT_HISTORY_REFUND_FALSE:FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_FALSE;
 if(capability==="finance.production-costing")return kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_PRODUCTION_COSTING:kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_FALSE:kind==="payment"?FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_FALSE:kind==="refund"?FINANCE_RD_DOCUMENT_HISTORY_REFUND_FALSE:FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_FALSE;
 if(kind==="refund")return FINANCE_RD_DOCUMENT_HISTORY_REFUND_FALSE;
 if(kind==="supplier-batch")return FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_FALSE;
 if(capability==="finance.pos-posting")return kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_POS:kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_POS:FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_POS;
 if(capability==="finance.hotel-posting")return kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_HOTEL:kind==="journal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_HOTEL:FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_HOTEL;
 if(kind==="journal")return capability==="finance.asset-recognition"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSET_RECOGNITION:capability==="finance.asset-disposal"?FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSET_DISPOSAL:FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_PAYROLL;
 return kind==="invoice"?FINANCE_RD_DOCUMENT_HISTORY_INVOICE_FALSE:FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_FALSE;
}
/** Keep Finance authority and original record rules. Included purchase rights
 * are selected only from actual immutable owner links, never a source label. */
export async function requireFinanceDocumentHistory(database:SqlDatabase,actor:WorkContext,kind:FinanceDocumentKind,id:string,purpose:CapabilityPurpose="history",strictPurchase=false){
  const initial=kind==='journal'&&await initialPhysicalStockJournalMarked(database,actor.companyId,id);
  const mode=strictPurchase||initial?"enforced" as const:await financePackageEnforcementMode();if(mode==="disabled")return {capability:base(kind),canSettle:true,additionalCapabilities:[] as string[],commerceProof:undefined as CommerceProof|undefined};
  await requireFinanceCurrentAuthority(database,actor,`finance-document:${crypto.randomUUID()}`);
  if(initial&&await serviceInitialStockJournalMarked(database,actor.companyId,id)){for(const capability of serviceInitialStockJournalCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose});if(!await nativeFinanceReadFirst<Record<string,unknown>>(FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD,[id,actor.companyId],database))throw new ApiError(404,'JOURNAL_NOT_FOUND','The original Service physical Count journal is unavailable.');return {capability:'finance.service-invoice',canSettle:false,additionalCapabilities:serviceInitialStockJournalCapabilities.filter(cap=>cap!=='finance.service-invoice'),commerceProof:undefined as CommerceProof|undefined};}
  if(initial&&await posInitialStockJournalMarked(database,actor.companyId,id)){for(const capability of posInitialStockJournalCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose});if(!await nativeFinanceReadFirst<Record<string,unknown>>(FINANCE_RD_DOCUMENT_POS_STOCK_GUARD,[id,actor.companyId],database))throw new ApiError(404,'JOURNAL_NOT_FOUND','The original POS physical Count journal is unavailable.');return {capability:'finance.pos-posting',canSettle:false,additionalCapabilities:posInitialStockJournalCapabilities.filter(cap=>cap!=='finance.pos-posting'),commerceProof:undefined as CommerceProof|undefined};}
  if(initial&&await manufacturingInitialStockJournalMarked(database,actor.companyId,id)){
   for(const capability of manufacturingInitialStockJournalCapabilities)await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose});
   if(!await nativeFinanceReadFirst<Record<string,unknown>>(FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD,[id,actor.companyId],database))throw new ApiError(404,'JOURNAL_NOT_FOUND','The original Manufacturing physical Count journal is unavailable.');
   return {capability:'finance.production-costing',canSettle:false,additionalCapabilities:manufacturingInitialStockJournalCapabilities.filter(cap=>cap!=='finance.production-costing'),commerceProof:undefined as CommerceProof|undefined};
  }
  if(initial){
   for(const capability of ['sales.orders','inventory.stock-core','finance.sales-posting'])await checkPurchasedCapability(database,'enforced',{companyId:actor.companyId,capability,purpose});
   if(!await nativeFinanceReadFirst<Record<string,unknown>>(FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD,[id,actor.companyId],database))throw new ApiError(404,'JOURNAL_NOT_FOUND','The original Initial Physical Stock Count journal is unavailable.');
   return {capability:'finance.sales-posting',canSettle:false,additionalCapabilities:['sales.orders','inventory.stock-core'],commerceProof:undefined as CommerceProof|undefined};
  }
  const access=await readPurchasedAccesses(database,mode,actor.companyId,[base(kind),...foundations]);
  let capability=base(kind),commerceProof:CommerceProof|undefined;
  if(access[capability].codes[purpose]==="GRANTED")return {capability,canSettle:access[base(kind)].settleExisting,additionalCapabilities:[] as string[]};
  if(access[capability].codes[purpose]!=="GRANTED"){
    foundationsLoop:for(const foundation of foundations){
      if(access[foundation].codes[purpose]!=="GRANTED")continue;
      for(const proof of commerceProofs(kind,foundation))if(await nativeFinanceReadFirst(documentHistoryKind(kind,foundation,proof),[id,actor.companyId],database)){capability=foundation;commerceProof=proof;break foundationsLoop;}
    }
  }
  await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability,purpose});
  const required=await additionalCapabilities(database,actor,kind,id,capability);for(const extra of required)await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability:extra,purpose});
  return {capability,canSettle:access[base(kind)].settleExisting,additionalCapabilities:required,commerceProof};
}
/** The original file transaction checks the exact owner relationship again
 * after deferred effects; retaining an included capability alone is not enough. */
/** A captured ordinary Commerce proof keeps its actual Commerce/Count owner
 * and rejects every private initial marker before and after the unit. Initial
 * proofs never select this branch and retain their complete original guards. */
function documentOwnerGuardKind(kind:FinanceDocumentKind,capability:string,commerceProof?:CommerceProof){
 if(capability==="finance.sales-posting")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SALES_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SALES_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_SALES:kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SALES_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SALES_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_SALES:FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_SALES;
 if(capability==="finance.inventory-valuation")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_INVENTORY_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_INVENTORY_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_INVENTORY:kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_INVENTORY_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_INVENTORY_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_INVENTORY:FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_INVENTORY;
 if(capability==="finance.pos-posting")return kind==="invoice"?FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_POS:kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_POS:kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_POS:kind==="refund"?FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_FALSE:FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_FALSE;
 if(capability==="finance.hotel-posting")return kind==="invoice"?FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_HOTEL:kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_HOTEL:kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_HOTEL:kind==="refund"?FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_FALSE:FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_FALSE;
 if(capability==="finance.service-invoice")return kind==="invoice"?FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_SERVICE:kind==="journal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SERVICE:kind==="payment"?FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SERVICE:kind==="refund"?FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_FALSE:FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_FALSE;
 if(kind==="journal")return capability==="assets.parts-costs"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSETS:capability==="finance.production-costing"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_PRODUCTION_COSTING:capability==="finance.asset-recognition"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSET_RECOGNITION:capability==="finance.asset-disposal"?FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSET_DISPOSAL:FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_PAYROLL;
 if(kind==="refund")return FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_FALSE;
 if(kind==="supplier-batch")return FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_FALSE;
 return kind==="invoice"?FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_FALSE:FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_FALSE;
}
const documentLocks={invoice:FINANCE_LOCK_DOCUMENT_INVOICE_ROWS,journal:FINANCE_LOCK_DOCUMENT_JOURNAL_ROWS,payment:FINANCE_LOCK_DOCUMENT_PAYMENT_ROWS,refund:FINANCE_LOCK_DOCUMENT_REFUND_ROWS,"supplier-batch":FINANCE_LOCK_DOCUMENT_SUPPLIER_BATCH_ROWS} as const;
export async function financeDocumentSourceGuards(database:SqlDatabase,actor:WorkContext,kind:FinanceDocumentKind,id:string,capability:string,key:string,commerceProof?:CommerceProof){
  if(capability===base(kind))return [];
  const plan=await nativeFinanceReadStatement(documentOwnerGuardKind(kind,capability,commerceProof),[id,actor.companyId]);
  return [...(capability==="finance.service-invoice"?nativeFieldFinanceSourceReadLocks(database):[]),...(capability==="finance.production-costing"?manufacturingFinanceSourceReadLocks(database):[]),...(capability==="assets.parts-costs"?maintenanceFinanceSourceReadLocks(database):[]),...(commercePostCapability(capability)?commerceFinanceSourceReadLocks(database):[]),...(capability==="finance.inventory-valuation"||kind==="journal"&&["finance.sales-posting","finance.production-costing","finance.pos-posting","finance.service-invoice"].includes(capability)?inventoryFinanceSourceReadLocks(database):[]),...(await nativeFinanceLock(documentLocks[kind], [id,actor.companyId], database)),...(capability==="finance.sales-posting"&&kind==="invoice"?[...(await nativeFinanceLock(FINANCE_LOCK_SALES_INVOICE_PREPARE_ROWS, [id], database))]:[]),assertionPlan(database,key,"finance-document-owner",plan)];
}
const commercePostCapability=(capability:string)=>["finance.sales-posting","finance.inventory-valuation"].includes(capability);
export function financeSourceDocumentReadLeases(database:SqlDatabase,companyId:string,paymentWriter=false,source?:"supplier-correction",refundCashWriter=false){
 const companyLocks=companyPurchaseReadLocks(database,companyId);
 return [companyLocks[0],...nativeFieldFinanceSourceReadLocks(database),...commerceFinanceSourceReadLocks(database,paymentWriter,refundCashWriter),...inventoryFinanceSourceReadLocks(database),...maintenanceFinanceSourceReadLocks(database),...manufacturingFinanceSourceReadLocks(database),...(paymentWriter?[nativeFinanceLockEffect(FINANCE_LOCK_SOURCE_PAYMENT_WRITER_SRE,[],database)]:[]),...(source==="supplier-correction"?[nativeFinanceLockEffect(FINANCE_LOCK_SOURCE_SUPPLIER_CORRECTION_JOURNALS_SRE,[],database),nativeFinanceLockEffect(FINANCE_LOCK_SOURCE_SUPPLIER_CORRECTION_CHARTS_SHARE,[],database)]:[])];
}
/** The complete source-first parent may acquire these query-free leases before
 * File/Tax/IAM leases. Original callers retain the identical full sequence. */
export function financeSourceDocumentReadLocks(database:SqlDatabase,companyId:string,paymentWriter=false,source?:"supplier-correction"){
 return [...financeSourceDocumentReadLeases(database,companyId,paymentWriter,source),...companyPurchaseReadLocks(database,companyId).slice(1)];
}
function documentPostSourceKind(kind:FinanceDocumentKind,capability:string,commerceProof?:CommerceProof){
 if(capability==="finance.sales-posting")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SALES_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_SALES_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_SALES:kind==="journal"?FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SALES_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_SALES_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_POST_SOURCE_REFUND_SALES:FINANCE_RD_DOCUMENT_POST_SOURCE_SUPPLIER_BATCH_SALES;
 if(capability==="assets.parts-costs")return FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_ASSETS;
 if(capability==="finance.service-invoice")return kind==="invoice"?FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_SERVICE:FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SERVICE;
 return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_INVENTORY_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_INVENTORY_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_INVENTORY:kind==="journal"?FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_INVENTORY_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_INVENTORY_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_POST_SOURCE_REFUND_INVENTORY:FINANCE_RD_DOCUMENT_POST_SOURCE_SUPPLIER_BATCH_INVENTORY;
}
async function commercePostSource(database:SqlDatabase,actor:WorkContext,kind:FinanceDocumentKind,id:string,capability:string,commerceProof?:CommerceProof){
 return (commercePostCapability(capability)||capability==="assets.parts-costs"&&kind==="journal"||capability==="finance.service-invoice"&&(kind==="journal"||kind==="invoice"))&&!!await nativeFinanceReadFirst(documentPostSourceKind(kind,capability,commerceProof),[id,actor.companyId],database);
}
/** Only original independent posting commands use these included foundations.
 * Generic document creation/edit/reversal retains its full Finance purchase. */
export async function withFinanceDocumentPost<Result>(actor:WorkContext,kind:"invoice"|"journal",id:string,command:{key:string;operation:"finance.journal.post"|"finance.invoice.post"|"flow.assign"},run:(transaction?:SqlDatabase)=>Promise<Result>){
 return withFinanceSourceDocuments(actor,[{kind,id}],command,run);
}
/** Closed owner operations supply actual IDs. An included source never grants
 * an arbitrary Finance operation just because it shares the same table. */
export async function withFinanceSourceDocuments<Result>(actor:WorkContext,targets:readonly {kind:FinanceDocumentKind;id:string}[],command:{key:string;operation:"finance.journal.post"|"finance.invoice.post"|"flow.assign"|"finance.refund.approve"|"finance.refund.prepare"|"finance.refund.export"|"finance.refund.exception"|"finance.refund.confirm"|"finance.bank.import"|`finance.supplier_batch.${"create"|"approve"|"cancel"|"export"|"result"|"confirm"}`;baseCapability?:"finance.banking";strictPurchase?:true},run:(transaction?:SqlDatabase)=>Promise<Result>,owned?:SqlDatabase){
 const mode=command.strictPurchase?"enforced" as const:await financePackageEnforcementMode();if(mode==="disabled")return run(owned);
 const owner=(await holdingResources(actor.holdingId)).write;if(!isTransactionalSqlDatabase(owner))throw new ApiError(503,"TRANSACTION_REQUIRED","Source posting requires the original Holding transaction.");
 const execute=async(transaction:SqlDatabase)=>{
  // These closed source commands must establish the owner relation leases
  // before their first receipt/source snapshot, including absent relations.
  await executeWithNativeEffects(transaction,financeSourceDocumentReadLocks(transaction,actor.companyId),{db:transaction,companyId:actor.companyId});
  const receipt=await nativeFinanceReadFirst(FINANCE_RD_DOCUMENT_COMMAND_RECEIPT_EXISTS,[command.key,command.operation,actor.userId,actor.companyId],transaction),purpose=receipt?"history" as const:"settle-existing" as const;
  const sources:{kind:FinanceDocumentKind;id:string;capability:string;additionalCapabilities?:readonly string[];commerceProof?:CommerceProof}[]=[];for(const target of [...targets].sort((a,b)=>a.kind.localeCompare(b.kind)||a.id.localeCompare(b.id))){
   if(command.baseCapability){
    await requireFinanceCurrentAuthority(transaction,actor,`finance-bank-source:${crypto.randomUUID()}`);const purchases=await readPurchasedAccesses(transaction,mode,actor.companyId,[command.baseCapability,"finance.inventory-valuation"]);let capability:string=command.baseCapability;
    if(purchases[capability].codes[purpose]!=="GRANTED"&&purchases["finance.inventory-valuation"].codes[purpose]==="GRANTED"&&await commercePostSource(transaction,actor,target.kind,target.id,"finance.inventory-valuation"))capability="finance.inventory-valuation";
    await checkPurchasedCapability(transaction,mode,{companyId:actor.companyId,capability,purpose});sources.push({...target,capability});
   }else{const access=await requireFinanceDocumentHistory(transaction,actor,target.kind,target.id,purpose,command.strictPurchase);sources.push({...target,additionalCapabilities:access.additionalCapabilities,commerceProof:access.commerceProof,capability:await commercePostSource(transaction,actor,target.kind,target.id,access.capability,access.commerceProof)?access.capability:base(target.kind)});}
  }
  const capability=sources[0]?.capability??"finance.banking",key=`finance-source-post:${crypto.randomUUID()}`;
  const fence=async()=>{const steps=[];for(const [index,target] of sources.entries())steps.push(...(target.capability===command.baseCapability?[]:await financeDocumentSourceGuards(transaction,actor,target.kind,target.id,target.capability,`${key}:${index}`,target.commerceProof)),clearWorkflowCommandAssertions(transaction,`${key}:${index}`));return steps;};
  await transaction.batch(await fence());
  const result=await withFinancePurchasedCommand(actor,{...command,purpose:"settle-existing",capability,companyPurchases:async()=>[...sources.slice(1).map(target=>({companyId:actor.companyId,capability:target.capability,purpose})),...sources.flatMap(target=>(target.additionalCapabilities??[]).map(capability=>({companyId:actor.companyId,capability,purpose})))]},run,transaction);
  // The normal Finance boundary has flushed complete deferred money/book
  // effects and checked current authority before this final owner fence.
  await transaction.batch(await fence());return result;
 };
 try{if(owned){const ownership=owner as SqlDatabase&{assertActiveTransaction?:(database:SqlDatabase)=>void};if(!ownership.assertActiveTransaction)throw new ApiError(503,"TRANSACTION_OWNERSHIP_REQUIRED","Finance requires its original owned Holding transaction.");ownership.assertActiveTransaction(owned);return await execute(owned);}return await owner.transaction(execute);}catch(error){if((error as {code?:string}).code==="23514"&&String((error as {detail?:string}).detail).includes("finance-document-owner"))throw new ApiError(409,"FINANCE_DOCUMENT_SOURCE_CHANGED","The original Finance document source changed before posting committed. Refresh its owner workflow.");throw error;}
}
export async function financeDocumentPostAccess(actor:WorkContext,kind:"invoice"|"journal",id:string){
 if(await financePackageEnforcementMode()==="disabled")return undefined;
 const database=(await holdingResources(actor.holdingId)).write,access=await requireFinanceDocumentHistory(database,actor,kind,id),source=await commercePostSource(database,actor,kind,id,access.capability,access.commerceProof),capabilities=[...new Set([base(kind),...(source?[access.capability,...access.additionalCapabilities]:[])])],purchases=await readPurchasedAccesses(database,await financePackageEnforcementMode(),actor.companyId,capabilities);
 return {canPost:purchases[base(kind)].settleExisting||source&&[access.capability,...access.additionalCapabilities].every(capability=>purchases[capability].settleExisting)};
}
export async function financeDocumentFlowAccess(database:SqlDatabase,actor:WorkContext,kind:"invoice"|"journal",id:string){
 const source=await requireFinanceDocumentHistory(database,actor,kind,id),capability=await commercePostSource(database,actor,kind,id,source.capability,source.commerceProof)?source.capability:base(kind);
 const access=await financeSourceAccess(database,actor,[capability,...source.additionalCapabilities]),selected=access[capability];return {...selected,newWork:selected.newWork&&source.additionalCapabilities.every(value=>access[value].newWork),settleExisting:selected.settleExisting&&source.additionalCapabilities.every(value=>access[value].settleExisting),history:selected.history&&source.additionalCapabilities.every(value=>access[value].history)};
}
export async function requireFinanceWorkspaceHistory(database:SqlDatabase,actor:WorkContext){await requireFinancePurchasedRead(database,actor);}
export async function financeFlowAccess(database:SqlDatabase,actor:WorkContext){return (await financeSourceAccess(database,actor,["finance.accounting"]))["finance.accounting"];}
export function withFinanceFlowAssignment<Result>(actor:WorkContext,key:string,run:(transaction?:SqlDatabase)=>Promise<Result>,target?:{kind:"invoice"|"journal";id:string}){return target?withFinanceDocumentPost(actor,target.kind,target.id,{key,operation:"flow.assign"},run):withFinancePurchasedCommand(actor,{key,operation:"flow.assign",purpose:"settle-existing"},run);}
/** Generic Finance preview/search records remain read-only. Filter before the
 * shared search LIMIT, with fresh assignment and one materialized SQL clock. */
export async function financeWorkspaceSearchScope(database:SqlDatabase,actor:WorkContext){
 const mode=await financePackageEnforcementMode();
 if(mode==='shadow')await checkPurchasedCapability(database,mode,{companyId:actor.companyId,capability:'finance.accounting',purpose:'history'});
 const purchase=mode==='enforced'?clockProbeSql(purchasedCapabilityPredicate('workspace_records.company_id','finance.accounting','history','finance_search_clock.now_ms'),'finance_search_clock'):'TRUE';
 const initial=`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=workspace_records.id AND d.company_id=workspace_records.company_id AND (${initialStockJournalPredicate} OR ${manufacturingInitialStockJournalPredicate('d')} OR ${posInitialStockJournalPredicate('d')} OR ${serviceInitialStockJournalPredicate('d')}))`;
 const rowFilter=clockProbeSql(initialPhysicalStockFinanceJournalFilter('workspace_records','finance_search_clock.now_ms'),'finance_search_clock');
 const authority=assignmentReadSql('workspace_records','finance.read');
 return {clock:`${materializedClockCteSql('finance_search_clock', packageClockSql)} `,where:`(module_id<>'finance' OR ((CASE WHEN ${initial} THEN ${rowFilter} AND ${authority} ELSE ${rowFilter} AND ${purchase}${mode==='enforced'?` AND ${authority}`:''} END)))`,args:mode==='enforced'?[actor.assignmentId,actor.userId,actor.role,actor.assignmentId,actor.userId,actor.role]:[actor.assignmentId,actor.userId,actor.role]};
}

/** Notifications remain durable; visibility is rechecked at read time before
 * search/cursor limits. The same original owner reader resolves each result. */
export async function financeNotificationReadScope(database:SqlDatabase,actor:WorkContext,surface:"staff"|"inbox"){
  const mode=await financePackageEnforcementMode();
  const type=surface==="staff"?"record_type":"e.source_type",id=surface==="staff"?"record_id":"e.source_id",company=surface==="staff"?"staff_notifications.company_id":"e.company_id";
  const purchase=(capability:string)=>clockProbeSql(purchasedCapabilityPredicate("d.company_id",capability,"history","finance_notice_clock.now_ms"),'finance_notice_clock');
  const document=(kind:"invoice"|"journal"|"refund"|"supplier-batch")=>`(${type}='${kind==="supplier-batch"?"supplier_batch":kind}' AND EXISTS(SELECT 1 FROM ${tables[kind]} d WHERE d.id=${id} AND d.company_id=${company} AND (${purchase(base(kind))} OR ${foundations.map(capability=>`(${purchase(capability)} AND ${ownerPredicate(kind,capability)}${capability==="finance.service-invoice"&&kind==="journal"?` AND (NOT ${servicePartsPredicate(kind)} OR ${purchase("service.parts-assets")})`:""})`).join(" OR ")})))`;
  const initialRow=`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=${id} AND d.company_id=${company} AND (${initialStockJournalPredicate} OR ${manufacturingInitialStockJournalPredicate('d')} OR ${posInitialStockJournalPredicate('d')} OR ${serviceInitialStockJournalPredicate('d')}))`;
  const knownInitial=`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=${id} AND d.company_id=${company} AND (${rootOwnerExistsSql(roots('journal'), inventoryFinanceRecordSources.initialPhysicalCountMarkedJournal, 'marker')} OR ${manufacturingInitialStockJournalMarkedPredicate('d')} OR ${posInitialStockJournalMarkedPredicate('d')} OR ${serviceInitialStockJournalMarkedPredicate('d')}))`;
  const initialAllowed=`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=${id} AND d.company_id=${company} AND ${clockProbeSql(initialPhysicalStockFinanceJournalFilter('d','finance_notice_clock.now_ms'),'finance_notice_clock')})`;
  const current=`(SELECT ${assignmentReadSql('finance_notice_scope','finance.read')} FROM (${FINANCE_SCOPE_BIND_SQL}) finance_notice_scope)`;
  const ordinary=mode==='enforced'?`(${document('invoice')} OR ${document('journal')} OR ${document('refund')} OR ${document('supplier-batch')})`:'TRUE';
  // Per-kind alternatives for body-bounded plan requests: each entry is one
  // disjunct of the unsplit predicate (pass-through, initial-journal per
  // marker, ordinary per document-kind foundation branch), so unioning the
  // alternatives reproduces the unsplit where exactly. Binds are exact:
  // only the shared current-assignment fragment carries placeholders.
  const currentArgs=[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId];
  const docBranches=(kind:"invoice"|"journal"|"refund"|"supplier-batch")=>{
    const kindName=kind==="supplier-batch"?"supplier_batch":kind;
    const exists=(condition:string)=>`(${type}='${kindName}' AND EXISTS(SELECT 1 FROM ${tables[kind]} d WHERE d.id=${id} AND d.company_id=${company} AND ${condition}))`;
    return [
      exists(purchase(base(kind))),
      ...foundations.map(capability=>exists(`(${purchase(capability)} AND ${ownerPredicate(kind,capability)}${capability==="finance.service-invoice"&&kind==="journal"?` AND (NOT ${servicePartsPredicate(kind)} OR ${purchase("service.parts-assets")})`:""})`)),
    ];
  };
  const markers=[rootOwnerExistsSql(roots('journal'), inventoryFinanceRecordSources.initialPhysicalCountMarkedJournal, 'marker'),manufacturingInitialStockJournalMarkedPredicate('d'),posInitialStockJournalMarkedPredicate('d'),serviceInitialStockJournalMarkedPredicate('d')];
  const knownInitialOf=(marker:string)=>`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=${id} AND d.company_id=${company} AND ${marker})`;
  // Initial-journal branch, fully distributed: knownInitial (per marker)
  // AND initialRow (per row source) AND initialAllowed (per CASE branch,
  // with negated higher-priority markers) AND current. Unioning these
  // alternatives reproduces the unsplit THEN branch exactly.
  const rowBranches=[initialStockJournalPredicate,manufacturingInitialStockJournalPredicate('d'),posInitialStockJournalPredicate('d'),serviceInitialStockJournalPredicate('d')];
  const rowOf=(branch:string)=>`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=${id} AND d.company_id=${company} AND ${branch})`;
  const validInitial=`EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=d.id AND initial_finance_document.company_id=d.company_id AND ${rootOwnerExistsSql(roots('journal','initial_finance_document'), inventoryFinanceRecordSources.salesInitialPhysicalCountJournal, 'source')} AND ${['sales.orders','inventory.stock-core','finance.sales-posting'].map(cap=>purchasedCapabilityPredicate('initial_finance_document.company_id',cap,'history','finance_notice_clock.now_ms')).join(' AND ')} AND ${['sales','inventory','finance'].map(module=>scheduledFeaturePredicate('initial_finance_document.company_id',module)).join(' AND ')})`;
  const allowedBranches=[
    `${serviceInitialStockJournalMarkedPredicate('d')} AND ${serviceInitialStockJournalReadPredicate('d','finance_notice_clock.now_ms')}`,
    `NOT ${serviceInitialStockJournalMarkedPredicate('d')} AND ${posInitialStockJournalMarkedPredicate('d')} AND ${posInitialStockJournalReadPredicate('d','finance_notice_clock.now_ms')}`,
    `NOT ${serviceInitialStockJournalMarkedPredicate('d')} AND NOT ${posInitialStockJournalMarkedPredicate('d')} AND ${manufacturingInitialStockJournalMarkedPredicate('d')} AND ${manufacturingInitialStockJournalReadPredicate('d','finance_notice_clock.now_ms')}`,
    `NOT ${serviceInitialStockJournalMarkedPredicate('d')} AND NOT ${posInitialStockJournalMarkedPredicate('d')} AND NOT ${manufacturingInitialStockJournalMarkedPredicate('d')} AND ${validInitial}`,
  ];
  const allowedOf=(branch:string)=>`EXISTS(SELECT 1 FROM finance_journals d WHERE d.id=${id} AND d.company_id=${company} AND (SELECT ${branch} FROM finance_notice_clock))`;
  const journalInitial=markers.flatMap(marker=>rowBranches.flatMap(branch=>allowedBranches.map(allowed=>({where:`(${type}='journal' AND ${knownInitialOf(marker)} AND ${rowOf(branch)} AND ${allowedOf(allowed)} AND ${current})`,args:currentArgs}))));
  const alternatives=[
    {where:`(${type} NOT IN ('invoice','journal','refund','supplier_batch'))`,args:[] as unknown[]},
    ...journalInitial,
    ...(mode==='enforced'
      ? [
          ...docBranches('journal').map(branch=>({where:`(${type}='journal' AND NOT ${knownInitial} AND ${current} AND ${branch})`,args:currentArgs})),
          ...docBranches('invoice').map(branch=>({where:`(${current} AND ${branch})`,args:currentArgs})),
          ...docBranches('refund').map(branch=>({where:`(${current} AND ${branch})`,args:currentArgs})),
          ...docBranches('supplier-batch').map(branch=>({where:`(${current} AND ${branch})`,args:currentArgs})),
        ]
      : [{where:`(${type} IN ('invoice','refund','supplier_batch') OR (${type}='journal' AND NOT ${knownInitial}))`,args:[] as unknown[]}]),
  ];
  return {clock:`${materializedClockCteSql('finance_notice_clock', packageClockSql)} `,where:`(${type} NOT IN ('invoice','journal','refund','supplier_batch') OR CASE WHEN ${type}='journal' AND ${knownInitial} THEN ${initialRow} AND ${initialAllowed} AND ${current} ELSE ${mode==='enforced'?`${current} AND `:''}${ordinary} END)`,args:mode==='enforced'?[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId,actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId]:[actor.assignmentId,actor.userId,actor.role,actor.companyId,actor.branchId,actor.departmentId],alternatives};
}
export function financeRefundHistoryPredicate(alias:string,clock:string){
 const purchased=(capability:string)=>purchasedCapabilityPredicate(`${alias}.company_id`,capability,"history",clock);
 return `(${purchased("finance.banking")} OR EXISTS(SELECT 1 FROM finance_refund_obligations d WHERE d.id=${alias}.id AND d.company_id=${alias}.company_id AND (${["finance.sales-posting","finance.inventory-valuation"].map(capability=>`(${purchased(capability)} AND ${ownerPredicate("refund",capability)})`).join(" OR ")})))`;
}

export type FinanceProductEntryScope={companyId:string;branchId:string|null;departmentId:string|null;userId:string;assignmentId:string;assignmentVersion:number;role:string};
export type FinanceProductDocumentSummary={id:string;number:string;date:string;status:string;version:number};
function documentProductKind(kind:FinanceDocumentKind,capability:string,commerceProof:CommerceProof|undefined,mode:string){
 if(mode==="service")return FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SERVICE_INITIAL;
 if(mode==="pos")return FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_POS_INITIAL;
 if(mode==="mfg")return FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PRODUCTION_COSTING_INITIAL;
 if(mode==="sales")return FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_INITIAL;
 if(capability==="finance.accounting")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_ACCOUNTING:FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ACCOUNTING;
 if(capability==="finance.banking")return kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_BANKING:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_BANKING:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_BANKING;
 if(capability==="finance.sales-posting")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SALES_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_SALES:kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SALES_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_SALES:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_SALES;
 if(capability==="finance.inventory-valuation")return commerceProof==="ordinary"&&kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_INVENTORY_ORDINARY:commerceProof==="ordinary"&&kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_INVENTORY_ORDINARY:kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_INVENTORY:kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_INVENTORY_DEFAULT:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_INVENTORY_DEFAULT:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_INVENTORY:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_INVENTORY;
 if(capability==="finance.pos-posting")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_POS:kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_POS:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_POS:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_POS:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_POS;
 if(capability==="finance.hotel-posting")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_HOTEL:kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_HOTEL:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_HOTEL:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_HOTEL:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_HOTEL;
 if(capability==="finance.service-invoice")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_SERVICE:kind==="journal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SERVICE:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SERVICE:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_SERVICE:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_SERVICE;
 if(kind==="journal")return capability==="assets.parts-costs"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSETS:capability==="finance.production-costing"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PRODUCTION_COSTING:capability==="finance.asset-recognition"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSET_RECOGNITION:capability==="finance.asset-disposal"?FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSET_DISPOSAL:FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PAYROLL;
 if(capability==="assets.parts-costs")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_ASSETS:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_ASSETS:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_ASSETS:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_ASSETS;
 if(capability==="finance.production-costing")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_PRODUCTION_COSTING:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_PRODUCTION_COSTING:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_PRODUCTION_COSTING:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_PRODUCTION_COSTING;
 if(capability==="people.payroll")return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_PAYROLL:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_PAYROLL:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_PAYROLL:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_PAYROLL;
 return kind==="invoice"?FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_FALSE:kind==="payment"?FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_FALSE:kind==="refund"?FINANCE_RD_DOCUMENT_PRODUCT_REFUND_FALSE:FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_FALSE;
}
/** Product discovery is strict even while legacy command rollout is disabled.
 * The final native SELECT repeats purchase, release and current role/version
 * alongside actual source ownership; request labels cannot establish a source.
 * Only private same-owner presentation uses the minimal summary. */
export async function financeProductDocumentRecord(database:SqlDatabase,scope:FinanceProductEntryScope,target:{kind:FinanceDocumentKind;id:string}){
 if(!Number.isSafeInteger(scope.assignmentVersion)||scope.assignmentVersion<1||target.kind==="supplier-batch"&&(scope.branchId||scope.departmentId))return null;
 const initial=target.kind==='journal'&&await initialPhysicalStockJournalMarked(database,scope.companyId,target.id),serviceInitial=initial&&await serviceInitialStockJournalMarked(database,scope.companyId,target.id),posInitial=initial&&await posInitialStockJournalMarked(database,scope.companyId,target.id),manufacturingInitial=initial&&await manufacturingInitialStockJournalMarked(database,scope.companyId,target.id);
 const access=await readPurchasedAccesses(database,"enforced",scope.companyId,[base(target.kind),...foundations,"service.parts-assets",'sales.orders','inventory.stock-core',...manufacturingInitialStockJournalCapabilities,...posInitialStockJournalCapabilities,...serviceInitialStockJournalCapabilities]);
 const summary=target.kind==="invoice"?["invoice_number","invoice_date"]:target.kind==="journal"?["journal_number","entry_date"]:target.kind==="payment"?["payment_number","payment_date"]:null;
 for(const capability of [base(target.kind),...foundations]){
  if(!access[capability].history||initial&&(capability!==(serviceInitial?'finance.service-invoice':posInitial?'finance.pos-posting':manufacturingInitial?'finance.production-costing':'finance.sales-posting')||!(serviceInitial?serviceInitialStockJournalCapabilities:posInitial?posInitialStockJournalCapabilities:manufacturingInitial?manufacturingInitialStockJournalCapabilities:['sales.orders','inventory.stock-core']).every(cap=>access[cap].history)))continue;
  for(const proof of commerceProofs(target.kind,capability)){
   const mode=initial?(serviceInitial?"service":posInitial?"pos":manufacturingInitial?"mfg":"sales"):"none" as const;
   const row=await nativeFinanceReadFirst<{id:string;number?:string;date?:string;status?:string;version?:number}>(documentProductKind(target.kind,capability,proof,mode),[scope.companyId,scope.branchId,scope.departmentId,target.id,scope.assignmentId,scope.userId,scope.role,scope.assignmentId,scope.assignmentVersion],database);
  if(row)return {capability,purchasePurpose:"history" as const,summary:summary&&typeof row.number==="string"&&typeof row.date==="string"&&typeof row.status==="string"&&typeof row.version==="number"?{id:row.id,number:row.number,date:row.date,status:row.status,version:row.version}:null};
  }
 }
 return null;
}
/** Candidate role discovery exposes only its decision, not document metadata. */
export async function financeProductDocumentEntry(database:SqlDatabase,scope:FinanceProductEntryScope,target:{kind:FinanceDocumentKind;id:string}){
 const source=await financeProductDocumentRecord(database,scope,target);return source?{capability:source.capability,purchasePurpose:source.purchasePurpose}:null;
}

/** Remaining generic Flow callers own non-Field Finance documents. A persisted
 * Field marker closes every TS path, including internal jobs and retries.
 * Remove this fence with the last non-Field Finance Flow caller. */
export async function requireLegacyFinanceInvoiceFlow(database:SqlDatabase,actor:Pick<WorkContext,'companyId'>,id:string){
 const row=await nativeFinanceReadFirst<{source_type:string|null}>(FINANCE_RD_DOCUMENT_SOURCE_TYPE,[id,actor.companyId],database);
 if(row?.source_type==='field_service')throw new ApiError(503,'NATIVE_SERVICE_INVOICE_FLOW_REQUIRED','Use the native Field invoice workflow.');
}

/** Transitional non-Field consumers only. The database predicate includes
 * Inventory provenance, so a relabelled native Field journal cannot opt out.
 * Retire when the remaining journal owners use native journal ports. */
export async function requireLegacyFinanceJournal(database:SqlDatabase,actor:Pick<WorkContext,'companyId'>,id:string){
 const row=await nativeFinanceReadFirst<{native:boolean|number}>(FINANCE_RD_DOCUMENT_LEGACY_FIELD_JOURNAL,[id,actor.companyId],database);
 if(row?.native===true||row?.native===1)throw new ApiError(503,'NATIVE_FIELD_JOURNAL_FLOW_REQUIRED','Use the native Field journal workflow.');
}
