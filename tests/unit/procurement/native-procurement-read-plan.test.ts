import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { createServer } from 'node:http';
vi.mock('server-only', () => ({}));
vi.mock('next/headers', () => ({
  headers: async () => new Headers({ host: 'acme.example.com', cookie: '__Host-erpx=session' }),
}));
import {
  nativeProcurementReadAll,
  nativeProcurementReadFirst,
  nativeProcurementReadPlan,
  nativeProcurementWriteStatement,
  PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE,
  PROCUREMENT_RD_REQUEST_QUOTATION,
  PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH,
  PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL,
  PROCUREMENT_RD_BILL_MATCH_RECEIPTS,
  PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT,
  PROCUREMENT_RD_REQUEST_ALLOCATIONS,
  PROCUREMENT_RD_REQUEST_ORDER_LINK,
  PROCUREMENT_RD_BILL_MATCH_VARIANCE,
  PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY,
  PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED,
  PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS,
  PROCUREMENT_RD_RECORD_RFQ_EXISTS,
  PROCUREMENT_RD_BILL_MATCH_EVENTS,
  PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE,
  PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE,
  PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION,
  PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION,
  PROCUREMENT_RD_PROGRESS_REQUEST_RFQS,
  PROCUREMENT_RD_RFQ_BY_ORDER,
  PROCUREMENT_RD_BILL_BY_INVOICE,
  PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT,
  PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER,
  PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER,
  PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER,
  PROCUREMENT_RD_RFQ_OFFER_LINES,
  PROCUREMENT_RD_RFQ_SCOPED_DETAIL,
  PROCUREMENT_RD_RFQ_SCOPED_LIST,
  PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE,
  PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE,
  PROCUREMENT_RD_RFQ_DETAIL_LINES,
  PROCUREMENT_RD_RFQ_DETAIL_EVENTS,
  PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,
  PROCUREMENT_RD_RFQ_OFFERS,
  PROCUREMENT_RD_RFQ_ACTIVE_PRODUCTS,
  PROCUREMENT_RD_RFQ_ACTIVE_WAREHOUSES,
  PROCUREMENT_RD_RFQ_ACTIVE_SUPPLIERS,
  PROCUREMENT_RD_RFQ_CURRENCY,
  PROCUREMENT_RD_RFQ_WAREHOUSE,
  PROCUREMENT_RD_RFQ_PRODUCT,
  PROCUREMENT_RD_RFQ_SUPPLIER,
  PROCUREMENT_RD_SUPPLIER_BILL_SETTINGS,
  PROCUREMENT_RD_SUPPLIER_BILL_POSTINGS,
  PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_ACCOUNT,
  PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_RECEIPTS,
  PROCUREMENT_RD_PROGRESS_ORDERS,
  PROCUREMENT_RD_PROGRESS_QUANTITIES,
  PROCUREMENT_RD_PROGRESS_RECEIPTS,
  PROCUREMENT_RD_SUPPLIER_BILL_HANDOFF_GUARD,
  PROCUREMENT_RD_SUPPLIER_BILL_POST_GUARD,
  PROCUREMENT_RD_SUPPLIER_BILL_REVIEW_GUARD,
  PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_GUARD,
  PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_GUARD,
  PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_GUARD,
  PROCUREMENT_RD_RFQ_VERSION_GUARD,
  PROCUREMENT_RD_RFQ_CURRENCY_GUARD,
  PROCUREMENT_RD_RFQ_WAREHOUSE_GUARD,
  PROCUREMENT_RD_RFQ_PRODUCT_GUARD,
  PROCUREMENT_RD_RFQ_SUPPLIER_GUARD,
  PROCUREMENT_RD_RFQ_HANDOFF_SOURCE_GUARD,
  PROCUREMENT_RD_SOURCE_RFQ,
  PROCUREMENT_RD_SOURCE_PURCHASE,
  PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_WITNESS,
  PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_WITNESS,
  PROCUREMENT_RD_SUPPLIER_BILL_PURCHASE_IMAGE,
  PROCUREMENT_RD_SOURCE_FENCE_RFQ,
  PROCUREMENT_RD_SOURCE_FENCE_PURCHASE,
  PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_OWNER,
  PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_OWNER,
  PROCUREMENT_RD_RECORD_RFQ_SCOPED,
  PROCUREMENT_RD_RECORD_RFQ_DENIED,
  PROCUREMENT_RD_RECORD_BILL_SCOPED,
  PROCUREMENT_RD_RECORD_BILL_DENIED,
  PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_READ,
  PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_PURCHASE,
  PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_APPROVE,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DISABLED,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DENIED,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_SHADOW,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_ENFORCED,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DISABLED,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DENIED,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_SHADOW,
  PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_ENFORCED,
  PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DISABLED,
  PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DENIED,
  PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_SHADOW,
  PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_ENFORCED,
  PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS,
  PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT,
  PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH,
  PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS,
  PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH,
  PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE,
  PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR,
  PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY,
  PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR,
  PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD,
  PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ,
  PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ,
  PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE,
  PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE,
  PROCUREMENT_RD_ATTACHMENT_CURRENT_BASE,
  PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY,
  PROCUREMENT_RD_ATTACHMENT_CURRENT_HR,
  PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY_HR,
  PROCUREMENT_WRITE_ATTACHMENT_VERSION_BILL,
  PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ,
  nativeProcurementLock,
  nativeProcurementLockStatement,
  PROCUREMENT_LOCK_ATTACHMENT_SOURCE_READ,
  PROCUREMENT_LOCK_SUPPLIER_BILL_SOURCE_READ,
  PROCUREMENT_LOCK_COMMERCE_SOURCE_READ,
  PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES,
  PROCUREMENT_LOCK_ATTACHMENT_RFQ_ROW,
  PROCUREMENT_LOCK_ATTACHMENT_BILL_ROW,
  PROCUREMENT_LOCK_ASSIGNMENT_ROW,
  PROCUREMENT_LOCK_PURCHASE_RECEIPT_ROW,
  PROCUREMENT_LOCK_SOURCE_RFQ,
  PROCUREMENT_LOCK_SOURCE_PURCHASE,
} from '../../../modules/procurement/server/src/adapters/native-procurement-read';
import { procurementInvoiceMatchForFinance } from '../../../modules/procurement/server/src/adapters/finance-entrypoint-queries';
import { requestQuotation } from '../../../modules/procurement/server/src/adapters/people-app-entrypoint-facts';
import { OperationalAttachmentProcurementFacts } from '../../../modules/procurement/server/src/adapters/attachments-operational-facts';
import { documentPostingPreviewFacts } from '../../../modules/procurement/server/src/adapters/document-posting-preview-facts';
import { EmployeeRequestsProcurementOwnedFacts } from '../../../modules/procurement/server/src/adapters/records-employee-requests-owned-facts';
import { CommerceProcurementFacts } from '../../../modules/procurement/server/src/adapters/commerce-facts';
import { nativeSupplierBillDetail, ownedSupplierBillDetail } from '../../../modules/procurement/ui/src/public/native-supplier-bill-detail-owned';
import { orderedRead, pointRead, branchDepartmentScope } from '../../../modules/procurement/server/src/adapters/read-tail-sql';
import { activeMasterLookup, orderScopedAggregate, versionStatusScopeGuard } from '../../../modules/procurement/server/src/adapters/read-tail-r30';
import { requestOrderLink, pointVersionGuard } from '../../../modules/procurement/server/src/adapters/read-tail-r19';
import { billMatchReceiptHead } from '../../../modules/procurement/server/src/adapters/read-tail-r50';
import { supplierBillPointGuard } from '../../../modules/procurement/server/src/adapters/read-tail-r34';
import { rfqLinesAgg, rfqOffersAgg, rfqOfferLinesAgg, procurementCommandSourceImage } from '../../../modules/procurement/server/src/adapters/command-source';
import { sourceImage } from '../../../modules/procurement/server/src/adapters/read-tail-r31';
import { receiptImage } from '../../../modules/procurement/server/src/adapters/read-tail-r19';
import { billReceiptBinding } from '../../../modules/procurement/server/src/adapters/read-tail-r23';
import { foreignBillReceiptWitness } from '../../../modules/procurement/server/src/adapters/read-tail-r25';
import { supplierBillOwnerPredicate } from '../../../modules/procurement/server/src/adapters/bill-source-sql';
import lockContract from '../../../modules/procurement/server/src/adapters/lock-plan-sources.json' with { type: 'json' };
import { expenseAccountBy } from '../../../modules/procurement/server/src/adapters/read-tail-r20';
import { settingsRead } from '../../../modules/procurement/server/src/adapters/read-tail-r27';
import { supplierDetailSelect } from '../../../modules/procurement/server/src/adapters/read-tail-r48';
import { platformOwnerProjectionSources as commerceSources } from '../../../modules/commerce/server/src/adapters/platform-owner-projection-sources';
import { platformOwnerProjectionSources as financeSources } from '../../../modules/finance/server/src/adapters/platform-owner-projection-sources';

const envKey = 'ERPX_NATIVE_PROCUREMENT_CONFIG';
const original = process.env[envKey];
const planned = {
  [PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE]: 'SELECT id,reference FROM procurement_bill_matches WHERE invoice_id=? AND company_id=?',
  [PROCUREMENT_RD_REQUEST_QUOTATION]: "SELECT id FROM procurement_rfqs WHERE request_id=? AND company_id=? AND status<>'cancelled'",
  [PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH]: 'SELECT company_id,branch_id,department_id,version FROM procurement_bill_matches WHERE id=? AND company_id=?',
  [PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL]: "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='invoiced'",
  [PROCUREMENT_RD_BILL_MATCH_RECEIPTS]: 'SELECT * FROM procurement_bill_match_receipts WHERE match_id=? ORDER BY id',
  [PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT]: "SELECT count(*) n FROM procurement_rfqs WHERE request_id=? AND status<>'cancelled'",
  [PROCUREMENT_RD_REQUEST_ALLOCATIONS]: "SELECT l.request_item_ordinal ordinal,COALESCE(sum(l.request_quantity_milli),0) allocated_milli FROM procurement_rfq_lines l JOIN procurement_rfqs r ON r.id=l.rfq_id WHERE r.request_id=? AND r.status<>'cancelled' GROUP BY l.request_item_ordinal",
  [PROCUREMENT_RD_REQUEST_ORDER_LINK]: 'SELECT request_id FROM procurement_request_orders WHERE request_id=? AND order_id=?',
  [PROCUREMENT_RD_BILL_MATCH_VARIANCE]: 'SELECT id FROM procurement_bill_match_lines WHERE match_id=? AND subtotal_minor<>expected_subtotal_minor LIMIT 1',
  [PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY]: 'SELECT br.match_id id FROM procurement_bill_match_receipts br WHERE br.fulfillment_id=? LIMIT 1',
  [PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED]: "SELECT 1 FROM procurement_invoice_policies WHERE company_id=? AND matching_mode='required'",
  [PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS]: 'SELECT 1 FROM procurement_bill_matches WHERE id=?',
  [PROCUREMENT_RD_RECORD_RFQ_EXISTS]: 'SELECT 1 FROM procurement_rfqs WHERE id=?',
  [PROCUREMENT_RD_BILL_MATCH_EVENTS]: 'SELECT * FROM procurement_bill_match_events WHERE match_id=? ORDER BY version DESC',
  [PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE]: "SELECT l.subtotal_minor,l.tax_minor FROM procurement_bill_match_lines l JOIN procurement_bill_matches m ON m.id=l.match_id WHERE m.invoice_id=? AND m.status='posted' AND l.fulfillment_line_id=?",
  [PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE]: "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='posted'",
  [PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION]: "SELECT id,order_id FROM procurement_rfqs WHERE request_id=? AND order_id=? AND status='ordered'",
  [PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION]: "SELECT id FROM procurement_rfqs WHERE request_id=? AND id=? AND status='approved'",
  [PROCUREMENT_RD_PROGRESS_REQUEST_RFQS]: "SELECT id,status,order_id FROM procurement_rfqs WHERE request_id=? AND company_id=? AND status<>'cancelled' ORDER BY updated_at DESC,id DESC",
  [PROCUREMENT_RD_RFQ_BY_ORDER]: 'SELECT id FROM procurement_rfqs WHERE order_id=? AND company_id=?',
  [PROCUREMENT_RD_BILL_BY_INVOICE]: 'SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=?',
  [PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT]: "SELECT id,status FROM procurement_bill_matches WHERE fulfillment_id=? ORDER BY (status<>'returned') DESC,created_at DESC,id DESC LIMIT 1",
  [PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER]: 'SELECT * FROM procurement_delivery_promises WHERE order_id=? ORDER BY order_version DESC',
  [PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER]: 'SELECT l.* FROM procurement_delivery_promise_lines l JOIN procurement_delivery_promises h ON h.id=l.promise_id WHERE h.order_id=? ORDER BY h.order_version DESC,l.promised_date,l.ordinal',
  [PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER]: 'SELECT p.* FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id WHERE h.order_id=? ORDER BY p.promised_date,p.ordinal',
  [PROCUREMENT_RD_RFQ_OFFER_LINES]: 'SELECT l.* FROM procurement_rfq_offer_lines l JOIN procurement_rfq_offers o ON o.id=l.offer_id WHERE o.rfq_id=?',
  [PROCUREMENT_RD_RFQ_SCOPED_DETAIL]: 'SELECT r.* FROM procurement_rfqs r WHERE r.id=? AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?)',
  [PROCUREMENT_RD_RFQ_SCOPED_LIST]: 'SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) ORDER BY r.updated_at DESC LIMIT 100',
  [PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE]: "SELECT jsonb_build_object('match',to_jsonb(r),'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.id) FROM procurement_bill_match_lines l WHERE l.match_id=r.id),'receipts',(SELECT jsonb_agg(to_jsonb(receipt) ORDER BY receipt.id) FROM procurement_bill_match_receipts receipt WHERE receipt.match_id=r.id),'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.id) FROM procurement_bill_match_events e WHERE e.match_id=r.id))::text image,NULL::text warehouse_id,ARRAY[]::text[] product_ids,ARRAY[r.supplier_id] supplier_ids,r.order_id,r.invoice_id,ARRAY(SELECT fulfillment_id FROM procurement_bill_match_receipts WHERE match_id=r.id UNION SELECT r.fulfillment_id) receipt_ids FROM procurement_bill_matches r WHERE r.id=? AND r.company_id=?",
  [PROCUREMENT_RD_RFQ_DETAIL_LINES]: 'SELECT * FROM procurement_rfq_lines WHERE rfq_id=? ORDER BY ordinal',
  [PROCUREMENT_RD_RFQ_DETAIL_EVENTS]: 'SELECT * FROM procurement_rfq_events WHERE rfq_id=? ORDER BY version DESC',
  [PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR]: 'SELECT company_id,branch_id AS branch_id,department_id AS department_id,version AS version FROM procurement_rfqs WHERE id=? AND company_id=?',
  [PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE]: "SELECT (jsonb_build_object('record',to_jsonb(r),\n 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),\n 'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),\n 'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id),\n 'events',(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_rfq_events event WHERE event.rfq_id=r.id),\n 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.rfq_id=r.id)))::text image,r.warehouse_id,ARRAY(SELECT product_id FROM procurement_rfq_lines WHERE rfq_id=r.id AND product_id IS NOT NULL) product_ids,ARRAY(SELECT supplier_id FROM procurement_rfq_offers WHERE rfq_id=r.id) supplier_ids,r.order_id,NULL::text invoice_id,ARRAY[]::text[] receipt_ids FROM procurement_rfqs r WHERE r.id=? AND r.company_id=?",
  [PROCUREMENT_RD_RFQ_OFFERS]: "SELECT o.*,p.name supplier_name FROM procurement_rfq_offers o JOIN (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) p ON p.id=o.supplier_id WHERE o.rfq_id=? ORDER BY o.rfq_version DESC",
  [PROCUREMENT_RD_RFQ_ACTIVE_PRODUCTS]: "SELECT id,sku,name,unit FROM (SELECT \"id\",\"company_id\",\"sku\",\"name\",\"unit\",\"price_minor\",\"tax_bps\",\"status\",\"version\",\"tracking_mode\" FROM commerce_products) commerce_products WHERE company_id=? AND status='active' ORDER BY sku",
  [PROCUREMENT_RD_RFQ_ACTIVE_WAREHOUSES]: "SELECT id,name,branch_id FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"code\",\"name\",\"status\",\"version\" FROM commerce_warehouses) commerce_warehouses WHERE company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?) ORDER BY name",
  [PROCUREMENT_RD_RFQ_ACTIVE_SUPPLIERS]: "SELECT id,name FROM (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) finance_parties WHERE company_id=? AND kind='supplier' AND status='active' ORDER BY name",
  [PROCUREMENT_RD_RFQ_CURRENCY]: "SELECT currency FROM (SELECT \"company_id\",\"chart_id\",\"currency\",\"receivable_account_id\",\"payable_account_id\",\"revenue_account_id\",\"inventory_account_id\",\"clearing_account_id\",\"cogs_account_id\",\"input_tax_account_id\",\"output_tax_account_id\",\"cash_account_id\" FROM commerce_settings) commerce_settings WHERE company_id=?",
  [PROCUREMENT_RD_RFQ_WAREHOUSE]: "SELECT * FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"code\",\"name\",\"status\",\"version\" FROM commerce_warehouses) commerce_warehouses WHERE id=? AND company_id=? AND status='active' AND (?::text IS NULL OR branch_id=?)",
  [PROCUREMENT_RD_RFQ_PRODUCT]: "SELECT * FROM (SELECT \"id\",\"company_id\",\"sku\",\"name\",\"unit\",\"price_minor\",\"tax_bps\",\"status\",\"version\",\"tracking_mode\" FROM commerce_products) commerce_products WHERE id=? AND company_id=? AND status='active'",
  [PROCUREMENT_RD_RFQ_SUPPLIER]: "SELECT * FROM (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) finance_parties WHERE id=? AND company_id=? AND kind='supplier' AND status='active' AND currency=?",
  [PROCUREMENT_RD_SUPPLIER_BILL_SETTINGS]: "SELECT * FROM (SELECT \"company_id\",\"chart_id\",\"currency\",\"receivable_account_id\",\"payable_account_id\",\"revenue_account_id\",\"inventory_account_id\",\"clearing_account_id\",\"cogs_account_id\",\"input_tax_account_id\",\"output_tax_account_id\",\"cash_account_id\" FROM commerce_settings) commerce_settings WHERE company_id=?",
  [PROCUREMENT_RD_SUPPLIER_BILL_POSTINGS]: "SELECT * FROM (SELECT \"id\",\"journal_id\",\"account_id\",\"description\",\"debit_minor\",\"credit_minor\",\"base_debit_minor\",\"base_credit_minor\",\"dimension_json\",\"ordinal\" FROM finance_journal_lines) finance_journal_lines WHERE journal_id=? ORDER BY ordinal",
  [PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_ACCOUNT]: "SELECT a.id FROM (SELECT \"id\",\"chart_id\",\"company_id\",\"code\",\"name\",\"category\",\"parent_id\",\"currency\",\"is_control\",\"status\",\"version\",\"created_at\",\"updated_at\",\"control_kind\" FROM finance_accounts) a JOIN (SELECT \"id\",\"company_id\",\"name\",\"base_currency\",\"accounting_basis\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\" FROM finance_charts) c ON c.id=a.chart_id AND c.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND a.chart_id=? AND a.currency=c.base_currency AND a.category='expense' AND a.status='active'",
  [PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_RECEIPTS]: "SELECT br.*,f.number receipt_number,f.fulfillment_date,f.version current_version,f.invoice_id,o.id order_id,o.number order_number\n      FROM procurement_bill_match_receipts br JOIN (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f ON f.id=br.fulfillment_id\n      JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id\n      WHERE br.match_id=? ORDER BY f.fulfillment_date,f.id\n    ",
  [PROCUREMENT_RD_PROGRESS_ORDERS]: "SELECT DISTINCT o.id,o.number,o.state,o.created_at FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o WHERE o.company_id=? AND o.kind='purchase' AND (o.id=? OR EXISTS(SELECT 1 FROM procurement_request_orders l WHERE l.request_id=? AND l.order_id=o.id)) ORDER BY o.created_at DESC,o.id DESC",
  [PROCUREMENT_RD_PROGRESS_QUANTITIES]: "SELECT COALESCE(SUM(l.quantity_milli),0) ordered_milli,COALESCE(SUM(l.fulfilled_milli),0) received_milli FROM (SELECT \"id\",\"order_id\",\"product_id\",\"description\",\"quantity_milli\",\"fulfilled_milli\",\"price_minor\",\"tax_bps\",\"subtotal_minor\",\"tax_minor\",\"ordinal\",\"list_price_minor\",\"discount_bps\" FROM commerce_order_lines) l JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=l.order_id WHERE o.company_id=? AND (o.id=? OR EXISTS(SELECT 1 FROM procurement_request_orders link WHERE link.request_id=? AND link.order_id=o.id))",
  [PROCUREMENT_RD_PROGRESS_RECEIPTS]: "SELECT COUNT(*) receipt_count FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id WHERE o.company_id=? AND (o.id=? OR EXISTS(SELECT 1 FROM procurement_request_orders link WHERE link.request_id=? AND link.order_id=o.id))",
  [PROCUREMENT_RD_SUPPLIER_BILL_HANDOFF_GUARD]: "EXISTS(SELECT 1 FROM procurement_bill_matches WHERE id=? AND company_id=? AND fulfillment_id=? AND status='approved' AND version=? AND invoice_id IS NULL)",
  [PROCUREMENT_RD_SUPPLIER_BILL_POST_GUARD]: "EXISTS(SELECT 1 FROM procurement_bill_matches WHERE id=? AND version=? AND status='invoiced' AND invoice_id=?)",
  [PROCUREMENT_RD_SUPPLIER_BILL_REVIEW_GUARD]: "EXISTS(SELECT 1 FROM procurement_bill_matches m WHERE m.id=? AND m.version=? AND m.status=? AND m.company_id=? AND (?::text IS NULL OR m.branch_id=?) AND (?::text IS NULL OR m.department_id=?))",
  [PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_GUARD]: "EXISTS(SELECT 1 FROM procurement_bill_match_receipts br JOIN (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f ON f.id=br.fulfillment_id WHERE br.id=? AND br.match_id=? AND br.active=TRUE AND f.version=br.captured_version AND f.invoice_id IS NULL)",
  [PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_GUARD]: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\" FROM commerce_fulfillments) f JOIN (SELECT \"id\",\"company_id\",\"chart_id\",\"period_id\",\"journal_number\",\"entry_date\",\"currency\",\"fx_rate_micros\",\"source_type\",\"source_id\",\"memo\",\"status\",\"is_opening\",\"version\",\"created_by\",\"posted_by\",\"posted_at\",\"reversed_by\",\"reversed_at\",\"created_at\",\"updated_at\" FROM finance_journals) j ON j.id=f.journal_id WHERE f.id=? AND f.order_id=? AND f.version=? AND f.invoice_id IS NULL AND j.status='posted')",
  [PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_GUARD]: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"chart_id\",\"company_id\",\"code\",\"name\",\"category\",\"parent_id\",\"currency\",\"is_control\",\"status\",\"version\",\"created_at\",\"updated_at\",\"control_kind\" FROM finance_accounts) a JOIN (SELECT \"id\",\"company_id\",\"name\",\"base_currency\",\"accounting_basis\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\" FROM finance_charts) c ON c.id=a.chart_id AND c.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND a.chart_id=? AND a.currency=c.base_currency AND a.category='expense' AND a.status='active')",
  [PROCUREMENT_RD_RFQ_VERSION_GUARD]: "EXISTS(SELECT 1 FROM procurement_rfqs r WHERE r.id=? AND r.version=? AND r.status=? AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?))",
  [PROCUREMENT_RD_RFQ_CURRENCY_GUARD]: "EXISTS(SELECT 1 FROM (SELECT \"company_id\",\"chart_id\",\"currency\",\"receivable_account_id\",\"payable_account_id\",\"revenue_account_id\",\"inventory_account_id\",\"clearing_account_id\",\"cogs_account_id\",\"input_tax_account_id\",\"output_tax_account_id\",\"cash_account_id\" FROM commerce_settings) commerce_settings WHERE company_id=? AND currency=?)",
  [PROCUREMENT_RD_RFQ_WAREHOUSE_GUARD]: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"code\",\"name\",\"status\",\"version\" FROM commerce_warehouses) commerce_warehouses WHERE id=? AND company_id=? AND status='active' AND version=?)",
  [PROCUREMENT_RD_RFQ_PRODUCT_GUARD]: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"company_id\",\"sku\",\"name\",\"unit\",\"price_minor\",\"tax_bps\",\"status\",\"version\",\"tracking_mode\" FROM commerce_products) commerce_products WHERE id=? AND company_id=? AND version=? AND status='active')",
  [PROCUREMENT_RD_RFQ_SUPPLIER_GUARD]: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) finance_parties WHERE id=? AND company_id=? AND version=? AND status='active' AND currency=?)",
  [PROCUREMENT_RD_RFQ_HANDOFF_SOURCE_GUARD]: "EXISTS(SELECT 1 FROM procurement_rfqs r JOIN commerce_orders o ON o.id=r.order_id AND o.company_id=r.company_id AND o.kind='purchase' WHERE r.id=? AND o.id=? AND jsonb_build_object('record',to_jsonb(r)-'updated_at','lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id))=?::jsonb)",
  [PROCUREMENT_RD_RECORD_RFQ_SCOPED]: "SELECT 1 FROM procurement_rfqs r WHERE r.id=? AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=r.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=r.branch_id OR g.scope_kind='department' AND g.scope_node_id=r.department_id)) AND TRUE",
  [PROCUREMENT_RD_RECORD_RFQ_DENIED]: "SELECT 1 FROM procurement_rfqs r WHERE r.id=? AND FALSE",
  [PROCUREMENT_RD_RECORD_BILL_SCOPED]: "SELECT 1 FROM procurement_bill_matches r WHERE r.id=? AND (r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=r.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'finance.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=r.branch_id OR g.scope_kind='department' AND g.scope_node_id=r.department_id)) AND TRUE) AND EXISTS(SELECT 1 FROM commerce_fulfillments primary_receipt JOIN commerce_orders primary_order ON primary_order.id=primary_receipt.order_id WHERE primary_receipt.id=r.fulfillment_id AND primary_receipt.order_id=r.order_id AND primary_order.company_id=r.company_id AND primary_order.kind='purchase' AND primary_order.party_id=r.supplier_id AND primary_order.currency=r.currency) AND EXISTS(SELECT 1 FROM procurement_bill_match_receipts br WHERE br.match_id=r.id AND br.fulfillment_id=r.fulfillment_id) AND NOT EXISTS(SELECT 1 FROM procurement_bill_match_receipts br LEFT JOIN commerce_fulfillments f ON f.id=br.fulfillment_id LEFT JOIN commerce_orders o ON o.id=f.order_id WHERE br.match_id=r.id AND (o.id IS NULL OR o.kind<>'purchase' OR o.company_id<>r.company_id OR o.party_id<>r.supplier_id OR o.currency<>r.currency))",
  [PROCUREMENT_RD_RECORD_BILL_DENIED]: "SELECT 1 FROM procurement_bill_matches r WHERE r.id=? AND (FALSE) AND EXISTS(SELECT 1 FROM commerce_fulfillments primary_receipt JOIN commerce_orders primary_order ON primary_order.id=primary_receipt.order_id WHERE primary_receipt.id=r.fulfillment_id AND primary_receipt.order_id=r.order_id AND primary_order.company_id=r.company_id AND primary_order.kind='purchase' AND primary_order.party_id=r.supplier_id AND primary_order.currency=r.currency) AND EXISTS(SELECT 1 FROM procurement_bill_match_receipts br WHERE br.match_id=r.id AND br.fulfillment_id=r.fulfillment_id) AND NOT EXISTS(SELECT 1 FROM procurement_bill_match_receipts br LEFT JOIN commerce_fulfillments f ON f.id=br.fulfillment_id LEFT JOIN commerce_orders o ON o.id=f.order_id WHERE br.match_id=r.id AND (o.id IS NULL OR o.kind<>'purchase' OR o.company_id<>r.company_id OR o.party_id<>r.supplier_id OR o.currency<>r.currency))",
  [PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_READ]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=procurement_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=procurement_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=procurement_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) procurement_scope",
  [PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_PURCHASE]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=procurement_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.purchase')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=procurement_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=procurement_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) procurement_scope",
  [PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_APPROVE]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=procurement_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.approve')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=procurement_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=procurement_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) procurement_scope",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DISABLED]: "SELECT p.id,h.order_id,o.number,p.promised_date,p.remaining_milli,p.description,o.version,o.branch_id,o.department_id FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=h.order_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND coalesce(o.department_id,o.branch_id,o.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND p.remaining_milli>0 AND p.promised_date>=? AND p.promised_date<? AND (?='team' OR h.recorded_by=? OR o.created_by=?) AND (?::text IS NULL OR h.recorded_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=o.company_id)) AND (?='' OR o.number ILIKE '%'||?||'%' OR p.description ILIKE '%'||?||'%') AND TRUE ORDER BY p.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DENIED]: "SELECT p.id,h.order_id,o.number,p.promised_date,p.remaining_milli,p.description,o.version,o.branch_id,o.department_id FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=h.order_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND coalesce(o.department_id,o.branch_id,o.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND p.remaining_milli>0 AND p.promised_date>=? AND p.promised_date<? AND (?='team' OR h.recorded_by=? OR o.created_by=?) AND (?::text IS NULL OR h.recorded_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=o.company_id)) AND (?='' OR o.number ILIKE '%'||?||'%' OR p.description ILIKE '%'||?||'%') AND FALSE ORDER BY p.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_SHADOW]: "SELECT p.id,h.order_id,o.number,p.promised_date,p.remaining_milli,p.description,o.version,o.branch_id,o.department_id FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=h.order_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND coalesce(o.department_id,o.branch_id,o.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND p.remaining_milli>0 AND p.promised_date>=? AND p.promised_date<? AND (?='team' OR h.recorded_by=? OR o.created_by=?) AND (?::text IS NULL OR h.recorded_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=o.company_id)) AND (?='' OR o.number ILIKE '%'||?||'%' OR p.description ILIKE '%'||?||'%') AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=o.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=o.branch_id OR g.scope_kind='department' AND g.scope_node_id=o.department_id)) AND TRUE ORDER BY p.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_ENFORCED]: "SELECT p.id,h.order_id,o.number,p.promised_date,p.remaining_milli,p.description,o.version,o.branch_id,o.department_id FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=h.order_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND coalesce(o.department_id,o.branch_id,o.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND p.remaining_milli>0 AND p.promised_date>=? AND p.promised_date<? AND (?='team' OR h.recorded_by=? OR o.created_by=?) AND (?::text IS NULL OR h.recorded_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=o.company_id)) AND (?='' OR o.number ILIKE '%'||?||'%' OR p.description ILIKE '%'||?||'%') AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=o.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=o.branch_id OR g.scope_kind='department' AND g.scope_node_id=o.department_id)) AND EXISTS(WITH procurement_source_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM procurement_source_clock WHERE ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=o.company_id AND starts_at<=procurement_source_clock.now_ms AND state<>'inactive'\n      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=o.company_id AND retained_at<=procurement_source_clock.now_ms\n        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='supply' AND purchase.package_version=1)))) ORDER BY p.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DISABLED]: "SELECT r.* FROM procurement_bill_matches r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND (r.status IN ('review','approved') OR (r.status='returned' AND r.id=(SELECT latest.id FROM procurement_bill_matches latest WHERE latest.fulfillment_id=r.fulfillment_id ORDER BY (latest.status<>'returned') DESC,latest.created_at DESC,latest.id DESC LIMIT 1))) AND r.due_date>=? AND r.due_date<? AND (?='team' OR r.created_by=? OR r.reviewed_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.reference ILIKE '%'||?||'%') AND TRUE ORDER BY r.due_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DENIED]: "SELECT r.* FROM procurement_bill_matches r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND (r.status IN ('review','approved') OR (r.status='returned' AND r.id=(SELECT latest.id FROM procurement_bill_matches latest WHERE latest.fulfillment_id=r.fulfillment_id ORDER BY (latest.status<>'returned') DESC,latest.created_at DESC,latest.id DESC LIMIT 1))) AND r.due_date>=? AND r.due_date<? AND (?='team' OR r.created_by=? OR r.reviewed_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.reference ILIKE '%'||?||'%') AND (FALSE) AND EXISTS(SELECT 1 FROM commerce_fulfillments primary_receipt JOIN commerce_orders primary_order ON primary_order.id=primary_receipt.order_id WHERE primary_receipt.id=r.fulfillment_id AND primary_receipt.order_id=r.order_id AND primary_order.company_id=r.company_id AND primary_order.kind='purchase' AND primary_order.party_id=r.supplier_id AND primary_order.currency=r.currency) AND EXISTS(SELECT 1 FROM procurement_bill_match_receipts br WHERE br.match_id=r.id AND br.fulfillment_id=r.fulfillment_id) AND NOT EXISTS(SELECT 1 FROM procurement_bill_match_receipts br LEFT JOIN commerce_fulfillments f ON f.id=br.fulfillment_id LEFT JOIN commerce_orders o ON o.id=f.order_id WHERE br.match_id=r.id AND (o.id IS NULL OR o.kind<>'purchase' OR o.company_id<>r.company_id OR o.party_id<>r.supplier_id OR o.currency<>r.currency)) ORDER BY r.due_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_SHADOW]: "SELECT r.* FROM procurement_bill_matches r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND (r.status IN ('review','approved') OR (r.status='returned' AND r.id=(SELECT latest.id FROM procurement_bill_matches latest WHERE latest.fulfillment_id=r.fulfillment_id ORDER BY (latest.status<>'returned') DESC,latest.created_at DESC,latest.id DESC LIMIT 1))) AND r.due_date>=? AND r.due_date<? AND (?='team' OR r.created_by=? OR r.reviewed_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.reference ILIKE '%'||?||'%') AND (r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=r.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'finance.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=r.branch_id OR g.scope_kind='department' AND g.scope_node_id=r.department_id)) AND TRUE) AND EXISTS(SELECT 1 FROM commerce_fulfillments primary_receipt JOIN commerce_orders primary_order ON primary_order.id=primary_receipt.order_id WHERE primary_receipt.id=r.fulfillment_id AND primary_receipt.order_id=r.order_id AND primary_order.company_id=r.company_id AND primary_order.kind='purchase' AND primary_order.party_id=r.supplier_id AND primary_order.currency=r.currency) AND EXISTS(SELECT 1 FROM procurement_bill_match_receipts br WHERE br.match_id=r.id AND br.fulfillment_id=r.fulfillment_id) AND NOT EXISTS(SELECT 1 FROM procurement_bill_match_receipts br LEFT JOIN commerce_fulfillments f ON f.id=br.fulfillment_id LEFT JOIN commerce_orders o ON o.id=f.order_id WHERE br.match_id=r.id AND (o.id IS NULL OR o.kind<>'purchase' OR o.company_id<>r.company_id OR o.party_id<>r.supplier_id OR o.currency<>r.currency)) ORDER BY r.due_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_ENFORCED]: "SELECT r.* FROM procurement_bill_matches r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND (r.status IN ('review','approved') OR (r.status='returned' AND r.id=(SELECT latest.id FROM procurement_bill_matches latest WHERE latest.fulfillment_id=r.fulfillment_id ORDER BY (latest.status<>'returned') DESC,latest.created_at DESC,latest.id DESC LIMIT 1))) AND r.due_date>=? AND r.due_date<? AND (?='team' OR r.created_by=? OR r.reviewed_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.reference ILIKE '%'||?||'%') AND (r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=r.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'finance.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=r.branch_id OR g.scope_kind='department' AND g.scope_node_id=r.department_id)) AND EXISTS(WITH procurement_source_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM procurement_source_clock WHERE ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=r.company_id AND starts_at<=procurement_source_clock.now_ms AND state<>'inactive'\n      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=r.company_id AND retained_at<=procurement_source_clock.now_ms\n        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='supply' AND purchase.package_version=1))))) AND EXISTS(SELECT 1 FROM commerce_fulfillments primary_receipt JOIN commerce_orders primary_order ON primary_order.id=primary_receipt.order_id WHERE primary_receipt.id=r.fulfillment_id AND primary_receipt.order_id=r.order_id AND primary_order.company_id=r.company_id AND primary_order.kind='purchase' AND primary_order.party_id=r.supplier_id AND primary_order.currency=r.currency) AND EXISTS(SELECT 1 FROM procurement_bill_match_receipts br WHERE br.match_id=r.id AND br.fulfillment_id=r.fulfillment_id) AND NOT EXISTS(SELECT 1 FROM procurement_bill_match_receipts br LEFT JOIN commerce_fulfillments f ON f.id=br.fulfillment_id LEFT JOIN commerce_orders o ON o.id=f.order_id WHERE br.match_id=r.id AND (o.id IS NULL OR o.kind<>'purchase' OR o.company_id<>r.company_id OR o.party_id<>r.supplier_id OR o.currency<>r.currency)) ORDER BY r.due_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DISABLED]: "SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND r.status NOT IN ('ordered','cancelled') AND r.needed_date>=? AND r.needed_date<? AND (?='team' OR r.created_by=? OR r.submitted_by=? OR r.approved_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.title ILIKE '%'||?||'%') AND TRUE ORDER BY r.needed_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DENIED]: "SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND r.status NOT IN ('ordered','cancelled') AND r.needed_date>=? AND r.needed_date<? AND (?='team' OR r.created_by=? OR r.submitted_by=? OR r.approved_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.title ILIKE '%'||?||'%') AND FALSE ORDER BY r.needed_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_SHADOW]: "SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND r.status NOT IN ('ordered','cancelled') AND r.needed_date>=? AND r.needed_date<? AND (?='team' OR r.created_by=? OR r.submitted_by=? OR r.approved_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.title ILIKE '%'||?||'%') AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=r.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=r.branch_id OR g.scope_kind='department' AND g.scope_node_id=r.department_id)) AND TRUE ORDER BY r.needed_date,r.id LIMIT ?",
  [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_ENFORCED]: "SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND coalesce(r.department_id,r.branch_id,r.company_id) IN (SELECT jsonb_array_elements_text(?::jsonb)) AND r.status NOT IN ('ordered','cancelled') AND r.needed_date>=? AND r.needed_date<? AND (?='team' OR r.created_by=? OR r.submitted_by=? OR r.approved_by=?) AND (?::text IS NULL OR r.created_by IN(SELECT user_id FROM (SELECT \"id\",\"user_id\",\"company_id\",\"legal_name\",\"preferred_name\",\"email\",\"phone\",\"country_code\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\",\"merged_into_id\",\"work_email\",\"work_phone\" FROM hr_people) hr_people WHERE id=? AND company_id=r.company_id)) AND (?='' OR r.title ILIKE '%'||?||'%') AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) AND EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=r.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=r.branch_id OR g.scope_kind='department' AND g.scope_node_id=r.department_id)) AND EXISTS(WITH procurement_source_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT 1 FROM procurement_source_clock WHERE ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=r.company_id AND starts_at<=procurement_source_clock.now_ms AND state<>'inactive'\n      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=r.company_id AND retained_at<=procurement_source_clock.now_ms\n        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='supply' AND purchase.package_version=1)))) ORDER BY r.needed_date,r.id LIMIT ?",
  [PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS]: "WITH scope AS(SELECT ?::text company_id),orders AS MATERIALIZED(SELECT o.* FROM (SELECT * FROM commerce_orders WHERE kind='purchase') o,scope WHERE o.company_id=scope.company_id)\n SELECT 'rfq' kind,r.id,(jsonb_build_object('record',to_jsonb(r),\n 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),\n 'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),\n 'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id),\n 'events',(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_rfq_events event WHERE event.rfq_id=r.id),\n 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.rfq_id=r.id)))::text fact,r.status NOT IN ('ordered','cancelled') OR NOT EXISTS\n (SELECT 1 FROM procurement_rfq_events event JOIN command_receipts command ON event.id='rfq-event-'||command.command_id\n  WHERE event.rfq_id=r.id AND event.version<=r.version AND command.authority_json::jsonb->>'companyId'=r.company_id\n  AND EXISTS(WITH RECURSIVE versions(version) AS(SELECT event.version UNION SELECT binding.next_version FROM versions\n   JOIN (SELECT source.company_id,source.target_type,source.target_id,\n source.expected_target_version previous_version,source.expected_target_version+1 next_version,\n command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image\n FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'\n JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id\n AND command.authority_json::jsonb->>'companyId'=source.company_id\n WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND\n ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'\n AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)\n OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'\n AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version AND binding.company_id=r.company_id\n   AND binding.target_type='procurement_rfq' AND binding.target_id=r.id WHERE binding.next_version<=r.version)\n   SELECT 1 FROM versions WHERE version=r.version)\n  AND command.actor_id=event.actor_id AND ((r.status='cancelled' AND command.record_id=r.id AND event.action='cancel' AND command.operation='procurement.rfq.cancel') OR\n   (r.status='ordered' AND command.record_id=r.order_id AND event.action='order-created' AND command.operation='commerce.order.create' AND command.result_json::jsonb->>'id'=r.order_id)))\n OR (r.status='ordered' AND NOT EXISTS(SELECT 1 FROM orders original JOIN procurement_rfq_offers offer ON offer.id=r.selected_offer_id AND offer.rfq_id=r.id\n  WHERE original.id=r.order_id AND original.warehouse_id=r.warehouse_id AND original.party_id=offer.supplier_id AND original.currency=r.currency\n  AND r.approved_by IS NOT NULL AND r.approved_by<>r.created_by AND r.approved_by IS DISTINCT FROM r.submitted_by AND r.approved_by<>offer.recorded_by)) pending\n FROM procurement_rfqs r,scope WHERE r.company_id=scope.company_id\n UNION ALL SELECT 'order',o.id,jsonb_build_array(to_jsonb(o),(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM (SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind='purchase') line WHERE line.order_id=o.id))::text,o.state NOT IN ('fulfilled','cancelled')\n OR (o.state='fulfilled' AND (NOT EXISTS(SELECT 1 FROM (SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind='purchase') line WHERE line.order_id=o.id) OR EXISTS(SELECT 1 FROM (SELECT line.* FROM commerce_order_lines line JOIN commerce_orders parent ON parent.id=line.order_id WHERE parent.kind='purchase') line WHERE line.order_id=o.id AND line.fulfilled_milli<>line.quantity_milli)))\n OR (o.state='cancelled' AND NOT EXISTS(SELECT 1 FROM command_receipts command WHERE command.record_id=o.id AND command.operation='commerce.order.cancel' AND command.authority_json::jsonb->>'companyId'=o.company_id AND command.result_json::jsonb->>'state'='cancelled')) FROM orders o\n UNION ALL SELECT 'receipt',receipt.id,jsonb_build_array(to_jsonb(receipt),(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM (SELECT line.* FROM commerce_fulfillment_lines line JOIN commerce_fulfillments receipt ON receipt.id=line.fulfillment_id JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') line WHERE line.fulfillment_id=receipt.id))::text,receipt.invoice_id IS NULL OR NOT EXISTS(SELECT 1 FROM (SELECT line.* FROM commerce_fulfillment_lines line JOIN commerce_fulfillments receipt ON receipt.id=line.fulfillment_id JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') line WHERE line.fulfillment_id=receipt.id)\n FROM (SELECT receipt.* FROM commerce_fulfillments receipt JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') receipt JOIN orders original ON original.id=receipt.order_id\n UNION ALL SELECT 'supplier-return',returned.id,jsonb_build_array(to_jsonb(returned),(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM (SELECT line.* FROM commerce_return_lines line JOIN commerce_returns returned ON returned.id=line.return_id JOIN commerce_orders parent ON parent.id=returned.order_id AND parent.company_id=returned.company_id WHERE parent.kind='purchase' AND returned.kind='supplier_return') line WHERE line.return_id=returned.id))::text,\n original.id IS NULL OR receipt.id IS NULL OR receipt.order_id IS DISTINCT FROM returned.order_id OR receipt.invoice_id IS DISTINCT FROM returned.invoice_id\n OR NOT EXISTS(SELECT 1 FROM (SELECT line.* FROM commerce_return_lines line JOIN commerce_returns returned ON returned.id=line.return_id JOIN commerce_orders parent ON parent.id=returned.order_id AND parent.company_id=returned.company_id WHERE parent.kind='purchase' AND returned.kind='supplier_return') line WHERE line.return_id=returned.id)\n OR EXISTS(SELECT 1 FROM (SELECT line.* FROM commerce_return_lines line JOIN commerce_returns returned ON returned.id=line.return_id JOIN commerce_orders parent ON parent.id=returned.order_id AND parent.company_id=returned.company_id WHERE parent.kind='purchase' AND returned.kind='supplier_return') line LEFT JOIN (SELECT line.* FROM commerce_fulfillment_lines line JOIN commerce_fulfillments receipt ON receipt.id=line.fulfillment_id JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') actual ON actual.id=line.fulfillment_line_id WHERE line.return_id=returned.id AND (actual.id IS NULL OR actual.fulfillment_id IS DISTINCT FROM returned.fulfillment_id))\n OR NOT EXISTS(SELECT 1 FROM command_receipts requested WHERE requested.record_id=returned.id AND requested.operation='commerce.return.request' AND requested.actor_id=returned.requested_by AND requested.authority_json::jsonb->>'companyId'=returned.company_id AND requested.result_json::jsonb->>'orderId'=returned.order_id)\n OR returned.status NOT IN ('rejected','posted') OR NOT EXISTS(SELECT 1 FROM command_receipts command WHERE command.record_id=returned.id\n AND command.authority_json::jsonb->>'companyId'=returned.company_id AND command.result_json::jsonb->>'orderId'=returned.order_id AND command.result_json::jsonb->>'status'=returned.status\n AND ((returned.status='rejected' AND command.operation='commerce.return.reject' AND command.actor_id=returned.approved_by AND returned.approved_by<>returned.requested_by)\n OR(returned.status='posted' AND command.operation='commerce.return.complete' AND returned.approved_by IS NOT NULL AND returned.approved_by<>returned.requested_by))\n   AND EXISTS(WITH RECURSIVE versions(version) AS(SELECT CASE WHEN command.result_json::jsonb->>'version' ~ '^[1-9][0-9]*$' THEN (command.result_json::jsonb->>'version')::bigint END UNION SELECT binding.next_version FROM versions\n   JOIN (SELECT source.company_id,source.target_type,source.target_id,\n source.expected_target_version previous_version,source.expected_target_version+1 next_version,\n command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image\n FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'\n JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id\n AND command.authority_json::jsonb->>'companyId'=source.company_id\n WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND\n ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'\n AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)\n OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'\n AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version AND binding.company_id=returned.company_id\n   AND binding.target_type='commerce_return' AND binding.target_id=returned.id WHERE binding.next_version<=returned.version)\n   SELECT 1 FROM versions WHERE version=returned.version))\n FROM (SELECT returned.* FROM commerce_returns returned JOIN commerce_orders parent ON parent.id=returned.order_id AND parent.company_id=returned.company_id WHERE parent.kind='purchase' AND returned.kind='supplier_return') returned CROSS JOIN scope LEFT JOIN orders original ON original.id=returned.order_id LEFT JOIN (SELECT receipt.* FROM commerce_fulfillments receipt JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') receipt ON receipt.id=returned.fulfillment_id WHERE returned.company_id=scope.company_id\n UNION ALL SELECT 'promise',promise.id,jsonb_build_array(to_jsonb(promise),(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_delivery_promise_lines line WHERE line.promise_id=promise.id))::text,original.id IS NULL OR original.party_id IS DISTINCT FROM promise.supplier_id OR original.currency IS DISTINCT FROM promise.currency\n OR NOT EXISTS(SELECT 1 FROM command_receipts command WHERE command.record_id=promise.order_id AND command.result_json::jsonb->>'promiseId'=promise.id AND command.operation='procurement.promise.record' AND command.actor_id=promise.recorded_by AND command.authority_json::jsonb->>'companyId'=promise.company_id)\n OR EXISTS(SELECT 1 FROM procurement_open_promise_lines pending WHERE pending.promise_id=promise.id AND pending.remaining_milli>0)\n FROM procurement_delivery_promises promise CROSS JOIN scope LEFT JOIN orders original ON original.id=promise.order_id WHERE promise.company_id=scope.company_id\n UNION ALL SELECT 'supplier-bill',bill.id,jsonb_build_array(to_jsonb(bill),(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_bill_match_lines line WHERE line.match_id=bill.id),(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_bill_match_events event WHERE event.match_id=bill.id),(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.fulfillment_id) FROM procurement_bill_match_receipts binding WHERE binding.match_id=bill.id))::text,original.id IS NULL OR original.party_id IS DISTINCT FROM bill.supplier_id OR original.currency IS DISTINCT FROM bill.currency OR bill.status NOT IN ('posted','returned')\n OR NOT EXISTS(SELECT 1 FROM procurement_bill_match_receipts binding WHERE binding.match_id=bill.id AND binding.fulfillment_id=bill.fulfillment_id)\n OR EXISTS(SELECT 1 FROM procurement_bill_match_receipts binding LEFT JOIN (SELECT receipt.* FROM commerce_fulfillments receipt JOIN commerce_orders parent ON parent.id=receipt.order_id WHERE parent.kind='purchase') receipt ON receipt.id=binding.fulfillment_id LEFT JOIN orders parent ON parent.id=receipt.order_id\n  WHERE binding.match_id=bill.id AND (parent.id IS NULL OR parent.party_id IS DISTINCT FROM bill.supplier_id OR parent.currency IS DISTINCT FROM bill.currency))\n OR NOT EXISTS(SELECT 1 FROM procurement_bill_match_events event JOIN command_receipts command ON event.id='bill-event-'||command.command_id\n  WHERE event.match_id=bill.id AND event.version<=bill.version AND command.authority_json::jsonb->>'companyId'=bill.company_id AND command.actor_id=event.actor_id\n  AND EXISTS(WITH RECURSIVE versions(version) AS(SELECT event.version UNION SELECT binding.next_version FROM versions\n   JOIN (SELECT source.company_id,source.target_type,source.target_id,\n source.expected_target_version previous_version,source.expected_target_version+1 next_version,\n command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image\n FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'\n JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id\n AND command.authority_json::jsonb->>'companyId'=source.company_id\n WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND\n ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'\n AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)\n OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'\n AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version AND binding.company_id=bill.company_id\n   AND binding.target_type='supplier_bill_match' AND binding.target_id=bill.id WHERE binding.next_version<=bill.version)\n   SELECT 1 FROM versions WHERE version=bill.version)\n  AND ((bill.status='returned' AND command.record_id=bill.id AND event.action IN ('return','return-ap-draft') AND command.operation='procurement.bill.return') OR (bill.status='posted' AND command.record_id=bill.invoice_id AND event.action='posted' AND command.operation='finance.invoice.post')))\n OR (bill.status='posted' AND bill.invoice_id IS NULL)\n FROM procurement_bill_matches bill CROSS JOIN scope LEFT JOIN orders original ON original.id=bill.order_id WHERE bill.company_id=scope.company_id\n ORDER BY kind,id",
  [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT]: "SELECT 'Supplier invoice match exceptions' label,count(*)::text value FROM procurement_bill_matches latest\n      WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=?\n        AND (\n          (latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n          OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))\n        )\n      GROUP BY 1 ORDER BY 1",
  [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH]: "SELECT substring(latest.invoice_date,1,7) label,count(*)::text value FROM procurement_bill_matches latest\n      WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=?\n        AND (\n          (latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n          OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))\n        )\n      GROUP BY 1 ORDER BY 1",
  [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS]: "SELECT CASE WHEN latest.status='returned' THEN 'Returned for correction' WHEN NOT latest.quantity_matches THEN 'Quantity variance' ELSE 'Subtotal variance' END label,count(*)::text value FROM procurement_bill_matches latest\n      WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=?\n        AND (\n          (latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n          OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))\n        )\n      GROUP BY 1 ORDER BY 1",
  [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH]: "SELECT COALESCE((SELECT n.display_name FROM (SELECT \"id\",\"kind\",\"slug\",\"display_name\",\"parent_id\",\"company_id\",\"branch_id\",\"status\",\"hierarchy_revision\" FROM organization_nodes) n WHERE n.id=latest.branch_id AND n.company_id=latest.company_id),'Company-wide') label,count(*)::text value FROM procurement_bill_matches latest\n      WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=?\n        AND (\n          (latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n          OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))\n        )\n      GROUP BY 1 ORDER BY 1",
  [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE]: "SELECT latest.id,latest.reference,latest.invoice_date,latest.due_date,latest.currency,\n      (latest.subtotal_minor::numeric+latest.tax_minor::numeric)::text total_minor,latest.status,latest.version,\n      p.name supplier_name,o.number order_number,latest.expected_subtotal_minor::text expected_subtotal_minor,\n      latest.subtotal_minor::text subtotal_minor,latest.tax_minor::text tax_minor,latest.quantity_matches\n    FROM procurement_bill_matches latest\n    JOIN (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) p ON p.id=latest.supplier_id AND p.company_id=latest.company_id\n    JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=latest.order_id AND o.company_id=latest.company_id\n    WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=? AND ((latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n      OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id)))\n    ORDER BY latest.invoice_date DESC,latest.id DESC LIMIT ?",
  [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR]: "SELECT latest.id,latest.reference,latest.invoice_date,latest.due_date,latest.currency,\n      (latest.subtotal_minor::numeric+latest.tax_minor::numeric)::text total_minor,latest.status,latest.version,\n      p.name supplier_name,o.number order_number,latest.expected_subtotal_minor::text expected_subtotal_minor,\n      latest.subtotal_minor::text subtotal_minor,latest.tax_minor::text tax_minor,latest.quantity_matches\n    FROM procurement_bill_matches latest\n    JOIN (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) p ON p.id=latest.supplier_id AND p.company_id=latest.company_id\n    JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=latest.order_id AND o.company_id=latest.company_id\n    WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=? AND ((latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n      OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))) AND (latest.invoice_date,latest.id)<(?,?)\n    ORDER BY latest.invoice_date DESC,latest.id DESC LIMIT ?",
  [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY]: "SELECT latest.id,latest.reference,latest.invoice_date,latest.due_date,latest.currency,\n      (latest.subtotal_minor::numeric+latest.tax_minor::numeric)::text total_minor,latest.status,latest.version,\n      p.name supplier_name,o.number order_number,latest.expected_subtotal_minor::text expected_subtotal_minor,\n      latest.subtotal_minor::text subtotal_minor,latest.tax_minor::text tax_minor,latest.quantity_matches\n    FROM procurement_bill_matches latest\n    JOIN (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) p ON p.id=latest.supplier_id AND p.company_id=latest.company_id\n    JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=latest.order_id AND o.company_id=latest.company_id\n    WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=? AND ((latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n      OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))) AND position(lower(?) in lower(latest.reference))>0\n    ORDER BY latest.invoice_date DESC,latest.id DESC LIMIT ?",
  [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR]: "SELECT latest.id,latest.reference,latest.invoice_date,latest.due_date,latest.currency,\n      (latest.subtotal_minor::numeric+latest.tax_minor::numeric)::text total_minor,latest.status,latest.version,\n      p.name supplier_name,o.number order_number,latest.expected_subtotal_minor::text expected_subtotal_minor,\n      latest.subtotal_minor::text subtotal_minor,latest.tax_minor::text tax_minor,latest.quantity_matches\n    FROM procurement_bill_matches latest\n    JOIN (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) p ON p.id=latest.supplier_id AND p.company_id=latest.company_id\n    JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=latest.order_id AND o.company_id=latest.company_id\n    WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=? AND ((latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n      OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))) AND position(lower(?) in lower(latest.reference))>0 AND (latest.invoice_date,latest.id)<(?,?)\n    ORDER BY latest.invoice_date DESC,latest.id DESC LIMIT ?",
  [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD]: "SELECT latest.id,latest.reference,latest.invoice_date,latest.due_date,latest.currency,\n      (latest.subtotal_minor::numeric+latest.tax_minor::numeric)::text total_minor,latest.status,latest.version,\n      p.name supplier_name,o.number order_number,latest.expected_subtotal_minor::text expected_subtotal_minor,\n      latest.subtotal_minor::text subtotal_minor,latest.tax_minor::text tax_minor,latest.quantity_matches\n    FROM procurement_bill_matches latest\n    JOIN (SELECT \"id\",\"company_id\",\"kind\",\"code\",\"name\",\"currency\",\"tax_registration\",\"payment_terms_days\",\"credit_limit_minor\",\"status\",\"version\",\"created_at\",\"updated_at\",\"person_id\",\"notification_email\",\"notification_consent\",\"merged_into_id\",\"merged_at\",\"merged_by\",\"phone\",\"address_json\" FROM finance_parties) p ON p.id=latest.supplier_id AND p.company_id=latest.company_id\n    JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=latest.order_id AND o.company_id=latest.company_id\n    WHERE latest.company_id=? AND (?::text IS NULL OR latest.branch_id=?) AND (?::text IS NULL OR latest.department_id=?) AND latest.invoice_date BETWEEN ? AND ? AND latest.currency=? AND ((latest.status='review' AND (NOT latest.quantity_matches OR latest.subtotal_minor<>latest.expected_subtotal_minor))\n      OR (latest.status='returned' AND NOT EXISTS( SELECT 1 FROM procurement_bill_match_receipts returned_receipt JOIN procurement_bill_match_receipts replacement_receipt ON replacement_receipt.fulfillment_id=returned_receipt.fulfillment_id AND replacement_receipt.active=TRUE WHERE returned_receipt.match_id=latest.id AND replacement_receipt.match_id<>latest.id))) AND latest.id=?\n    ORDER BY latest.invoice_date DESC,latest.id DESC LIMIT ?",
  [PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=bill_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=bill_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=bill_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) bill_scope",
  [PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=bill_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'finance.read')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=bill_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=bill_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) bill_scope",
  [PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=bill_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'finance.write')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=bill_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=bill_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) bill_scope",
  [PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE]: "SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=bill_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'finance.approve')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=bill_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=bill_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) bill_scope",
  [PROCUREMENT_RD_ATTACHMENT_CURRENT_BASE]: "SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))\n AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)\n AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)\n AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)",
  [PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY]: "SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))\n AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)\n AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)\n AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)",
  [PROCUREMENT_RD_ATTACHMENT_CURRENT_HR]: "SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))\n AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)\n AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)\n AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT \"company_id\",\"kind\",\"scope_id\",\"version\",\"position_id\",\"person_id\",\"effective_at\" FROM authority_seats) s JOIN (SELECT \"id\", \"user_id\", \"company_id\", \"legal_name\", \"preferred_name\", \"email\", \"phone\", \"country_code\", \"status\", \"version\", \"created_by\", \"created_at\", \"updated_at\", \"merged_into_id\", \"work_email\", \"work_phone\" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT \"id\", \"person_id\", \"company_id\", \"branch_id\", \"department_id\", \"worker_type\", \"employment_type\", \"status\", \"start_date\", \"end_date\", \"manager_person_id\", \"job_title\", \"currency\", \"version\", \"created_by\", \"created_at\", \"updated_at\", \"pay_group_id\", \"level_id\", \"position_id\", \"self_service_top_level\" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))",
  [PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY_HR]: "SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))\n AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)\n AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)\n AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM (SELECT \"company_id\",\"kind\",\"scope_id\",\"version\",\"position_id\",\"person_id\",\"effective_at\" FROM authority_seats) s JOIN (SELECT \"id\", \"user_id\", \"company_id\", \"legal_name\", \"preferred_name\", \"email\", \"phone\", \"country_code\", \"status\", \"version\", \"created_by\", \"created_at\", \"updated_at\", \"merged_into_id\", \"work_email\", \"work_phone\" FROM hr_people) p ON p.id=s.person_id AND p.company_id=s.company_id AND p.status='active' AND p.merged_into_id IS NULL JOIN (SELECT \"id\", \"person_id\", \"company_id\", \"branch_id\", \"department_id\", \"worker_type\", \"employment_type\", \"status\", \"start_date\", \"end_date\", \"manager_person_id\", \"job_title\", \"currency\", \"version\", \"created_by\", \"created_at\", \"updated_at\", \"pay_group_id\", \"level_id\", \"position_id\", \"self_service_top_level\" FROM hr_engagements) e ON e.person_id=p.id AND e.company_id=p.company_id AND e.status='active' WHERE s.company_id=? AND s.kind='hr' AND s.scope_id=? AND s.version=? AND s.effective_at<=floor(extract(epoch FROM clock_timestamp())*1000)::bigint AND iam_same_person(p.user_id,?,s.company_id))",
};
const stubFetch = (payload: unknown, status = 200) => {
  const fetchMock = vi.fn(async () => ({
    status,
    body: { cancel: vi.fn(async () => undefined) },
    json: async () => payload,
  }));
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
};

beforeEach(() => {
  process.env[envKey] = JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:44997',
    timeoutMs: 1000,
    holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
  });
});
afterEach(() => {
  if (original === undefined) delete process.env[envKey];
  else process.env[envKey] = original;
  vi.unstubAllGlobals();
});

const fakeDb = (rows: Record<string, unknown>[] = [{ id: 'row-1' }]) => {
  const bound: unknown[][] = [];
  const prepared: string[] = [];
  let batched: { sql: string; values: unknown[] }[] = [];
  const db = {
    prepare(sql: string) {
      prepared.push(sql);
      return {
        bind(...values: unknown[]) { bound.push(values); return this; },
      };
    },
    async batch(statements: { __sql?: string; __values?: unknown[] }[]) {
      batched = statements.map((s) => ({ sql: s.__sql ?? prepared[0] ?? '', values: s.__values ?? bound[0] ?? [] }));
      return [{ results: rows, success: true, meta: { changes: 0, duration: 0 } }];
    },
    async exec() { return { count: 0, duration: 0 }; },
  };
  return { db, bound, prepared, get batched() { return batched; } };
};

describe('native Procurement caller-unit read plan', () => {
  it('exposes allow-listed PROCUREMENT_RD_* kinds with no SQL on the wire', () => {
    expect(PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE).toBe('procurement_rd_invoice_match_finance');
    expect(PROCUREMENT_RD_REQUEST_QUOTATION).toBe('procurement_rd_request_quotation');
    expect(PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH).toBe('procurement_rd_operational_attachment_bill_match');
    expect(PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL).toBe('procurement_rd_document_posting_matched_bill');
    expect(PROCUREMENT_RD_BILL_MATCH_RECEIPTS).toBe('procurement_rd_bill_match_receipts');
    expect(PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT).toBe('procurement_rd_active_quotation_count');
    expect(PROCUREMENT_RD_REQUEST_ALLOCATIONS).toBe('procurement_rd_request_allocations');
    expect(PROCUREMENT_RD_REQUEST_ORDER_LINK).toBe('procurement_rd_request_order_link');
    expect(PROCUREMENT_RD_BILL_MATCH_VARIANCE).toBe('procurement_rd_bill_match_variance');
    expect(PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY).toBe('procurement_rd_bill_match_receipt_history');
    expect(PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED).toBe('procurement_rd_invoice_policy_matching_required');
    expect(PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS).toBe('procurement_rd_record_bill_match_exists');
    expect(PROCUREMENT_RD_RECORD_RFQ_EXISTS).toBe('procurement_rd_record_rfq_exists');
    expect(PROCUREMENT_RD_BILL_MATCH_EVENTS).toBe('procurement_rd_bill_match_events');
    expect(PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE).toBe('procurement_rd_bill_match_lines_for_invoice');
    expect(PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE).toBe('procurement_rd_posted_bill_match_for_invoice');
    expect(PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION).toBe('procurement_rd_employee_request_ordered_quotation');
    expect(PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION).toBe('procurement_rd_handoff_approved_quotation');
    expect(PROCUREMENT_RD_PROGRESS_REQUEST_RFQS).toBe('procurement_rd_progress_request_rfqs');
    expect(PROCUREMENT_RD_RFQ_BY_ORDER).toBe('procurement_rd_rfq_by_order');
    expect(PROCUREMENT_RD_BILL_BY_INVOICE).toBe('procurement_rd_bill_by_invoice');
    expect(PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT).toBe('procurement_rd_latest_bill_by_fulfillment');
    expect(PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER).toBe('procurement_rd_promise_history_by_order');
    expect(PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER).toBe('procurement_rd_promise_schedule_by_order');
    expect(PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER).toBe('procurement_rd_open_promise_lines_by_order');
    expect(PROCUREMENT_RD_RFQ_OFFER_LINES).toBe('procurement_rd_rfq_offer_lines');
    expect(PROCUREMENT_RD_RFQ_SCOPED_DETAIL).toBe('procurement_rd_rfq_scoped_detail');
    expect(PROCUREMENT_RD_RFQ_SCOPED_LIST).toBe('procurement_rd_rfq_scoped_list');
    expect(PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE).toBe('procurement_rd_attachment_rfq_source_image');
    expect(PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE).toBe('procurement_rd_attachment_bill_source_image');
    expect(PROCUREMENT_RD_RFQ_DETAIL_LINES).toBe('procurement_rd_rfq_detail_lines');
    expect(PROCUREMENT_RD_RFQ_DETAIL_EVENTS).toBe('procurement_rd_rfq_detail_events');
    expect(PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR).toBe('procurement_rd_attachment_policy_rfq_descriptor');
    expect(PROCUREMENT_RD_RECORD_RFQ_SCOPED).toBe('procurement_rd_record_rfq_scoped');
    expect(PROCUREMENT_RD_RECORD_RFQ_DENIED).toBe('procurement_rd_record_rfq_denied');
    expect(PROCUREMENT_RD_RECORD_BILL_SCOPED).toBe('procurement_rd_record_bill_scoped');
    expect(PROCUREMENT_RD_RECORD_BILL_DENIED).toBe('procurement_rd_record_bill_denied');
    expect(PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_READ).toBe('procurement_rd_purchase_scope_commerce_read');
    expect(PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_PURCHASE).toBe('procurement_rd_purchase_scope_commerce_purchase');
    expect(PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_APPROVE).toBe('procurement_rd_purchase_scope_commerce_approve');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DISABLED).toBe('procurement_rd_calendar_supplier_promises_disabled');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DENIED).toBe('procurement_rd_calendar_supplier_promises_denied');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_SHADOW).toBe('procurement_rd_calendar_supplier_promises_shadow');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_ENFORCED).toBe('procurement_rd_calendar_supplier_promises_enforced');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DISABLED).toBe('procurement_rd_calendar_supplier_bills_disabled');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DENIED).toBe('procurement_rd_calendar_supplier_bills_denied');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_SHADOW).toBe('procurement_rd_calendar_supplier_bills_shadow');
    expect(PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_ENFORCED).toBe('procurement_rd_calendar_supplier_bills_enforced');
    expect(PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DISABLED).toBe('procurement_rd_calendar_procurement_rfqs_disabled');
    expect(PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DENIED).toBe('procurement_rd_calendar_procurement_rfqs_denied');
    expect(PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_SHADOW).toBe('procurement_rd_calendar_procurement_rfqs_shadow');
    expect(PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_ENFORCED).toBe('procurement_rd_calendar_procurement_rfqs_enforced');
    expect(PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS).toBe('procurement_rd_supply_package_obligations');
    expect(PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT).toBe('procurement_rd_exec_metric_invoice_match_exceptions_default');
    expect(PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH).toBe('procurement_rd_exec_metric_invoice_match_exceptions_month');
    expect(PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS).toBe('procurement_rd_exec_metric_invoice_match_exceptions_status');
    expect(PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH).toBe('procurement_rd_exec_metric_invoice_match_exceptions_branch');
    expect(PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE).toBe('procurement_rd_exec_evidence_supplier_bill_base');
    expect(PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR).toBe('procurement_rd_exec_evidence_supplier_bill_cursor');
    expect(PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY).toBe('procurement_rd_exec_evidence_supplier_bill_query');
    expect(PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR).toBe('procurement_rd_exec_evidence_supplier_bill_query_cursor');
    expect(PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD).toBe('procurement_rd_exec_evidence_supplier_bill_record');
    expect(PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ).toBe('procurement_rd_bill_scope_commerce_read');
    expect(PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ).toBe('procurement_rd_bill_scope_finance_read');
    expect(PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE).toBe('procurement_rd_bill_scope_finance_write');
    expect(PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE).toBe('procurement_rd_bill_scope_finance_approve');
    expect(PROCUREMENT_RD_ATTACHMENT_CURRENT_BASE).toBe('procurement_rd_attachment_current_base');
    expect(PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY).toBe('procurement_rd_attachment_current_authority');
    expect(PROCUREMENT_RD_ATTACHMENT_CURRENT_HR).toBe('procurement_rd_attachment_current_hr');
    expect(PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY_HR).toBe('procurement_rd_attachment_current_authority_hr');
    expect(PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ).toBe('procurement_write_attachment_version_rfq');
    expect(PROCUREMENT_WRITE_ATTACHMENT_VERSION_BILL).toBe('procurement_write_attachment_version_bill');
    for (const kind of [PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE, PROCUREMENT_RD_REQUEST_QUOTATION, PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH, PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL, PROCUREMENT_RD_BILL_MATCH_RECEIPTS, PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT, PROCUREMENT_RD_REQUEST_ALLOCATIONS, PROCUREMENT_RD_REQUEST_ORDER_LINK, PROCUREMENT_RD_BILL_MATCH_VARIANCE, PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY, PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED, PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS, PROCUREMENT_RD_RECORD_RFQ_EXISTS, PROCUREMENT_RD_BILL_MATCH_EVENTS, PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE, PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE, PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION, PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION, PROCUREMENT_RD_PROGRESS_REQUEST_RFQS, PROCUREMENT_RD_RFQ_BY_ORDER, PROCUREMENT_RD_BILL_BY_INVOICE, PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT, PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER, PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER, PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER, PROCUREMENT_RD_RFQ_OFFER_LINES, PROCUREMENT_RD_RFQ_SCOPED_DETAIL, PROCUREMENT_RD_RFQ_SCOPED_LIST, PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE, PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE, PROCUREMENT_RD_RFQ_DETAIL_LINES, PROCUREMENT_RD_RFQ_DETAIL_EVENTS, PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR]) {
      expect(kind).not.toMatch(/SELECT|INSERT|UPDATE|DELETE/);
    }
  });

  it('plans the invoice-match read in Rust and runs it on the caller unit', async () => {
    const fetchMock = stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE], values: ['inv-1', 'company'] }] } });
    const { db } = fakeDb([{ id: 'bill-1', reference: 'INV-1' }]);
    const row = await nativeProcurementReadFirst<{ id: string; reference: string }>(
      PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE, ['inv-1', 'company'], db as never,
    );
    expect(row).toEqual({ id: 'bill-1', reference: 'INV-1' });
    const [url, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    expect(String(url)).toContain('/api/v1/holdings/acme/procurement/command-plan');
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_invoice_match_finance');
    expect(body.values).toEqual(['inv-1', 'company']);
    expect(JSON.stringify(body)).not.toContain('SELECT');
  });

  it('switched finance entrypoint adapter carries no SQL and returns the planned row', async () => {
    stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE], values: ['inv-1', 'company'] }] } });
    const { db, prepared, bound } = fakeDb([{ id: 'bill-1', reference: 'INV-1' }]);
    const row = await procurementInvoiceMatchForFinance(db as never, 'inv-1', 'company');
    expect(row).toEqual({ id: 'bill-1', reference: 'INV-1' });
    expect(prepared).toEqual([planned[PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE]]);
    expect(bound).toEqual([['inv-1', 'company']]);
  });

  it('switched people-app entrypoint adapter carries no SQL and returns the planned row', async () => {
    stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_REQUEST_QUOTATION], values: ['req-1', 'company'] }] } });
    const { db, prepared, bound } = fakeDb([{ id: 'rfq-1' }]);
    const row = await requestQuotation(db as never, 'req-1', 'company');
    expect(row).toEqual({ id: 'rfq-1' });
    expect(prepared).toEqual([planned[PROCUREMENT_RD_REQUEST_QUOTATION]]);
    expect(bound).toEqual([['req-1', 'company']]);
  });

  it('switched attachments-operational facts adapter carries no SQL and returns the planned row', async () => {
    const row = { company_id: 'company', branch_id: null, department_id: null, version: 3 };
    stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH], values: ['bill-1', 'company'] }] } });
    const { db, prepared, bound } = fakeDb([row]);
    const facts = OperationalAttachmentProcurementFacts(db as never);
    const result = await facts.readProcurementBillMatches1({ targetId: 'bill-1', companyId: 'company' });
    expect(result).toEqual(row);
    expect(prepared).toEqual([planned[PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH]]);
    expect(bound).toEqual([['bill-1', 'company']]);
  });

  it('switched document-posting-preview facts adapter carries no SQL and returns the planned lines', async () => {
    const bill = {
      expected_subtotal_minor: 1000, subtotal_minor: 1000, tax_minor: 70,
      clearing_account_id: 'clearing', variance_account_id: 'variance',
      tax_account_id: 'tax', payable_account_id: 'payable',
    };
    stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL], values: ['bill-1', 'company'] }] } });
    const { db, prepared, bound } = fakeDb([bill]);
    const lines = await documentPostingPreviewFacts(db as never).matchedInvoiceLines('company', 'bill-1');
    expect(lines).toEqual([
      { id: 'clearing', debit: 1000, credit: 0 },
      { id: 'tax', debit: 70, credit: 0 },
      { id: 'payable', debit: 0, credit: 1070 },
    ]);
    expect(prepared).toEqual([planned[PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL]]);
    expect(bound).toEqual([['bill-1', 'company']]);
  });

  it('plans the bill-match receipts read and retires the supplier-bills SELECT', async () => {
    const sql = planned[PROCUREMENT_RD_BILL_MATCH_RECEIPTS];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['bill-1'] }] } });
    const { db, prepared, bound } = fakeDb([{ id: 'receipt-1', match_id: 'bill-1' }]);
    const rows = await nativeProcurementReadAll<Record<string, unknown>>(
      PROCUREMENT_RD_BILL_MATCH_RECEIPTS, ['bill-1'], db as never,
    );
    expect(rows.results).toEqual([{ id: 'receipt-1', match_id: 'bill-1' }]);
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['bill-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_bill_match_receipts');
    expect(body.values).toEqual(['bill-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT * FROM procurement_bill_match_receipts WHERE match_id=? ORDER BY id');
    expect(source).toContain('PROCUREMENT_RD_BILL_MATCH_RECEIPTS');
  });

  it('plans the active-quotation-count read and retires both TypeScript literals', async () => {
    const sql = planned[PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['req-1'] }] } });
    const { db, prepared, bound } = fakeDb([{ n: 2 }]);
    const facts = EmployeeRequestsProcurementOwnedFacts(db as never);
    expect(await facts.readActOnEmployeeRequestQuotationCount('req-1')).toBe(2);
    expect(await facts.readPrepareRequestOrderHandoffActiveQuotationCount('req-1')).toBe(2);
    expect(prepared).toEqual([sql, sql]);
    expect(bound).toEqual([['req-1'], ['req-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_active_quotation_count');
    expect(body.values).toEqual(['req-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/records-employee-requests-owned-facts.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain("SELECT count(*) n FROM procurement_rfqs WHERE request_id=? AND status<>'cancelled'");
    expect(source).toContain('PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT');
  });

  it('plans the request-allocation read and retires all three TypeScript literals', async () => {
    const sql = planned[PROCUREMENT_RD_REQUEST_ALLOCATIONS];
    const allocation = { ordinal: 1, allocated_milli: 5000 };
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['req-1'] }] } });
    const { db, prepared, bound } = fakeDb([allocation]);
    const facts = EmployeeRequestsProcurementOwnedFacts(db as never);
    expect((await facts.readActOnEmployeeRequestAllocations('req-1')).results).toEqual([allocation]);
    expect((await facts.readRequestQuotationSourceAllocated('req-1')).results).toEqual([allocation]);
    expect(prepared).toEqual([sql, sql]);
    expect(bound).toEqual([['req-1'], ['req-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_request_allocations');
    expect(body.values).toEqual(['req-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const literal = "SELECT l.request_item_ordinal ordinal,COALESCE(sum(l.request_quantity_milli),0) allocated_milli FROM procurement_rfq_lines l JOIN procurement_rfqs r ON r.id=l.rfq_id WHERE r.request_id=? AND r.status<>'cancelled' GROUP BY l.request_item_ordinal";
    for (const rel of [
      '../../../modules/procurement/server/src/adapters/records-employee-requests-owned-facts.ts',
      '../../../modules/procurement/server/src/adapters/purchase-request-progress.ts',
    ]) {
      const source = readFileSync(new URL(rel, import.meta.url), 'utf8');
      expect(source).not.toContain(literal);
      expect(source).toContain('PROCUREMENT_RD_REQUEST_ALLOCATIONS');
    }
  });

  it('plans the request-order link read and retires both TypeScript literals', async () => {
    const sql = planned[PROCUREMENT_RD_REQUEST_ORDER_LINK];
    const link = { request_id: 'req-1' };
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['req-1', 'order-1'] }] } });
    const { db, prepared, bound } = fakeDb([link]);
    const facts = EmployeeRequestsProcurementOwnedFacts(db as never);
    expect(await facts.readActOnEmployeeRequestLinked('req-1', 'order-1')).toEqual(link);
    expect(await facts.readPrepareRequestOrderHandoffExistingLink('req-1', 'order-1')).toEqual(link);
    expect(prepared).toEqual([sql, sql]);
    expect(bound).toEqual([['req-1', 'order-1'], ['req-1', 'order-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_request_order_link');
    expect(body.values).toEqual(['req-1', 'order-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/records-employee-requests-owned-facts.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT 1 ok FROM procurement_request_orders WHERE request_id=? AND order_id=?');
    expect(source).not.toContain('SELECT request_id FROM procurement_request_orders WHERE request_id=? AND order_id=?');
    expect(source).toContain('PROCUREMENT_RD_REQUEST_ORDER_LINK');
  });

  it('plans the bill-match variance read and retires the supplier-bills SELECT', async () => {
    const sql = planned[PROCUREMENT_RD_BILL_MATCH_VARIANCE];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['bill-1'] }] } });
    const { db, prepared, bound } = fakeDb([{ id: 'line-1' }]);
    const row = await nativeProcurementReadFirst<{ id: string }>(
      PROCUREMENT_RD_BILL_MATCH_VARIANCE, ['bill-1'], db as never,
    );
    expect(row).toEqual({ id: 'line-1' });
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['bill-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_bill_match_variance');
    expect(body.values).toEqual(['bill-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT id FROM procurement_bill_match_lines WHERE match_id=? AND subtotal_minor<>expected_subtotal_minor LIMIT 1');
    expect(source).toContain('PROCUREMENT_RD_BILL_MATCH_VARIANCE');
  });

  it('plans the bill-match receipt-history read and retires the supplier-bills SELECT', async () => {
    const sql = planned[PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['fulfillment-1'] }] } });
    const { db, prepared, bound } = fakeDb([{ id: 'bill-1' }]);
    const row = await nativeProcurementReadFirst<{ id: string }>(
      PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY, ['fulfillment-1'], db as never,
    );
    expect(row).toEqual({ id: 'bill-1' });
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['fulfillment-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_bill_match_receipt_history');
    expect(body.values).toEqual(['fulfillment-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT br.match_id id FROM procurement_bill_match_receipts br WHERE br.fulfillment_id=? LIMIT 1');
    expect(source).toContain('PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY');
  });

  it('plans the invoice-policy matching-required read and retires the supplier-bills SELECT', async () => {
    const sql = planned[PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['company'] }] } });
    const { db, prepared, bound } = fakeDb([{ '1': 1 }]);
    const row = await nativeProcurementReadFirst<{ 1: number }>(
      PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED, ['company'], db as never,
    );
    expect(row).toEqual({ '1': 1 });
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['company']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_invoice_policy_matching_required');
    expect(body.values).toEqual(['company']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain("SELECT 1 FROM procurement_invoice_policies WHERE company_id=? AND matching_mode='required'");
    expect(source).toContain('PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED');
  });

  it('plans both record-purchases existence reads and retires the TypeScript literals', async () => {
    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/record-purchases.ts', import.meta.url),
      'utf8',
    );

    // The two fixed existence literals are retired from the owner adapter.
    expect(source).not.toContain('SELECT 1 FROM procurement_bill_matches WHERE id=?');
    expect(source).not.toContain('SELECT 1 FROM procurement_rfqs WHERE id=?');
    expect(source).toContain('PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS');
    expect(source).toContain('PROCUREMENT_RD_RECORD_RFQ_EXISTS');

    // The scoped workspace authorization query is planned in Rust by the four
    // fixed record-scope kinds; the owner adapter no longer executes TS SQL.
    expect(source).not.toContain('sourceScopeExists(bill,scope.where)');
    expect(source).toContain('PROCUREMENT_RD_RECORD_RFQ_SCOPED');
    expect(source).toContain('PROCUREMENT_RD_RECORD_RFQ_DENIED');
    expect(source).toContain('PROCUREMENT_RD_RECORD_BILL_SCOPED');
    expect(source).toContain('PROCUREMENT_RD_RECORD_BILL_DENIED');
    const r25 = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/read-tail-r25.ts', import.meta.url),
      'utf8',
    );
    expect(r25).toContain('SELECT 1 FROM ${bill ? "procurement_bill_matches" : "procurement_rfqs"} r WHERE r.id=? AND ${where}');

    // Both kinds plan in Rust and execute on the caller's open unit with the
    // same single `[id]` bind; no SQL crosses the wire.
    for (const [kind, sql] of [
      [PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS, planned[PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS]],
      [PROCUREMENT_RD_RECORD_RFQ_EXISTS, planned[PROCUREMENT_RD_RECORD_RFQ_EXISTS]],
    ] as const) {
      const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['rec-1'] }] } });
      const { db, prepared, bound } = fakeDb([{ '1': 1 }]);
      const row = await nativeProcurementReadFirst<{ 1: number }>(kind, ['rec-1'], db as never);
      expect(row).toEqual({ '1': 1 });
      expect(prepared).toEqual([sql]);
      expect(bound).toEqual([['rec-1']]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual(['rec-1']);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans the record-scope and purchase-scope reads and retires both TS probes', async () => {
    const purchases = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/purchases.ts', import.meta.url),
      'utf8',
    );
    expect(purchases).not.toContain('assignmentScopeProbe("procurement_scope",permission)');
    expect(purchases).toContain('PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_READ');
    expect(purchases).toContain('PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_PURCHASE');
    expect(purchases).toContain('PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_APPROVE');

    const scopedBinds = ['rec-1', 'co', 'br', 'br', 'dp', 'dp', 'as-1', 'us-1', 'role'];
    const probeBinds = ['as-1', 'us-1', 'role', 'co', 'br', 'dp'];
    for (const [kind, values] of [
      [PROCUREMENT_RD_RECORD_RFQ_SCOPED, scopedBinds],
      [PROCUREMENT_RD_RECORD_RFQ_DENIED, ['rec-1']],
      [PROCUREMENT_RD_RECORD_BILL_SCOPED, scopedBinds],
      [PROCUREMENT_RD_RECORD_BILL_DENIED, ['rec-1']],
      [PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_READ, probeBinds],
      [PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_PURCHASE, probeBinds],
      [PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_APPROVE, probeBinds],
    ] as const) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values: [...values] }] } });
      const { db, prepared, bound } = fakeDb([{ allowed: true }]);
      const row = await nativeProcurementReadFirst<{ allowed: boolean }>(kind, [...values], db as never);
      expect(row).toEqual({ allowed: true });
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans the bill-match events read and retires the supplier-bills detail SELECT', async () => {
    const sql = planned[PROCUREMENT_RD_BILL_MATCH_EVENTS];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['bill-1'] }] } });
    const { db, prepared, bound } = fakeDb([{ id: 'event-1', version: 1 }]);
    const result = await nativeProcurementReadAll<Record<string, unknown>>(
      PROCUREMENT_RD_BILL_MATCH_EVENTS, ['bill-1'], db as never,
    );
    expect(result.results).toEqual([{ id: 'event-1', version: 1 }]);
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['bill-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_bill_match_events');
    expect(body.values).toEqual(['bill-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT * FROM procurement_bill_match_events WHERE match_id=? ORDER BY version DESC');
    expect(source).toContain('PROCUREMENT_RD_BILL_MATCH_EVENTS');
  });

  it('plans both commerce-facts bill-match reads and retires the TypeScript literals', async () => {
    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/commerce-facts.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT l.subtotal_minor,l.tax_minor FROM procurement_bill_match_lines');
    expect(source).not.toContain("SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='posted'");
    expect(source).toContain('PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE');
    expect(source).toContain('PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE');

    for (const [kind, values, rows] of [
      [PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE, ['inv-1', 'line-1'], [{ subtotal_minor: 1000, tax_minor: 70 }]],
      [PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE, ['inv-1', 'company'], [{ id: 'bill-1' }]],
    ] as const) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const { db, prepared, bound } = fakeDb([...rows]);
      const facts = CommerceProcurementFacts(db as never);
      const row = kind === PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE
        ? await facts.readProcurementBillMatchLines1({ invoice_id: 'inv-1', id: 'line-1' })
        : await facts.readProcurementBillMatches1({ invoice_id: 'inv-1', companyId: 'company' });
      expect(row).toEqual(rows[0]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans both employee-request quotation lookups and retires the TypeScript literals', async () => {
    const ordered = { id: 'rfq-1', order_id: 'order-1' };
    const orderedMock = stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION], values: ['req-1', 'order-1'] }] } });
    const orderedDb = fakeDb([ordered]);
    const facts = EmployeeRequestsProcurementOwnedFacts(orderedDb.db as never);
    expect(await facts.readActOnEmployeeRequestQuotation('req-1', 'order-1')).toEqual(ordered);
    expect(orderedDb.prepared).toEqual([planned[PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION]]);
    expect(orderedDb.bound).toEqual([['req-1', 'order-1']]);
    const [, orderedInit] = orderedMock.mock.calls[0] as unknown as [URL, RequestInit];
    const orderedBody = JSON.parse(orderedInit.body as string) as { kind: string; values: unknown[] };
    expect(orderedBody.kind).toBe('procurement_rd_employee_request_ordered_quotation');
    expect(orderedBody.values).toEqual(['req-1', 'order-1']);
    expect(JSON.stringify(orderedBody)).not.toContain('SELECT');

    const approved = { id: 'rfq-2' };
    const approvedMock = stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION], values: ['req-1', 'rfq-2'] }] } });
    const approvedDb = fakeDb([approved]);
    const handoffFacts = EmployeeRequestsProcurementOwnedFacts(approvedDb.db as never);
    expect(await handoffFacts.readPrepareRequestOrderHandoffQuotation('req-1', 'rfq-2')).toEqual(approved);
    expect(approvedDb.prepared).toEqual([planned[PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION]]);
    expect(approvedDb.bound).toEqual([['req-1', 'rfq-2']]);
    const [, approvedInit] = approvedMock.mock.calls[0] as unknown as [URL, RequestInit];
    const approvedBody = JSON.parse(approvedInit.body as string) as { kind: string; values: unknown[] };
    expect(approvedBody.kind).toBe('procurement_rd_handoff_approved_quotation');
    expect(approvedBody.values).toEqual(['req-1', 'rfq-2']);
    expect(JSON.stringify(approvedBody)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/records-employee-requests-owned-facts.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain("SELECT id,order_id FROM procurement_rfqs WHERE request_id=? AND order_id=? AND status='ordered'");
    expect(source).not.toContain("SELECT id FROM procurement_rfqs WHERE request_id=? AND id=? AND status='approved'");
    expect(source).toContain('PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION');
    expect(source).toContain('PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION');
  });

  it('plans the four owner-local read-tail kinds and retires their TypeScript literals', async () => {
    const cases = [
      [PROCUREMENT_RD_PROGRESS_REQUEST_RFQS, ['req-1', 'company'], [{ id: 'rfq-1', status: 'ordered', order_id: 'order-1' }]],
      [PROCUREMENT_RD_RFQ_BY_ORDER, ['order-1', 'company'], [{ id: 'rfq-1' }]],
      [PROCUREMENT_RD_BILL_BY_INVOICE, ['inv-1', 'company'], [{ id: 'bill-1' }]],
      [PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT, ['fulfillment-1'], [{ id: 'bill-1', status: 'posted' }]],
    ] as const;
    for (const [kind, values, rows] of cases) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const { db, prepared, bound } = fakeDb([...rows]);
      const result = await nativeProcurementReadAll<Record<string, unknown>>(kind, values, db as never);
      expect(result.results).toEqual([...rows]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }

    const progress = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/purchase-request-progress.ts', import.meta.url),
      'utf8',
    );
    expect(progress).not.toContain("SELECT id,status,order_id FROM procurement_rfqs WHERE request_id=? AND company_id=? AND status<>'cancelled' ORDER BY updated_at DESC,id DESC");
    expect(progress).toContain('PROCUREMENT_RD_PROGRESS_REQUEST_RFQS');

    const rfqs = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/rfqs.ts', import.meta.url),
      'utf8',
    );
    expect(rfqs).not.toContain('SELECT id FROM procurement_rfqs WHERE order_id=? AND company_id=?');
    expect(rfqs).toContain('PROCUREMENT_RD_RFQ_BY_ORDER');

    const bills = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(bills).not.toContain('SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=?');
    expect(bills).not.toContain("SELECT id,status FROM procurement_bill_matches WHERE fulfillment_id=? ORDER BY (status<>'returned') DESC,created_at DESC,id DESC LIMIT 1");
    expect(bills).toContain('PROCUREMENT_RD_BILL_BY_INVOICE');
    expect(bills).toContain('PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT');
  });

  it('plans the three supplier-promise detail reads and retires their TypeScript literals', async () => {
    const cases = [
      [PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER, ['order-1'], [{ id: 'promise-1' }]],
      [PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER, ['order-1'], [{ id: 'line-1' }]],
      [PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER, ['order-1'], [{ id: 'open-1' }]],
    ] as const;
    for (const [kind, values, rows] of cases) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const { db, prepared, bound } = fakeDb([...rows]);
      const result = await nativeProcurementReadAll<Record<string, unknown>>(kind, values, db as never);
      expect(result.results).toEqual([...rows]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }

    const promises = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-promises.ts', import.meta.url),
      'utf8',
    );
    expect(promises).not.toContain('SELECT * FROM procurement_delivery_promises WHERE order_id=? ORDER BY order_version DESC');
    expect(promises).not.toContain('SELECT l.* FROM procurement_delivery_promise_lines l JOIN procurement_delivery_promises h ON h.id=l.promise_id WHERE h.order_id=? ORDER BY h.order_version DESC,l.promised_date,l.ordinal');
    expect(promises).not.toContain('SELECT p.* FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id WHERE h.order_id=? ORDER BY p.promised_date,p.ordinal');
    expect(promises).toContain('PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER');
    expect(promises).toContain('PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER');
    expect(promises).toContain('PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER');
  });

  it('plans the rfq offer-lines read and retires the rfqs detail TypeScript literal', async () => {
    const sql = planned[PROCUREMENT_RD_RFQ_OFFER_LINES];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['rfq-1'] }] } });
    const rows = [{ id: 'line-1', rfq_id: 'rfq-1' }];
    const { db, prepared, bound } = fakeDb([...rows]);
    const result = await nativeProcurementReadAll<Record<string, unknown>>(
      PROCUREMENT_RD_RFQ_OFFER_LINES, ['rfq-1'], db as never,
    );
    expect(result.results).toEqual(rows);
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['rfq-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_rfq_offer_lines');
    expect(body.values).toEqual(['rfq-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/rfqs.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('SELECT l.* FROM procurement_rfq_offer_lines l JOIN procurement_rfq_offers o ON o.id=l.offer_id WHERE o.rfq_id=?');
    expect(source).toContain('PROCUREMENT_RD_RFQ_OFFER_LINES');
  });

  it('plans the RFQ scoped master reads and retires the r34 rfqScopedRead literal', async () => {
    const cases = [
      [PROCUREMENT_RD_RFQ_SCOPED_DETAIL, ['rfq-1', 'company', 'branch', 'branch', 'dept', 'dept'], [{ id: 'rfq-1' }]],
      [PROCUREMENT_RD_RFQ_SCOPED_LIST, ['company', 'branch', 'branch', 'dept', 'dept'], [{ id: 'rfq-1' }, { id: 'rfq-2' }]],
    ] as const;
    for (const [kind, values, rows] of cases) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const { db, prepared, bound } = fakeDb([...rows]);
      const result = await nativeProcurementReadAll<Record<string, unknown>>(kind, values, db as never);
      expect(result.results).toEqual([...rows]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }

    const rfqs = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/rfqs.ts', import.meta.url),
      'utf8',
    );
    expect(rfqs).not.toContain('rfqScopedRead');
    expect(rfqs).toContain('PROCUREMENT_RD_RFQ_SCOPED_DETAIL');
    expect(rfqs).toContain('PROCUREMENT_RD_RFQ_SCOPED_LIST');
    const r34 = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/read-tail-r34.ts', import.meta.url),
      'utf8',
    );
    expect(r34).not.toContain('rfqScopedRead');
  });

  it('plans the RFQ attachment source image and retires the r45/r55 RFQ renderers', async () => {
    const sql = planned[PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE];
    const fetchMock = stubFetch({ data: { statements: [{ sql, values: ['rfq-1', 'company'] }] } });
    const row = { image: '{"record":{}}', warehouse_id: 'wh-1', product_ids: ['p-1'], supplier_ids: ['s-1'], order_id: null, invoice_id: null, receipt_ids: [] };
    const { db, prepared, bound } = fakeDb([row]);
    const result = await nativeProcurementReadFirst<Record<string, unknown>>(
      PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE, ['rfq-1', 'company'], db as never,
    );
    expect(result).toEqual(row);
    expect(prepared).toEqual([sql]);
    expect(bound).toEqual([['rfq-1', 'company']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('procurement_rd_attachment_rfq_source_image');
    expect(body.values).toEqual(['rfq-1', 'company']);
    expect(JSON.stringify(body)).not.toContain('SELECT');

    const source = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/attachment-read-sources.ts', import.meta.url),
      'utf8',
    );
    expect(source).not.toContain('arraySelectBy');
    expect(source).not.toContain('read-tail-r55');
    expect(source).not.toContain('procurementCommandSourceImage');
    expect(source).not.toContain('ARRAY(SELECT product_id FROM procurement_rfq_lines');
    expect(source).toContain('PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE');
    expect(() => readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/read-tail-r55.ts', import.meta.url),
      'utf8',
    )).toThrow();
  });

  it('plans the r46 attachment, RFQ detail and policy descriptor reads', async () => {
    const cases = [
      [PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE, ['bill-1', 'company'], [{ image: '{}', supplier_ids: ['supplier-1'] }]],
      [PROCUREMENT_RD_RFQ_DETAIL_LINES, ['rfq-1'], [{ id: 'line-1' }]],
      [PROCUREMENT_RD_RFQ_DETAIL_EVENTS, ['rfq-1'], [{ id: 'event-1' }]],
      [PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR, ['rfq-1', 'company'], [{ version: 3 }]],
    ] as const;
    for (const [kind, values, rows] of cases) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const { db, prepared, bound } = fakeDb([...rows]);
      const result = await nativeProcurementReadAll<Record<string, unknown>>(kind, values, db as never);
      expect(result.results).toEqual([...rows]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }

    const attachments = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/attachment-read-sources.ts', import.meta.url),
      'utf8',
    );
    expect(attachments).toContain('PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE');
    expect(attachments).not.toContain('procurementAttachmentReadOuterFrame');
    const rfqs = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/rfqs.ts', import.meta.url),
      'utf8',
    );
    expect(rfqs).toContain('PROCUREMENT_RD_RFQ_DETAIL_LINES');
    expect(rfqs).toContain('PROCUREMENT_RD_RFQ_DETAIL_EVENTS');
    expect(rfqs).not.toContain("orderedRead('*','procurement_rfq_lines'");
    expect(rfqs).not.toContain("orderedRead('*','procurement_rfq_events'");
    const policy = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/attachments-policy-facts.ts', import.meta.url),
      'utf8',
    );
    expect(policy).toContain('PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR');
    expect(policy).not.toContain('pointRead(');
  });

  it('plans the fixed RFQ master, supplier-bill and request-progress reads', async () => {
    const cases = [
      [PROCUREMENT_RD_RFQ_OFFERS, ['rfq-1']],
      [PROCUREMENT_RD_RFQ_ACTIVE_PRODUCTS, ['company']],
      [PROCUREMENT_RD_RFQ_ACTIVE_WAREHOUSES, ['company', 'branch', 'branch']],
      [PROCUREMENT_RD_RFQ_ACTIVE_SUPPLIERS, ['company']],
      [PROCUREMENT_RD_RFQ_CURRENCY, ['company']],
      [PROCUREMENT_RD_RFQ_WAREHOUSE, ['warehouse-1', 'company', 'branch', 'branch']],
      [PROCUREMENT_RD_RFQ_PRODUCT, ['product-1', 'company']],
      [PROCUREMENT_RD_RFQ_SUPPLIER, ['supplier-1', 'company', 'USD']],
      [PROCUREMENT_RD_SUPPLIER_BILL_SETTINGS, ['company']],
      [PROCUREMENT_RD_SUPPLIER_BILL_POSTINGS, ['journal-1']],
      [PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_ACCOUNT, ['account-1', 'company', 'chart-1']],
      [PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_RECEIPTS, ['bill-1']],
      [PROCUREMENT_RD_PROGRESS_ORDERS, ['company', 'order-1', 'request-1']],
      [PROCUREMENT_RD_PROGRESS_QUANTITIES, ['company', 'order-1', 'request-1']],
      [PROCUREMENT_RD_PROGRESS_RECEIPTS, ['company', 'order-1', 'request-1']],
    ] as const;
    for (const [kind, values] of cases) {
      const row = { id: 'row-1' };
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const { db, prepared, bound } = fakeDb([row]);
      const result = await nativeProcurementReadAll<Record<string, unknown>>(kind, [...values], db as never);
      expect(result.results).toEqual([row]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
    const parties = financeSources.finance_parties;
    expect(orderedRead('o.*,p.name supplier_name', `procurement_rfq_offers o JOIN (${parties}) p ON p.id=o.supplier_id`, 'o.rfq_id=?', 'o.rfq_version DESC'))
      .toBe(planned[PROCUREMENT_RD_RFQ_OFFERS]);
    expect(activeMasterLookup('id,sku,name,unit', `${commerceSources.commerce_products}`, 'commerce_products', 'sku'))
      .toBe(planned[PROCUREMENT_RD_RFQ_ACTIVE_PRODUCTS]);
    expect(activeMasterLookup('id,name,branch_id', `${commerceSources.commerce_warehouses}`, 'commerce_warehouses', 'name', '', ' AND (?::text IS NULL OR branch_id=?)'))
      .toBe(planned[PROCUREMENT_RD_RFQ_ACTIVE_WAREHOUSES]);
    expect(activeMasterLookup('id,name', `${parties}`, 'finance_parties', 'name', " AND kind='supplier'"))
      .toBe(planned[PROCUREMENT_RD_RFQ_ACTIVE_SUPPLIERS]);
    expect(settingsRead('currency', commerceSources.commerce_settings)).toBe(planned[PROCUREMENT_RD_RFQ_CURRENCY]);
    expect(pointRead('*', `(${commerceSources.commerce_warehouses}) commerce_warehouses`, " AND status='active' AND (?::text IS NULL OR branch_id=?)"))
      .toBe(planned[PROCUREMENT_RD_RFQ_WAREHOUSE]);
    expect(pointRead('*', `(${commerceSources.commerce_products}) commerce_products`, " AND status='active'"))
      .toBe(planned[PROCUREMENT_RD_RFQ_PRODUCT]);
    expect(pointRead('*', `(${parties}) finance_parties`, " AND kind='supplier' AND status='active' AND currency=?"))
      .toBe(planned[PROCUREMENT_RD_RFQ_SUPPLIER]);
    expect(settingsRead('*', commerceSources.commerce_settings)).toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_SETTINGS]);
    expect(`SELECT * FROM (${financeSources.finance_journal_lines}) finance_journal_lines WHERE journal_id=? ORDER BY ordinal`)
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_POSTINGS]);
    expect(expenseAccountBy(financeSources.finance_accounts, financeSources.finance_charts, 'a.id'))
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_ACCOUNT]);
    expect(supplierDetailSelect(
      'br.*,f.number receipt_number,f.fulfillment_date,f.version current_version,f.invoice_id,o.id order_id,o.number order_number',
      `procurement_bill_match_receipts br JOIN (${commerceSources.commerce_fulfillments}) f ON f.id=br.fulfillment_id
      JOIN (${commerceSources.commerce_orders}) o ON o.id=f.order_id
      WHERE br.match_id=? ORDER BY f.fulfillment_date,f.id
    `,
      '\n      ',
    )).toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_RECEIPTS]);
    expect(orderScopedAggregate('DISTINCT o.id,o.number,o.state,o.created_at', `(${commerceSources.commerce_orders}) o`, requestOrderLink('l', 'o'), 'o', " AND o.kind='purchase'", ' ORDER BY o.created_at DESC,o.id DESC'))
      .toBe(planned[PROCUREMENT_RD_PROGRESS_ORDERS]);
    expect(orderScopedAggregate('COALESCE(SUM(l.quantity_milli),0) ordered_milli,COALESCE(SUM(l.fulfilled_milli),0) received_milli', `(${commerceSources.commerce_order_lines}) l JOIN (${commerceSources.commerce_orders}) o ON o.id=l.order_id`, requestOrderLink('link', 'o'), 'o'))
      .toBe(planned[PROCUREMENT_RD_PROGRESS_QUANTITIES]);
    expect(orderScopedAggregate('COUNT(*) receipt_count', `(${commerceSources.commerce_fulfillments}) f JOIN (${commerceSources.commerce_orders}) o ON o.id=f.order_id`, requestOrderLink('link', 'o'), 'o'))
      .toBe(planned[PROCUREMENT_RD_PROGRESS_RECEIPTS]);

    const rfqs = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/rfqs.ts', import.meta.url),
      'utf8',
    );
    expect(rfqs).not.toContain('orderedRead(');
    expect(rfqs).not.toContain('activeMasterLookup');
    expect(rfqs).not.toContain('currencyRead');
    expect(rfqs).toContain('PROCUREMENT_RD_RFQ_OFFERS');
    const bills = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(bills).not.toContain('settingsRead');
    expect(bills).not.toContain('finance_journal_lines');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_RECEIPTS');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_ACCOUNT');
    const progress = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/purchase-request-progress.ts', import.meta.url),
      'utf8',
    );
    expect(progress).not.toContain('orderScopedAggregate');
    expect(progress).toContain('PROCUREMENT_RD_PROGRESS_ORDERS');
  });

  it('plans the fixed Procurement guard family and retires the TypeScript guard literals', async () => {
    const cases = [
      [PROCUREMENT_RD_SUPPLIER_BILL_HANDOFF_GUARD, ['bill-1', 'company', 'fulfillment-1', 4]],
      [PROCUREMENT_RD_SUPPLIER_BILL_POST_GUARD, ['bill-1', 3, 'invoice-1']],
      [PROCUREMENT_RD_SUPPLIER_BILL_REVIEW_GUARD, ['bill-1', 3, 'review', 'company', 'branch', 'branch', null, null]],
      [PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_GUARD, ['receipt-1', 'bill-1']],
      [PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_GUARD, ['fulfillment-1', 'order-1', 2]],
      [PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_GUARD, ['account-1', 'company', 'chart-1']],
      [PROCUREMENT_RD_RFQ_VERSION_GUARD, ['rfq-1', 3, 'review', 'company', 'branch', 'branch', null, null]],
      [PROCUREMENT_RD_RFQ_CURRENCY_GUARD, ['company', 'THB']],
      [PROCUREMENT_RD_RFQ_WAREHOUSE_GUARD, ['warehouse-1', 'company', 2]],
      [PROCUREMENT_RD_RFQ_PRODUCT_GUARD, ['product-1', 'company', 2]],
      [PROCUREMENT_RD_RFQ_SUPPLIER_GUARD, ['supplier-1', 'company', 2, 'THB']],
      [PROCUREMENT_RD_RFQ_HANDOFF_SOURCE_GUARD, ['rfq-1', 'order-1', '{"record":{}}']],
    ] as const;
    for (const [kind, values] of cases) {
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values }] } });
      const statement = await nativeProcurementReadPlan(kind, [...values]);
      expect(statement).toEqual({ sql: planned[kind], values: [...values] });
      expect(statement.sql.startsWith('EXISTS(SELECT ')).toBe(true);
      expect(statement.sql.split('?').length - 1).toBe(values.length);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }

    const billScope = branchDepartmentScope('m'), rfqScope = branchDepartmentScope('r');
    expect(supplierBillPointGuard(" AND company_id=? AND fulfillment_id=? AND status='approved' AND version=? AND invoice_id IS NULL"))
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_HANDOFF_GUARD]);
    expect(supplierBillPointGuard(" AND version=? AND status='invoiced' AND invoice_id=?"))
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_POST_GUARD]);
    expect(versionStatusScopeGuard('procurement_bill_matches', 'm', billScope))
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_REVIEW_GUARD]);
    expect(`EXISTS(${billMatchReceiptHead("br")} JOIN (${commerceSources.commerce_fulfillments}) f ON f.id=br.fulfillment_id WHERE br.id=? AND br.match_id=? AND br.active=TRUE AND f.version=br.captured_version AND f.invoice_id IS NULL)`)
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_GUARD]);
    expect(`EXISTS(SELECT 1 FROM (${commerceSources.commerce_fulfillments}) f JOIN (${financeSources.finance_journals}) j ON j.id=f.journal_id WHERE f.id=? AND f.order_id=? AND f.version=? AND f.invoice_id IS NULL AND j.status='posted')`)
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_GUARD]);
    expect(`EXISTS(${expenseAccountBy(financeSources.finance_accounts, financeSources.finance_charts, '1')})`)
      .toBe(planned[PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_GUARD]);
    expect(versionStatusScopeGuard('procurement_rfqs', 'r', rfqScope))
      .toBe(planned[PROCUREMENT_RD_RFQ_VERSION_GUARD]);
    expect(`EXISTS(${settingsRead('1', commerceSources.commerce_settings, ' AND currency=?')})`)
      .toBe(planned[PROCUREMENT_RD_RFQ_CURRENCY_GUARD]);
    expect(pointVersionGuard(`(${commerceSources.commerce_warehouses}) commerce_warehouses`, " AND status='active'"))
      .toBe(planned[PROCUREMENT_RD_RFQ_WAREHOUSE_GUARD]);
    expect(pointVersionGuard(`(${commerceSources.commerce_products}) commerce_products`, '', " AND status='active'"))
      .toBe(planned[PROCUREMENT_RD_RFQ_PRODUCT_GUARD]);
    expect(pointVersionGuard(`(${financeSources.finance_parties}) finance_parties`, '', " AND status='active' AND currency=?"))
      .toBe(planned[PROCUREMENT_RD_RFQ_SUPPLIER_GUARD]);
    expect(`EXISTS(SELECT 1 FROM procurement_rfqs r JOIN commerce_orders o ON o.id=r.order_id AND o.company_id=r.company_id AND o.kind='purchase' WHERE r.id=? AND o.id=? AND jsonb_build_object('record',to_jsonb(r)-'updated_at','lines',${rfqLinesAgg},'offers',${rfqOffersAgg},'offerLines',${rfqOfferLinesAgg})=?::jsonb)`)
      .toBe(planned[PROCUREMENT_RD_RFQ_HANDOFF_SOURCE_GUARD]);

    const bills = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/supplier-bills.ts', import.meta.url),
      'utf8',
    );
    expect(bills).not.toContain('supplierBillPointGuard');
    expect(bills).not.toContain('versionStatusScopeGuard');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_HANDOFF_GUARD');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_POST_GUARD');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_REVIEW_GUARD');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_GUARD');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_GUARD');
    expect(bills).toContain('PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_GUARD');
    const rfqs = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/rfqs.ts', import.meta.url),
      'utf8',
    );
    expect(rfqs).not.toContain('pointVersionGuard');
    expect(rfqs).not.toContain('settingsRead');
    expect(rfqs).not.toContain('versionStatusScopeGuard');
    for (const kind of ['PROCUREMENT_RD_RFQ_VERSION_GUARD', 'PROCUREMENT_RD_RFQ_CURRENCY_GUARD', 'PROCUREMENT_RD_RFQ_WAREHOUSE_GUARD', 'PROCUREMENT_RD_RFQ_PRODUCT_GUARD', 'PROCUREMENT_RD_RFQ_SUPPLIER_GUARD'])
      expect(rfqs).toContain(kind);
    const purchases = readFileSync(
      new URL('../../../modules/procurement/server/src/adapters/purchases.ts', import.meta.url),
      'utf8',
    );
    expect(purchases).not.toContain('rfqLinesAgg');
    expect(purchases).toContain('PROCUREMENT_RD_RFQ_HANDOFF_SOURCE_GUARD');
  });

  it('plans the closed source/witness reads and the fixed lock plan', async () => {
    const source=async(kind:'rfq'|'purchase')=>`SELECT r.id,r.company_id,r.branch_id,r.department_id,(${await procurementCommandSourceImage(kind,'r')})::text image FROM ${kind==='rfq'?'procurement_rfqs':'commerce_orders'} r WHERE r.id=?${kind==='purchase'?" AND r.kind='purchase'":''}`;
    const rfqWitness=sourceImage("(to_jsonb(r)-'version'-'updated_at')::text image",'procurement_rfqs r','id=? AND company_id=?');
    const billWitness=sourceImage(`jsonb_build_object('bill',to_jsonb(r)-'version'-'updated_at','receipts',${receiptImage('r.id')})::text image`,'procurement_bill_matches r',`r.id=? AND r.company_id=? AND ${supplierBillOwnerPredicate('r')}`);
    const billImage=sourceImage(`jsonb_build_object('bill',to_jsonb(m),'receipts',${receiptImage('m.id')})::text image`,`procurement_bill_matches m JOIN commerce_fulfillments primary_receipt ON primary_receipt.id=m.fulfillment_id AND primary_receipt.order_id=m.order_id JOIN commerce_orders primary_order ON primary_order.id=m.order_id AND primary_order.company_id=m.company_id AND primary_order.kind='purchase'`,`m.id=? AND ${branchDepartmentScope('m')} AND ${billReceiptBinding(false,'br','m')} AND ${foreignBillReceiptWitness('m')}`);
    const commerceLinesServer=createServer((_req,res)=>{res.writeHead(200,{'content-type':'application/json'});res.end(JSON.stringify({data:{statements:[{sql:'SELECT line.* FROM commerce_order_lines line',values:[]}]}}));});
    await new Promise<void>(resolve=>commerceLinesServer.listen(0,'127.0.0.1',resolve));
    const commerceLinesAddress=commerceLinesServer.address();
    if(!commerceLinesAddress||typeof commerceLinesAddress==='string')throw Error('no listener');
    const priorCommerceConfig=process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG;
    process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG=JSON.stringify({privateBaseUrl:`http://127.0.0.1:${commerceLinesAddress.port}`,host:'acme.example.com',holdingSlug:'acme',origin:'https://acme.example.com',timeoutMs:1000});
    const reads=[
      [PROCUREMENT_RD_SOURCE_RFQ,await source('rfq'),['rfq-1']],
      [PROCUREMENT_RD_SOURCE_PURCHASE,await source('purchase'),['order-1']],
      [PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_WITNESS,rfqWitness,['rfq-1','company']],
      [PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_WITNESS,billWitness,['bill-1','company']],
      [PROCUREMENT_RD_SUPPLIER_BILL_PURCHASE_IMAGE,billImage,['bill-1','company','branch','branch',null,null]],
      [PROCUREMENT_RD_SOURCE_FENCE_RFQ,`EXISTS(SELECT 1 FROM procurement_rfqs r WHERE r.id=? AND (${await procurementCommandSourceImage('rfq','r')})=?::jsonb)`,['rfq-1','{"record":{}}']],
      [PROCUREMENT_RD_SOURCE_FENCE_PURCHASE,`EXISTS(SELECT 1 FROM commerce_orders r WHERE r.id=? AND (${await procurementCommandSourceImage('purchase','r')})=?::jsonb AND r.kind='purchase')`,['order-1','{"record":{}}']],
      [PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_OWNER,`(${rfqWitness})=?`,['rfq-1','company','witness']],
      [PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_OWNER,`(${billWitness})=?`,['bill-1','company','witness']],
    ] as const;
    commerceLinesServer.close();
    if(priorCommerceConfig===undefined)delete process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG;else process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG=priorCommerceConfig;
    for (const [kind,sql,values] of reads) {
      const fetchMock=stubFetch({data:{statements:[{sql,values}]}});
      expect(await nativeProcurementReadPlan(kind,[...values])).toEqual({sql,values:[...values]});
      const [,init]=fetchMock.mock.calls[0] as unknown as [URL,RequestInit];
      expect((JSON.parse(init.body as string) as {kind:string}).kind).toBe(kind);
    }

    const locks=[
      [PROCUREMENT_LOCK_ATTACHMENT_SOURCE_READ,[]],
      [PROCUREMENT_LOCK_SUPPLIER_BILL_SOURCE_READ,[]],
      [PROCUREMENT_LOCK_COMMERCE_SOURCE_READ,[]],
      [PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES,[]],
      [PROCUREMENT_LOCK_ATTACHMENT_RFQ_ROW,['rfq-1','company']],
      [PROCUREMENT_LOCK_ATTACHMENT_BILL_ROW,['bill-1','company']],
      [PROCUREMENT_LOCK_ASSIGNMENT_ROW,['assignment-1','company']],
      [PROCUREMENT_LOCK_PURCHASE_RECEIPT_ROW,['fulfillment-1','company','branch','branch',null,null]],
      [PROCUREMENT_LOCK_SOURCE_RFQ,['rfq-1']],
      [PROCUREMENT_LOCK_SOURCE_PURCHASE,['order-1']],
    ] as const;
    expect(Object.keys(lockContract)).toHaveLength(10);
    for (const [kind,values] of locks) {
      const sql=lockContract[kind];
      expect(sql).toBeDefined();
      expect(sql.split('?').length-1).toBe(values.length);
      expect(sql.startsWith('LOCK TABLE ')||sql.includes(' FOR SHARE')||sql.endsWith(' FOR UPDATE')).toBe(true);
      const fetchMock=stubFetch({data:{statements:[{sql,values}]}});
      const {db,prepared,bound}=fakeDb();
      const statement=await nativeProcurementLock(kind,[...values],db as never);
      expect(statement).toBeDefined();
      expect(prepared).toEqual([sql]);
      expect(bound).toEqual([[...values]]);
      const [url]=fetchMock.mock.calls[0] as unknown as [URL,RequestInit];
      expect(String(url)).toContain('/procurement/lock-plan');
      const sync=fakeDb();
      nativeProcurementLockStatement(sync.db as never,kind,[...values]);
      expect(sync.prepared).toEqual([sql]);
      expect(sync.bound).toEqual([[...values]]);
    }

    const attachment=readFileSync(new URL('../../../modules/procurement/server/src/adapters/attachment-purchases.ts',import.meta.url),'utf8');
    expect(attachment).not.toContain('LOCK TABLE');
    expect(attachment).not.toContain('FOR SHARE');
    expect(attachment).not.toContain('sourceImage');
    expect(attachment).toContain('PROCUREMENT_LOCK_ATTACHMENT_SOURCE_READ');
    expect(attachment).toContain('PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_WITNESS');
    const bill=readFileSync(new URL('../../../modules/procurement/server/src/adapters/bill-purchases.ts',import.meta.url),'utf8');
    expect(bill).not.toContain('LOCK TABLE');
    expect(bill).not.toContain('FOR SHARE');
    expect(bill).not.toContain('sourceImage');
    expect(bill).toContain('PROCUREMENT_LOCK_SUPPLIER_BILL_SOURCE_READ');
    expect(bill).toContain('PROCUREMENT_RD_SUPPLIER_BILL_PURCHASE_IMAGE');
    const commerce=readFileSync(new URL('../../../modules/procurement/server/src/adapters/commerce-source-locks.ts',import.meta.url),'utf8');
    expect(commerce).not.toContain('LOCK TABLE');
    expect(commerce).toContain('PROCUREMENT_LOCK_COMMERCE_SOURCE_READ');
    const pkg=readFileSync(new URL('../../../modules/procurement/server/src/adapters/package-obligations.ts',import.meta.url),'utf8');
    expect(pkg).not.toContain('LOCK TABLE');
    expect(pkg).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    const purchase=readFileSync(new URL('../../../modules/procurement/server/src/adapters/purchases.ts',import.meta.url),'utf8');
    expect(purchase).not.toContain('FOR UPDATE');
    expect(purchase).not.toContain('procurementCommandSourceImage');
    expect(purchase).toContain('PROCUREMENT_LOCK_SOURCE_');
    expect(purchase).toContain('PROCUREMENT_RD_SOURCE_FENCE_');
  });


  it('plans the three calendar facts reads and retires the TypeScript literals', async () => {
    for (const file of ['calendar-supplier-promises-facts.ts', 'calendar-supplier-bills-facts.ts', 'calendar-procurement-rfqs-facts.ts']) {
      const source = readFileSync(new URL(`../../../modules/procurement/server/src/adapters/${file}`, import.meta.url), 'utf8');
      expect(source).not.toContain('calendarScopedListRead(');
      expect(source).toContain('nativeProcurementReadAll');
    }
    const scoped = (n: number) => Array.from({ length: n }, (_, i) => `v${i}`);
    const reads = [
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DISABLED, scoped(17)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DENIED, scoped(17)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_SHADOW, scoped(25)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_ENFORCED, scoped(25)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DISABLED, scoped(16)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DENIED, scoped(16)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_SHADOW, scoped(24)],
      [PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_ENFORCED, scoped(24)],
      [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DISABLED, scoped(17)],
      [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DENIED, scoped(17)],
      [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_SHADOW, scoped(25)],
      [PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_ENFORCED, scoped(25)],
    ] as const;
    for (const [kind, values] of reads) {
      expect(planned[kind].split('?').length - 1).toBe(values.length);
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values: [...values] }] } });
      const { db, prepared, bound } = fakeDb([{ id: 'fact-1' }]);
      const result = await nativeProcurementReadAll<{ id: string }>(kind, [...values], db as never);
      expect(result.results).toEqual([{ id: 'fact-1' }]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans the supply package obligations read and retires the TypeScript literal', async () => {
    const pkg = readFileSync(new URL('../../../modules/procurement/server/src/adapters/package-obligations.ts', import.meta.url), 'utf8');
    expect(pkg).not.toContain('WITH scope AS(SELECT ?::text company_id)');
    expect(pkg).toContain('PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS');
    expect(pkg).toContain('PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES');
    expect(planned[PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS].split('?').length - 1).toBe(1);
    const fetchMock = stubFetch({ data: { statements: [{ sql: planned[PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS], values: ['co-1'] }] } });
    const { db, prepared, bound } = fakeDb([{ kind: 'rfq', id: 'r1', fact: '{}', pending: true }]);
    const result = await nativeProcurementReadAll<{ kind: string; id: string; fact: string; pending: boolean }>(PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS, ['co-1'], db as never);
    expect(result.results).toEqual([{ kind: 'rfq', id: 'r1', fact: '{}', pending: true }]);
    expect(prepared).toEqual([planned[PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS]]);
    expect(bound).toEqual([['co-1']]);
    const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe(PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS);
    expect(body.values).toEqual(['co-1']);
    expect(JSON.stringify(body)).not.toContain('SELECT');
  });


  it('plans the four invoice-match metric reads and retires the TypeScript literal', async () => {
    const source = readFileSync(new URL('../../../modules/procurement/server/src/adapters/executive-metric-projections.ts', import.meta.url), 'utf8');
    expect(source).not.toContain("label,count(*)::text value FROM procurement_bill_matches latest");
    expect(source).not.toContain('prepare(sql)');
    expect(source).toContain("'PROCUREMENT_NATIVE_READ_UNAVAILABLE'");
    const scoped = (n: number) => Array.from({ length: n }, (_, i) => `v${i}`);
    const reads = [
      [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT, scoped(8)],
      [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH, scoped(8)],
      [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS, scoped(8)],
      [PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH, scoped(8)],
    ] as const;
    for (const [kind, values] of reads) {
      expect(source).toContain('PROCUREMENT_RD_' + kind.slice('procurement_rd_'.length).toUpperCase());
      expect(planned[kind].split('?').length - 1).toBe(values.length);
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values: [...values] }] } });
      const { db, prepared, bound } = fakeDb([{ id: 'row-1' }]);
      const result = await nativeProcurementReadAll<{ id: string }>(kind, [...values], db as never);
      expect(result.results).toEqual([{ id: 'row-1' }]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans the five supplier-bill evidence reads and retires the TypeScript literal', async () => {
    const source = readFileSync(new URL('../../../modules/procurement/server/src/adapters/executive-main-evidence-sources.ts', import.meta.url), 'utf8');
    expect(source).not.toContain("ORDER BY latest.invoice_date DESC,latest.id DESC LIMIT ?");
    const scoped = (n: number) => Array.from({ length: n }, (_, i) => `v${i}`);
    const reads = [
      [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE, scoped(9)],
      [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR, scoped(11)],
      [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY, scoped(10)],
      [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR, scoped(12)],
      [PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD, scoped(10)],
    ] as const;
    for (const [kind, values] of reads) {
      expect(source).toContain('PROCUREMENT_RD_' + kind.slice('procurement_rd_'.length).toUpperCase());
      expect(planned[kind].split('?').length - 1).toBe(values.length);
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values: [...values] }] } });
      const { db, prepared, bound } = fakeDb([{ id: 'row-1' }]);
      const result = await nativeProcurementReadAll<{ id: string }>(kind, [...values], db as never);
      expect(result.results).toEqual([{ id: 'row-1' }]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans the four bill-scope authority probes and retires the TypeScript probe', async () => {
    const source = readFileSync(new URL('../../../modules/procurement/server/src/adapters/bill-purchases.ts', import.meta.url), 'utf8');
    expect(source).not.toContain("assignmentScopeProbe(\"bill_scope\",permission)");
    const scoped = (n: number) => Array.from({ length: n }, (_, i) => `v${i}`);
    const reads = [
      [PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ, scoped(6)],
      [PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ, scoped(6)],
      [PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE, scoped(6)],
      [PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE, scoped(6)],
    ] as const;
    for (const [kind, values] of reads) {
      expect(source).toContain('PROCUREMENT_RD_' + kind.slice('procurement_rd_'.length).toUpperCase());
      expect(planned[kind].split('?').length - 1).toBe(values.length);
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values: [...values] }] } });
      const { db, prepared, bound } = fakeDb([{ id: 'row-1' }]);
      const result = await nativeProcurementReadAll<{ id: string }>(kind, [...values], db as never);
      expect(result.results).toEqual([{ id: 'row-1' }]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('plans the four attachment current-scope reads and retires the TypeScript literal', async () => {
    const source = readFileSync(new URL('../../../modules/procurement/server/src/adapters/attachment-read.ts', import.meta.url), 'utf8');
    expect(source).not.toContain("SELECT 1 FROM${workforceActorScopeColumns}workforce_actor_scope WHERE");
    const scoped = (n: number) => Array.from({ length: n }, (_, i) => `v${i}`);
    const reads = [
      [PROCUREMENT_RD_ATTACHMENT_CURRENT_BASE, scoped(19)],
      [PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY, scoped(25)],
      [PROCUREMENT_RD_ATTACHMENT_CURRENT_HR, scoped(23)],
      [PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY_HR, scoped(29)],
    ] as const;
    for (const [kind, values] of reads) {
      expect(source).toContain('PROCUREMENT_RD_' + kind.slice('procurement_rd_'.length).toUpperCase());
      expect(planned[kind].split('?').length - 1).toBe(values.length);
      const fetchMock = stubFetch({ data: { statements: [{ sql: planned[kind], values: [...values] }] } });
      const { db, prepared, bound } = fakeDb([{ id: 'row-1' }]);
      const result = await nativeProcurementReadAll<{ id: string }>(kind, [...values], db as never);
      expect(result.results).toEqual([{ id: 'row-1' }]);
      expect(prepared).toEqual([planned[kind]]);
      expect(bound).toEqual([[...values]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([...values]);
      expect(JSON.stringify(body)).not.toContain('SELECT');
    }
  });

  it('reuses the record-scope kinds for the attachment purchase authorization read', async () => {
    const source = readFileSync(new URL('../../../modules/procurement/server/src/adapters/attachment-purchases.ts', import.meta.url), 'utf8');
    expect(source).not.toContain('sourceScopeExists(bill,authority.where)');
    expect(source).toContain('PROCUREMENT_RD_RECORD_RFQ_SCOPED');
    expect(source).toContain('PROCUREMENT_RD_RECORD_RFQ_DENIED');
    expect(source).toContain('PROCUREMENT_RD_RECORD_BILL_SCOPED');
    expect(source).toContain('PROCUREMENT_RD_RECORD_BILL_DENIED');
  });

  it('plans the two attachment version-step writes through deferred descriptors and retires both UPDATE literals', async () => {
    const service = readFileSync(new URL('../../../modules/procurement/server/src/adapters/attachments-service-facts.ts', import.meta.url), 'utf8');
    expect(service).not.toContain('UPDATE ${descriptor.table}');
    expect(service).toContain('PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ');
    const operational = readFileSync(new URL('../../../modules/procurement/server/src/adapters/attachments-operational-facts.ts', import.meta.url), 'utf8');
    expect(operational).not.toContain('UPDATE ${table}');
    expect(operational).toContain('PROCUREMENT_WRITE_ATTACHMENT_VERSION_BILL');
    const writes = [
      [PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ, 'UPDATE procurement_rfqs SET version=version+1,updated_at=? WHERE id=? AND version=?'],
      [PROCUREMENT_WRITE_ATTACHMENT_VERSION_BILL, 'UPDATE procurement_bill_matches SET version=version+1,updated_at=? WHERE id=? AND version=?'],
    ] as const;
    for (const [kind, sql] of writes) {
      expect(sql.split('?').length - 1).toBe(3);
      const fetchMock = stubFetch({ data: { statements: [{ sql, values: [99, 'tgt-1', 3] }] } });
      const prepared: string[] = [];
      const bound: unknown[][] = [];
      const db = {
        prepare(statement: string) {
          prepared.push(statement);
          const stmt = {
            bind(...values: unknown[]) { bound.push(values); return stmt; },
            async run() { return { results: [], success: true, meta: { changes: 1, duration: 0 } }; },
          };
          return stmt;
        },
      };
      const descriptor = nativeProcurementWriteStatement(db as never, kind, [99, 'tgt-1', 3]);
      expect(fetchMock).not.toHaveBeenCalled();
      const result = await descriptor.run();
      expect(result.meta.changes).toBe(1);
      expect(prepared).toEqual([sql]);
      expect(bound).toEqual([[99, 'tgt-1', 3]]);
      const [, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
      const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
      expect(body.kind).toBe(kind);
      expect(body.values).toEqual([99, 'tgt-1', 3]);
      expect(JSON.stringify(body)).not.toContain('UPDATE');
    }
    expect(() => nativeProcurementWriteStatement({} as never, PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE, [])).toThrowError(expect.objectContaining({ status: 503 }));
  });

  it('fails closed when the native transport is not configured', async () => {
    delete process.env[envKey];
    await expect(nativeProcurementReadAll(
      PROCUREMENT_RD_REQUEST_QUOTATION, ['req-1', 'company'], fakeDb().db as never,
    )).rejects.toMatchObject({ status: 503 });
  });
});

describe('native Procurement supplier-bill detail read', () => {
  const actor = {
    holdingSlug: 'acme', holdingId: 'h001', companyId: 'company',
    assignmentId: 'assignment', authority: { revision: 7, assignmentVersion: 3 },
    iam: { permissions: ['finance.read', 'commerce.read'] }, scope: { kind: 'holding' },
    modules: ['procurement'],
  };
  const data = {
    bill: { id: 'bill-1', company_id: 'company', status: 'review', version: 4 },
    lines: [{ id: 'line-1', match_id: 'bill-1' }],
    receipts: [{ id: 'receipt-1', match_id: 'bill-1' }],
    events: [{ id: 'event-1', match_id: 'bill-1' }],
    accounts: [{ id: 'account-1', code: '5100', name: 'Variance' }],
    canReview: true, canPrepare: false,
    purchase: { newWork: true, settleExisting: true, history: true, revision: 'rev-1' },
  };
  const context = {
    companyId: 'company', assignmentId: 'assignment', revision: 7,
    assignmentVersion: 3, permissions: ['finance.read', 'commerce.read'],
  };
  const reply = (value: unknown = { data, context }, status = 200) => {
    const fetchMock = vi.fn(async () =>
      new Response(JSON.stringify(value), { status, headers: { 'content-type': 'application/json' } }));
    vi.stubGlobal('fetch', fetchMock);
    return fetchMock;
  };

  it('returns the complete native owner payload with the purchased-package overlay', async () => {
    const fetchMock = reply();
    expect(await nativeSupplierBillDetail(actor as never, 'bill-1')).toEqual(data);
    const [url, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    expect(String(url)).toBe('http://127.0.0.1:44997/api/v1/holdings/acme/supplier-bills/bill-1');
    expect(init.method).toBe('GET');
    expect(new Headers(init.headers).get('x-erpx-context-company')).toBe('company');
    expect(new Headers(init.headers).get('x-erpx-context-revision')).toBe('7');
    expect(new Headers(init.headers).get('cookie')).toBe('__Host-erpx=session');
  });

  it('fails closed on scope drift, a foreign bill and an owner denial', async () => {
    reply({ data, context: { ...context, revision: 8 } });
    await expect(nativeSupplierBillDetail(actor as never, 'bill-1'))
      .rejects.toMatchObject({ status: 409, code: 'WORK_CONTEXT_CHANGED' });
    reply({ data: { ...data, bill: { ...data.bill, id: 'foreign' } }, context });
    await expect(nativeSupplierBillDetail(actor as never, 'bill-1'))
      .rejects.toMatchObject({ status: 503, code: 'NATIVE_PROCUREMENT_RESPONSE_INVALID' });
    reply({ error: { code: 'NOT_FOUND', message: 'Not found.' } }, 404);
    await expect(nativeSupplierBillDetail(actor as never, 'bill-1'))
      .rejects.toMatchObject({ status: 404, code: 'PERMISSION_REQUIRED' });
    delete process.env[envKey];
    await expect(nativeSupplierBillDetail(actor as never, 'bill-1'))
      .rejects.toMatchObject({ status: 503, code: 'NATIVE_PROCUREMENT_UNAVAILABLE' });
  });

  it('exposes an owned port that returns undefined without the native owner and rejects drift', async () => {
    delete process.env[envKey];
    expect(await ownedSupplierBillDetail(actor as never, 'acme', 'bill-1')).toBeUndefined();
    process.env[envKey] = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44997', timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
    });
    await expect(ownedSupplierBillDetail(actor as never, 'other', 'bill-1'))
      .rejects.toMatchObject({ status: 409, code: 'WORK_CONTEXT_CHANGED' });
    await expect(ownedSupplierBillDetail({ ...actor, modules: [] } as never, 'acme', 'bill-1'))
      .rejects.toMatchObject({ status: 403, code: 'MODULE_FORBIDDEN' });
  });
});
