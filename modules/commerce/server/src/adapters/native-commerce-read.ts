import 'server-only';
import { Agent, request as httpRequest } from 'node:http';
import { executeNativeRun } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';

/** Allow-listed settings read kinds resolved by the mounted owner command-plan route. */
export const RD_SETTINGS_BY_COMPANY = 'commerce_rd_settings_by_company';
export const RD_CURRENCY_BY_COMPANY = 'commerce_rd_currency_by_company';
export const RD_POSTING_MAPPING_STATE = 'commerce_rd_posting_mapping_state';

/** Allow-listed product-config read kinds resolved by the mounted owner command-plan route. */
export const RD_PRODUCT_PAGE_ROWS = 'commerce_rd_product_page_rows';
export const RD_PRODUCT_MASTER_ROWS = 'commerce_rd_product_master_rows';
export const RD_PRODUCT_ACTIVE = 'commerce_rd_product_active';
export const RD_PRODUCT_ACTIVE_OPTIONS = 'commerce_rd_product_active_options';
export const RD_PRODUCT_MASTER_DETAIL = 'commerce_rd_product_master_detail';
export const RD_PRODUCT_POINT = 'commerce_rd_product_point';

/** Allow-listed r28 Inventory count product selectors resolved by the mounted owner command-plan route. */
export const RD_COUNT_ACTIVE_STOCK_PRODUCTS = 'commerce_rd_count_active_stock_products';
export const RD_COUNT_ACTIVE_PRODUCTS = 'commerce_rd_count_active_products';

/** Allow-listed r27 posting-setup settings-image reads resolved by the mounted owner command-plan route. */
export const RD_EXPENSE_SETTINGS_IMAGE = 'commerce_rd_expense_settings_image';
export const RD_MFG_EXISTING_SETTINGS_IMAGE = 'commerce_rd_mfg_existing_settings_image';

/** Allow-listed r30 posting-setup receipt-image reads resolved by the mounted owner command-plan route. */
export const RD_EXPENSE_RECEIPT_IMAGE = 'commerce_rd_expense_receipt_image';
export const RD_MFG_EXISTING_RECEIPT_IMAGE = 'commerce_rd_mfg_existing_receipt_image';
export const RD_EXPENSE_RECEIPT_SOURCE_IMAGE = 'commerce_rd_expense_receipt_source_image';

/** Allow-listed r26 attachment source-image reads resolved by the mounted owner command-plan route. */
export const RD_SUPPORT_ORDER_SOURCE_IMAGE = 'commerce_rd_support_order_source_image';
export const RD_CRM_ORDER_SOURCE_IMAGE = 'commerce_rd_crm_order_source_image';

/** Owner kinds for the r25 settlement-line composite source fragments. */
export const RD_SALES_SETTLEMENT_LINES = 'commerce_rd_sales_settlement_lines';
export const RD_SUPPLY_SETTLEMENT_LINES = 'commerce_rd_supply_settlement_lines';

/** Allow-listed r15 owner schema-ready probes resolved by the mounted command-plan route. */
export const RD_BILLING_TEST_FINANCE_SCHEMA = 'commerce_rd_billing_test_finance_schema';
export const RD_MFG_EXISTING_POSTING_SCHEMA = 'commerce_rd_mfg_existing_posting_schema';

/** Allow-listed legacy attachment owner scope read. */
export const RD_LEGACY_ATTACHMENT_SCOPE = 'commerce_rd_legacy_attachment_scope';

/** Allow-listed expense-posting prerequisite settings-source read. */
export const RD_EXPENSE_PREREQUISITE_SETTINGS_SOURCE = 'commerce_rd_expense_prerequisite_settings_source';

/** Allow-listed supplier-bill attachment receipt-id read. */

/** Allow-listed fixed Commerce→Inventory stock rowset. */
export const RD_STOCK_BY_WAREHOUSE_PRODUCT = 'commerce_rd_stock_by_warehouse_product';

/** Allow-listed Service refund cash account/source rowsets. */
export const RD_SERVICE_REFUND_CASH_ACCOUNTS = 'commerce_rd_service_refund_cash_accounts';
export const RD_REFUND_CASH_ACCOUNTS = 'commerce_rd_refund_cash_accounts';
export const RD_SERVICE_REFUND_CASH_SOURCE = 'commerce_rd_service_refund_cash_source';
export const RD_GUARD_SERVICE_REFUND_CASH_SOURCE = 'commerce_rd_guard_service_refund_cash_source';

/** Allow-listed POS private-image product reads. */
export const RD_POS_PRODUCT_VERSION = 'commerce_rd_pos_product_version';
export const RD_POS_PRODUCT_IMAGE = 'commerce_rd_pos_product_image';

/** Allow-listed owner-local landed-cost reads. */
export const RD_LANDED_COST_RECEIPT_LINES = 'commerce_rd_landed_cost_receipt_lines';
export const RD_LANDED_COST_POSTING_CONFIG = 'commerce_rd_landed_cost_posting_config';

/** Allow-listed transit guard predicates owned by the native Commerce plan registry. */
export const RD_TRANSIT_ACTIVE_LOCATION = 'commerce_rd_transit_active_location';
export const RD_TRANSIT_PRODUCT_VERSION = 'commerce_rd_transit_product_version';

/** Allow-listed caller-unit Commerce guard predicates. */
export const RD_GUARD_WAREHOUSE_PRODUCT_ACTIVE = 'commerce_rd_guard_warehouse_product_active';
export const RD_GUARD_RETURN_LINE_REMAINING = 'commerce_rd_guard_return_line_remaining';
export const RD_GUARD_ORDER_LINE_FULFILLABLE = 'commerce_rd_guard_order_line_fulfillable';
export const RD_GUARD_FULFILLMENT_INVOICE_ABSENT = 'commerce_rd_guard_fulfillment_invoice_absent';
export const RD_GUARD_RETURN_REQUESTED_VERSION = 'commerce_rd_guard_return_requested_version';
export const RD_GUARD_PRODUCT_ACTIVE_VERSION = 'commerce_rd_guard_product_active_version';
export const RD_GUARD_PRODUCT_COMPANY_ACTIVE = 'commerce_rd_guard_product_company_active';
export const RD_GUARD_WAREHOUSE_VERSION_ACTIVE = 'commerce_rd_guard_warehouse_version_active';
export const RD_GUARD_WAREHOUSE_COMPANY_ACTIVE = 'commerce_rd_guard_warehouse_company_active';
export const RD_GUARD_WAREHOUSE_BRANCH_VERSION_ACTIVE = 'commerce_rd_guard_warehouse_branch_version_active';
export const RD_GUARD_PRODUCT_COMPANY_VERSION = 'commerce_rd_guard_product_company_version';
export const RD_GUARD_WAREHOUSE_COMPANY_BRANCH_VERSION = 'commerce_rd_guard_warehouse_company_branch_version';

/** Allow-listed Commerce stock guard predicates. */
export const RD_GUARD_STOCK_ABSENT = 'commerce_rd_guard_stock_absent';
export const RD_GUARD_STOCK_VERSION = 'commerce_rd_guard_stock_version';
export const RD_GUARD_STOCK_SNAPSHOT = 'commerce_rd_guard_stock_snapshot';
export const RD_GUARD_STOCK_ISSUE = 'commerce_rd_guard_stock_issue';
export const RD_GUARD_STOCK_RESERVE_AVAILABILITY = 'commerce_rd_guard_stock_reserve_availability';
export const RD_GUARD_STOCK_WAREHOUSE_EMPTY = 'commerce_rd_guard_stock_warehouse_empty';

/** Allow-listed refund cash/foreign-credit guards and Service owner-shape probe. */
export const RD_GUARD_REFUND_CASH_ACCOUNT = 'commerce_rd_guard_refund_cash_account';
export const RD_GUARD_REFUND_FOREIGN_CREDIT = 'commerce_rd_guard_refund_foreign_credit';
export const RD_SERVICE_REFUND_CASH_OWNER_SHAPE = 'commerce_rd_service_refund_cash_owner_shape';

/** Allow-listed flow-routing readiness witnesses and parent lookup. */
export const RD_FLOW_DEFINITIONS_READY = 'commerce_rd_flow_definitions_ready';
export const RD_FLOW_DEFINITIONS_STOCK_GL = 'commerce_rd_flow_definitions_stock_gl';
export const RD_FLOW_PARENT = 'commerce_rd_flow_parent';

/** Follow-up closed-renderer and fixed-rowset read kinds. */
export const RD_RECORD_SOURCE_ORDER = 'commerce_rd_record_source_order';
export const RD_GUARD_RECORD_SOURCE_ORDER = 'commerce_rd_guard_record_source_order';
export const RD_MASTER_PRODUCT_SOURCE = 'commerce_rd_master_product_source';
export const RD_MASTER_WAREHOUSE_SOURCE = 'commerce_rd_master_warehouse_source';
export const RD_WORK_REFERENCE_ORDERS = 'commerce_rd_work_reference_orders';
export const RD_GUARD_MFG_INVENTORY_MAPPING = 'commerce_rd_guard_mfg_inventory_mapping';
export const RD_GUARD_MFG_FUNCTIONAL_CURRENCY = 'commerce_rd_guard_mfg_functional_currency';
export const RD_INVOICE_GOODS_CARRYING = 'commerce_rd_invoice_goods_carrying';
export const RD_GUARD_INVOICE_GOODS_CARRYING = 'commerce_rd_guard_invoice_goods_carrying';
export const RD_WORK_FULFILLMENTS_ROWS = 'commerce_rd_work_fulfillments_rows';
export const RD_QUALITY_ORIGIN_ROW = 'commerce_rd_quality_origin_row';
export const RD_LANDED_COST_RECEIPT = 'commerce_rd_landed_cost_receipt';
export const RD_SUPPLIER_BILL_MATCH_RECEIPT_IDS = 'commerce_rd_supplier_bill_match_receipt_ids';
export const RD_SUPPLIER_BILL_MATCH_RECEIPT_IDS_ACTIVE = 'commerce_rd_supplier_bill_match_receipt_ids_active';
export const RD_INITIAL_STOCK_SOURCE = 'commerce_rd_initial_stock_source';
export const RD_MFG_INITIAL_STOCK_SOURCE = 'commerce_rd_mfg_initial_stock_source';
export const RD_SERVICE_INITIAL_STOCK_SOURCE = 'commerce_rd_service_initial_stock_source';
export const RD_POS_INITIAL_STOCK_SOURCE = 'commerce_rd_pos_initial_stock_source';
export const RD_GUARD_ORDER_STATE = 'commerce_rd_guard_order_state';
export const RD_GUARD_ORDER_STATES = 'commerce_rd_guard_order_states';
export const RD_PURCHASE_REQUEST_ORDER_ROWS = 'commerce_rd_purchase_request_order_rows';
export const RD_GUARD_PURCHASE_ORDER_VERSION = 'commerce_rd_guard_purchase_order_version';
export const RD_GUARD_RETURN_INVOICE_UNREJECTED = 'commerce_rd_guard_return_invoice_unrejected';
export const RD_GUARD_RETURN_PENDING_APPROVED = 'commerce_rd_guard_return_pending_approved';
export const RD_RETURN_CREDIT_ACCOUNT_TOTALS = 'commerce_rd_return_credit_account_totals';
export const RD_BILLING_TEST_ENTRY = 'commerce_rd_billing_test_entry';
export const RD_BILLING_TEST_SOURCE_KEY = 'commerce_rd_billing_test_source_key';
export const RD_BILLING_TEST_TOTALS = 'commerce_rd_billing_test_totals';
export const RD_BILLING_TEST_BALANCE = 'commerce_rd_billing_test_balance';
export const RD_POLICY_COMMERCE_ORDER = 'commerce_rd_policy_commerce_order';
export const RD_POLICY_COMMERCE_ORDER_DELIVERY = 'commerce_rd_policy_commerce_order_delivery';
export const RD_POLICY_COMMERCE_RETURN = 'commerce_rd_policy_commerce_return';
export const RD_POLICY_PURCHASE_ORDER_DESCRIPTOR = 'commerce_rd_policy_purchase_order_descriptor';
export const RD_ATTACHMENT_WITNESS_ORDER = 'commerce_rd_attachment_witness_order';
export const RD_ATTACHMENT_WITNESS_FULFILLMENT = 'commerce_rd_attachment_witness_fulfillment';
export const RD_ATTACHMENT_WITNESS_RETURN = 'commerce_rd_attachment_witness_return';
export const RD_GUARD_ATTACHMENT_SOURCE_ORDER = 'commerce_rd_guard_attachment_source_order';
export const RD_GUARD_ATTACHMENT_SOURCE_FULFILLMENT = 'commerce_rd_guard_attachment_source_fulfillment';
export const RD_GUARD_ATTACHMENT_SOURCE_RETURN = 'commerce_rd_guard_attachment_source_return';
export const RD_STOCK_AVAILABLE_ROWS = 'commerce_rd_stock_available_rows';
export const RD_STOCK_SERVICE_ROW = 'commerce_rd_stock_service_row';
export const RD_GUARD_STOCK_AVAILABLE = 'commerce_rd_guard_stock_available';
export const RD_COUNT_STOCK_OPTIONS = 'commerce_rd_count_stock_options';
export const RD_TRANSFER_STOCK_AVAILABLE = 'commerce_rd_transfer_stock_available';
export const RD_TRANSFER_STOCK_SOURCE = 'commerce_rd_transfer_stock_source';
export const RD_GUARD_TRANSFER_STOCK_SNAPSHOT = 'commerce_rd_guard_transfer_stock_snapshot';
export const RD_PRODUCTION_STOCK_AVAILABLE = 'commerce_rd_production_stock_available';

/** Allow-listed billing-correction open-return probe. */
export const RD_BILLING_CORRECTION_EXTERNAL_CREDIT = 'commerce_rd_billing_correction_external_credit';

/** Allow-listed POS full active-warehouses read. */
export const RD_POS_WAREHOUSES_ALL = 'commerce_rd_pos_warehouses_all';

/** Allow-listed existing Manufacturing posting confirmation-image read. */
export const RD_MFG_EXISTING_POSTING_CONFIRMATION_IMAGE = 'commerce_rd_mfg_existing_posting_confirmation_image';

/** Allow-listed sales delivery-notification line read. */
export const RD_SALES_NOTIFICATION_LINES = 'commerce_rd_sales_notification_lines';

/** Allow-listed purchase-control source/return-line reads. */
export const RD_PURCHASE_CONTROL_ORDER = 'commerce_rd_purchase_control_order';
export const RD_PURCHASE_CONTROL_INVOICE = 'commerce_rd_purchase_control_invoice';
export const RD_PURCHASE_CONTROL_RETURN_LINES = 'commerce_rd_purchase_control_return_lines';

/** Allow-listed initial physical-count master reads. */
export const RD_INITIAL_COUNT_WAREHOUSES = 'commerce_rd_initial_count_warehouses';
export const RD_INITIAL_COUNT_STOCK_PRODUCT = 'commerce_rd_initial_count_stock_product';

/** Allow-listed PMS owner-local product/warehouse reads. */
export const RD_PMS_PRODUCT_OPTIONS = 'commerce_rd_pms_product_options';
export const RD_PMS_WAREHOUSE_ID = 'commerce_rd_pms_warehouse_id';
export const RD_PMS_PRODUCT_WAREHOUSE_SCOPE = 'commerce_rd_pms_product_warehouse_scope';

/** Allow-listed attachment product source image read. */
export const RD_ATTACHMENT_PRODUCT_IMAGE = 'commerce_rd_attachment_product_image';

/** Allow-listed executive order-evidence plans (closed metric variants). */
export const RD_EXEC_SALES_ORDERS_EVIDENCE = 'commerce_rd_exec_sales_orders_evidence';
export const RD_EXEC_SALES_CANCELLATIONS_EVIDENCE = 'commerce_rd_exec_sales_cancellations_evidence';
export const RD_EXEC_SALES_CANCELLATION_VALUE_EVIDENCE = 'commerce_rd_exec_sales_cancellation_value_evidence';
export const RD_EXEC_SALES_FULFILLMENT_EVIDENCE = 'commerce_rd_exec_sales_fulfillment_evidence';

/** Owner kinds for the inline Inventory/executive projection fragments. */
export const RD_PROJECTION_ORDER_LINES = 'commerce_rd_projection_order_lines';
export const RD_PROJECTION_PRODUCTS = 'commerce_rd_projection_products';
export const RD_PROJECTION_RETURN_LINES = 'commerce_rd_projection_return_lines';
export const RD_PROJECTION_RETURN_LOT_ALLOCATIONS = 'commerce_rd_projection_return_lot_allocations';

/** Allow-listed attachment policy descriptor reads. */
export const RD_POLICY_PURCHASE_RECEIPT = 'commerce_rd_policy_purchase_receipt';
export const RD_POLICY_FULFILLMENT = 'commerce_rd_policy_fulfillment';
export const RD_POLICY_PRODUCT = 'commerce_rd_policy_product';

/** Allow-listed Commerce posting-prerequisite state witness. */
export const RD_POSTING_PREREQUISITE_STATE = 'commerce_rd_posting_prerequisite_state';

/** Allow-listed posting/flow receipt replays and the posting-absence guard. */
export const RD_POSTING_RECEIPT = 'commerce_rd_posting_receipt';
export const RD_POSTING_RECEIPT_RECORD = 'commerce_rd_posting_receipt_record';
export const RD_MFG_INITIALIZED_RECEIPT = 'commerce_rd_mfg_initialized_receipt';
export const RD_COMMAND_RECEIPT = 'commerce_rd_command_receipt';
export const RD_FLOW_ASSIGN_RECEIPT = 'commerce_rd_flow_assign_receipt';
export const RD_GUARD_POSTING_ABSENT = 'commerce_rd_guard_posting_absent';
export const RD_POSTING_HISTORY_STATE = 'commerce_rd_posting_history_state';

/** Allow-listed inventory attachment image reads. */
export const RD_INVENTORY_ATTACHMENT_WAREHOUSES = 'commerce_rd_inventory_attachment_warehouses';
export const RD_INVENTORY_ATTACHMENT_PRODUCTS = 'commerce_rd_inventory_attachment_products';
export const RD_INVENTORY_ATTACHMENT_STOCK = 'commerce_rd_inventory_attachment_stock';
export const RD_INVENTORY_ATTACHMENT_RECEIPT = 'commerce_rd_inventory_attachment_receipt';

/** Allow-listed workspace-record Commerce order existence probe. */
export const RD_WORKSPACE_ORDER_EXISTS = 'commerce_rd_workspace_order_exists';

/** Allow-listed order source-id lookup. */
export const RD_ORDER_BY_SOURCE_ID = 'commerce_rd_order_by_source_id';
export const RD_ORDER_READ_HISTORY = 'commerce_rd_order_read_history';
export const RD_ORDER_READ_FULFILLMENT_EVIDENCE = 'commerce_rd_order_read_fulfillment_evidence';
export const RD_ORDER_READ_CUSTOMER_NOTIFICATIONS = 'commerce_rd_order_read_customer_notifications';
export const RD_ORDER_READ_NOTIFICATION_SETTINGS = 'commerce_rd_order_read_notification_settings';

/** Allow-listed r16 order/fulfillment/return source reads. */
export const RD_ORDER_LINE_BY_ORDER = 'commerce_rd_order_line_by_order';
export const RD_FULFILLMENT_LINE_SOURCE = 'commerce_rd_fulfillment_line_source';
export const RD_RETURN_FULFILLMENT_LINE_TOTALS = 'commerce_rd_return_fulfillment_line_totals';
export const RD_RETURN_ALLOCATION_TOTALS = 'commerce_rd_return_allocation_totals';
export const RD_RETURN_LINES_EVIDENCE = 'commerce_rd_return_lines_evidence';
export const RD_FULFILLMENT_BY_ORDER = 'commerce_rd_fulfillment_by_order';
export const RD_ORDER_LINE_PRODUCT = 'commerce_rd_order_line_product';
export const RD_ORDER_LINE_FULFILLMENT_TOTALS = 'commerce_rd_order_line_fulfillment_totals';
export const RD_FULFILLMENT = 'commerce_rd_fulfillment';
export const RD_FULFILLMENT_TOTALS = 'commerce_rd_fulfillment_totals';
export const RD_FULFILLMENT_ORDER_ID = 'commerce_rd_fulfillment_order_id';

/** Allow-listed r16 production and transfer source reads. */
export const RD_PRODUCTION_PRODUCTS = 'commerce_rd_production_products';
export const RD_PRODUCTION_DEMAND_SOURCES = 'commerce_rd_production_demand_sources';
export const RD_PRODUCTION_DEMAND_SOURCE = 'commerce_rd_production_demand_source';
export const RD_PRODUCTION_INCOMING_SUPPLY = 'commerce_rd_production_incoming_supply';
export const RD_TRANSFER_ACTIVE_WAREHOUSES = 'commerce_rd_transfer_active_warehouses';

/** Allow-listed r16 flow-routing owner witnesses. */
export const RD_FLOW_SERVICE_ORDER = 'commerce_rd_flow_service_order';
export const RD_FLOW_FULFILLMENT_PENDING = 'commerce_rd_flow_fulfillment_pending';

/** Allow-listed r32 attachment, return, workflow and Sales service sources. */
export const RD_ORDER_ATTACHMENT_PURCHASE = 'commerce_rd_order_attachment_purchase';
export const RD_ORDER_ATTACHMENT_QUOTE_SALES = 'commerce_rd_order_attachment_quote_sales';
export const RD_POLICY_SALES_DELIVERY = 'commerce_rd_policy_sales_delivery';
export const RD_POLICY_PURCHASE_ORDER = 'commerce_rd_policy_purchase_order';
export const RD_FULFILLMENT_CURRENT = 'commerce_rd_fulfillment_current';
export const RD_RETURN_STOCK_LINES = 'commerce_rd_return_stock_lines';
export const RD_PURCHASE_SOURCE_ORDER = 'commerce_rd_purchase_source_order';
export const RD_PURCHASE_SOURCE_FULFILLMENT = 'commerce_rd_purchase_source_fulfillment';
export const RD_PURCHASE_SOURCE_RETURN = 'commerce_rd_purchase_source_return';
export const RD_PURCHASE_SOURCE_INVOICE = 'commerce_rd_purchase_source_invoice';
export const RD_PURCHASE_SCOPE_ALLOWED = 'commerce_rd_purchase_scope_allowed';
export const RD_PURCHASE_STOCK_LINES = 'commerce_rd_purchase_stock_lines';
export const RD_RETURN_VERSION_BY_COMPANY = 'commerce_rd_return_version_by_company';
export const RD_ORDER_STATE_VERSION = 'commerce_rd_order_state_version';
export const RD_PRODUCT_SOURCE_IMAGE = 'commerce_rd_product_source_image';
export const RD_PRODUCT_CREATE_RECEIPT = 'commerce_rd_product_create_receipt';
export const RD_SERVICE_PRODUCTS = 'commerce_rd_service_products';
export const RD_GUARD_FULFILLMENT_ORDER_VERSION = 'commerce_rd_guard_fulfillment_order_version';
export const RD_GUARD_ATTACHMENT_PURCHASE_ORDER_VERSION = 'commerce_rd_guard_attachment_purchase_order_version';
export const RD_GUARD_ATTACHMENT_PRODUCT_VERSION = 'commerce_rd_guard_attachment_product_version';
export const RD_GUARD_ATTACHMENT_ORDER_VERSION = 'commerce_rd_guard_attachment_order_version';
export const RD_GUARD_ATTACHMENT_RETURN_VERSION = 'commerce_rd_guard_attachment_return_version';
export const RD_SALES_ORDER_WORK_ROWS = 'commerce_rd_sales_order_work_rows';
export const RD_SALES_DELIVERY_NOTIFICATION_FACTS = 'commerce_rd_sales_delivery_notification_facts';
export const RD_COMMERCE_ORDERS_PAGE = 'commerce_rd_commerce_orders_page';
export const RD_EMPLOYEE_REQUEST_ORDER = 'commerce_rd_employee_request_order';
/** Allow-listed commerce ten-site batch kinds (run-20261209-g5-lead-r2). */
export const RD_SERVICE_PARTS_POSTING_ENTRY = 'commerce_rd_service_parts_posting_entry';
export const RD_SERVICE_PARTS_POSTING_ENTRY_SCHEDULED = 'commerce_rd_service_parts_posting_entry_scheduled';
export const RD_SERVICE_PARTS_POSTING_ENTRY_BUILT = 'commerce_rd_service_parts_posting_entry_built';
export const RD_SERVICE_PARTS_POSTING_ENTRY_ENG = 'commerce_rd_service_parts_posting_entry_eng';
export const RD_SALES_GOODS_POSTING_DOCUMENT_STATE = 'commerce_rd_sales_goods_posting_document_state';
export const RD_WORK_ORDER_ACCESS_ANY = 'commerce_rd_work_order_access_any';
export const RD_POSTING_SETUP_PRODUCT_ENTRY = 'commerce_rd_posting_setup_product_entry';
export const RD_POSTING_SETUP_PRODUCT_ENTRY_SCHEDULED = 'commerce_rd_posting_setup_product_entry_scheduled';
export const RD_POSTING_SETUP_PRODUCT_ENTRY_BUILT = 'commerce_rd_posting_setup_product_entry_built';
export const RD_POSTING_SETUP_PRODUCT_ENTRY_ENG = 'commerce_rd_posting_setup_product_entry_eng';
export const RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_DEFAULT = 'commerce_rd_exec_metric_sales_fulfillment_rate_default';
export const RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_MONTH = 'commerce_rd_exec_metric_sales_fulfillment_rate_month';
export const RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_STATUS = 'commerce_rd_exec_metric_sales_fulfillment_rate_status';
export const RD_EXEC_METRIC_SALES_FULFILLMENT_RATE_BRANCH = 'commerce_rd_exec_metric_sales_fulfillment_rate_branch';
export const RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_DEFAULT = 'commerce_rd_exec_metric_sales_purchase_orders_default';
export const RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_STATUS = 'commerce_rd_exec_metric_sales_purchase_orders_status';
export const RD_EXEC_METRIC_SALES_PURCHASE_ORDERS_BRANCH = 'commerce_rd_exec_metric_sales_purchase_orders_branch';
export const RD_EXEC_METRIC_SALES_CANCELLATIONS_DEFAULT = 'commerce_rd_exec_metric_sales_cancellations_default';
export const RD_EXEC_METRIC_SALES_CANCELLATIONS_MONTH = 'commerce_rd_exec_metric_sales_cancellations_month';
export const RD_EXEC_METRIC_SALES_CANCELLATIONS_BRANCH = 'commerce_rd_exec_metric_sales_cancellations_branch';
export const RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_DEFAULT = 'commerce_rd_exec_metric_sales_cancellation_value_default';
export const RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_MONTH = 'commerce_rd_exec_metric_sales_cancellation_value_month';
export const RD_EXEC_METRIC_SALES_CANCELLATION_VALUE_BRANCH = 'commerce_rd_exec_metric_sales_cancellation_value_branch';
export const RD_EXEC_METRIC_OPEN_PO_RECEIPTS_DEFAULT = 'commerce_rd_exec_metric_open_po_receipts_default';
export const RD_EXEC_METRIC_OPEN_PO_RECEIPTS_MONTH = 'commerce_rd_exec_metric_open_po_receipts_month';
export const RD_EXEC_METRIC_OPEN_PO_RECEIPTS_STATUS = 'commerce_rd_exec_metric_open_po_receipts_status';
export const RD_EXEC_METRIC_OPEN_PO_RECEIPTS_BRANCH = 'commerce_rd_exec_metric_open_po_receipts_branch';

/** Scheduled-fragment contract shared byte-for-byte with
 * `COMMERCE_SCHEDULED_FEATURE_*` in `native_commerce_read_sql.rs`
 * (PMS `PMS_SCHEDULED_FEATURE_*` precedent; retire.commerce.posting-builteng-recent).
 * The posting-entry gates receive PMS-rendered scheduled fragments and must
 * dispatch them to exactly one Rust planner form: the fixed production
 * scheduled kind, the built kind (release stamp substituted in Rust) or the
 * engineering kind (compact literals reconstructed in Rust). Validation is
 * exact-shape — head prefix, tail suffix, single rollout occurrence, no
 * foreign acceptance/engineering segments — never substring presence, and
 * any other shape fails closed (the caller rejects with 503). */
export const COMMERCE_SCHEDULED_FRAGMENT_CONTRACT = Object.freeze({
  existsHead: 'EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id={company} AND f.module_id=\'{module}\' AND ',
  engPrefix: '(SELECT (',
  engTail: 'FROM (SELECT {company}::text company_id) engineering_subject)',
  prodTail: 'AND FALSE)) END))',
});

/** Rollout EXISTS head for one posting-entry module scope, filled
 * single-pass from the contract so a placeholder-like company/module value
 * is never re-substituted. Callers pass only fixed scope literals. */
export function commerceRolloutHead(companyExpression: string, moduleId: string): string {
  return COMMERCE_SCHEDULED_FRAGMENT_CONTRACT.existsHead.replace(/\{([a-z]+)\}/g, (_slot, name: string) =>
    name === 'company' ? companyExpression : name === 'module' ? moduleId : _slot);
}
function rolloutOccurrences(fragment: string): number {
  return fragment.split('company_feature_rollouts').length - 1;
}
/** Production unbuilt scheduled form: exact rollout head, exact FALSE
 * acceptance tail, no stamped acceptance and no engineering attestation. */
export function isCommerceProdScheduledFragment(fragment: string, head: string): boolean {
  return fragment.startsWith(head)
    && fragment.endsWith(COMMERCE_SCHEDULED_FRAGMENT_CONTRACT.prodTail)
    && rolloutOccurrences(fragment) === 1
    && !fragment.includes('company_release_acceptances')
    && !fragment.includes('engineering_verification_contexts');
}
/** Built scheduled form: exact rollout head carrying one compiled-artifact
 * stamp (`release-...`), no engineering attestation. Returns the stamp so
 * callers can require both module segments to carry the same stamp; the
 * Rust planner substitutes its own compiled stamp and fails closed unbuilt. */
export function commerceBuiltStamp(fragment: string, head: string): string | undefined {
  if (!fragment.startsWith(head) || rolloutOccurrences(fragment) !== 1 || fragment.includes('engineering_verification_contexts')) return undefined;
  const stamp = fragment.match(/release\.software_version='([^']+)'/)?.[1];
  return stamp?.startsWith('release-') ? stamp : undefined;
}
/** Engineering scheduled form: the `(SELECT (<accepted> OR <engineering>)
 * FROM (SELECT <company>::text company_id) engineering_subject)` wrap,
 * exact prefix and company-scoped tail, attestation segment present. */
export function isCommerceEngScheduledFragment(fragment: string, companyExpression: string): boolean {
  const tail = COMMERCE_SCHEDULED_FRAGMENT_CONTRACT.engTail.replace('{company}', companyExpression);
  return fragment.startsWith(COMMERCE_SCHEDULED_FRAGMENT_CONTRACT.engPrefix)
    && fragment.endsWith(tail)
    && rolloutOccurrences(fragment) <= 1
    && fragment.includes('engineering_verification_contexts');
}

/** Attachment version-step write kinds shared with the Rust separate writes
 * registry in `native_commerce_read_sql.rs` (Projects precedent). */
export const WRITE_ATTACHMENT_ORDER_VERSION_STEP = 'commerce_write_attachment_order_version_step';
export const WRITE_ATTACHMENT_PURCHASE_ORDER_VERSION_STEP = 'commerce_write_attachment_purchase_order_version_step';
export const WRITE_ATTACHMENT_RETURN_VERSION_STEP = 'commerce_write_attachment_return_version_step';
export const WRITE_ATTACHMENT_PRODUCT_VERSION_STEP = 'commerce_write_attachment_product_version_step';
export const RD_ATTACHMENT_CURRENT_SCOPE_BASE = 'commerce_rd_attachment_current_scope_base';
export const RD_ATTACHMENT_CURRENT_SCOPE_AUTHORITY = 'commerce_rd_attachment_current_scope_authority';
export const RD_ATTACHMENT_CURRENT_SCOPE_HR = 'commerce_rd_attachment_current_scope_hr';
export const RD_ATTACHMENT_CURRENT_SCOPE_AUTHORITY_HR = 'commerce_rd_attachment_current_scope_authority_hr';
export const RD_ATTACHMENT_SOURCE_IMAGE_PURCHASE = 'commerce_rd_attachment_source_image_purchase';
export const RD_ATTACHMENT_SOURCE_IMAGE_ORDER = 'commerce_rd_attachment_source_image_order';
export const RD_ATTACHMENT_SOURCE_IMAGE_DELIVERY = 'commerce_rd_attachment_source_image_delivery';
export const RD_ATTACHMENT_SOURCE_IMAGE_FULFILLMENT = 'commerce_rd_attachment_source_image_fulfillment';
export const RD_ATTACHMENT_SOURCE_IMAGE_RETURN = 'commerce_rd_attachment_source_image_return';
export const RD_GUARD_ATTACHMENT_FILE_SCOPE_INVENTORY_PREPARE = 'commerce_rd_guard_attachment_file_scope_inventory_prepare';
export const RD_GUARD_ATTACHMENT_FILE_SCOPE_INVENTORY_PREPARE_PURCHASE = 'commerce_rd_guard_attachment_file_scope_inventory_prepare_purchase';
export const RD_GUARD_ATTACHMENT_FILE_SCOPE_PURCHASE = 'commerce_rd_guard_attachment_file_scope_purchase';
export const RD_GUARD_ATTACHMENT_FILE_SCOPE_SALES = 'commerce_rd_guard_attachment_file_scope_sales';
export const RD_GUARD_ORDER_CONFIRMED_VERSION = 'commerce_rd_guard_order_confirmed_version';
export const RD_GUARD_SALES_SOURCE_ORDER = 'commerce_rd_guard_sales_source_order';
export const RD_GUARD_RETURN_CREDIT_CAPACITY = 'commerce_rd_guard_return_credit_capacity';
export const RD_GUARD_RETURN_VERSION = 'commerce_rd_guard_return_version';

/** Allow-listed warehouse-config read kinds resolved by the mounted owner command-plan route. */
export const RD_WAREHOUSE_PAGE_ROWS = 'commerce_rd_warehouse_page_rows';
export const RD_WAREHOUSE_MASTER_ROWS = 'commerce_rd_warehouse_master_rows';
export const RD_WAREHOUSE_ACTIVE = 'commerce_rd_warehouse_active';
export const RD_WAREHOUSES_ACTIVE = 'commerce_rd_warehouses_active';
export const RD_WAREHOUSE_BRANCH_ACTIVE = 'commerce_rd_warehouse_branch_active';

/**
 * Strict owner transport for the mounted native Commerce read routes. This
 * bridge emits no SQL and accepts no SQL from a caller. Reads
 * (`nativeCommerceReadFirst`/`nativeCommerceReadAll`) execute natively: the
 * Rust `read-execute` route resolves the allow-listed kind, binds and runs
 * the statement with sqlx and returns typed JSON rows; the caller's `db`
 * argument is retained for signature compatibility and is not executed on.
 * Guards, caller-unit writes and `nativeCommerceReadPlan` fragment
 * consumers still use the `command-plan` route because they must execute on
 * the caller's already-open unit inside its serializable transaction. Read
 * kinds carry no receipt/audit/outbox ledger. Missing configuration or any
 * failed configured request fails closed with no TypeScript fallback.
 */
type NativeConfig = Readonly<{
  base: string;
  host: string;
  holdingSlug: string;
  origin: string;
  timeoutMs: number;
}>;
function config(): NativeConfig {
  const raw = process.env.ERPX_NATIVE_COMMERCE_OWNER_WRITE_CONFIG;
  if (raw === undefined)
    throw new NativeCommerceReadError('COMMERCE_READ_UNAVAILABLE', 503, 'The native Commerce read service is not configured.');
  let value: {
    privateBaseUrl?: unknown;
    host?: unknown;
    holdingSlug?: unknown;
    origin?: unknown;
    timeoutMs?: unknown;
  };
  try {
    value = JSON.parse(raw) as typeof value;
  } catch {
    throw new NativeCommerceReadError('COMMERCE_READ_CONFIG_INVALID', 503, 'The native Commerce read transport is misconfigured.');
  }
  let base: URL, origin: URL;
  try {
    base = new URL(String(value.privateBaseUrl));
    origin = new URL(String(value.origin));
  } catch {
    throw new NativeCommerceReadError('COMMERCE_READ_CONFIG_INVALID', 503, 'The native Commerce read transport is misconfigured.');
  }
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    origin.protocol !== 'https:' ||
    typeof value.host !== 'string' ||
    value.host !== origin.host ||
    typeof value.holdingSlug !== 'string' ||
    !/^[a-z0-9_-]{1,128}$/.test(value.holdingSlug) ||
    !Number.isInteger(value.timeoutMs) ||
    (value.timeoutMs as number) < 250 ||
    (value.timeoutMs as number) > 30_000
  )
    throw new NativeCommerceReadError('COMMERCE_READ_CONFIG_INVALID', 503, 'The native Commerce read transport is misconfigured.');
  return {
    base: base.origin,
    host: value.host,
    holdingSlug: value.holdingSlug,
    origin: origin.origin,
    timeoutMs: value.timeoutMs as number,
  };
}

export class NativeCommerceReadError extends Error {
  readonly code: string;
  readonly status: number;
  constructor(code: string, status: number, message: string) {
    super(message);
    this.name = 'NativeCommerceReadError';
    this.code = code;
    this.status = status;
  }
}

const isRecord = (v: unknown): v is Record<string, unknown> =>
  v !== null && typeof v === 'object' && !Array.isArray(v);

/** POST with an explicit Host header; fetch forbids overriding Host. */
function post(
  url: URL,
  headers: Record<string, string>,
  body: string,
  timeoutMs: number,
): Promise<{ status: number; value: unknown }> {
  return new Promise((resolve, reject) => {
    const agent = new Agent({
      keepAlive: false,
      maxSockets: 1,
      maxTotalSockets: 1,
      proxyEnv: {} as import('node:http').ProxyEnv,
    });
    const outgoing = httpRequest(
      url,
      {
        method: 'POST',
        agent,
        headers: { ...headers, 'content-length': String(Buffer.byteLength(body)) },
        signal: AbortSignal.timeout(timeoutMs),
        maxHeaderSize: 8192,
      },
      incoming => {
        const chunks: Buffer[] = [];
        incoming.on('data', chunk => chunks.push(Buffer.from(chunk)));
        incoming.on('end', () => {
          agent.destroy();
          const text = Buffer.concat(chunks).toString('utf8');
          let value: unknown = null;
          try {
            value = text ? JSON.parse(text) : null;
          } catch {
            value = null;
          }
          resolve({ status: incoming.statusCode ?? 502, value });
        });
        incoming.on('error', error => {
          agent.destroy();
          reject(error);
        });
      },
    );
    outgoing.on('error', error => {
      agent.destroy();
      reject(error);
    });
    outgoing.end(body);
  });
}

type Planned = { sql: string; values: unknown[] };

/** Ask the owner to plan one read; only the typed kind and positional values
 * cross the wire. The reply is validated to carry exactly one owner statement. */
async function plan(kind: string, values: readonly unknown[]): Promise<Planned> {
  const cfg = config();
  let response: { status: number; value: unknown };
  try {
    response = await post(
      new URL(`/api/v1/holdings/${encodeURIComponent(cfg.holdingSlug)}/commerce/command-plan`, cfg.base),
      {
        host: cfg.host,
        origin: cfg.origin,
        accept: 'application/json',
        'content-type': 'application/json',
      },
      JSON.stringify({ kind, values }),
      cfg.timeoutMs,
    );
  } catch {
    throw new NativeCommerceReadError('COMMERCE_READ_UNAVAILABLE', 503, 'The native Commerce read service is unavailable.');
  }
  const value: unknown = response.value;
  if (response.status !== 200) {
    const error = isRecord(value) && isRecord(value.error) ? value.error : {};
    throw new NativeCommerceReadError(
      typeof error.code === 'string' ? error.code : 'COMMERCE_READ_FAILED',
      response.status,
      typeof error.message === 'string' ? error.message : 'The owned read could not be planned.',
    );
  }
  const statements = isRecord(value) && isRecord(value.data) ? value.data.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1)
    throw new NativeCommerceReadError('COMMERCE_READ_RESPONSE_INVALID', 503, 'The native Commerce plan reply was invalid.');
  const entry = statements[0];
  if (
    !isRecord(entry) ||
    typeof entry.sql !== 'string' ||
    !Array.isArray(entry.values) ||
    entry.values.length > 64
  )
    throw new NativeCommerceReadError('COMMERCE_READ_RESPONSE_INVALID', 503, 'The native Commerce plan reply was invalid.');
  return { sql: entry.sql, values: entry.values as unknown[] };
}

/** Execute one allow-listed owner read natively. Only the typed kind and
 * positional values cross the wire; the reply is validated to carry exactly
 * an array of row objects under `data.results`. No SQL returns to (or is
 * prepared by) TypeScript. */
async function executeRead(kind: string, values: readonly unknown[]): Promise<Record<string, unknown>[]> {
  const cfg = config();
  let response: { status: number; value: unknown };
  try {
    response = await post(
      new URL(`/api/v1/holdings/${encodeURIComponent(cfg.holdingSlug)}/commerce/read-execute`, cfg.base),
      {
        host: cfg.host,
        origin: cfg.origin,
        accept: 'application/json',
        'content-type': 'application/json',
      },
      JSON.stringify({ kind, values }),
      cfg.timeoutMs,
    );
  } catch {
    throw new NativeCommerceReadError('COMMERCE_READ_UNAVAILABLE', 503, 'The native Commerce read service is unavailable.');
  }
  const value: unknown = response.value;
  if (response.status !== 200) {
    const error = isRecord(value) && isRecord(value.error) ? value.error : {};
    throw new NativeCommerceReadError(
      typeof error.code === 'string' ? error.code : 'COMMERCE_READ_FAILED',
      response.status,
      typeof error.message === 'string' ? error.message : 'The owned read could not be executed.',
    );
  }
  const results = isRecord(value) && isRecord(value.data) ? value.data.results : undefined;
  if (!Array.isArray(results) || !results.every(isRecord))
    throw new NativeCommerceReadError('COMMERCE_READ_RESPONSE_INVALID', 503, 'The native Commerce read reply was invalid.');
  return results as Record<string, unknown>[];
}

/** Natively executed owner read returning all rows. The `db` argument is
 * retained for signature compatibility; execution happens in Rust. */
export async function nativeCommerceReadAll<T>(
  kind: string,
  values: readonly unknown[],
  _db: SqlDatabase,
): Promise<T[]> {
  return (await executeRead(kind, values)) as T[];
}

/** Natively executed owner read returning a single row (retired `.first()`
 * parity: the full first row object, or null when no row matches). */
export async function nativeCommerceReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  _db: SqlDatabase,
): Promise<T | null> {
  const rows = await executeRead(kind, values);
  return (rows[0] as T | undefined) ?? null;
}

/** Owner-planned statement for a caller that already owns its unit (for
 * example a workflow assertion). No SQL is accepted from the caller; only the
 * typed kind and positional values cross the wire. */
export async function nativeCommerceReadPlan(
  kind: string,
  values: readonly unknown[],
): Promise<{ sql: string; values: unknown[] }> {
  return plan(kind, values);
}

type GuardContext = Readonly<{ holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number }>;

/** Plan one allow-listed Commerce guard and hand it to the Workflow assertion
 * writer on the caller's open unit. Planning is deferred until the descriptor
 * runs so retained synchronous commerce guard ports keep their shape; no guard
 * SQL is composed in TypeScript. Caller-unit flushes supply
 * `{holdingId, companyId, db, key, now}` through withContext; forward it
 * merged with the creation defaults to the Workflow assertion so it executes
 * on that unit. Without a caller context the inner descriptor is left
 * untouched, preserving the prior fallback exactly. */
export function nativeCommerceGuard(
  db: SqlDatabase,
  key: string,
  step: string,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  let context: GuardContext | undefined;
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const statement = await plan(kind, values);
    const guard = assertionPlan(context?.db ?? db, context?.key ?? key, step, { sql: statement.sql, values: statement.values });
    if (!context) return guard.run();
    return guard.withContext({
      ...context,
      db: context.db ?? db,
      key: context.key ?? key,
      now: context.now ?? Date.now(),
    }).run();
  };
  const descriptor = {
    __nativeWrite: true,
    kind,
    values,
    withContext(next: GuardContext) {
      context = { ...context, ...next };
      return descriptor;
    },
    bind() {
      return descriptor;
    },
    run() {
      return execute();
    },
    async first<T>() {
      await execute();
      return null as T | null;
    },
    async all<T>() {
      await execute();
      return { results: [] as T[], success: true, meta: { changes: 0, duration: 0 } } as SqlResult<T>;
    },
    async raw<T>() {
      return [] as T[];
    },
  };
  return descriptor as unknown as SqlStatement;
}

/** One owner-planned caller-unit write descriptor (Projects
 * `nativeProjectWriteStatement` precedent). Planning happens at execution
 * time through the command-plan route's write branch so a retained
 * synchronous repository contract can still hand the descriptor to its
 * native effect runner (`executeWithNativeEffects` / `resolveNativeEffects`)
 * on the caller's open unit; no SQL is composed here, no ledger is touched
 * and row counts stay unchecked exactly as the retired literal's batch
 * semantics. */
export function nativeCommerceWriteStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!/^commerce_write_[a-z0-9_]{1,100}$/.test(kind)) throw new NativeCommerceReadError('COMMERCE_WRITE_INVALID', 503, 'The native Commerce write kind is invalid.');
  let context: { holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number } | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await plan(kind, bound);
    return executeNativeRun<Record<string, unknown>>(context?.db ?? db, planned);
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    withContext(next: { holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number }) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      return ((await execute()).results[0] as T | undefined) ?? null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}
