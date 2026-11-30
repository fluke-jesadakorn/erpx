//! Owner-owned caller-unit read plans for Procurement. Generated from the
//! retired TypeScript owner-local SELECT literals with the exact positional
//! payloads; the axum `command-plan` route resolves the kind here and returns
//! the statement for the caller to prepare and run on its own already-open
//! unit.
//!
//! Reads carry no receipt/audit/outbox ledger: the caller executes them on the
//! same unit as the surrounding command, so they observe uncommitted effects.
//! No SQL is ever accepted from the wire and no TypeScript SQL remains for
//! these kinds.

/// A planned owner read. `kind` is the allow-listed discriminator, `sql` the
/// exact statement the retired owner literal bound, `bind_count` the positional
/// argument count and `scope` the routing scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeReadStatement {
    pub kind: &'static str,
    pub sql: &'static str,
    pub bind_count: usize,
    pub scope: &'static str,
}

/// Native successor of the TypeScript `finance-entrypoint-queries` invoice
/// match read. The owner plans this literal; the caller executes it on its open
/// unit with the same `[invoiceId, companyId]` binds.
pub const RD_INVOICE_MATCH_FOR_FINANCE: &str = "procurement_rd_invoice_match_finance";
const SQL_INVOICE_MATCH_FOR_FINANCE: &str =
    "SELECT id,reference FROM procurement_bill_matches WHERE invoice_id=? AND company_id=?";
const READ_INVOICE_MATCH_FOR_FINANCE: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_MATCH_FOR_FINANCE,
    sql: SQL_INVOICE_MATCH_FOR_FINANCE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `people-app-entrypoint-facts` quotation
/// read. Same owner literal and `[requestId, companyId]` binds.
pub const RD_REQUEST_QUOTATION: &str = "procurement_rd_request_quotation";
const SQL_REQUEST_QUOTATION: &str =
    "SELECT id FROM procurement_rfqs WHERE request_id=? AND company_id=? AND status<>'cancelled'";
const READ_REQUEST_QUOTATION: NativeReadStatement = NativeReadStatement {
    kind: RD_REQUEST_QUOTATION,
    sql: SQL_REQUEST_QUOTATION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `attachments-operational-facts` bill
/// match read. Same owner literal and `[targetId, companyId]` binds.
pub const RD_OPERATIONAL_ATTACHMENT_BILL_MATCH: &str =
    "procurement_rd_operational_attachment_bill_match";
const SQL_OPERATIONAL_ATTACHMENT_BILL_MATCH: &str =
    "SELECT company_id,branch_id,department_id,version FROM procurement_bill_matches WHERE id=? AND company_id=?";
const READ_OPERATIONAL_ATTACHMENT_BILL_MATCH: NativeReadStatement = NativeReadStatement {
    kind: RD_OPERATIONAL_ATTACHMENT_BILL_MATCH,
    sql: SQL_OPERATIONAL_ATTACHMENT_BILL_MATCH,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `document-posting-preview-facts`
/// matched-invoice read. Same owner literal and `[invoiceId, companyId]` binds.
pub const RD_DOCUMENT_POSTING_MATCHED_BILL: &str = "procurement_rd_document_posting_matched_bill";
const SQL_DOCUMENT_POSTING_MATCHED_BILL: &str =
    "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='invoiced'";
const READ_DOCUMENT_POSTING_MATCHED_BILL: NativeReadStatement = NativeReadStatement {
    kind: RD_DOCUMENT_POSTING_MATCHED_BILL,
    sql: SQL_DOCUMENT_POSTING_MATCHED_BILL,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` `billReceipts` read.
/// The owner plans this literal; the caller executes it on its open unit with
/// the same `[matchId]` bind. It reads back receipts written by the mounted
/// command-plan statements `procurement_stmt_5`/`procurement_stmt_9`.
pub const RD_BILL_MATCH_RECEIPTS: &str = "procurement_rd_bill_match_receipts";
const SQL_BILL_MATCH_RECEIPTS: &str =
    "SELECT * FROM procurement_bill_match_receipts WHERE match_id=? ORDER BY id";
const READ_BILL_MATCH_RECEIPTS: NativeReadStatement = NativeReadStatement {
    kind: RD_BILL_MATCH_RECEIPTS,
    sql: SQL_BILL_MATCH_RECEIPTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the two identical TypeScript
/// `records-employee-requests-owned-facts` active-quotation-count literals.
/// The owner plans this literal; the caller executes it on its open unit with
/// the same `[requestId]` bind.
pub const RD_ACTIVE_QUOTATION_COUNT: &str = "procurement_rd_active_quotation_count";
const SQL_ACTIVE_QUOTATION_COUNT: &str =
    "SELECT count(*) n FROM procurement_rfqs WHERE request_id=? AND status<>'cancelled'";
const READ_ACTIVE_QUOTATION_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_ACTIVE_QUOTATION_COUNT,
    sql: SQL_ACTIVE_QUOTATION_COUNT,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the three identical TypeScript request-allocation
/// literals (`records-employee-requests-owned-facts` act/handoff paths and
/// `purchase-request-progress`). The owner plans this literal; the caller
/// executes it on its open unit with the same `[requestId]` bind and reads all
/// allocation rows.
pub const RD_REQUEST_ALLOCATIONS: &str = "procurement_rd_request_allocations";
const SQL_REQUEST_ALLOCATIONS: &str =
    "SELECT l.request_item_ordinal ordinal,COALESCE(sum(l.request_quantity_milli),0) allocated_milli FROM procurement_rfq_lines l JOIN procurement_rfqs r ON r.id=l.rfq_id WHERE r.request_id=? AND r.status<>'cancelled' GROUP BY l.request_item_ordinal";
const READ_REQUEST_ALLOCATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_REQUEST_ALLOCATIONS,
    sql: SQL_REQUEST_ALLOCATIONS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the two TypeScript request-order link literals in
/// `records-employee-requests-owned-facts` (linked-order check and handoff
/// existing-link check). The owner plans this literal; the caller executes it
/// on its open unit with the same `[requestId, orderId]` binds.
pub const RD_REQUEST_ORDER_LINK: &str = "procurement_rd_request_order_link";
const SQL_REQUEST_ORDER_LINK: &str =
    "SELECT request_id FROM procurement_request_orders WHERE request_id=? AND order_id=?";
const READ_REQUEST_ORDER_LINK: NativeReadStatement = NativeReadStatement {
    kind: RD_REQUEST_ORDER_LINK,
    sql: SQL_REQUEST_ORDER_LINK,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` price-variance read.
/// The owner plans this literal; the caller executes it on its open unit with
/// the same `[matchId]` bind. It reads back matched-bill lines written by the
/// mounted command-plan statements.
pub const RD_BILL_MATCH_VARIANCE: &str = "procurement_rd_bill_match_variance";
const SQL_BILL_MATCH_VARIANCE: &str =
    "SELECT id FROM procurement_bill_match_lines WHERE match_id=? AND subtotal_minor<>expected_subtotal_minor LIMIT 1";
const READ_BILL_MATCH_VARIANCE: NativeReadStatement = NativeReadStatement {
    kind: RD_BILL_MATCH_VARIANCE,
    sql: SQL_BILL_MATCH_VARIANCE,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` `receiptHistory` read.
/// The owner plans this literal; the caller executes it on its open unit with
/// the same `[fulfillmentId]` bind.
pub const RD_BILL_MATCH_RECEIPT_HISTORY: &str = "procurement_rd_bill_match_receipt_history";
const SQL_BILL_MATCH_RECEIPT_HISTORY: &str =
    "SELECT br.match_id id FROM procurement_bill_match_receipts br WHERE br.fulfillment_id=? LIMIT 1";
const READ_BILL_MATCH_RECEIPT_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_BILL_MATCH_RECEIPT_HISTORY,
    sql: SQL_BILL_MATCH_RECEIPT_HISTORY,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` `matchingRequired`
/// policy-existence read. The owner plans this literal; the caller executes it
/// on its open unit with the same `[companyId]` bind.
pub const RD_INVOICE_POLICY_MATCHING_REQUIRED: &str =
    "procurement_rd_invoice_policy_matching_required";
const SQL_INVOICE_POLICY_MATCHING_REQUIRED: &str =
    "SELECT 1 FROM procurement_invoice_policies WHERE company_id=? AND matching_mode='required'";
const READ_INVOICE_POLICY_MATCHING_REQUIRED: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_POLICY_MATCHING_REQUIRED,
    sql: SQL_INVOICE_POLICY_MATCHING_REQUIRED,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `record-purchases`
/// `requireProcurementWorkspaceRecordRead` supplier-bill existence literal. The
/// owner plans this exact literal; the caller executes it on its open unit with
/// the same `[id]` bind. The scoped workspace authorization query stays intact
/// in the owner transport.
pub const RD_RECORD_BILL_MATCH_EXISTS: &str = "procurement_rd_record_bill_match_exists";
const SQL_RECORD_BILL_MATCH_EXISTS: &str = "SELECT 1 FROM procurement_bill_matches WHERE id=?";
const READ_RECORD_BILL_MATCH_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_RECORD_BILL_MATCH_EXISTS,
    sql: SQL_RECORD_BILL_MATCH_EXISTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `record-purchases`
/// `requireProcurementWorkspaceRecordRead` RFQ existence literal. Same exact
/// literal, `[id]` bind and scoped-authorization boundary as the bill-match
/// kind above.
pub const RD_RECORD_RFQ_EXISTS: &str = "procurement_rd_record_rfq_exists";
const SQL_RECORD_RFQ_EXISTS: &str = "SELECT 1 FROM procurement_rfqs WHERE id=?";
const READ_RECORD_RFQ_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_RECORD_RFQ_EXISTS,
    sql: SQL_RECORD_RFQ_EXISTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` `detail` bill-match
/// events read. The owner plans this literal; the caller executes it on its
/// open unit with the same `[matchId]` bind. It reads back event rows written
/// by the mounted command-plan statement `procurement_stmt_1`.
pub const RD_BILL_MATCH_EVENTS: &str = "procurement_rd_bill_match_events";
const SQL_BILL_MATCH_EVENTS: &str =
    "SELECT * FROM procurement_bill_match_events WHERE match_id=? ORDER BY version DESC";
const READ_BILL_MATCH_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_BILL_MATCH_EVENTS,
    sql: SQL_BILL_MATCH_EVENTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `commerce-facts`
/// `readProcurementBillMatchLines1` read. The owner plans this literal; the
/// caller executes it on its open unit with the same `[invoiceId, lineId]`
/// binds.
pub const RD_BILL_MATCH_LINES_FOR_INVOICE: &str = "procurement_rd_bill_match_lines_for_invoice";
const SQL_BILL_MATCH_LINES_FOR_INVOICE: &str =
    "SELECT l.subtotal_minor,l.tax_minor FROM procurement_bill_match_lines l JOIN procurement_bill_matches m ON m.id=l.match_id WHERE m.invoice_id=? AND m.status='posted' AND l.fulfillment_line_id=?";
const READ_BILL_MATCH_LINES_FOR_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_BILL_MATCH_LINES_FOR_INVOICE,
    sql: SQL_BILL_MATCH_LINES_FOR_INVOICE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `commerce-facts`
/// `readProcurementBillMatches1` read. The owner plans this literal; the caller
/// executes it on its open unit with the same `[invoiceId, companyId]` binds.
pub const RD_POSTED_BILL_MATCH_FOR_INVOICE: &str = "procurement_rd_posted_bill_match_for_invoice";
const SQL_POSTED_BILL_MATCH_FOR_INVOICE: &str =
    "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='posted'";
const READ_POSTED_BILL_MATCH_FOR_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_POSTED_BILL_MATCH_FOR_INVOICE,
    sql: SQL_POSTED_BILL_MATCH_FOR_INVOICE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `records-employee-requests-owned-facts`
/// `readActOnEmployeeRequestQuotation` literal. The owner plans this exact
/// statement; the caller executes it on its open unit with the same
/// `[requestId, purchaseOrderId]` binds.
pub const RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION: &str =
    "procurement_rd_employee_request_ordered_quotation";
const SQL_EMPLOYEE_REQUEST_ORDERED_QUOTATION: &str =
    "SELECT id,order_id FROM procurement_rfqs WHERE request_id=? AND order_id=? AND status='ordered'";
const READ_EMPLOYEE_REQUEST_ORDERED_QUOTATION: NativeReadStatement = NativeReadStatement {
    kind: RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION,
    sql: SQL_EMPLOYEE_REQUEST_ORDERED_QUOTATION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `records-employee-requests-owned-facts`
/// `readPrepareRequestOrderHandoffQuotation` literal. Same owner literal and
/// `[requestId, rfqId]` binds.
pub const RD_HANDOFF_APPROVED_QUOTATION: &str = "procurement_rd_handoff_approved_quotation";
const SQL_HANDOFF_APPROVED_QUOTATION: &str =
    "SELECT id FROM procurement_rfqs WHERE request_id=? AND id=? AND status='approved'";
const READ_HANDOFF_APPROVED_QUOTATION: NativeReadStatement = NativeReadStatement {
    kind: RD_HANDOFF_APPROVED_QUOTATION,
    sql: SQL_HANDOFF_APPROVED_QUOTATION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `purchase-request-progress` RFQ-list
/// literal. The owner plans this exact statement; the caller executes it on its
/// open unit with the same `[requestId, companyId]` binds.
pub const RD_PROGRESS_REQUEST_RFQS: &str = "procurement_rd_progress_request_rfqs";
const SQL_PROGRESS_REQUEST_RFQS: &str =
    "SELECT id,status,order_id FROM procurement_rfqs WHERE request_id=? AND company_id=? AND status<>'cancelled' ORDER BY updated_at DESC,id DESC";
const READ_PROGRESS_REQUEST_RFQS: NativeReadStatement = NativeReadStatement {
    kind: RD_PROGRESS_REQUEST_RFQS,
    sql: SQL_PROGRESS_REQUEST_RFQS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `rfqs` `linkedRfq` literal. Same owner
/// literal and `[orderId, companyId]` binds.
pub const RD_RFQ_BY_ORDER: &str = "procurement_rd_rfq_by_order";
const SQL_RFQ_BY_ORDER: &str =
    "SELECT id FROM procurement_rfqs WHERE order_id=? AND company_id=?";
const READ_RFQ_BY_ORDER: NativeReadStatement = NativeReadStatement {
    kind: RD_RFQ_BY_ORDER,
    sql: SQL_RFQ_BY_ORDER,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` `billByInvoice` literal.
/// The owner plans this exact statement; the caller executes it on its open unit
/// with the same `[invoiceId, companyId]` binds.
pub const RD_BILL_BY_INVOICE: &str = "procurement_rd_bill_by_invoice";
const SQL_BILL_BY_INVOICE: &str =
    "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=?";
const READ_BILL_BY_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_BILL_BY_INVOICE,
    sql: SQL_BILL_BY_INVOICE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-bills` `workFacts`
/// latest-by-fulfillment literal. The owner plans this exact statement; the
/// caller executes it on its open unit with the same `[fulfillmentId]` bind.
pub const RD_LATEST_BILL_BY_FULFILLMENT: &str = "procurement_rd_latest_bill_by_fulfillment";
const SQL_LATEST_BILL_BY_FULFILLMENT: &str =
    "SELECT id,status FROM procurement_bill_matches WHERE fulfillment_id=? ORDER BY (status<>'returned') DESC,created_at DESC,id DESC LIMIT 1";
const READ_LATEST_BILL_BY_FULFILLMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_LATEST_BILL_BY_FULFILLMENT,
    sql: SQL_LATEST_BILL_BY_FULFILLMENT,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-promises` `detail` promise
/// history literal. The owner plans this exact statement; the caller executes
/// it on its open unit with the same `[orderId]` bind.
pub const RD_PROMISE_HISTORY_BY_ORDER: &str = "procurement_rd_promise_history_by_order";
const SQL_PROMISE_HISTORY_BY_ORDER: &str =
    "SELECT * FROM procurement_delivery_promises WHERE order_id=? ORDER BY order_version DESC";
const READ_PROMISE_HISTORY_BY_ORDER: NativeReadStatement = NativeReadStatement {
    kind: RD_PROMISE_HISTORY_BY_ORDER,
    sql: SQL_PROMISE_HISTORY_BY_ORDER,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-promises` `detail` promise
/// schedule literal. Same owner literal and `[orderId]` bind.
pub const RD_PROMISE_SCHEDULE_BY_ORDER: &str = "procurement_rd_promise_schedule_by_order";
const SQL_PROMISE_SCHEDULE_BY_ORDER: &str =
    "SELECT l.* FROM procurement_delivery_promise_lines l JOIN procurement_delivery_promises h ON h.id=l.promise_id WHERE h.order_id=? ORDER BY h.order_version DESC,l.promised_date,l.ordinal";
const READ_PROMISE_SCHEDULE_BY_ORDER: NativeReadStatement = NativeReadStatement {
    kind: RD_PROMISE_SCHEDULE_BY_ORDER,
    sql: SQL_PROMISE_SCHEDULE_BY_ORDER,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `supplier-promises` `detail` open promise
/// lines literal. Same owner literal and `[orderId]` bind.
pub const RD_OPEN_PROMISE_LINES_BY_ORDER: &str = "procurement_rd_open_promise_lines_by_order";
const SQL_OPEN_PROMISE_LINES_BY_ORDER: &str =
    "SELECT p.* FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id WHERE h.order_id=? ORDER BY p.promised_date,p.ordinal";
const READ_OPEN_PROMISE_LINES_BY_ORDER: NativeReadStatement = NativeReadStatement {
    kind: RD_OPEN_PROMISE_LINES_BY_ORDER,
    sql: SQL_OPEN_PROMISE_LINES_BY_ORDER,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `rfqs` offer-lines detail read. The owner
/// plans this literal; the caller executes it on its open unit with the same
/// single `[rfqId]` bind. This is a pure read with no receipt ledger.
pub const RD_RFQ_OFFER_LINES: &str = "procurement_rd_rfq_offer_lines";
const SQL_RFQ_OFFER_LINES: &str =
    "SELECT l.* FROM procurement_rfq_offer_lines l JOIN procurement_rfq_offers o ON o.id=l.offer_id WHERE o.rfq_id=?";
const READ_RFQ_OFFER_LINES: NativeReadStatement = NativeReadStatement {
    kind: RD_RFQ_OFFER_LINES,
    sql: SQL_RFQ_OFFER_LINES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `read-tail-r34` `rfqScopedRead`
/// detail statement. The owner plans the exact `SELECT r.*` master read; the
/// caller executes it on its open unit with the same
/// `[id, company, branch, branch, department, department]` binds.
pub const RD_RFQ_SCOPED_DETAIL: &str = "procurement_rd_rfq_scoped_detail";
const SQL_RFQ_SCOPED_DETAIL: &str = "SELECT r.* FROM procurement_rfqs r WHERE r.id=? AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?)";
const READ_RFQ_SCOPED_DETAIL: NativeReadStatement = NativeReadStatement {
    kind: RD_RFQ_SCOPED_DETAIL,
    sql: SQL_RFQ_SCOPED_DETAIL,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the TypeScript `read-tail-r34` `rfqScopedRead` list
/// statement. Same owner literal and `[company, branch, branch, department,
/// department]` binds, including the retained `updated_at DESC` order and
/// 100-row limit.
pub const RD_RFQ_SCOPED_LIST: &str = "procurement_rd_rfq_scoped_list";
const SQL_RFQ_SCOPED_LIST: &str = "SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) ORDER BY r.updated_at DESC LIMIT 100";
const READ_RFQ_SCOPED_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_RFQ_SCOPED_LIST,
    sql: SQL_RFQ_SCOPED_LIST,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the TypeScript RFQ attachment source-image read
/// (`read-tail-r45` outer frame, `read-tail-r55` ARRAY heads and the
/// `command-source` RFQ image). The statement projects only Procurement owner
/// tables, so the retired literal is recorded here byte-identically. The caller
/// executes it on its open unit with the same `[id, companyId]` binds and keeps
/// the Commerce/Finance source-image calls outside this statement.
pub const RD_ATTACHMENT_RFQ_SOURCE_IMAGE: &str = "procurement_rd_attachment_rfq_source_image";
const SQL_ATTACHMENT_RFQ_SOURCE_IMAGE: &str = concat!(
    "SELECT (jsonb_build_object('record',to_jsonb(r),\n",
    " 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),\n",
    " 'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),\n",
    " 'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id),\n",
    " 'events',(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_rfq_events event WHERE event.rfq_id=r.id),\n",
    " 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.rfq_id=r.id))))::text image,r.warehouse_id,ARRAY(SELECT product_id FROM procurement_rfq_lines WHERE rfq_id=r.id AND product_id IS NOT NULL) product_ids,ARRAY(SELECT supplier_id FROM procurement_rfq_offers WHERE rfq_id=r.id) supplier_ids,r.order_id,NULL::text invoice_id,ARRAY[]::text[] receipt_ids FROM procurement_rfqs r WHERE r.id=? AND r.company_id=?",
);
const READ_ATTACHMENT_RFQ_SOURCE_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_ATTACHMENT_RFQ_SOURCE_IMAGE,
    sql: SQL_ATTACHMENT_RFQ_SOURCE_IMAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `attachment-read-sources` supplier-bill
/// source image. The owner plans this exact statement; the caller executes it
/// on its open unit with the same `[id, companyId]` binds and keeps the
/// Commerce/Finance source-image calls outside this statement.
pub const RD_ATTACHMENT_BILL_SOURCE_IMAGE: &str = "procurement_rd_attachment_bill_source_image";
const SQL_ATTACHMENT_BILL_SOURCE_IMAGE: &str = concat!(
    "SELECT jsonb_build_object('match',to_jsonb(r),",
    "'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.id) FROM procurement_bill_match_lines l WHERE l.match_id=r.id),",
    "'receipts',(SELECT jsonb_agg(to_jsonb(receipt) ORDER BY receipt.id) FROM procurement_bill_match_receipts receipt WHERE receipt.match_id=r.id),",
    "'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.id) FROM procurement_bill_match_events e WHERE e.match_id=r.id))::text image,",
    "NULL::text warehouse_id,ARRAY[]::text[] product_ids,ARRAY[r.supplier_id] supplier_ids,r.order_id,r.invoice_id,",
    "ARRAY(SELECT fulfillment_id FROM procurement_bill_match_receipts WHERE match_id=r.id UNION SELECT r.fulfillment_id) receipt_ids",
    " FROM procurement_bill_matches r WHERE r.id=? AND r.company_id=?",
);
const READ_ATTACHMENT_BILL_SOURCE_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_ATTACHMENT_BILL_SOURCE_IMAGE,
    sql: SQL_ATTACHMENT_BILL_SOURCE_IMAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `rfqs` detail demand-lines read. The
/// owner plans this exact statement; the caller executes it on its open unit
/// with the same `[rfqId]` bind.
pub const RD_RFQ_DETAIL_LINES: &str = "procurement_rd_rfq_detail_lines";
const SQL_RFQ_DETAIL_LINES: &str = "SELECT * FROM procurement_rfq_lines WHERE rfq_id=? ORDER BY ordinal";
const READ_RFQ_DETAIL_LINES: NativeReadStatement = NativeReadStatement {
    kind: RD_RFQ_DETAIL_LINES,
    sql: SQL_RFQ_DETAIL_LINES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `rfqs` detail event-history read. Same
/// owner literal and `[rfqId]` bind, with the original version ordering.
pub const RD_RFQ_DETAIL_EVENTS: &str = "procurement_rd_rfq_detail_events";
const SQL_RFQ_DETAIL_EVENTS: &str = "SELECT * FROM procurement_rfq_events WHERE rfq_id=? ORDER BY version DESC";
const READ_RFQ_DETAIL_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_RFQ_DETAIL_EVENTS,
    sql: SQL_RFQ_DETAIL_EVENTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `attachments-policy-facts` RFQ
/// descriptor read. The owner plans this exact statement; the caller executes
/// it on its open unit with the same `[id, companyId]` binds.
pub const RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR: &str =
    "procurement_rd_attachment_policy_rfq_descriptor";
const SQL_ATTACHMENT_POLICY_RFQ_DESCRIPTOR: &str =
    "SELECT company_id,branch_id AS branch_id,department_id AS department_id,version AS version FROM procurement_rfqs WHERE id=? AND company_id=?";
const READ_ATTACHMENT_POLICY_RFQ_DESCRIPTOR: NativeReadStatement = NativeReadStatement {
    kind: RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,
    sql: SQL_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,
    bind_count: 2,
    scope: "holding",
};

const READS: &[NativeReadStatement] = &[
    READ_INVOICE_MATCH_FOR_FINANCE,
    READ_REQUEST_QUOTATION,
    READ_OPERATIONAL_ATTACHMENT_BILL_MATCH,
    READ_DOCUMENT_POSTING_MATCHED_BILL,
    READ_BILL_MATCH_RECEIPTS,
    READ_ACTIVE_QUOTATION_COUNT,
    READ_REQUEST_ALLOCATIONS,
    READ_REQUEST_ORDER_LINK,
    READ_BILL_MATCH_VARIANCE,
    READ_BILL_MATCH_RECEIPT_HISTORY,
    READ_INVOICE_POLICY_MATCHING_REQUIRED,
    READ_RECORD_BILL_MATCH_EXISTS,
    READ_RECORD_RFQ_EXISTS,
    READ_BILL_MATCH_EVENTS,
    READ_BILL_MATCH_LINES_FOR_INVOICE,
    READ_POSTED_BILL_MATCH_FOR_INVOICE,
    READ_EMPLOYEE_REQUEST_ORDERED_QUOTATION,
    READ_HANDOFF_APPROVED_QUOTATION,
    READ_PROGRESS_REQUEST_RFQS,
    READ_RFQ_BY_ORDER,
    READ_BILL_BY_INVOICE,
    READ_LATEST_BILL_BY_FULFILLMENT,
    READ_PROMISE_HISTORY_BY_ORDER,
    READ_PROMISE_SCHEDULE_BY_ORDER,
    READ_OPEN_PROMISE_LINES_BY_ORDER,
    READ_RFQ_OFFER_LINES,
    READ_RFQ_SCOPED_DETAIL,
    READ_RFQ_SCOPED_LIST,
    READ_ATTACHMENT_RFQ_SOURCE_IMAGE,
    READ_ATTACHMENT_BILL_SOURCE_IMAGE,
    READ_RFQ_DETAIL_LINES,
    READ_RFQ_DETAIL_EVENTS,
    READ_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,
];

/// Whether a kind is an allow-listed owner read (never a write command).
pub fn is_read(kind: &str) -> bool {
    READS.iter().any(|read| read.kind == kind)
}

/// Resolve an allow-listed owner read by kind.
pub fn read_statement(kind: &str) -> Option<&'static NativeReadStatement> {
    READS.iter().find(|read| read.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_kinds_are_distinct_from_write_kinds() {
        assert!(is_read(RD_INVOICE_MATCH_FOR_FINANCE));
        assert!(is_read(RD_REQUEST_QUOTATION));
        assert!(is_read(RD_OPERATIONAL_ATTACHMENT_BILL_MATCH));
        assert!(is_read(RD_DOCUMENT_POSTING_MATCHED_BILL));
        assert!(is_read(RD_BILL_MATCH_RECEIPTS));
        assert!(is_read(RD_ACTIVE_QUOTATION_COUNT));
        assert!(is_read(RD_REQUEST_ALLOCATIONS));
        assert!(is_read(RD_REQUEST_ORDER_LINK));
        assert!(is_read(RD_BILL_MATCH_VARIANCE));
        assert!(is_read(RD_BILL_MATCH_RECEIPT_HISTORY));
        assert!(is_read(RD_INVOICE_POLICY_MATCHING_REQUIRED));
        assert!(is_read(RD_RECORD_BILL_MATCH_EXISTS));
        assert!(is_read(RD_RECORD_RFQ_EXISTS));
        assert!(is_read(RD_BILL_MATCH_EVENTS));
        assert!(is_read(RD_BILL_MATCH_LINES_FOR_INVOICE));
        assert!(is_read(RD_POSTED_BILL_MATCH_FOR_INVOICE));
        assert!(is_read(RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION));
        assert!(is_read(RD_HANDOFF_APPROVED_QUOTATION));
        assert!(is_read(RD_PROGRESS_REQUEST_RFQS));
        assert!(is_read(RD_RFQ_BY_ORDER));
        assert!(is_read(RD_BILL_BY_INVOICE));
        assert!(is_read(RD_LATEST_BILL_BY_FULFILLMENT));
        assert!(is_read(RD_PROMISE_HISTORY_BY_ORDER));
        assert!(is_read(RD_PROMISE_SCHEDULE_BY_ORDER));
        assert!(is_read(RD_OPEN_PROMISE_LINES_BY_ORDER));
        assert!(is_read(RD_RFQ_OFFER_LINES));
        assert!(is_read(RD_RFQ_SCOPED_DETAIL));
        assert!(is_read(RD_RFQ_SCOPED_LIST));
        assert!(is_read(RD_ATTACHMENT_RFQ_SOURCE_IMAGE));
        assert!(is_read(RD_ATTACHMENT_BILL_SOURCE_IMAGE));
        assert!(is_read(RD_RFQ_DETAIL_LINES));
        assert!(is_read(RD_RFQ_DETAIL_EVENTS));
        assert!(is_read(RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR));
        assert!(!is_read("procurement_stmt_1"));
        assert!(read_statement("not_a_native_read").is_none());
    }

    #[test]
    fn entrypoint_read_plans_are_ledger_free_and_bounded() {
        for (kind, binds, table) in [
            (
                RD_INVOICE_MATCH_FOR_FINANCE,
                2usize,
                "procurement_bill_matches",
            ),
            (RD_REQUEST_QUOTATION, 2usize, "procurement_rfqs"),
            (
                RD_OPERATIONAL_ATTACHMENT_BILL_MATCH,
                2usize,
                "procurement_bill_matches",
            ),
            (
                RD_DOCUMENT_POSTING_MATCHED_BILL,
                2usize,
                "procurement_bill_matches",
            ),
            (
                RD_BILL_MATCH_RECEIPTS,
                1usize,
                "procurement_bill_match_receipts",
            ),
            (
                RD_ACTIVE_QUOTATION_COUNT,
                1usize,
                "procurement_rfqs",
            ),
            (
                RD_REQUEST_ALLOCATIONS,
                1usize,
                "procurement_rfq_lines",
            ),
            (
                RD_REQUEST_ORDER_LINK,
                2usize,
                "procurement_request_orders",
            ),
            (
                RD_BILL_MATCH_VARIANCE,
                1usize,
                "procurement_bill_match_lines",
            ),
            (
                RD_BILL_MATCH_RECEIPT_HISTORY,
                1usize,
                "procurement_bill_match_receipts",
            ),
            (
                RD_INVOICE_POLICY_MATCHING_REQUIRED,
                1usize,
                "procurement_invoice_policies",
            ),
            (
                RD_RECORD_BILL_MATCH_EXISTS,
                1usize,
                "procurement_bill_matches",
            ),
            (RD_RECORD_RFQ_EXISTS, 1usize, "procurement_rfqs"),
            (
                RD_BILL_MATCH_EVENTS,
                1usize,
                "procurement_bill_match_events",
            ),
            (
                RD_BILL_MATCH_LINES_FOR_INVOICE,
                2usize,
                "procurement_bill_match_lines",
            ),
            (
                RD_POSTED_BILL_MATCH_FOR_INVOICE,
                2usize,
                "procurement_bill_matches",
            ),
            (
                RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION,
                2usize,
                "procurement_rfqs",
            ),
            (RD_HANDOFF_APPROVED_QUOTATION, 2usize, "procurement_rfqs"),
            (
                RD_PROGRESS_REQUEST_RFQS,
                2usize,
                "procurement_rfqs",
            ),
            (RD_RFQ_BY_ORDER, 2usize, "procurement_rfqs"),
            (
                RD_BILL_BY_INVOICE,
                2usize,
                "procurement_bill_matches",
            ),
            (
                RD_LATEST_BILL_BY_FULFILLMENT,
                1usize,
                "procurement_bill_matches",
            ),
            (
                RD_PROMISE_HISTORY_BY_ORDER,
                1usize,
                "procurement_delivery_promises",
            ),
            (
                RD_PROMISE_SCHEDULE_BY_ORDER,
                1usize,
                "procurement_delivery_promise_lines",
            ),
            (
                RD_OPEN_PROMISE_LINES_BY_ORDER,
                1usize,
                "procurement_open_promise_lines",
            ),
            (RD_RFQ_SCOPED_DETAIL, 6usize, "procurement_rfqs"),
            (RD_RFQ_SCOPED_LIST, 5usize, "procurement_rfqs"),
            (
                RD_ATTACHMENT_RFQ_SOURCE_IMAGE,
                2usize,
                "procurement_rfqs",
            ),
            (
                RD_ATTACHMENT_BILL_SOURCE_IMAGE,
                2usize,
                "procurement_bill_matches",
            ),
            (RD_RFQ_DETAIL_LINES, 1usize, "procurement_rfq_lines"),
            (RD_RFQ_DETAIL_EVENTS, 1usize, "procurement_rfq_events"),
            (
                RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,
                2usize,
                "procurement_rfqs",
            ),
        ] {
            let read = read_statement(kind).expect("read kind");
            let upper = read.sql.to_ascii_uppercase();
            assert!(upper.starts_with("SELECT"));
            // Keyword tokens, not bare substrings: an `updated_at` column is a
            // read projection, not an UPDATE statement.
            let tokens: Vec<&str> = upper
                .split(|c: char| !c.is_ascii_alphanumeric())
                .filter(|token| !token.is_empty())
                .collect();
            for write in ["INSERT", "UPDATE", "DELETE"] {
                assert!(!tokens.contains(&write), "read kind {kind} carries write keyword {write}");
            }
            assert_eq!(read.bind_count, binds);
            assert_eq!(read.sql.matches('?').count(), binds);
            assert!(read.sql.contains(table));
            assert!(is_read(kind));
        }
    }

    #[test]
    fn operational_attachment_bill_match_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_OPERATIONAL_ATTACHMENT_BILL_MATCH).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT company_id,branch_id,department_id,version FROM procurement_bill_matches WHERE id=? AND company_id=?"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_OPERATIONAL_ATTACHMENT_BILL_MATCH));
    }

    #[test]
    fn document_posting_matched_bill_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_DOCUMENT_POSTING_MATCHED_BILL).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='invoiced'"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_DOCUMENT_POSTING_MATCHED_BILL));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn active_quotation_count_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_ACTIVE_QUOTATION_COUNT).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT count(*) n FROM procurement_rfqs WHERE request_id=? AND status<>'cancelled'"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_ACTIVE_QUOTATION_COUNT));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn request_allocations_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_REQUEST_ALLOCATIONS).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT l.request_item_ordinal ordinal,COALESCE(sum(l.request_quantity_milli),0) allocated_milli FROM procurement_rfq_lines l JOIN procurement_rfqs r ON r.id=l.rfq_id WHERE r.request_id=? AND r.status<>'cancelled' GROUP BY l.request_item_ordinal"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_REQUEST_ALLOCATIONS));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn request_order_link_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_REQUEST_ORDER_LINK).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT request_id FROM procurement_request_orders WHERE request_id=? AND order_id=?"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_REQUEST_ORDER_LINK));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn bill_match_variance_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_BILL_MATCH_VARIANCE).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT id FROM procurement_bill_match_lines WHERE match_id=? AND subtotal_minor<>expected_subtotal_minor LIMIT 1"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BILL_MATCH_VARIANCE));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn bill_match_receipts_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_BILL_MATCH_RECEIPTS).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT * FROM procurement_bill_match_receipts WHERE match_id=? ORDER BY id"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BILL_MATCH_RECEIPTS));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn bill_match_receipt_history_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_BILL_MATCH_RECEIPT_HISTORY).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT br.match_id id FROM procurement_bill_match_receipts br WHERE br.fulfillment_id=? LIMIT 1"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BILL_MATCH_RECEIPT_HISTORY));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn invoice_policy_matching_required_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_INVOICE_POLICY_MATCHING_REQUIRED).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT 1 FROM procurement_invoice_policies WHERE company_id=? AND matching_mode='required'"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_INVOICE_POLICY_MATCHING_REQUIRED));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn record_bill_match_exists_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_RECORD_BILL_MATCH_EXISTS).expect("read kind");
        assert_eq!(read.sql, "SELECT 1 FROM procurement_bill_matches WHERE id=?");
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_RECORD_BILL_MATCH_EXISTS));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn record_rfq_exists_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_RECORD_RFQ_EXISTS).expect("read kind");
        assert_eq!(read.sql, "SELECT 1 FROM procurement_rfqs WHERE id=?");
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_RECORD_RFQ_EXISTS));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn bill_match_events_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_BILL_MATCH_EVENTS).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT * FROM procurement_bill_match_events WHERE match_id=? ORDER BY version DESC"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BILL_MATCH_EVENTS));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn bill_match_lines_for_invoice_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_BILL_MATCH_LINES_FOR_INVOICE).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT l.subtotal_minor,l.tax_minor FROM procurement_bill_match_lines l JOIN procurement_bill_matches m ON m.id=l.match_id WHERE m.invoice_id=? AND m.status='posted' AND l.fulfillment_line_id=?"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BILL_MATCH_LINES_FOR_INVOICE));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn posted_bill_match_for_invoice_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_POSTED_BILL_MATCH_FOR_INVOICE).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=? AND status='posted'"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_POSTED_BILL_MATCH_FOR_INVOICE));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn employee_request_ordered_quotation_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT id,order_id FROM procurement_rfqs WHERE request_id=? AND order_id=? AND status='ordered'"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn handoff_approved_quotation_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_HANDOFF_APPROVED_QUOTATION).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT id FROM procurement_rfqs WHERE request_id=? AND id=? AND status='approved'"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_HANDOFF_APPROVED_QUOTATION));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn progress_request_rfqs_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_PROGRESS_REQUEST_RFQS).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT id,status,order_id FROM procurement_rfqs WHERE request_id=? AND company_id=? AND status<>'cancelled' ORDER BY updated_at DESC,id DESC"
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_PROGRESS_REQUEST_RFQS));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn rfq_by_order_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_RFQ_BY_ORDER).expect("read kind");
        assert_eq!(read.sql, "SELECT id FROM procurement_rfqs WHERE order_id=? AND company_id=?");
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_RFQ_BY_ORDER));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn bill_by_invoice_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_BILL_BY_INVOICE).expect("read kind");
        assert_eq!(read.sql, "SELECT * FROM procurement_bill_matches WHERE invoice_id=? AND company_id=?");
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_BILL_BY_INVOICE));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn latest_bill_by_fulfillment_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_LATEST_BILL_BY_FULFILLMENT).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT id,status FROM procurement_bill_matches WHERE fulfillment_id=? ORDER BY (status<>'returned') DESC,created_at DESC,id DESC LIMIT 1"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_LATEST_BILL_BY_FULFILLMENT));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn promise_history_by_order_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_PROMISE_HISTORY_BY_ORDER).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT * FROM procurement_delivery_promises WHERE order_id=? ORDER BY order_version DESC"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_PROMISE_HISTORY_BY_ORDER));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn promise_schedule_by_order_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_PROMISE_SCHEDULE_BY_ORDER).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT l.* FROM procurement_delivery_promise_lines l JOIN procurement_delivery_promises h ON h.id=l.promise_id WHERE h.order_id=? ORDER BY h.order_version DESC,l.promised_date,l.ordinal"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_PROMISE_SCHEDULE_BY_ORDER));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn open_promise_lines_by_order_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_OPEN_PROMISE_LINES_BY_ORDER).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT p.* FROM procurement_open_promise_lines p JOIN procurement_delivery_promises h ON h.id=p.promise_id WHERE h.order_id=? ORDER BY p.promised_date,p.ordinal"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_OPEN_PROMISE_LINES_BY_ORDER));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn rfq_offer_lines_plan_matches_retired_typescript_literal() {
        let read = read_statement(RD_RFQ_OFFER_LINES).expect("read kind");
        assert_eq!(
            read.sql,
            "SELECT l.* FROM procurement_rfq_offer_lines l JOIN procurement_rfq_offers o ON o.id=l.offer_id WHERE o.rfq_id=?"
        );
        assert_eq!(read.bind_count, 1);
        assert_eq!(read.sql.matches('?').count(), 1);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_RFQ_OFFER_LINES));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn rfq_scoped_reads_match_retired_typescript_literals() {
        let detail = read_statement(RD_RFQ_SCOPED_DETAIL).expect("read kind");
        assert_eq!(
            detail.sql,
            "SELECT r.* FROM procurement_rfqs r WHERE r.id=? AND r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?)"
        );
        assert_eq!(detail.bind_count, 6);
        assert_eq!(detail.sql.matches('?').count(), 6);
        assert_eq!(detail.scope, "holding");
        assert!(is_read(RD_RFQ_SCOPED_DETAIL));

        let list = read_statement(RD_RFQ_SCOPED_LIST).expect("read kind");
        assert_eq!(
            list.sql,
            "SELECT r.* FROM procurement_rfqs r WHERE r.company_id=? AND (?::text IS NULL OR r.branch_id=?) AND (?::text IS NULL OR r.department_id=?) ORDER BY r.updated_at DESC LIMIT 100"
        );
        assert_eq!(list.bind_count, 5);
        assert_eq!(list.sql.matches('?').count(), 5);
        assert_eq!(list.scope, "holding");
        assert!(is_read(RD_RFQ_SCOPED_LIST));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn attachment_rfq_source_image_matches_retired_typescript_literal() {
        let read = read_statement(RD_ATTACHMENT_RFQ_SOURCE_IMAGE).expect("read kind");
        assert_eq!(
            read.sql,
            concat!(
                "SELECT (jsonb_build_object('record',to_jsonb(r),\n",
                " 'lines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_lines line WHERE line.rfq_id=r.id),\n",
                " 'offers',(SELECT jsonb_agg(to_jsonb(offer) ORDER BY offer.id) FROM procurement_rfq_offers offer WHERE offer.rfq_id=r.id),\n",
                " 'offerLines',(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.id) FROM procurement_rfq_offer_lines line JOIN procurement_rfq_offers offer ON offer.id=line.offer_id WHERE offer.rfq_id=r.id),\n",
                " 'events',(SELECT jsonb_agg(to_jsonb(event) ORDER BY event.id) FROM procurement_rfq_events event WHERE event.rfq_id=r.id),\n",
                " 'handoffs',(SELECT jsonb_agg(to_jsonb(binding) ORDER BY binding.request_id,binding.order_id) FROM procurement_request_orders binding WHERE binding.rfq_id=r.id))))::text image,r.warehouse_id,ARRAY(SELECT product_id FROM procurement_rfq_lines WHERE rfq_id=r.id AND product_id IS NOT NULL) product_ids,ARRAY(SELECT supplier_id FROM procurement_rfq_offers WHERE rfq_id=r.id) supplier_ids,r.order_id,NULL::text invoice_id,ARRAY[]::text[] receipt_ids FROM procurement_rfqs r WHERE r.id=? AND r.company_id=?",
            )
        );
        assert_eq!(read.bind_count, 2);
        assert_eq!(read.sql.matches('?').count(), 2);
        assert_eq!(read.scope, "holding");
        assert!(is_read(RD_ATTACHMENT_RFQ_SOURCE_IMAGE));
        assert!(!is_read("procurement_stmt_1"));
    }

    #[test]
    fn r46_owner_read_plans_match_retired_typescript_literals() {
        for (kind, sql) in [
            (
                RD_ATTACHMENT_BILL_SOURCE_IMAGE,
                concat!(
                    "SELECT jsonb_build_object('match',to_jsonb(r),",
                    "'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.id) FROM procurement_bill_match_lines l WHERE l.match_id=r.id),",
                    "'receipts',(SELECT jsonb_agg(to_jsonb(receipt) ORDER BY receipt.id) FROM procurement_bill_match_receipts receipt WHERE receipt.match_id=r.id),",
                    "'events',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.id) FROM procurement_bill_match_events e WHERE e.match_id=r.id))::text image,",
                    "NULL::text warehouse_id,ARRAY[]::text[] product_ids,ARRAY[r.supplier_id] supplier_ids,r.order_id,r.invoice_id,",
                    "ARRAY(SELECT fulfillment_id FROM procurement_bill_match_receipts WHERE match_id=r.id UNION SELECT r.fulfillment_id) receipt_ids",
                    " FROM procurement_bill_matches r WHERE r.id=? AND r.company_id=?",
                ),
            ),
            (
                RD_RFQ_DETAIL_LINES,
                "SELECT * FROM procurement_rfq_lines WHERE rfq_id=? ORDER BY ordinal",
            ),
            (
                RD_RFQ_DETAIL_EVENTS,
                "SELECT * FROM procurement_rfq_events WHERE rfq_id=? ORDER BY version DESC",
            ),
            (
                RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR,
                "SELECT company_id,branch_id AS branch_id,department_id AS department_id,version AS version FROM procurement_rfqs WHERE id=? AND company_id=?",
            ),
        ] {
            let read = read_statement(kind).expect("read kind");
            assert_eq!(read.sql, sql, "kind {kind}");
            assert_eq!(read.bind_count, sql.matches('?').count());
            assert_eq!(read.scope, "holding");
            assert!(is_read(kind));
        }
    }
}
