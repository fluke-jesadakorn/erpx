import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import { executeNativeBatch, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the native Finance `command-plan` read route.
 *
 * The axum owner plans the exact statement for a registered read kind; this
 * bridge emits no SQL, accepts no SQL from a caller, and executes the returned
 * statement on the caller's already-open unit so the read observes uncommitted
 * effects in the caller's serializable transaction. Read kinds carry no
 * receipt/audit/outbox ledger. Missing configuration or any configured failure
 * fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

/** Read-kind ids shared with the Rust read registry in `native_finance_read_sql.rs`. */
export const FINANCE_RD_ASSET_POLICY_ROW = 'finance_rd_asset_policy_row';
export const FINANCE_RD_ASSET_POLICY_RUNS = 'finance_rd_asset_policy_runs';
export const FINANCE_RD_BANK_MATCH_GROUP_ROW = 'finance_rd_bank_match_group_row';
export const FINANCE_RD_BANK_CSV_MAPPING_ROW = 'finance_rd_bank_csv_mapping_row';
export const FINANCE_RD_RECORD_HISTORICAL_INVOICES = 'finance_rd_record_historical_invoices';
export const FINANCE_RD_RECORD_BANK_ACCOUNTS = 'finance_rd_record_bank_accounts';
export const FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY = 'finance_rd_customer_authority_identity';
export const FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES = 'finance_rd_customer_authority_duplicates';
export const FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR = 'finance_rd_policy_supplier_bill_descriptor';
export const FINANCE_RD_PAYROLL_PAYSLIP_POSTING = 'finance_rd_payroll_payslip_posting';
export const FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS = 'finance_rd_production_command_accounts';
export const FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT = 'finance_rd_legacy_attachment_invoice_payment';
export const FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT = 'finance_rd_clearance_invoice_document';
export const FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT = 'finance_rd_clearance_journal_document';
export const FINANCE_RD_STARTER_OVERLAPPING_PERIOD = 'finance_rd_starter_overlapping_period';
export const FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER = 'finance_rd_journal_closed_period_cover';
export const FINANCE_RD_ASSET_POLICY_ACCOUNTS = 'finance_rd_asset_policy_accounts';
export const FINANCE_RD_INSTRUMENT_ACCOUNTS = 'finance_rd_instrument_accounts';
export const FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART = 'finance_rd_accounting_profile_active_chart';
export const FINANCE_RD_ACCOUNTING_PROFILE_ROW = 'finance_rd_accounting_profile_row';
export const FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS = 'finance_rd_accounting_profile_chart_exists';
export const FINANCE_RD_BANK_TRANSACTION_STATEMENT = 'finance_rd_bank_transaction_statement';
export const FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY = 'finance_rd_payroll_final_pay_cancellation_money';
export const FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE = 'finance_rd_payroll_other_money_image';
export const FINANCE_RD_MARKETING_EXPENSE_SOURCES = 'finance_rd_marketing_expense_sources';
export const FINANCE_RD_COMMERCE_PARTY_KIND = 'finance_rd_commerce_party_kind';
export const FINANCE_RD_COMMERCE_FX_ACCOUNTS = 'finance_rd_commerce_fx_accounts';
export const FINANCE_RD_DOC_PREVIEW_INVOICE = 'finance_rd_doc_preview_invoice';
export const FINANCE_RD_DOC_PREVIEW_CUSTOMER = 'finance_rd_doc_preview_customer';
export const FINANCE_RD_MONEY_SCALES = 'finance_rd_money_scales';
export const FINANCE_RD_MONEY_SCALES_IN = 'finance_rd_money_scales_in';
export const FINANCE_RD_EXPENSE_POSTING_SETUP_STATE = 'finance_rd_expense_posting_setup_state';
export const FINANCE_RD_ACCRUAL_SCHEDULE_ROWS = 'finance_rd_accrual_schedule_rows';
export const FINANCE_RD_ACCRUAL_RUN_ROWS = 'finance_rd_accrual_run_rows';
export const FINANCE_RD_REFUND_INSTRUCTIONS = 'finance_rd_refund_instructions';
export const FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS = 'finance_rd_refund_instruction_siblings';
export const FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE = 'finance_rd_legal_invoice_attachment_image';
export const FINANCE_RD_REFUND_OBLIGATION_EVIDENCE = 'finance_rd_refund_obligation_evidence';
export const FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS = 'finance_rd_refund_reference_money_settings';
export const FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES = 'finance_rd_refund_reference_currency_scales';
export const FINANCE_RD_REFUND_REFERENCE_FX_RATES = 'finance_rd_refund_reference_fx_rates';
export const FINANCE_RD_REFUND_REFERENCE_BOOK_RULES = 'finance_rd_refund_reference_book_rules';
export const FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE = 'finance_rd_inventory_attachment_image';
export const FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE = 'finance_rd_commerce_attachment_image';
export const FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS = 'finance_rd_payroll_accounts_by_charts';
export const FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS = 'finance_rd_payroll_mapping_accounts';
export const FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS = 'finance_rd_payroll_accrual_accounts';
export const FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT = 'finance_rd_payroll_batch_bank_account';
export const FINANCE_RD_PAYROLL_BATCH_POSTING = 'finance_rd_payroll_batch_posting';
export const FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT = 'finance_rd_payroll_confirm_bank_account';
export const FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST = 'finance_rd_payroll_open_period_list';
export const FINANCE_RD_PAYROLL_POST_PERIODS = 'finance_rd_payroll_post_periods';
export const FINANCE_RD_PAYROLL_POST_NEXT = 'finance_rd_payroll_post_next';
export const FINANCE_RD_PAYROLL_POST_EFFECT = 'finance_rd_payroll_post_effect';
export const FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY = 'finance_rd_payroll_chart_base_currency';
export const FINANCE_RD_PAYROLL_CONFIRM_PERIODS = 'finance_rd_payroll_confirm_periods';
export const FINANCE_RD_ASSET_DISPOSAL_ASSET_ID = 'finance_rd_asset_disposal_asset_id';
export const FINANCE_RD_ACCOUNT_CHART_ID = 'finance_rd_account_chart_id';
export const FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES = 'finance_rd_ecommerce_customer_candidates';
export const FINANCE_RD_PAYROLL_RECOVERY_CHART = 'finance_rd_payroll_recovery_chart';
export const FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY = 'finance_rd_workflow_journal_posted_by';
export const FINANCE_RD_SOURCE_ACCESS_SCOPE = 'finance_rd_source_access_scope';
export const FINANCE_RD_COMMAND_RECEIPT_EXISTS = 'finance_rd_command_receipt_exists';
export const FINANCE_GUARD_COMMERCE_INVOICE_VERSION = 'finance_guard_commerce_invoice_version';
export const FINANCE_GUARD_COMMERCE_PARTY_CREDIT_LIMIT = 'finance_guard_commerce_party_credit_limit';
export const FINANCE_GUARD_OWNED_REVERSAL_SOURCE_JOURNAL = 'finance_guard_owned_reversal_source_journal';
export const FINANCE_GUARD_TAX_IDENTITY_STATUS_VERSION = 'finance_guard_tax_identity_status_version';
export const FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION = 'finance_guard_payroll_other_bank_statement_version';
export const FINANCE_GUARD_ACCOUNTING_PROFILE_ACTIVE_THB_CHART = 'finance_guard_accounting_profile_active_thb_chart';
export const FINANCE_GUARD_ACCOUNTING_PROFILE_NO_APPROVED = 'finance_guard_accounting_profile_no_approved';
export const FINANCE_GUARD_ACCOUNTING_PROFILE_DRAFT_VERSION = 'finance_guard_accounting_profile_draft_version';
export const FINANCE_RD_EXPANSION_INSTRUMENT_ROW = 'finance_rd_expansion_instrument_row';
export const FINANCE_RD_EXPANSION_INSTRUMENT_RUN_ROW = 'finance_rd_expansion_instrument_run_row';
export const FINANCE_RD_EXPANSION_ASSET_POLICY_ROW = 'finance_rd_expansion_asset_policy_row';
export const FINANCE_RD_EXPANSION_ASSET_POLICY_RUN_ROW = 'finance_rd_expansion_asset_policy_run_row';
export const FINANCE_RD_INSTRUMENT_EDITION = 'finance_rd_instrument_edition';
export const FINANCE_RD_INSTRUMENT_RUNS = 'finance_rd_instrument_runs';
export const FINANCE_RD_COLLECTION_CASE_ROW = 'finance_rd_collection_case_row';
export const FINANCE_RD_BUSINESS_BILL_ROW = 'finance_rd_business_bill_row';
export const FINANCE_RD_PERIOD_END_DATES = 'finance_rd_period_end_dates';
export const FINANCE_RD_ALL_PERIODS = 'finance_rd_all_periods';
export const FINANCE_RD_SUPPLIER_BATCH_ROW = 'finance_rd_supplier_batch_row';
export const FINANCE_RD_SUPPLIER_INSTRUCTION_ROW = 'finance_rd_supplier_instruction_row';
export const FINANCE_RD_SUPPLIER_BATCH_LIST = 'finance_rd_supplier_batch_list';
export const FINANCE_RD_SUPPLIER_BATCH_WORK_LIST = 'finance_rd_supplier_batch_work_list';
export const FINANCE_RD_SUPPLIER_BATCH_ITEMS = 'finance_rd_supplier_batch_items';
export const FINANCE_RD_SUPPLIER_BATCH_INVOICES = 'finance_rd_supplier_batch_invoices';
export const FINANCE_RD_SUPPLIER_BATCH_INVOICE = 'finance_rd_supplier_batch_invoice';
export const FINANCE_RD_SUPPLIER_BATCH_ACCOUNTS = 'finance_rd_supplier_batch_accounts';
export const FINANCE_RD_SUPPLIER_BATCH_PERIODS = 'finance_rd_supplier_batch_periods';
export const FINANCE_RD_SUPPLIER_BATCH_BANK = 'finance_rd_supplier_batch_bank';
export const FINANCE_RD_TAX_PROFILE = 'finance_rd_tax_profile';
export const FINANCE_RD_TAX_PACKAGE = 'finance_rd_tax_package';
export const FINANCE_RD_TAX_CORRECTION = 'finance_rd_tax_correction';
export const FINANCE_RD_TAX_ENTRY = 'finance_rd_tax_entry';
export const FINANCE_RD_TAX_PREVIOUS_ENTRY = 'finance_rd_tax_previous_entry';
export const FINANCE_RD_TAX_ORIGINAL_ENTRY = 'finance_rd_tax_original_entry';
export const FINANCE_RD_TAX_PENDING_FAMILY = 'finance_rd_tax_pending_family';
export const FINANCE_RD_TAX_PROFILES = 'finance_rd_tax_profiles';
export const FINANCE_RD_TAX_CHART = 'finance_rd_tax_chart';
export const FINANCE_RD_TAX_CURRENT_ENTRY = 'finance_rd_tax_current_entry';
export const FINANCE_RD_TAX_PENDING_CORRECTION_COUNT = 'finance_rd_tax_pending_correction_count';
export const FINANCE_RD_TAX_CLOSE_PROFILE = 'finance_rd_tax_close_profile';
export const FINANCE_RD_BANK_IMPORTED_FILE = 'finance_rd_bank_imported_file';
export const FINANCE_RD_TAX_IDENTITY_ACTIVE_PARTY = 'finance_rd_tax_identity_active_party';
export const FINANCE_RD_TAX_IDENTITY_PREDECESSOR = 'finance_rd_tax_identity_predecessor';
export const FINANCE_RD_TAX_IDENTITY_ROW = 'finance_rd_tax_identity_row';
export const FINANCE_RD_TAX_IDENTITY_REVIEWED = 'finance_rd_tax_identity_reviewed';
export const FINANCE_RD_TAX_IDENTITY_LIST = 'finance_rd_tax_identity_list';
export const FINANCE_RD_TAX_IDENTITY_PARTY_LIST = 'finance_rd_tax_identity_party_list';
export const FINANCE_RD_ASSET_ACCOUNT_ROWS = 'finance_rd_asset_account_rows';
export const FINANCE_RD_ASSET_EVENT_LIST = 'finance_rd_asset_event_list';
export const FINANCE_RD_ASSET_DISPOSAL_LIST = 'finance_rd_asset_disposal_list';
export const FINANCE_RD_ASSET_REVIEWED_POLICY = 'finance_rd_asset_reviewed_policy';
export const FINANCE_RD_ASSET_DEPRECIATION_HISTORY = 'finance_rd_asset_depreciation_history';
export const FINANCE_RD_ASSET_LATEST_DEPRECIATION = 'finance_rd_asset_latest_depreciation';
export const FINANCE_RD_ASSET_RETAINED_POLICY_HASH = 'finance_rd_asset_retained_policy_hash';
export const FINANCE_RD_ASSET_DIMENSION_VALUES = 'finance_rd_asset_dimension_values';
export const FINANCE_RD_REPORT_REVISION = 'finance_rd_report_revision';
export const FINANCE_RD_REPORT_PROFILE = 'finance_rd_report_profile';
export const FINANCE_RD_REPORT_PACKAGE_LIST = 'finance_rd_report_package_list';
export const FINANCE_RD_REPORT_CLOSING_LIST = 'finance_rd_report_closing_list';
export const FINANCE_RD_REPORT_ACCOUNT_LIST = 'finance_rd_report_account_list';
export const FINANCE_RD_REPORT_STATEMENT_HISTORY = 'finance_rd_report_statement_history';
export const FINANCE_RD_REPORT_PREVIOUS_PACKAGE = 'finance_rd_report_previous_package';
export const FINANCE_RD_REPORT_NEXT_EDITION = 'finance_rd_report_next_edition';
export const FINANCE_RD_REPORT_CHART = 'finance_rd_report_chart';
export const FINANCE_RD_REPORT_CHART_EXISTS = 'finance_rd_report_chart_exists';
export const FINANCE_RD_REPORT_EXISTING_CLOSING = 'finance_rd_report_existing_closing';
export const FINANCE_RD_REPORT_PERIOD = 'finance_rd_report_period';
export const FINANCE_RD_REPORT_PACKAGE = 'finance_rd_report_package';
export const FINANCE_RD_REPORT_YEAR_CLOSING = 'finance_rd_report_year_closing';
export const FINANCE_RD_REPORT_EQUITY_ACCOUNT = 'finance_rd_report_equity_account';
export const FINANCE_RD_WITHHOLDING_BANK_ACCOUNT = 'finance_rd_withholding_bank_account';
export const FINANCE_RD_WITHHOLDING_LIABILITY_ACCOUNT = 'finance_rd_withholding_liability_account';
export const FINANCE_RD_WITHHOLDING_INVOICE = 'finance_rd_withholding_invoice';
export const FINANCE_RD_WITHHOLDING_CONFIGURED_OWNER = 'finance_rd_withholding_configured_owner';
export const FINANCE_RD_WITHHOLDING_APPROVED_ASSESSMENT = 'finance_rd_withholding_approved_assessment';
export const FINANCE_RD_WITHHOLDING_CONSUMED_ASSESSMENT = 'finance_rd_withholding_consumed_assessment';
export const FINANCE_RD_WITHHOLDING_PAYMENT_DOCUMENTS = 'finance_rd_withholding_payment_documents';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_IDENTITIES = 'finance_rd_withholding_workspace_identities';
export const FINANCE_RD_WITHHOLDING_REMIT_PACKAGE = 'finance_rd_withholding_remit_package';
export const FINANCE_RD_WITHHOLDING_REMIT_DOCUMENT = 'finance_rd_withholding_remit_document';
export const FINANCE_RD_WITHHOLDING_REMIT_JOURNAL_VALUE = 'finance_rd_withholding_remit_journal_value';
export const FINANCE_RD_WITHHOLDING_REMIT_BANK_TXN = 'finance_rd_withholding_remit_bank_txn';
export const FINANCE_RD_WITHHOLDING_REMIT_PACKAGE_EDITION = 'finance_rd_withholding_remit_package_edition';
export const FINANCE_RD_WITHHOLDING_REMIT_ROW = 'finance_rd_withholding_remit_row';
export const FINANCE_RD_WITHHOLDING_REMIT_PACKAGE_LIST = 'finance_rd_withholding_remit_package_list';
export const FINANCE_RD_WITHHOLDING_REMIT_BANK_CANDIDATES = 'finance_rd_withholding_remit_bank_candidates';
export const FINANCE_RD_PLAN_ACCOUNTS = 'finance_rd_plan_accounts';
export const FINANCE_RD_PLAN_DIMENSION = 'finance_rd_plan_dimension';
export const FINANCE_RD_PLAN_BANK_ACCOUNT = 'finance_rd_plan_bank_account';
export const FINANCE_RD_PLAN_EDITIONS = 'finance_rd_plan_editions';
export const FINANCE_RD_PLAN_SNAPSHOTS = 'finance_rd_plan_snapshots';
export const FINANCE_RD_PLAN_CATEGORY = 'finance_rd_plan_category';
export const FINANCE_RD_PLAN_EXPORT_ROW = 'finance_rd_plan_export_row';
export const FINANCE_RD_PLAN_SOURCE_SNAPSHOT = 'finance_rd_plan_source_snapshot';
export const FINANCE_RD_CONTRACT_CUSTOMER = 'finance_rd_contract_customer';
export const FINANCE_RD_CONTRACT_DIMENSIONS = 'finance_rd_contract_dimensions';
export const FINANCE_RD_CONTRACT_DIMENSION_VALUE = 'finance_rd_contract_dimension_value';
export const FINANCE_RD_CONTRACT_TAX_CODE = 'finance_rd_contract_tax_code';
export const FINANCE_RD_CONTRACT_BILLING_RUN = 'finance_rd_contract_billing_run';
export const FINANCE_RD_CONTRACT_BILLING_EXISTS = 'finance_rd_contract_billing_exists';
export const FINANCE_RD_CONTRACT_BILL_SOURCE = 'finance_rd_contract_bill_source';
export const FINANCE_RD_CONTRACT_POSTED_CORRECTION = 'finance_rd_contract_posted_correction';
export const FINANCE_RD_CONTRACT_POINT = 'finance_rd_contract_point';
export const FINANCE_RD_CONTRACT_CHART_POINT = 'finance_rd_contract_chart_point';
export const FINANCE_RD_CONTRACT_SECONDARY_RULE = 'finance_rd_contract_secondary_rule';
export const FINANCE_RD_CONTRACT_BILLED_WINDOW = 'finance_rd_contract_billed_window';
export const FINANCE_RD_CONTRACT_POSTED_CREDIT = 'finance_rd_contract_posted_credit';
export const FINANCE_RD_CONTRACT_CHILD_BILL = 'finance_rd_contract_child_bill';
export const FINANCE_RD_CONTRACT_RECOGNITION_EXISTS = 'finance_rd_contract_recognition_exists';
export const FINANCE_RD_CONTRACT_BILL_CONTRACT_ID = 'finance_rd_contract_bill_contract_id';
export const FINANCE_RD_CONTRACT_RECOGNITION_INVOICE = 'finance_rd_contract_recognition_invoice';
export const FINANCE_RD_CONTRACT_OPEN_PERIOD = 'finance_rd_contract_open_period';
export const FINANCE_RD_CONTRACT_RECOGNITION_ITEM_EXISTS = 'finance_rd_contract_recognition_item_exists';
export const FINANCE_RD_CONTRACT_RECOGNITION_ROW = 'finance_rd_contract_recognition_row';
export const FINANCE_RD_CONTRACT_POSTED_RECOGNITION_ROW = 'finance_rd_contract_posted_recognition_row';
export const FINANCE_RD_CONTRACT_ZERO_BILL_ROW = 'finance_rd_contract_zero_bill_row';
export const FINANCE_RD_CONTRACT_PARENT_BILL_ROW = 'finance_rd_contract_parent_bill_row';
export const FINANCE_RD_CONTRACT_WORKSPACE_CONTRACTS = 'finance_rd_contract_workspace_contracts';
export const FINANCE_RD_CONTRACT_WORKSPACE_BILLS = 'finance_rd_contract_workspace_bills';
export const FINANCE_RD_CONTRACT_WORKSPACE_RECOGNITIONS = 'finance_rd_contract_workspace_recognitions';
export const FINANCE_RD_CONTRACT_WORKSPACE_ACCOUNTS = 'finance_rd_contract_workspace_accounts';
export const FINANCE_RD_CONTRACT_WORKSPACE_CUSTOMERS = 'finance_rd_contract_workspace_customers';
export const FINANCE_RD_CONTRACT_WORKSPACE_CHARTS = 'finance_rd_contract_workspace_charts';
export const FINANCE_RD_CONTRACT_WORKSPACE_PERIODS = 'finance_rd_contract_workspace_periods';
export const FINANCE_RD_CONTRACT_WORKSPACE_CORRECTIONS = 'finance_rd_contract_workspace_corrections';
export const FINANCE_RD_INVOICE_REPORT_CHARTS = 'finance_rd_invoice_report_charts';
export const FINANCE_RD_INVOICE_CHART_EXISTS = 'finance_rd_invoice_chart_exists';
export const FINANCE_RD_INVOICE_PERIOD_EXISTS = 'finance_rd_invoice_period_exists';
export const FINANCE_RD_INVOICE_PERIOD_DATES = 'finance_rd_invoice_period_dates';
export const FINANCE_RD_INVOICE_OPEN_PERIOD_LIST = 'finance_rd_invoice_open_period_list';
export const FINANCE_RD_INVOICE_WORKSPACE_PARTIES = 'finance_rd_invoice_workspace_parties';
export const FINANCE_RD_LEDGER_DIMENSIONS = 'finance_rd_ledger_dimensions';
export const FINANCE_RD_ACTIVE_ACCOUNT_CATEGORY_PROBE = 'finance_rd_active_account_category_probe';
export const FINANCE_RD_SETTLEMENT_INVOICE_SHARE = 'finance_rd_settlement_invoice_share';
export const FINANCE_RD_POSTING_PREREQ_PERIODS = 'finance_rd_posting_prereq_periods';
export const FINANCE_RD_POSTING_RECEIPT_RECORD = 'finance_rd_posting_receipt_record';
export const FINANCE_RD_POSTING_RECEIPT_IMAGE = 'finance_rd_posting_receipt_image';
export const FINANCE_RD_FINANCE_RECEIPT_IMAGE = 'finance_rd_finance_receipt_image';
export const FINANCE_RD_COMMAND_RECEIPT_RECORD_IMAGE = 'finance_rd_command_receipt_record_image';
export const FINANCE_RD_OPEN_PERIOD_IDS = 'finance_rd_open_period_ids';
export const FINANCE_RD_ENGINE_PERIOD_EXISTS = 'finance_rd_engine_period_exists';
export const FINANCE_RD_PLAN_EDITION_POINT = 'finance_rd_plan_edition_point';
export const FINANCE_RD_THAI_DOCUMENT_POINT = 'finance_rd_thai_document_point';
export const FINANCE_RD_CHART_IMAGE = 'finance_rd_chart_image';
export const FINANCE_RD_ACTIVE_CHART_BASE_CURRENCY = 'finance_rd_active_chart_base_currency';
export const FINANCE_RD_LEDGER_JOURNAL = 'finance_rd_ledger_journal';
export const FINANCE_RD_LEDGER_JOURNAL_LINES = 'finance_rd_ledger_journal_lines';
export const FINANCE_RD_LEDGER_DRAFT_HISTORY = 'finance_rd_ledger_draft_history';
export const FINANCE_RD_MONEY_SETTINGS_IMAGE = 'finance_rd_money_settings_image';
export const FINANCE_RD_MONEY_TXN_SNAPSHOT_SOURCE = 'finance_rd_money_txn_snapshot_source';
export const FINANCE_RD_BOOK_ADJUSTMENT_ROW = 'finance_rd_book_adjustment_row';
export const FINANCE_RD_SUPPLIER_BATCH_IMAGE = 'finance_rd_supplier_batch_image';
export const FINANCE_RD_THAI_DOCUMENT_CHANGE_ROW = 'finance_rd_thai_document_change_row';
export const FINANCE_RD_GROUP_CALC_RUN_PREPARED = 'finance_rd_group_calc_run_prepared';
export const FINANCE_RD_INTERCOMPANY_JOURNAL_POSTED = 'finance_rd_intercompany_journal_posted';
export const FINANCE_RD_PAYROLL_JOURNAL_LINE_IMAGE = 'finance_rd_payroll_journal_line_image';
export const FINANCE_RD_MANUFACTURING_EXISTING_POSTING_IMAGE = 'finance_rd_manufacturing_existing_posting_image';
export const FINANCE_RD_TAX_FAMILY_EVIDENCE = 'finance_rd_tax_family_evidence';
export const FINANCE_RD_TAX_REGISTER_JSON = 'finance_rd_tax_register_json';
export const FINANCE_RD_SUPPLIER_INSTRUCTION_PAYMENT = 'finance_rd_supplier_instruction_payment';
export const FINANCE_RD_SUPPLIER_INSTRUCTION_BATCH = 'finance_rd_supplier_instruction_batch';
export const FINANCE_RD_PAYMENT_ALLOCATIONS = 'finance_rd_payment_allocations';
export const FINANCE_RD_PAYMENT_REVERSALS = 'finance_rd_payment_reversals';
export const FINANCE_RD_SUPPLIER_PURCHASE_OWNED = 'finance_rd_supplier_purchase_owned';
export const FINANCE_RD_BANK_CSV_COLUMNS = 'finance_rd_bank_csv_columns';
export const FINANCE_RD_BANK_CASH_JOURNAL_LINE = 'finance_rd_bank_cash_journal_line';
export const FINANCE_RD_THAI_PARTY_FROM_PAYMENT = 'finance_rd_thai_party_from_payment';
export const FINANCE_RD_GROUP_ENTITIES_PAIR = 'finance_rd_group_entities_pair';
export const FINANCE_RD_CONSOLIDATION_PROPOSED_PENDING = 'finance_rd_consolidation_proposed_pending';
export const FINANCE_RD_MONEY_INVOICE_SNAPSHOT_EXISTS = 'finance_rd_money_invoice_snapshot_exists';
export const FINANCE_RD_THAI_DOCUMENT_EVENTS = 'finance_rd_thai_document_events';
export const FINANCE_RD_AI_PROPOSAL_POINT = 'finance_rd_ai_proposal_point';
export const FINANCE_RD_ASSET_OPENING_BALANCE = 'finance_rd_asset_opening_balance';
export const FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES = 'finance_rd_asset_carrying_journal_lines';
export const FINANCE_RD_ASSET_CARRYING_POSTINGS = 'finance_rd_asset_carrying_postings';
export const FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS = 'finance_rd_asset_carrying_adjustments';
export const FINANCE_RD_PLAN_EDITION_PARENT = 'finance_rd_plan_edition_parent';
export const FINANCE_RD_DUE_DRAFT_KIND = 'finance_rd_due_draft_kind';
export const FINANCE_RD_WORKSPACE_PENDING_VAT = 'finance_rd_workspace_pending_vat';
export const FINANCE_RD_WORKSPACE_REFUNDS = 'finance_rd_workspace_refunds';
export const FINANCE_RD_AI_QUOTA = 'finance_rd_ai_quota';
export const FINANCE_RD_DUE_SOURCE_BILLING = 'finance_rd_due_source_billing';
export const FINANCE_RD_INITIAL_STOCK_COUNT_IMAGE = 'finance_rd_initial_stock_count_image';
export const FINANCE_RD_WITHHOLDING_MONTHLY_ROWS = 'finance_rd_withholding_monthly_rows';
export const FINANCE_RD_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY = 'finance_rd_customer_receipt_by_payment_company';
export const FINANCE_RD_WORKSPACE_WORKBENCH_COUNTERS = 'finance_rd_workspace_workbench_counters';
export const FINANCE_RD_SALES_GOODS_SETTINGS_IMAGE = 'finance_rd_sales_goods_settings_image';
export const FINANCE_RD_SALES_GOODS_POSTING_HISTORY = 'finance_rd_sales_goods_posting_history';
export const FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED = 'finance_rd_document_initial_stock_marked';
export const FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES = 'finance_rd_pms_day_missing_direct_invoices';
export const FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO = 'finance_rd_sales_default_accounts_two';
export const FINANCE_RD_INVOICE_ACCOUNTS_IDS = 'finance_rd_invoice_accounts_ids';
export const FINANCE_RD_INVOICES_IDS = 'finance_rd_invoices_ids';
export const FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS = 'finance_rd_confirmation_accounts_ids';
export const FINANCE_RD_EXPORTED_PAYMENTS_IDS = 'finance_rd_exported_payments_ids';
export const FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH = 'finance_rd_executive_invoice_evidence_search';
export const FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT = 'finance_rd_executive_invoice_evidence_point';
export const FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH = 'finance_rd_executive_close_blocker_search';
export const FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT = 'finance_rd_executive_close_blocker_point';
export const FINANCE_RD_SALES_WORKSPACE_SUMMARY = 'finance_rd_sales_workspace_summary';
export const FINANCE_RD_SALES_WORKSPACE_RECEIVED = 'finance_rd_sales_workspace_received';
export const FINANCE_RD_SALES_COMPLETION_RECEIPT = 'finance_rd_sales_completion_receipt';
export const FINANCE_RD_SALES_CUSTOMER_RECEIPTS = 'finance_rd_sales_customer_receipts';
export const FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE = 'finance_rd_sales_default_accounts_three';
export const FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS = 'finance_rd_pms_day_unmatched_transfers';
export const FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS = 'finance_rd_pms_day_unmatched_hotel_transfers';
export const FINANCE_RD_PMS_DAY_STOCK_LEDGER = 'finance_rd_pms_day_stock_ledger';
export const FINANCE_RD_PMS_DAY_UNBALANCED_JOURNALS = 'finance_rd_pms_day_unbalanced_journals';
export const FINANCE_RD_PROJECT_PACKAGE_OBLIGATIONS = 'finance_rd_project_package_obligations';
export const FINANCE_RD_MARKETING_PACKAGE_OBLIGATIONS = 'finance_rd_marketing_package_obligations';
export const FINANCE_RD_POS_PACKAGE_OBLIGATIONS = 'finance_rd_pos_package_obligations';
export const FINANCE_RD_PMS_PACKAGE_OBLIGATIONS = 'finance_rd_pms_package_obligations';
export const FINANCE_RD_ASSETS_PACKAGE_OBLIGATIONS = 'finance_rd_assets_package_obligations';
export const FINANCE_RD_EXPENSE_POSTING_PREREQUISITES_PRODUCT_ENTRY = 'finance_rd_expense_posting_prerequisites_product_entry';
export const FINANCE_RD_ENGINE_PERIOD_LIST = 'finance_rd_engine_period_list';
export const FINANCE_RD_BENEFITS_PACKAGE_OBLIGATIONS = 'finance_rd_benefits_package_obligations';
export const FINANCE_RD_REPORT_TOTALS = 'finance_rd_report_totals';
export const FINANCE_RD_PLAN_SOURCE_JOURNALS = 'finance_rd_plan_source_journals';
export const FINANCE_RD_AI_DUE_PERIODS = 'finance_rd_ai_due_periods';
export const FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_DISABLED = 'finance_rd_calendar_supplier_batches_disabled';
export const FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_SHADOW = 'finance_rd_calendar_supplier_batches_shadow';
export const FINANCE_RD_CALENDAR_SUPPLIER_BATCHES_ENFORCED = 'finance_rd_calendar_supplier_batches_enforced';
export const FINANCE_RD_CONTRACT_CONFIGURATION_ACCOUNTS = 'finance_rd_contract_configuration_accounts';
export const FINANCE_RD_INVOICE_LINE_ACCOUNTS = 'finance_rd_invoice_line_accounts';
export const FINANCE_RD_CALENDAR_REFUNDS_DISABLED = 'finance_rd_calendar_refunds_disabled';
export const FINANCE_RD_CALENDAR_REFUNDS_SHADOW = 'finance_rd_calendar_refunds_shadow';
export const FINANCE_RD_CALENDAR_REFUNDS_ENFORCED = 'finance_rd_calendar_refunds_enforced';
export const FINANCE_RD_ASSETS_FINANCIAL_PRODUCT_ENTRY = 'finance_rd_assets_financial_product_entry';
export const FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD = 'finance_rd_document_service_stock_guard';
export const FINANCE_RD_DOCUMENT_POS_STOCK_GUARD = 'finance_rd_document_pos_stock_guard';
export const FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD = 'finance_rd_document_manufacturing_stock_guard';
export const FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD = 'finance_rd_document_sales_stock_guard';
export const FINANCE_RD_CUSTOMER_RECEIPT_BY_PAYMENT = 'finance_rd_customer_receipt_by_payment';
export const FINANCE_RD_SALES_DOCUMENT_NUMBER_RC = 'finance_rd_sales_document_number_rc';
export const FINANCE_RD_DUE_SOURCE_RECOGNITION = 'finance_rd_due_source_recognition';
export const FINANCE_RD_DUE_SOURCE_ASSET = 'finance_rd_due_source_asset';
export const FINANCE_RD_DUE_SOURCE_INSTRUMENT = 'finance_rd_due_source_instrument';
export const FINANCE_RD_INVOICE_ASSET_ACCOUNTS = 'finance_rd_invoice_asset_accounts';
export const FINANCE_RD_AI_PROPOSAL_DRAFT = 'finance_rd_ai_proposal_draft';
export const FINANCE_RD_AI_PROPOSAL_INVOICE = 'finance_rd_ai_proposal_invoice';
export const FINANCE_RD_THAI_DOCUMENT_CHANGES = 'finance_rd_thai_document_changes';
export const FINANCE_RD_SALES_DOCUMENT_NUMBER_INV = 'finance_rd_sales_document_number_inv';
export const FINANCE_RD_MONEY_PAYMENT_SNAPSHOT_EXISTS = 'finance_rd_money_payment_snapshot_exists';
export const FINANCE_RD_ADJUSTMENT_ACCOUNTS = 'finance_rd_adjustment_accounts';
export const FINANCE_RD_CONSOLIDATION_UNPOSTED_PENDING = 'finance_rd_consolidation_unposted_pending';
export const FINANCE_RD_GROUP_ENTITIES_ACTIVE = 'finance_rd_group_entities_active';
export const FINANCE_RD_GROUP_ENTITY_HOLDING_COMPANY = 'finance_rd_group_entity_holding_company';
export const FINANCE_RD_INTERCOMPANY_PAIR_POINT = 'finance_rd_intercompany_pair_point';
export const FINANCE_RD_INTERCOMPANY_PAIR_POINT_ENFORCED = 'finance_rd_intercompany_pair_point_enforced';
export const FINANCE_RD_INTERCOMPANY_PAIR_WORKSPACE = 'finance_rd_intercompany_pair_workspace';
export const FINANCE_RD_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED = 'finance_rd_intercompany_pair_workspace_enforced';
export const FINANCE_RD_INTERCOMPANY_POINT = 'finance_rd_intercompany_point';
export const FINANCE_RD_INTERCOMPANY_POINT_ENFORCED = 'finance_rd_intercompany_point_enforced';
export const FINANCE_RD_INTERCOMPANY_WORKSPACE = 'finance_rd_intercompany_workspace';
export const FINANCE_RD_INTERCOMPANY_WORKSPACE_ENFORCED = 'finance_rd_intercompany_workspace_enforced';
export const FINANCE_RD_GROUP_OWNERSHIP_ROW = 'finance_rd_group_ownership_row';
export const FINANCE_RD_GROUP_OWNERSHIP_ROW_ENFORCED = 'finance_rd_group_ownership_row_enforced';
export const FINANCE_RD_GROUP_ACQUISITION_ROW = 'finance_rd_group_acquisition_row';
export const FINANCE_RD_GROUP_ACQUISITION_ROW_ENFORCED = 'finance_rd_group_acquisition_row_enforced';
export const FINANCE_RD_GROUP_OWNERSHIP_LIST = 'finance_rd_group_ownership_list';
export const FINANCE_RD_GROUP_OWNERSHIP_LIST_ENFORCED = 'finance_rd_group_ownership_list_enforced';
export const FINANCE_RD_GROUP_ACQUISITION_LIST = 'finance_rd_group_acquisition_list';
export const FINANCE_RD_GROUP_ACQUISITION_LIST_ENFORCED = 'finance_rd_group_acquisition_list_enforced';
export const FINANCE_RD_GROUP_EDITION_SOURCE_PERIODS = 'finance_rd_group_edition_source_periods';
export const FINANCE_RD_GROUP_EDITION_SOURCE_LINES = 'finance_rd_group_edition_source_lines';
export const FINANCE_RD_GROUP_EDITION_SOURCE_PAIR = 'finance_rd_group_edition_source_pair';
export const FINANCE_RD_GROUP_EDITION_SOURCE_ACQUISITION = 'finance_rd_group_edition_source_acquisition';
export const FINANCE_RD_GROUP_EDITION_SOURCE_EFFECT = 'finance_rd_group_edition_source_effect';
export const FINANCE_RD_GROUP_EDITION_POINT = 'finance_rd_group_edition_point';
export const FINANCE_RD_GROUP_EDITION_POINT_ENFORCED = 'finance_rd_group_edition_point_enforced';
export const FINANCE_RD_GROUP_EDITION_LIST = 'finance_rd_group_edition_list';
export const FINANCE_RD_GROUP_EDITION_LIST_ENFORCED = 'finance_rd_group_edition_list_enforced';
export const FINANCE_RD_GROUP_EDITION_CHARTS = 'finance_rd_group_edition_charts';
export const FINANCE_RD_GROUP_EDITION_CHARTS_ENFORCED = 'finance_rd_group_edition_charts_enforced';
export const FINANCE_RD_GROUP_EDITION_PERIODS = 'finance_rd_group_edition_periods';
export const FINANCE_RD_GROUP_EDITION_PERIODS_ENFORCED = 'finance_rd_group_edition_periods_enforced';
export const FINANCE_RD_GROUP_EDITION_ACCOUNTS = 'finance_rd_group_edition_accounts';
export const FINANCE_RD_GROUP_EDITION_ACCOUNTS_ENFORCED = 'finance_rd_group_edition_accounts_enforced';
export const FINANCE_RD_GROUP_EDITION_JOURNALS = 'finance_rd_group_edition_journals';
export const FINANCE_RD_GROUP_EDITION_JOURNALS_ENFORCED = 'finance_rd_group_edition_journals_enforced';
export const FINANCE_RD_CONSOLIDATION_RUN_LIST = 'finance_rd_consolidation_run_list';
export const FINANCE_RD_CONSOLIDATION_RUN_LIST_ENFORCED = 'finance_rd_consolidation_run_list_enforced';
export const FINANCE_RD_CONSOLIDATION_ELIM_HOLDING = 'finance_rd_consolidation_elim_holding';
export const FINANCE_RD_CONSOLIDATION_ELIM_HOLDING_ENFORCED = 'finance_rd_consolidation_elim_holding_enforced';
export const FINANCE_RD_CONSOLIDATION_ACCOUNTS_CHART = 'finance_rd_consolidation_accounts_chart';
export const FINANCE_RD_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED = 'finance_rd_consolidation_accounts_chart_enforced';
export const FINANCE_RD_CONSOLIDATION_ACCOUNTS_IDS = 'finance_rd_consolidation_accounts_ids';
export const FINANCE_RD_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED = 'finance_rd_consolidation_accounts_ids_enforced';
export const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_LIST = 'finance_rd_consolidation_intercompany_list';
export const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED = 'finance_rd_consolidation_intercompany_list_enforced';
export const FINANCE_RD_CONSOLIDATION_RUN_BY_ID = 'finance_rd_consolidation_run_by_id';
export const FINANCE_RD_CONSOLIDATION_RUN_BY_ID_ENFORCED = 'finance_rd_consolidation_run_by_id_enforced';
export const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_ROW = 'finance_rd_consolidation_intercompany_row';
export const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED = 'finance_rd_consolidation_intercompany_row_enforced';
export const FINANCE_RD_CONSOLIDATION_ELIM_RUN = 'finance_rd_consolidation_elim_run';
export const FINANCE_RD_CONSOLIDATION_ELIM_RUN_ENFORCED = 'finance_rd_consolidation_elim_run_enforced';
export const FINANCE_RD_HOSPITALITY_TAX_INVOICE_VIEW = 'finance_rd_hospitality_tax_invoice_view';
export const FINANCE_RD_LANDED_COST_POSTED_RECEIPT = 'finance_rd_landed_cost_posted_receipt';
export const FINANCE_RD_JOURNAL_ACTIVE_ACCOUNT_IDS = 'finance_rd_journal_active_account_ids';
export const FINANCE_RD_GROUP_ENTITY_IDS = 'finance_rd_group_entity_ids';
export const FINANCE_RD_PMS_RECEIPT_CREDITS = 'finance_rd_pms_receipt_credits';
export const FINANCE_RD_PMS_OVERVIEW_LEDGER = 'finance_rd_pms_overview_ledger';
export const FINANCE_RD_SALES_REVERSAL_SOURCE = 'finance_rd_sales_reversal_source';
export const FINANCE_RD_SUPPLIER_CORRECTION_SOURCE = 'finance_rd_supplier_correction_source';
export const FINANCE_RD_LEDGER_ACCOUNT_REFERENCES = 'finance_rd_ledger_account_references';
export const FINANCE_RD_LEDGER_JOURNALS_PAGED = 'finance_rd_ledger_journals_paged';
export const FINANCE_RD_WORKFLOW_DOCUMENT_INVOICE = 'finance_rd_workflow_document_invoice';
export const FINANCE_RD_TAX_SIGNATURE_IDENTITY_IMAGE = 'finance_rd_tax_signature_identity_image';
export const FINANCE_RD_REFUND_BANK_PLAIN = 'finance_rd_refund_bank_plain';
export const FINANCE_RD_REFUND_OBLIGATION_WORK = 'finance_rd_refund_obligation_work';
export const FINANCE_RD_INVOICE_BANK_STATEMENTS_PAGED = 'finance_rd_invoice_bank_statements_paged';
export const FINANCE_RD_INVOICE_TRIAL_BALANCE = 'finance_rd_invoice_trial_balance';
export const FINANCE_RD_INVOICE_BANK_STATEMENTS = 'finance_rd_invoice_bank_statements';
export const FINANCE_RD_INVOICE_BANK_TRANSACTIONS_PAGED = 'finance_rd_invoice_bank_transactions_paged';
export const FINANCE_RD_INVOICE_BANK_TRANSACTIONS = 'finance_rd_invoice_bank_transactions';
export const FINANCE_RD_REFUND_OBLIGATION_ALL = 'finance_rd_refund_obligation_all';
export const FINANCE_RD_REFUND_OBLIGATION_PAGE = 'finance_rd_refund_obligation_page';
export const FINANCE_RD_REFUND_BANK_RELEVANT = 'finance_rd_refund_bank_relevant';
export const FINANCE_RD_TAX_SIGNATURE_APPROVAL_IMAGE = 'finance_rd_tax_signature_approval_image';
export const FINANCE_RD_TAX_SIGNATURE_IDENTITY_VERSION = 'finance_rd_tax_signature_identity_version';
export const FINANCE_RD_TAX_SIGNATURE_ACTOR_SCOPE = 'finance_rd_tax_signature_actor_scope';
export const FINANCE_RD_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT = 'finance_rd_tax_signature_actor_scope_context';
export const FINANCE_RD_WORKFLOW_DOCUMENT_JOURNAL = 'finance_rd_workflow_document_journal';
export const FINANCE_RD_WORKFLOW_PAGE_INVOICE = 'finance_rd_workflow_page_invoice';
export const FINANCE_RD_WORKFLOW_PAGE_JOURNAL = 'finance_rd_workflow_page_journal';
export const FINANCE_RD_WORKFLOW_REFERENCE_INVOICE = 'finance_rd_workflow_reference_invoice';
export const FINANCE_RD_WORKFLOW_REFERENCE_JOURNAL = 'finance_rd_workflow_reference_journal';
export const FINANCE_RD_LEDGER_JOURNALS = 'finance_rd_ledger_journals';
export const FINANCE_RD_LEDGER_PERIOD_REFERENCES = 'finance_rd_ledger_period_references';
export const FINANCE_RD_SUPPLIER_CORRECTION_CANDIDATES = 'finance_rd_supplier_correction_candidates';
export const FINANCE_RD_SUPPLIER_CORRECTION_PREPARED = 'finance_rd_supplier_correction_prepared';
export const FINANCE_RD_SALES_REVERSAL_RECEIPT = 'finance_rd_sales_reversal_receipt';
export const FINANCE_RD_SALES_REVERSAL_EXISTS = 'finance_rd_sales_reversal_exists';
export const FINANCE_RD_PMS_OVERVIEW_EXCEPTIONS = 'finance_rd_pms_overview_exceptions';
export const FINANCE_RD_PMS_OVERVIEW_DOCUMENTS = 'finance_rd_pms_overview_documents';
export const FINANCE_RD_PMS_JOURNAL_LINES = 'finance_rd_pms_journal_lines';
export const FINANCE_RD_PMS_BANK_TRANSACTIONS = 'finance_rd_pms_bank_transactions';
export const FINANCE_RD_PMS_REVENUE_ACCOUNT = 'finance_rd_pms_revenue_account';
export const FINANCE_RD_GROUP_ENTITY_ACTIVE = 'finance_rd_group_entity_active';
export const FINANCE_RD_GROUP_PURCHASE_OWNERSHIP_ROW = 'finance_rd_group_purchase_ownership_row';
export const FINANCE_RD_GROUP_PURCHASE_ACQUISITION_ROW = 'finance_rd_group_purchase_acquisition_row';
export const FINANCE_RD_GROUP_PURCHASE_PAIR_COMPANIES = 'finance_rd_group_purchase_pair_companies';
export const FINANCE_RD_GROUP_PURCHASE_INTERCOMPANY_COMPANIES = 'finance_rd_group_purchase_intercompany_companies';
export const FINANCE_GUARD_JOURNAL_OPEN_PERIOD = 'finance_guard_journal_open_period';
export const FINANCE_GUARD_REFUND_BANK_MATCH = 'finance_guard_refund_bank_match';
export const FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY = 'finance_guard_goods_account_category';
export const FINANCE_GUARD_INVENTORY_CONSUMPTION_MAPPING = 'finance_guard_inventory_consumption_mapping';
export const FINANCE_GUARD_MFG_ACCOUNT_ASSET = 'finance_guard_mfg_account_asset';
export const FINANCE_GUARD_MFG_ACCOUNT_SCRAP = 'finance_guard_mfg_account_scrap';
export const FINANCE_GUARD_MFG_ACCOUNT_CONVERSION = 'finance_guard_mfg_account_conversion';
export const FINANCE_GUARD_PAYROLL_REMITTANCE_LIABILITY = 'finance_guard_payroll_remittance_liability';
export const FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT = 'finance_guard_journal_posting_account';
export const FINANCE_RD_LANDED_COST_SOURCE_RECEIPT = 'finance_rd_landed_cost_source_receipt';
export const FINANCE_GUARD_LANDED_COST_POSTED_RECEIPT = 'finance_guard_landed_cost_posted_receipt';
export const FINANCE_RD_COUNT_FUNCTIONAL_CURRENCY = 'finance_rd_count_functional_currency';
export const FINANCE_RD_COUNT_VARIANCE_CONFIG = 'finance_rd_count_variance_config';
export const FINANCE_GUARD_COUNT_OPEN_PERIOD = 'finance_guard_count_open_period';
export const FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT = 'finance_guard_hospitality_tax_invoice_current';
export const FINANCE_RD_ACQUISITION_SOURCE_EFFECT = 'finance_rd_acquisition_source_effect';
export const FINANCE_RD_THAI_PARTY_FROM_INVOICE = 'finance_rd_thai_party_from_invoice';
export const FINANCE_RD_THAI_PARTY_STATUS_PAYMENT = 'finance_rd_thai_party_status_payment';
export const FINANCE_RD_THAI_PARTY_STATUS_INVOICE = 'finance_rd_thai_party_status_invoice';
export const FINANCE_RD_ACCOUNT_CURRENCY = 'finance_rd_account_currency';
export const FINANCE_RD_SUPPLIER_PAYMENT_NATIVE = 'finance_rd_supplier_payment_native';
export const FINANCE_RD_ASSETS_FINANCIAL_REFERENCE_IMAGE = 'finance_rd_assets_financial_reference_image';
export const FINANCE_RD_SALES_SERVICE_REFERENCE_IMAGE = 'finance_rd_sales_service_reference_image';
export const FINANCE_RD_ASSIGNMENT_VERSION = 'finance_rd_assignment_version';
export const FINANCE_RD_PLAN_EDITION_APPROVED_POINT = 'finance_rd_plan_edition_approved_point';
export const FINANCE_RD_ENGINE_CALCULATION_RUN = 'finance_rd_engine_calculation_run';
export const FINANCE_RD_ENGINE_PERIOD = 'finance_rd_engine_period';
export const FINANCE_RD_POSTING_PREREQ_FX_RATES = 'finance_rd_posting_prereq_fx_rates';
export const FINANCE_RD_POSTING_PREREQ_MONEY_IMAGE = 'finance_rd_posting_prereq_money_image';
export const FINANCE_RD_LEDGER_DIMENSION_VALUES = 'finance_rd_ledger_dimension_values';
export const FINANCE_RD_INVOICE_ACCOUNTS = 'finance_rd_invoice_accounts';
export const FINANCE_RD_INVOICE_LINE_HISTORY = 'finance_rd_invoice_line_history';
export const FINANCE_RD_INVOICE_THAI_DOCUMENTS = 'finance_rd_invoice_thai_documents';
export const FINANCE_RD_INVOICE_PAYMENT_REVERSAL = 'finance_rd_invoice_payment_reversal';
export const FINANCE_RD_INVOICE_OPEN_PERIODS = 'finance_rd_invoice_open_periods';
export const FINANCE_RD_INVOICE_STATEMENT_ROWS = 'finance_rd_invoice_statement_rows';
export const FINANCE_RD_INVOICE_OPEN_INVOICES = 'finance_rd_invoice_open_invoices';
export const FINANCE_RD_INVOICE2_INVOICE_SNAPSHOT = 'finance_rd_invoice2_invoice_snapshot';
export const FINANCE_RD_INVOICE2_INVOICE_ALLOCATIONS = 'finance_rd_invoice2_invoice_allocations';
export const FINANCE_RD_INVOICE2_PAYMENTS = 'finance_rd_invoice2_payments';
export const FINANCE_RD_INVOICE2_PAYMENT_ALLOCATIONS = 'finance_rd_invoice2_payment_allocations';
export const FINANCE_RD_INVOICE2_BANK_CANDIDATES = 'finance_rd_invoice2_bank_candidates';
export const FINANCE_RD_INVOICE2_BANK_ACCOUNTS = 'finance_rd_invoice2_bank_accounts';
export const FINANCE_RD_INVOICE2_BANK_STATEMENT = 'finance_rd_invoice2_bank_statement';
export const FINANCE_RD_AI_POLICY = 'finance_rd_ai_policy';
export const FINANCE_RD_AI_PROPOSAL_EXACT = 'finance_rd_ai_proposal_exact';
export const FINANCE_RD_AI_CLAIMABLE = 'finance_rd_ai_claimable';
export const FINANCE_RD_AI_EVENTS = 'finance_rd_ai_events';
export const FINANCE_RD_AI_DUE_POLICIES = 'finance_rd_ai_due_policies';
export const FINANCE_RD_AI_BANK_CANDIDATES = 'finance_rd_ai_bank_candidates';
export const FINANCE_RD_AI_REPORT_CHARTS = 'finance_rd_ai_report_charts';
export const FINANCE_RD_AI_PROPOSAL_BY_SOURCE = 'finance_rd_ai_proposal_by_source';
export const FINANCE_RD_ASSET_POLICY_RULE = 'finance_rd_asset_policy_rule';
export const FINANCE_RD_ASSET_POLICY_MAPPINGS = 'finance_rd_asset_policy_mappings';
export const FINANCE_RD_ASSET_POLICY_POSTED_RUNS = 'finance_rd_asset_policy_posted_runs';
export const FINANCE_RD_ASSET_POLICY_LEGACY = 'finance_rd_asset_policy_legacy';
export const FINANCE_RD_ASSET_POLICY_WORKSPACE_ASSETS = 'finance_rd_asset_policy_workspace_assets';
export const FINANCE_RD_ASSET_POLICY_WORKSPACE_BOOKS = 'finance_rd_asset_policy_workspace_books';
export const FINANCE_RD_ASSET_POLICY_DISPOSAL = 'finance_rd_asset_policy_disposal';
export const FINANCE_RD_ASSET_POLICY_GAIN_LOSS = 'finance_rd_asset_policy_gain_loss';
export const FINANCE_RD_ASSET_POLICY_ASSET = 'finance_rd_asset_policy_asset';
export const FINANCE_RD_ASSET_POLICY_DISPOSAL_PENDING = 'finance_rd_asset_policy_disposal_pending';
export const FINANCE_RD_ASSET_POLICY_EDITION_ROW = 'finance_rd_asset_policy_edition_row';
export const FINANCE_RD_ASSET_POLICY_LEGACY_COUNT = 'finance_rd_asset_policy_legacy_count';
export const FINANCE_RD_ASSET_POLICY_RUN_PENDING = 'finance_rd_asset_policy_run_pending';
export const FINANCE_RD_ASSET_POLICY_OPEN_PERIOD = 'finance_rd_asset_policy_open_period';
export const FINANCE_RD_ASSET_POLICY_RUN_ROW = 'finance_rd_asset_policy_run_row';
export const FINANCE_RD_ASSET_POLICY_EDITION_PENDING = 'finance_rd_asset_policy_edition_pending';
export const FINANCE_RD_ASSET_POLICY_WORKSPACE_POLICIES = 'finance_rd_asset_policy_workspace_policies';
export const FINANCE_RD_ASSET_POLICY_WORKSPACE_RUNS = 'finance_rd_asset_policy_workspace_runs';
export const FINANCE_RD_ASSET_POLICY_WORKSPACE_PERIODS = 'finance_rd_asset_policy_workspace_periods';
export const FINANCE_RD_ASSET_POLICY_DISPOSAL_ASSET = 'finance_rd_asset_policy_disposal_asset';
export const FINANCE_RD_FIN_COMMAND_EXISTS = 'finance_rd_fin_command_exists';
export const FINANCE_RD_FIN_CHART_ROW = 'finance_rd_fin_chart_row';
export const FINANCE_RD_FIN_ACCOUNT_ROW = 'finance_rd_fin_account_row';
export const FINANCE_RD_FIN_ACCOUNT_BY_CODE = 'finance_rd_fin_account_by_code';
export const FINANCE_RD_FIN_JOURNAL_DEBIT = 'finance_rd_fin_journal_debit';
export const FINANCE_RD_FIN_JOURNAL_ROW = 'finance_rd_fin_journal_row';
export const FINANCE_RD_FIN_JOURNAL_LINES = 'finance_rd_fin_journal_lines';
export const FINANCE_RD_FIN_OPEN_PERIOD = 'finance_rd_fin_open_period';
export const FINANCE_RD_FIN2_ACCOUNT_INVOICE = 'finance_rd_fin2_account_invoice';
export const FINANCE_RD_FIN2_BUSINESS_BILLED = 'finance_rd_fin2_business_billed';
export const FINANCE_RD_FIN2_EDITABLE_INVOICE = 'finance_rd_fin2_editable_invoice';
export const FINANCE_RD_FIN2_POSTABLE_INVOICE = 'finance_rd_fin2_postable_invoice';
export const FINANCE_RD_FIN2_INVOICE_CHART = 'finance_rd_fin2_invoice_chart';
export const FINANCE_RD_FIN2_SETTLED_MONEY = 'finance_rd_fin2_settled_money';
export const FINANCE_RD_FIN2_APPROVED_PAYMENT = 'finance_rd_fin2_approved_payment';
export const FINANCE_RD_FIN2_FX_RUNS = 'finance_rd_fin2_fx_runs';
export const FINANCE_RD_FIN3_BANK_ACCOUNT = 'finance_rd_fin3_bank_account';
export const FINANCE_RD_FIN3_PAID_PAYMENT = 'finance_rd_fin3_paid_payment';
export const FINANCE_RD_FIN3_PAYMENT_ALLOCATIONS = 'finance_rd_fin3_payment_allocations';
export const FINANCE_RD_FIN3_CORRECTION_EXISTS = 'finance_rd_fin3_correction_exists';
export const FINANCE_RD_FIN3_FX_RUN_PERIOD = 'finance_rd_fin3_fx_run_period';
export const FINANCE_RD_FIN3_PERIOD_BY_ID = 'finance_rd_fin3_period_by_id';
export const FINANCE_RD_FIN3_BOOK_MAPPING = 'finance_rd_fin3_book_mapping';
export const FINANCE_RD_FIN3_OTHER_ACCOUNTS = 'finance_rd_fin3_other_accounts';
export const FINANCE_RD_FIN4_CUSTOMER_PARTY = 'finance_rd_fin4_customer_party';export const FINANCE_RD_FIN4_REVENUE_CONTRACT_ROW = 'finance_rd_fin4_revenue_contract_row';export const FINANCE_RD_FIN4_PAYMENT_ROW = 'finance_rd_fin4_payment_row';export const FINANCE_RD_FIN4_ACTIVE_CHART_ROW = 'finance_rd_fin4_active_chart_row';export const FINANCE_RD_FIN4_PERIOD_ROW = 'finance_rd_fin4_period_row';export const FINANCE_RD_FIN4_BANK_TXN_ROW = 'finance_rd_fin4_bank_txn_row';export const FINANCE_RD_FIN4_CONTROL_ACCOUNTS = 'finance_rd_fin4_control_accounts';export const FINANCE_RD_FIN4_BANK_CLOSING = 'finance_rd_fin4_bank_closing';export const FINANCE_RD_FIN4_LEDGER_SIGNED = 'finance_rd_fin4_ledger_signed';
export const FINANCE_RD_FIN5_PAYMENT_BANK_RECEIPTS = 'finance_rd_fin5_payment_bank_receipts';
export const FINANCE_RD_FIN5_DRAFT_ACCOUNT_USAGE = 'finance_rd_fin5_draft_account_usage';
export const FINANCE_RD_FIN5_CHART_CURRENCY = 'finance_rd_fin5_chart_currency';
export const FINANCE_RD_FIN5_ACCOUNT_UNUSED = 'finance_rd_fin5_account_unused';
export const FINANCE_RD_FIN5_CONFIRMATION_PAYMENT = 'finance_rd_fin5_confirmation_payment';
export const FINANCE_RD_FIN5_REALIZED_FX_ACCOUNTS = 'finance_rd_fin5_realized_fx_accounts';
export const FINANCE_RD_FIN5_BANK_ACCOUNT = 'finance_rd_fin5_bank_account';
export const FINANCE_RD_FIN5_FX_EXPOSURE_ROWS = 'finance_rd_fin5_fx_exposure_rows';
export const FINANCE_RD_FIN5_FX_CURRENCIES = 'finance_rd_fin5_fx_currencies';
export const FINANCE_RD_FIN5_CLOSE_SUBLEDGER = 'finance_rd_fin5_close_subledger';
export const FINANCE_RD_TAX_REGISTER_RECONCILIATION_ROWS = 'finance_rd_tax_register_reconciliation_rows';
export const FINANCE_RD_TAX_REGISTER_MISSING_SOURCES = 'finance_rd_tax_register_missing_sources';
export const FINANCE_RD_TAX_REGISTER_REPLACEMENT_ENTRIES = 'finance_rd_tax_register_replacement_entries';
export const FINANCE_RD_TAX_REGISTER_WORKSPACE_ENTRIES = 'finance_rd_tax_register_workspace_entries';
export const FINANCE_RD_TAX_REGISTER_WORKSPACE_CANDIDATES = 'finance_rd_tax_register_workspace_candidates';
export const FINANCE_RD_TAX_REGISTER_WORKSPACE_PACKAGES = 'finance_rd_tax_register_workspace_packages';
export const FINANCE_RD_TAX_REGISTER_WORKSPACE_CORRECTIONS = 'finance_rd_tax_register_workspace_corrections';
export const FINANCE_RD_TAX_REGISTER_CORRECTION_DETAIL_ROWS = 'finance_rd_tax_register_correction_detail_rows';
export const FINANCE_RD_TAX_REGISTER_ENTRY_HISTORY = 'finance_rd_tax_register_entry_history';
export const FINANCE_RD_TAX_REGISTER_PACKAGE_EVENTS = 'finance_rd_tax_register_package_events';
export const FINANCE_RD_MONEY_SCALE = 'finance_rd_money_scale';
export const FINANCE_RD_MONEY_SETTINGS = 'finance_rd_money_settings';
export const FINANCE_RD_MONEY_PREFERENCE = 'finance_rd_money_preference';
export const FINANCE_RD_MONEY_CARRY_SOURCE = 'finance_rd_money_carry_source';
export const FINANCE_RD_MONEY_REVERSAL_SOURCE = 'finance_rd_money_reversal_source';
export const FINANCE_RD_PROFILE_LIST = 'finance_rd_profile_list';
export const FINANCE_RD_PROFILE_APPROVED_EXISTS = 'finance_rd_profile_approved_exists';
export const FINANCE_RD_PROFILE_EVENTS = 'finance_rd_profile_events';
export const FINANCE_RD_WORKSPACE_DUE_AMOUNTS = 'finance_rd_workspace_due_amounts';
export const FINANCE_RD_WORKSPACE_GENERIC_PAYMENTS = 'finance_rd_workspace_generic_payments';
export const FINANCE_RD_WORKSPACE_SUPPLIER_BATCHES = 'finance_rd_workspace_supplier_batches';
export const FINANCE_RD_WORKSPACE_PARTIES = 'finance_rd_workspace_parties';
export const FINANCE_RD_WORKSPACE_PROFILE_COUNT = 'finance_rd_workspace_profile_count';
export const FINANCE_RD_WORKSPACE_CONTROL_COUNT = 'finance_rd_workspace_control_count';
export const FINANCE_RD_WORKSPACE_PERIODS = 'finance_rd_workspace_periods';
export const FINANCE_RD_COMMERCE_SETTINGS_IMAGE = 'finance_rd_commerce_settings_image';
export const FINANCE_RD_COMMERCE_SALES_DEFAULTS = 'finance_rd_commerce_sales_defaults';
export const FINANCE_RD_COMMERCE_ORDER_ROW = 'finance_rd_commerce_order_row';
export const FINANCE_RD_COMMERCE_ORDER_LIST = 'finance_rd_commerce_order_list';
export const FINANCE_RD_COMMERCE_ORDER_WORK_LIST = 'finance_rd_commerce_order_work_list';
export const FINANCE_RD_COMMERCE_FULFILLMENT_LIST = 'finance_rd_commerce_fulfillment_list';
export const FINANCE_RD_COMMERCE_RETURN_LIST = 'finance_rd_commerce_return_list';
export const FINANCE_RD_COMMERCE_FULFILLMENT_ROW = 'finance_rd_commerce_fulfillment_row';
export const FINANCE_RD_COMMERCE_RETURN_ROW = 'finance_rd_commerce_return_row';
export const FINANCE_RD_COMMERCE_FULFILLMENT_JOURNAL = 'finance_rd_commerce_fulfillment_journal';
export const FINANCE_RD_COMMERCE_RETURN_INVOICE = 'finance_rd_commerce_return_invoice';
export const FINANCE_RD_THAI_DOCUMENT_SEQUENCE = 'finance_rd_thai_document_sequence';
export const FINANCE_RD_THAI_INVOICE_SOURCE = 'finance_rd_thai_invoice_source';
export const FINANCE_RD_THAI_INVOICE_DOCUMENT_EXISTS = 'finance_rd_thai_invoice_document_exists';
export const FINANCE_RD_THAI_DOCUMENT_IDENTITIES = 'finance_rd_thai_document_identities';
export const FINANCE_RD_THAI_DOCUMENT_EXPORT = 'finance_rd_thai_document_export';
export const FINANCE_RD_CONSOLIDATION_ENTITIES = 'finance_rd_consolidation_entities';
export const FINANCE_RD_CONSOLIDATION_PERIOD = 'finance_rd_consolidation_period';
export const FINANCE_RD_CONSOLIDATION_SNAPSHOT_ACCOUNTS = 'finance_rd_consolidation_snapshot_accounts';
export const FINANCE_RD_CONSOLIDATION_ELIMINATION_ROW = 'finance_rd_consolidation_elimination_row';
export const FINANCE_RD_CONSOLIDATION_JOURNAL_LINE_COUNT = 'finance_rd_consolidation_journal_line_count';
export const FINANCE_RD_CONSOLIDATION_RUN_DUPLICATE = 'finance_rd_consolidation_run_duplicate';
export const FINANCE_RD_CONSOLIDATION_ELIMINATION_DETAIL = 'finance_rd_consolidation_elimination_detail';
export const FINANCE_RD_INTERCOMPANY_ENTITIES = 'finance_rd_intercompany_entities';
export const FINANCE_RD_INTERCOMPANY_JOURNAL = 'finance_rd_intercompany_journal';
export const FINANCE_RD_INTERCOMPANY_WORKSPACE_ENTITIES = 'finance_rd_intercompany_workspace_entities';
export const FINANCE_RD_INTERCOMPANY_AVAILABLE_COMPANIES = 'finance_rd_intercompany_available_companies';
export const FINANCE_RD_INTERCOMPANY_EXISTING_ENTITY = 'finance_rd_intercompany_existing_entity';
export const FINANCE_RD_INTERCOMPANY_PREVIOUS_ACTOR = 'finance_rd_intercompany_previous_actor';
export const FINANCE_RD_BOOK_OPENING_BALANCES = 'finance_rd_book_opening_balances';
export const FINANCE_RD_BOOK_SOURCE_POSTED_SINCE = 'finance_rd_book_source_posted_since';
export const FINANCE_RD_BOOK_SECONDARY_RULE_ACTIVE = 'finance_rd_book_secondary_rule_active';
export const FINANCE_RD_BOOK_POSTED_CHART = 'finance_rd_book_posted_chart';
export const FINANCE_RD_BOOK_WORKSPACE_RULES = 'finance_rd_book_workspace_rules';
export const FINANCE_RD_BOOK_WORKSPACE_MAPPINGS = 'finance_rd_book_workspace_mappings';
export const FINANCE_RD_BOOK_WORKSPACE_DEFINITIONS = 'finance_rd_book_workspace_definitions';
export const FINANCE_RD_BOOK_WORKSPACE_VALUES = 'finance_rd_book_workspace_values';
export const FINANCE_RD_BOOK_ACTIVE_CHARTS = 'finance_rd_book_active_charts';
export const FINANCE_RD_BOOK_WORKSPACE_ACCOUNTS = 'finance_rd_book_workspace_accounts';
export const FINANCE_RD_BOOK_CHART_PAIR = 'finance_rd_book_chart_pair';
export const FINANCE_RD_BOOK_CHAIN = 'finance_rd_book_chain';
export const FINANCE_RD_BOOK_PRIMARY_CHART_BY_RULE = 'finance_rd_book_primary_chart_by_rule';
export const FINANCE_RD_BOOK_OPEN_PERIOD = 'finance_rd_book_open_period';
export const FINANCE_RD_BOOK_ACCOUNTS = 'finance_rd_book_accounts';
export const FINANCE_RD_BOOK_MAPPING_CHANGED = 'finance_rd_book_mapping_changed';
export const FINANCE_RD_TAX_REGISTER_SOURCE_INVOICE = 'finance_rd_tax_register_source_invoice';
export const FINANCE_RD_TAX_REGISTER_SOURCE_BILLING_CREDIT = 'finance_rd_tax_register_source_billing_credit';
export const FINANCE_RD_WITHHOLDING_PREVIOUS_INCOME = 'finance_rd_withholding_previous_income';
export const FINANCE_RD_WITHHOLDING_ASSESSMENT_ROW = 'finance_rd_withholding_assessment_row';
export const FINANCE_RD_WITHHOLDING_CONFIGURED_SUPPLIER = 'finance_rd_withholding_configured_supplier';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_INVOICES = 'finance_rd_withholding_workspace_invoices';
export const FINANCE_RD_REFUND_BANK_EXPORT_RECEIPT = 'finance_rd_refund_bank_export_receipt';
export const FINANCE_RD_REFUND_BANK_TRANSACTION_COUNT = 'finance_rd_refund_bank_transaction_count';
export const FINANCE_RD_REFUND_BANK_MAPPINGS = 'finance_rd_refund_bank_mappings';
export const FINANCE_RD_GROUP_EDITION_SOURCE_REGISTRATION = 'finance_rd_group_edition_source_registration';
export const FINANCE_RD_GROUP_EDITION_SOURCE_OWNERSHIP = 'finance_rd_group_edition_source_ownership';
export const FINANCE_RD_GROUP_EDITION_SOURCE_CALC = 'finance_rd_group_edition_source_calc';
export const FINANCE_RD_GROUP_EDITION_SOURCE_CALC_CURRENCY = 'finance_rd_group_edition_source_calc_currency';
export const FINANCE_RD_INSTRUMENT_BANK = 'finance_rd_instrument_bank';
export const FINANCE_RD_INSTRUMENT_WORKSPACE_BANK = 'finance_rd_instrument_workspace_bank';
export const FINANCE_RD_COMMERCE_JOURNAL_LINES = 'finance_rd_commerce_journal_lines';
export const FINANCE_RD_COMMERCE_JOURNAL_LINE_NET = 'finance_rd_commerce_journal_line_net';
export const FINANCE_RD_COMMERCE_SUPPLIER_INSTRUCTION = 'finance_rd_commerce_supplier_instruction';
export const FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT = 'finance_guard_withholding_bank_account';
export const FINANCE_GUARD_GROUP_EDITION_VERSION = 'finance_guard_group_edition_version';
export const FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED = 'finance_guard_commerce_fulfillment_invoiced';
export const FINANCE_GUARD_COMMERCE_RETURN_POSTED = 'finance_guard_commerce_return_posted';
export const FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL = 'finance_guard_commerce_return_fx_journal';
export const FINANCE_GUARD_THAI_DOCUMENT_NUMBER = 'finance_guard_thai_document_number';
export const FINANCE_GUARD_THAI_INVOICE_SOURCE = 'finance_guard_thai_invoice_source';
export const FINANCE_GUARD_THAI_SINGLE_DOCUMENT = 'finance_guard_thai_single_document';
export const FINANCE_GUARD_CONSOLIDATION_ELIMINATION_SOURCE_UNIQUE = 'finance_guard_consolidation_elimination_source_unique';
export const FINANCE_GUARD_CONSOLIDATION_ELIMINATION_VERSION = 'finance_guard_consolidation_elimination_version';
export const FINANCE_GUARD_CONSOLIDATION_JOURNAL_NOT_REVERSED = 'finance_guard_consolidation_journal_not_reversed';
export const FINANCE_GUARD_CONSOLIDATION_JOURNAL_LINE_UNIQUE = 'finance_guard_consolidation_journal_line_unique';
export const FINANCE_GUARD_CONSOLIDATION_RUN_UNIQUE = 'finance_guard_consolidation_run_unique';
export const FINANCE_GUARD_CONSOLIDATION_RUN_VERSION = 'finance_guard_consolidation_run_version';
export const FINANCE_GUARD_INTERCOMPANY_ENTITY_UNIQUE = 'finance_guard_intercompany_entity_unique';
export const FINANCE_GUARD_INTERCOMPANY_EVENT_INDEPENDENT = 'finance_guard_intercompany_event_independent';
export const FINANCE_GUARD_ASSET_POLICY_EDITION_VERSION = 'finance_guard_asset_policy_edition_version';
export const FINANCE_GUARD_ASSET_POLICY_RUN_VERSION = 'finance_guard_asset_policy_run_version';
export const FINANCE_RD_COLLECTION_INVOICE_ROW = 'finance_rd_collection_invoice_row';
export const FINANCE_RD_COLLECTION_EXISTING_STAGE = 'finance_rd_collection_existing_stage';
export const FINANCE_RD_COLLECTION_CASE_BY_ID = 'finance_rd_collection_case_by_id';
export const FINANCE_RD_COLLECTION_CASE_CHILD = 'finance_rd_collection_case_child';
export const FINANCE_RD_COLLECTION_CASE_DELIVERY = 'finance_rd_collection_case_delivery';
export const FINANCE_RD_PAYROLL_PAYMENT_BATCH_INVOICE = 'finance_rd_payroll_payment_batch_invoice';
export const FINANCE_RD_PAYROLL_PAYABLES = 'finance_rd_payroll_payables';
export const FINANCE_RD_COMMERCE_INVOICE_ROW = 'finance_rd_commerce_invoice_row';
export const FINANCE_RD_COMMERCE_JOURNAL_POSTED = 'finance_rd_commerce_journal_posted';
export const FINANCE_RD_COMMERCE_BANK_ACCOUNT = 'finance_rd_commerce_bank_account';
export const FINANCE_RD_REFUND_INSTRUCTION_POINT = 'finance_rd_refund_instruction_point';
export const FINANCE_RD_REFUND_WORKSPACE_INSTRUCTIONS = 'finance_rd_refund_workspace_instructions';
export const FINANCE_RD_DOCUMENT_COMMAND_RECEIPT_EXISTS = 'finance_rd_document_command_receipt_exists';
export const FINANCE_RD_DOCUMENT_SOURCE_TYPE = 'finance_rd_document_source_type';
export const FINANCE_RD_COLLECTION_BANK_OPENING = 'finance_rd_collection_bank_opening';
export const FINANCE_RD_PAYROLL_PAYMENT_BATCH_TRANSACTION = 'finance_rd_payroll_payment_batch_transaction';
export const FINANCE_RD_DOCUMENT_LEGACY_FIELD_JOURNAL = 'finance_rd_document_legacy_field_journal';
export const FINANCE_RD_REFUND_BANK_RETAINED_RECEIPT = 'finance_rd_refund_bank_retained_receipt';
export const FINANCE_RD_REFUND_BANK_MARKED_INSTRUCTION = 'finance_rd_refund_bank_marked_instruction';
export const FINANCE_RD_ACCRUAL_EXISTING_RUN = 'finance_rd_accrual_existing_run';
export const FINANCE_RD_ACCRUAL_RUN_ROW = 'finance_rd_accrual_run_row';
export const FINANCE_RD_INSTRUMENT_HISTORY = 'finance_rd_instrument_history';
export const FINANCE_RD_INSTRUMENT_DRAFT_CHILD_EDITION = 'finance_rd_instrument_draft_child_edition';
export const FINANCE_RD_REFUND_BANK_ACCOUNT_ROW = 'finance_rd_refund_bank_account_row';
export const FINANCE_RD_REFUND_BANK_CHART_ROW = 'finance_rd_refund_bank_chart_row';
export const FINANCE_RD_ACCRUAL_SCHEDULE_POINT = 'finance_rd_accrual_schedule_point';
export const FINANCE_RD_ASSET_ROW = 'finance_rd_asset_row';
export const FINANCE_RD_ASSET_DISPOSAL_ROW = 'finance_rd_asset_disposal_row';
export const FINANCE_RD_INSTRUMENT_EDITION_ROW = 'finance_rd_instrument_edition_row';
export const FINANCE_RD_INSTRUMENT_RUN_ROW = 'finance_rd_instrument_run_row';
export const FINANCE_RD_INSTRUMENT_CHART_POINT = 'finance_rd_instrument_chart_point';
export const FINANCE_RD_ASSET_DEPRECIATIONS = 'finance_rd_asset_depreciations';
export const FINANCE_RD_SECONDARY_CHART_RULE_APPROVED = 'finance_rd_secondary_chart_rule_approved';
export const FINANCE_RD_ACTIVE_ACCOUNT_LIST = 'finance_rd_active_account_list';
export const FINANCE_RD_ACTIVE_ACCOUNT_CHART_ID = 'finance_rd_active_account_chart_id';
export const FINANCE_RD_COMMERCE_GOODS_JOURNAL_LINES = 'finance_rd_commerce_goods_journal_lines';
export const FINANCE_RD_INVENTORY_CONSUMPTION_POSTING_CONFIG = 'finance_rd_inventory_consumption_posting_config';
export const FINANCE_RD_DUE_WORKSPACE_OPEN = 'finance_rd_due_workspace_open';
export const FINANCE_RD_ASSET_FINANCIAL_OWNER_IMAGE = 'finance_rd_asset_financial_owner_image';
export const FINANCE_RD_ASSET_FINANCIAL_RETAINED_IMAGE = 'finance_rd_asset_financial_retained_image';
export const FINANCE_RD_BANK_MATCH_CANDIDATES = 'finance_rd_bank_match_candidates';
export const FINANCE_RD_BANK_SUGGESTION_TARGETS = 'finance_rd_bank_suggestion_targets';
export const FINANCE_RD_EXPANSION_WORK_ROWS = 'finance_rd_expansion_work_rows';
export const FINANCE_RD_EXPANSION_WORK_ROWS_OPEN = 'finance_rd_expansion_work_rows_open';
export const FINANCE_RD_EXPANSION_WORK_DUE = 'finance_rd_expansion_work_due';
export const FINANCE_RD_EXPANSION_WORK_DUE_OPEN = 'finance_rd_expansion_work_due_open';
export const FINANCE_RD_COLLECTION_BOOK_SOURCE = 'finance_rd_collection_book_source';
export const FINANCE_RD_COLLECTION_EXPOSURES = 'finance_rd_collection_exposures';
export const FINANCE_RD_PMS_RECORD_CONTROL_ROWS = 'finance_rd_pms_record_control_rows';
export const FINANCE_RD_PMS_RECORD_CONTROL_BALANCE = 'finance_rd_pms_record_control_balance';
export const FINANCE_RD_MFG_POSTING_PERIOD = 'finance_rd_mfg_posting_period';
export const FINANCE_RD_PAYROLL_REMITTANCE_POSTED_RUN = 'finance_rd_payroll_remittance_posted_run';
export const FINANCE_RD_RECORD_PRESENTATION_PARTIES = 'finance_rd_record_presentation_parties';
export const FINANCE_RD_RECORD_PRESENTATION_INVOICE = 'finance_rd_record_presentation_invoice';
export const FINANCE_RD_RECORD_PRESENTATION_PAYMENT = 'finance_rd_record_presentation_payment';
export const FINANCE_RD_HOSPITALITY_ADDON_POS_RESTAURANT = 'hospitality_addon_pos_restaurant';
export const FINANCE_RD_HOSPITALITY_ADDON_POS_HOTEL = 'hospitality_addon_pos_hotel';
export const FINANCE_RD_HOSPITALITY_ADDON_PMS_HOTEL = 'hospitality_addon_pms_hotel';
export const FINANCE_RD_HOSPITALITY_ADDON_PMS_MINIBAR = 'hospitality_addon_pms_minibar';
export const FINANCE_RD_PEOPLE_ADDON_FACTS_PAYROLL = 'people_addon_facts_payroll';
export const FINANCE_RD_PEOPLE_ADDON_FACTS_EXPENSES = 'people_addon_facts_expenses';
export const FINANCE_RD_PEOPLE_ADDON_EVIDENCE_PAYROLL = 'people_addon_evidence_payroll';
export const FINANCE_RD_PEOPLE_ADDON_EVIDENCE_EXPENSES = 'people_addon_evidence_expenses';
export const FINANCE_RD_SERVICE_PAYMENT_SOURCE_INVOICE = 'service_payment_source_invoice';
export const FINANCE_RD_SERVICE_PAYMENT_SOURCE_PAYMENT = 'service_payment_source_payment';
export const FINANCE_RD_SERVICE_PAYMENT_LEGACY_INVOICE = 'service_payment_legacy_invoice';
export const FINANCE_RD_SERVICE_PAYMENT_LEGACY_PAYMENT = 'service_payment_legacy_payment';
export const FINANCE_RD_SUPPLIER_PAYMENT_BATCH_SOURCE = 'supplier_payment_batch_source';
export const FINANCE_RD_SUPPLIER_PAYMENT_INSTRUCTION_SOURCE = 'supplier_payment_instruction_source';
export const FINANCE_RD_SUPPLIER_PAYMENT_OWNED_INVOICE = 'supplier_payment_owned_invoice';
export const FINANCE_RD_DUE_WORKSPACE_SCOPED = 'finance_rd_due_workspace_scoped';
export const FINANCE_RD_DUE_CANDIDATES_OPEN = 'finance_rd_due_candidates_open';
export const FINANCE_RD_DUE_CANDIDATES_SCOPED = 'finance_rd_due_candidates_scoped';
export const FINANCE_RD_COMMERCE_OPEN_PERIODS = 'finance_rd_commerce_open_periods';
export const FINANCE_RD_COMMERCE_ACTIVE_PARTIES = 'finance_rd_commerce_active_parties';
export const FINANCE_RD_REFUND_FX_ACCOUNTS = 'finance_rd_refund_fx_accounts';
export const FINANCE_RD_REFUND_WORKSPACE_FX_ACCOUNTS = 'finance_rd_refund_workspace_fx_accounts';
export const FINANCE_RD_WITHHOLDING_REMITTED = 'finance_rd_withholding_remitted';
export const FINANCE_RD_REFUND_BANK_IMPORT_REPLAY = 'finance_rd_refund_bank_import_replay';
export const FINANCE_RD_REFUND_BANK_INSTRUCTION_MARKER = 'finance_rd_refund_bank_instruction_marker';
export const FINANCE_RD_REFUND_CONFIRM_REPLAY = 'finance_rd_refund_confirm_replay';
export const FINANCE_RD_ACCRUAL_OPEN_PERIODS = 'finance_rd_accrual_open_periods';
export const FINANCE_RD_ACCRUAL_SCHEDULE_DETAIL = 'finance_rd_accrual_schedule_detail';
export const FINANCE_RD_ACCRUAL_RUN_DETAIL = 'finance_rd_accrual_run_detail';
export const FINANCE_RD_ASSET_REFERENCE_LIST = 'finance_rd_asset_reference_list';
export const FINANCE_RD_ASSET_DRAFT_DISPOSAL = 'finance_rd_asset_draft_disposal';
export const FINANCE_RD_COMMERCE_ACCOUNT_PROBE = 'finance_rd_commerce_account_probe';
export const FINANCE_RD_REFUND_ACTIVE_CHART_CURRENCY = 'finance_rd_refund_active_chart_currency';
export const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_EXPORTED = 'finance_guard_tax_statutory_package_exported';
export const FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT = 'finance_guard_withholding_payment_draft';
export const FINANCE_GUARD_INSTRUMENT_RUN_DRAFT = 'finance_guard_instrument_run_draft';
export const FINANCE_GUARD_PERIOD_OPEN_DATES = 'finance_guard_period_open_dates';
export const FINANCE_GUARD_TAX_VAT_CORRECTION_PREPARED = 'finance_guard_tax_vat_correction_prepared';
export const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_PREPARED = 'finance_guard_tax_statutory_package_prepared';
export const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_APPROVED_FOR_EXPORT = 'finance_guard_tax_statutory_package_approved_for_export';
export const FINANCE_GUARD_TAX_ENTRY_PREPARED = 'finance_guard_tax_entry_prepared';
export const FINANCE_GUARD_TAX_CURRENT_ENTRY_APPROVED = 'finance_guard_tax_current_entry_approved';
export const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_CONSUMED = 'finance_guard_withholding_assessment_consumed';
export const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_DRAFT = 'finance_guard_withholding_assessment_draft';
export const FINANCE_GUARD_ACCRUAL_SCHEDULE_ACTIVE = 'finance_guard_accrual_schedule_active';
export const FINANCE_GUARD_ASSET_DISPOSAL_DRAFT = 'finance_guard_asset_disposal_draft';
export const FINANCE_GUARD_INSTRUMENT_EDITION_DRAFT = 'finance_guard_instrument_edition_draft';
export const FINANCE_GUARD_TAX_VAT_CORRECTION_VOLUME = 'finance_guard_tax_vat_correction_volume';
export const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_OPEN = 'finance_guard_tax_statutory_package_open';
export const FINANCE_GUARD_WITHHOLDING_UNREMITTED = 'finance_guard_withholding_unremitted';
export const FINANCE_GUARD_SUPPLIER_BATCH_OWNER = 'finance_guard_supplier_batch_owner';
export const FINANCE_GUARD_TAX_FAMILY_EVIDENCE = 'finance_guard_tax_family_evidence';
export const FINANCE_GUARD_TAX_REGISTER_JSON = 'finance_guard_tax_register_json';
export const FINANCE_GUARD_BANK_TXN_OPEN_VERSION = 'finance_guard_bank_txn_open_version';
export const FINANCE_GUARD_BANK_TXN_MATCHED_GROUP = 'finance_guard_bank_txn_matched_group';
export const FINANCE_GUARD_JOURNAL_POSTED_VERSION = 'finance_guard_journal_posted_version';
export const FINANCE_GUARD_THAI_DOCUMENT_ACTIVE = 'finance_guard_thai_document_active';
export const FINANCE_GUARD_THAI_CHANGE_DRAFT_VERSION = 'finance_guard_thai_change_draft_version';
export const FINANCE_GUARD_THAI_PAYMENT_SETTLED = 'finance_guard_thai_payment_settled';
export const FINANCE_GUARD_THAI_INVOICE_POSTED = 'finance_guard_thai_invoice_posted';
export const FINANCE_GUARD_ACQUISITION_APPROVED_VERSION = 'finance_guard_acquisition_approved_version';
export const FINANCE_GUARD_ACQUISITION_DRAFT_VERSION = 'finance_guard_acquisition_draft_version';
export const FINANCE_GUARD_WITHHOLDING_REMITTED_BIT = 'finance_guard_withholding_remitted_bit';
export const FINANCE_GUARD_WITHHOLDING_PACKAGE_DRAFT_VERSION = 'finance_guard_withholding_package_draft_version';
export const FINANCE_GUARD_WITHHOLDING_PACKAGE_APPROVED_VERSION = 'finance_guard_withholding_package_approved_version';
export const FINANCE_GUARD_WITHHOLDING_REMITTANCE_CONFIRMED_VERSION = 'finance_guard_withholding_remittance_confirmed_version';
export const FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION = 'finance_guard_active_account_version';
export const FINANCE_GUARD_TAX_RECONCILIATION_EVIDENCE = 'finance_guard_tax_reconciliation_evidence';
export const FINANCE_GUARD_TAX_MISSING_SOURCES = 'finance_guard_tax_missing_sources';
export const FINANCE_GUARD_TAX_PENDING_CORRECTIONS = 'finance_guard_tax_pending_corrections';
export const FINANCE_GUARD_ACTIVE_PARTY_VERSION = 'finance_guard_active_party_version';
export const FINANCE_GUARD_INVOICE_LINE_REVISION = 'finance_guard_invoice_line_revision';
export const FINANCE_GUARD_STATEMENT_PACKAGE_DRAFT_VERSION = 'finance_guard_statement_package_draft_version';
export const FINANCE_GUARD_YEAR_CLOSING_DRAFT_VERSION = 'finance_guard_year_closing_draft_version';
export const FINANCE_GUARD_PERIOD_OPEN_END_DATE = 'finance_guard_period_open_end_date';
export const FINANCE_GUARD_EARLIER_PERIODS_CLOSED = 'finance_guard_earlier_periods_closed';
export const FINANCE_GUARD_BUSINESS_CONTRACT_ACTIVE_VERSION = 'finance_guard_business_contract_active_version';
export const FINANCE_GUARD_BUSINESS_CONTRACT_RETAINED_VERSION = 'finance_guard_business_contract_retained_version';
export const FINANCE_GUARD_CONTRACT_INVOICE_DRAFT_VOIDED = 'finance_guard_contract_invoice_draft_voided';
export const FINANCE_GUARD_RECOGNITION_DRAFT_VERSION = 'finance_guard_recognition_draft_version';
export const FINANCE_GUARD_RECOGNITION_POSTED_VERSION = 'finance_guard_recognition_posted_version';
export const FINANCE_GUARD_PLAN_EDITION_APPROVED_VERSION = 'finance_guard_plan_edition_approved_version';
export const FINANCE_GUARD_PLAN_EDITION_DRAFT_VERSION = 'finance_guard_plan_edition_draft_version';
export const FINANCE_GUARD_AI_BUDGET = 'finance_guard_ai_budget';
export const FINANCE_GUARD_WITHHOLDING_BANK_MATCH = 'finance_guard_withholding_bank_match';
export const FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT_ACTIVE = 'finance_guard_withholding_bank_account_active';
export const FINANCE_GUARD_WITHHOLDING_LIABILITY_ACCOUNT_ACTIVE = 'finance_guard_withholding_liability_account_active';
export const FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT_CREATOR = 'finance_guard_withholding_payment_draft_creator';
export const FINANCE_GUARD_ACCRUAL_SCHEDULE_VERSION = 'finance_guard_accrual_schedule_version';
export const FINANCE_GUARD_ASSET_VERSION = 'finance_guard_asset_version';
export const FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE = 'finance_guard_commerce_account_chart_active';
export const FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE = 'finance_guard_commerce_bank_chart_active';
export const FINANCE_GUARD_REFUND_INSTRUCTION_STATUS_VERSION = 'finance_guard_refund_instruction_status_version';
export const FINANCE_GUARD_REFUND_OBLIGATION_APPROVED_FLOOR = 'finance_guard_refund_obligation_approved_floor';
export const FINANCE_GUARD_TAX_PARTY_VERSION = 'finance_guard_tax_party_version';
export const FINANCE_GUARD_TAX_PROFILE_STATUTORY = 'finance_guard_tax_profile_statutory';
export const FINANCE_GUARD_TAX_CLOSE_PROFILE_ABSENT = 'finance_guard_tax_close_profile_absent';
export const FINANCE_GUARD_TAX_CLOSE_PROFILE = 'finance_guard_tax_close_profile';
export const FINANCE_GUARD_TAX_FAMILY_CORRECTION_ABSENT = 'finance_guard_tax_family_correction_absent';
export const FINANCE_GUARD_TAX_PROFILE_APPROVED = 'finance_guard_tax_profile_approved';
export const FINANCE_GUARD_TAX_CALCULATION_PREPARED = 'finance_guard_tax_calculation_prepared';
export const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_APPROVED = 'finance_guard_withholding_assessment_approved';
export const FINANCE_GUARD_WITHHOLDING_INVOICE_POSTED = 'finance_guard_withholding_invoice_posted';
export const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_ABSENT = 'finance_guard_withholding_assessment_absent';
export const FINANCE_GUARD_ACCRUAL_RUN_PREPARED = 'finance_guard_accrual_run_prepared';
export const FINANCE_GUARD_ACCRUAL_PERIOD_OPEN = 'finance_guard_accrual_period_open';
export const FINANCE_GUARD_ASSET_POLICY_ABSENT = 'finance_guard_asset_policy_absent';
export const FINANCE_GUARD_ASSET_DRAFT_DISPOSAL_ABSENT = 'finance_guard_asset_draft_disposal_absent';
export const FINANCE_GUARD_COLLECTION_REVISE_PARENT = 'finance_guard_collection_revise_parent';
export const FINANCE_GUARD_COLLECTION_CASE_VERSION = 'finance_guard_collection_case_version';
export const FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY = 'finance_guard_commerce_party_active_currency';
export const FINANCE_GUARD_COMMERCE_PARTY_VERSION = 'finance_guard_commerce_party_version';
export const FINANCE_GUARD_SUPPLIER_RESERVATION = 'finance_guard_supplier_reservation';
export const FINANCE_GUARD_COLLECTIONS_TOOL = 'finance_guard_collections_tool';
export const FINANCE_GUARD_COLLECTION_INVOICE_PREPARE = 'finance_guard_collection_invoice_prepare';
export const FINANCE_GUARD_COLLECTION_INVOICE_REVISE = 'finance_guard_collection_invoice_revise';
export const FINANCE_GUARD_COLLECTION_INVOICE_DECIDE = 'finance_guard_collection_invoice_decide';
export const FINANCE_GUARD_COMMERCE_JOURNAL_PERIODS_OPEN = 'finance_guard_commerce_journal_periods_open';
export const FINANCE_GUARD_COMMERCE_CHART_INVOICE_FX = 'finance_guard_commerce_chart_invoice_fx';
export const FINANCE_GUARD_COMMERCE_INVOICE_OUTSTANDING = 'finance_guard_commerce_invoice_outstanding';
export const FINANCE_GUARD_REFUND_OBLIGATION_PENDING = 'finance_guard_refund_obligation_pending';
export const FINANCE_GUARD_REFUND_OBLIGATION_AVAILABLE = 'finance_guard_refund_obligation_available';
export const FINANCE_GUARD_REFUND_INSTRUCTION_PREPARED = 'finance_guard_refund_instruction_prepared';
export const FINANCE_GUARD_REFUND_INSTRUCTION_EXPORTED = 'finance_guard_refund_instruction_exported';
export const FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION = 'finance_guard_payroll_supplier_instruction';
export const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_SOURCE = 'finance_guard_withholding_assessment_source';
export const FINANCE_GUARD_WITHHOLDING_PACKAGE_PENDING = 'finance_guard_withholding_package_pending';
export const FINANCE_GUARD_WITHHOLDING_SOURCE_COUNT = 'finance_guard_withholding_source_count';
export const FINANCE_GUARD_WITHHOLDING_SOURCE_DOCUMENT = 'finance_guard_withholding_source_document';

const unavailable = (): never => {
  throw new ApiError(503, 'FINANCE_NATIVE_READ_UNAVAILABLE', 'The native Finance read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_FINANCE_READ_CONFIG;
  if (!raw) return unavailable();
  let value: unknown;
  try { value = JSON.parse(raw); } catch { return unavailable(); }
  if (!record(value) || typeof value.privateBaseUrl !== 'string' || !Array.isArray(value.holdings)) return unavailable();
  if (typeof value.timeoutMs !== 'number' || !Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 250 || value.timeoutMs > 30_000) return unavailable();
  let base: URL;
  try { base = new URL(value.privateBaseUrl); } catch { return unavailable(); }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname) || !base.port ||
    reservedPorts.has(port) || (port >= 3200 && port <= 3299) || base.username || base.password ||
    value.privateBaseUrl !== base.origin
  ) return unavailable();
  const holdings = value.holdings.map((item: unknown) => {
    if (!record(item) || typeof item.origin !== 'string' || typeof item.holdingSlug !== 'string' ||
        typeof item.holdingId !== 'string' || typeof item.companyId !== 'string') return unavailable();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return unavailable(); }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password ||
        !/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug)) return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId, companyId: item.companyId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

/** Test seam: the production transport always preserves the explicit Host. */
let financeReadTransport: ((url: URL, init: RequestInit) => Promise<Response>) | undefined;

export function setNativeFinanceReadTransportForTest(
  transport: (url: URL, init: RequestInit) => Promise<Response>,
): void {
  financeReadTransport = transport;
}

/** Plan one owner statement in Rust and prepare it for the caller's unit. The
 * kind selects the SQL; only routing-scoped values cross the wire. */
async function financePlanStatements(
  kind: string,
  values: readonly unknown[],
  path: 'command-plan' | 'lock-plan',
  suppliedKey?: string,
  operation?: string,
  fragments?: readonly string[],
  scheduledFragment?: string,
): Promise<Array<{ sql: string; values: readonly unknown[] }>> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = suppliedKey ?? 'fin-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).update(fragments ? JSON.stringify(fragments) : '').update(scheduledFragment ?? '').digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/finance/${path}`, config.privateBaseUrl);
  let response: Response;
  try {
    const init: RequestInit = {
      method: 'POST',
      headers: {
        host: new URL(holding.origin).host,
        origin: holding.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
        'x-erpx-context-company': holding.companyId,
      },
      body: JSON.stringify({ kind, values, now: Date.now(), ...(operation ? { operation } : {}), ...(fragments ? { fragments: [...fragments] } : {}), ...(scheduledFragment ? { scheduledFragment } : {}) }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    };
    response = financeReadTransport
      ? await financeReadTransport(url, init)
      : await nativeRequest(url, {
          method: 'POST',
          headers: Object.fromEntries(new Headers(init.headers).entries()),
          body: typeof init.body === 'string' ? init.body : undefined,
          signal: init.signal ?? undefined,
        }, config.timeoutMs);
  } catch { return unavailable(); }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(response.status, err?.code ?? 'FINANCE_NATIVE_READ_FAILED', err?.message ?? 'The native Finance read was rejected.');
    }
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const statements = record(payload) ? (payload as { data?: { statements?: unknown } }).data?.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1) return unavailable();
  return statements.map((statement: unknown) => {
    if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values)) return unavailable();
    return { sql: statement.sql, values: statement.values };
  });
}

async function financePlan<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  suppliedKey?: string,
  operation?: string,
  fragments?: readonly string[],
  scheduledFragment?: string,
): Promise<SqlResult<T>> {
  const results = await executeNativeBatch<T>(db, await financePlanStatements(kind, values, 'command-plan', suppliedKey, operation, fragments, scheduledFragment));
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

export async function nativeFinanceReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  return financePlan<T>(kind, values, db);
}


/** Plan one owner read and return its SQL/values without executing it, for
 * callers that compose native-owned SQL into a cursor page. */
export async function nativeFinanceReadStatement(
  kind: string,
  values: readonly unknown[],
): Promise<{ sql: string; values: readonly unknown[] }> {
  const [statement] = await financePlanStatements(kind, values, 'command-plan');
  if (!statement) throw new ApiError(503, 'FINANCE_NATIVE_READ_UNAVAILABLE', 'The native Finance read is unavailable.');
  return statement;
}

/** Plan a fixed caller-unit lock in Rust and prepare it for the caller's open
 * unit. The caller batches the returned statement, preserving lock order and
 * the surrounding serializable transaction. */
export async function nativeFinanceLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlStatement[]> {
  if (!/^finance_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  return (await financePlanStatements(kind, values, 'lock-plan')).map(plan => nativeStatement(db, plan));
}

type FinanceLockContext = { db?: SqlDatabase };
type FinanceLock = SqlStatement & { __nativeWrite: true; withContext(next: FinanceLockContext): FinanceLock };
/** Owner-planned caller-unit lock descriptor. Plans on execution so callers
 * can keep synchronous effect arrays and batch the returned statement in
 * order with the surrounding guards and writes. */
export function nativeFinanceLockEffect(kind: string, values: readonly unknown[], db?: SqlDatabase): FinanceLock {
  if (!/^finance_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  const bound = [...values];
  const context: FinanceLockContext = { db };
  const execute = async (): Promise<SqlResult> => {
    if (!context.db) return unavailable();
    const [result] = await executeNativeBatch(context.db, await financePlanStatements(kind, bound, 'lock-plan'));
    return result ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
  };
  const descriptor: FinanceLock = {
    __nativeWrite: true as const,
    withContext(next: FinanceLockContext) { Object.assign(context, next); return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    async run<T = Record<string, unknown>>() { return await execute() as SqlResult<T>; },
    async first<T = Record<string, unknown>>() { return ((await execute()).results[0] ?? null) as T | null; },
    async all<T = Record<string, unknown>>() { return await execute() as SqlResult<T>; },
    async raw<T = unknown[]>() { return (await execute()).results as T[]; },
  };
  return descriptor;
}

type FinanceGuardContext = { db?: SqlDatabase; companyId?: string };
type FinanceGuard = SqlStatement & { __nativeWrite: true; withContext(next: FinanceGuardContext): FinanceGuard };
export function nativeFinanceGuard(kind: string, key: string, step: string, values: readonly unknown[]): FinanceGuard {
  const context: FinanceGuardContext = {};
  const execute = async (): Promise<SqlResult> => {
    if (!context.db) return unavailable();
    return financePlan(kind, values, context.db, key, step);
  };
  const descriptor = {
    __nativeWrite: true as const,
    withContext(next: FinanceGuardContext) { Object.assign(context, next); return descriptor; },
    bind() { return descriptor; },
    async run<T = Record<string, unknown>>() { return await execute() as SqlResult<T>; },
    async first<T = Record<string, unknown>>() { await execute(); return null as T | null; },
    async all<T = Record<string, unknown>>() { const result = await execute(); return { ...result, results: [] as T[] }; },
    async raw<T = unknown[]>() { await execute(); return [] as T[]; },
  };
  return descriptor;
}

/** Planned owner read returning a single row. The retired TypeScript
 * `.first()` ran the same statement on the caller's unit and took `rows[0]`;
 * the native plan is executed the same way and the first row is returned (or
 * null), so the shape and fail-closed behavior are unchanged. */
export async function nativeFinanceReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeFinanceReadAll<T>(kind, values, db);
  return result.results[0] ?? null;
}

/** Plan a fragment-template read (ops/collaboration precedent): the owner
 * planner validates every fragment against its closed allow-list, splices
 * the joined fragments at the template marker, and returns the assembled
 * statement for execution on the caller's unit. Fragment text comes from
 * owner builders in this process, never from a request; the planner fails
 * closed on any unlisted or unsafe fragment. */
export async function nativeFinanceFragmentReadFirst<T>(
  kind: string,
  fragments: readonly string[],
  values: readonly unknown[],
  db: SqlDatabase,
  scheduledFragment?: string,
): Promise<T | null> {
  const result = await financePlan<T>(kind, values, db, undefined, undefined, fragments, scheduledFragment);
  return result.results[0] ?? null;
}

/** Planned owner read returning one named column of the first row. Mirrors the
 * retired `.first<T>(column)` used by the VAT count ports: a count row is
 * `{count: ...}`, so extracting the column yields the scalar rather than
 * the whole row object. A zero-row result mirrors `.first(column)`'s null. The
 * registered SQL bytes are unchanged; only the caller-side projection differs. */
export async function nativeFinanceReadScalarFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  column: string,
): Promise<T | null> {
  const result = await nativeFinanceReadAll<Record<string, unknown>>(kind, values, db);
  const row = result.results[0];
  if (!row || typeof row !== 'object') return null;
  const value = (row as Record<string, unknown>)[column];
  return value === undefined ? null : value as T;
}

/** r10 fixed native Finance read and guard kinds. */
export const FINANCE_RD_AI_DAILY_EXISTS = 'finance_rd_ai_daily_exists';
export const FINANCE_RD_AI_SCAN_INVOICES = 'finance_rd_ai_scan_invoices';
export const FINANCE_RD_AI_PROPOSAL_LIST = 'finance_rd_ai_proposal_list';
export const FINANCE_RD_BOOK_ADJ_CHART_LIST = 'finance_rd_book_adj_chart_list';
export const FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS = 'finance_rd_book_adj_account_options';
export const FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS = 'finance_rd_book_adj_posted_journals';
export const FINANCE_RD_BOOK_ADJ_OPEN_PERIODS = 'finance_rd_book_adj_open_periods';
export const FINANCE_RD_BOOK_ADJ_JOURNAL_ROW = 'finance_rd_book_adj_journal_row';
export const FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST = 'finance_rd_book_adj_workspace_list';
export const FINANCE_RD_BOOK_ADJUSTMENT_ACCOUNTS = 'finance_rd_book_adjustment_accounts';
export const FINANCE_GUARD_BOOK_ADJUSTMENT_DRAFT = 'finance_guard_book_adjustment_draft';
export const FINANCE_GUARD_BOOK_ADJUSTMENT_POSTED = 'finance_guard_book_adjustment_posted';
export const FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW = 'finance_rd_billing_correction_invoice_row';
export const FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS = 'finance_rd_billing_correction_recognition_runs';
export const FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES = 'finance_rd_billing_correction_journal_lines';
export const FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS = 'finance_rd_billing_correction_allocations';
export const FINANCE_RD_BILLING_CORRECTION_EXISTS = 'finance_rd_billing_correction_exists';
export const FINANCE_RD_BILLING_CORRECTION_POINT = 'finance_rd_billing_correction_point';
export const FINANCE_GUARD_BILLING_CORRECTION_DRAFT = 'finance_guard_billing_correction_draft';
export const FINANCE_GUARD_BILLING_CORRECTION_INVOICE = 'finance_guard_billing_correction_invoice';
export const FINANCE_RD_ENGINE_RUN_COUNTS = 'finance_rd_engine_run_counts';
export const FINANCE_RD_ENGINE_POLICY_APPROVED = 'finance_rd_engine_policy_approved';
export const FINANCE_RD_ENGINE_RUN_EVENTS = 'finance_rd_engine_run_events';
export const FINANCE_RD_ENGINE_RUN_LIST = 'finance_rd_engine_run_list';
export const FINANCE_RD_REPORTING_SOURCE_LINES = 'finance_rd_reporting_source_lines';
export const FINANCE_RD_GROUP_EDITION_OWNERSHIP = 'finance_rd_group_edition_ownership';
export const FINANCE_RD_GROUP_EDITION_APPROVED_RUNS = 'finance_rd_group_edition_approved_runs';
export const FINANCE_RD_INTERCOMPANY_PAIR_LINES = 'finance_rd_intercompany_pair_lines';
export const FINANCE_RD_OPENING_JOURNAL_EXISTS = 'finance_rd_opening_journal_exists';
export const FINANCE_RD_TAX_SOURCE_VERSION_INVOICE = 'finance_rd_tax_source_version_invoice';
export const FINANCE_RD_TAX_SOURCE_VERSION_BILLING = 'finance_rd_tax_source_version_billing';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS = 'finance_rd_withholding_workspace_accounts';
export const FINANCE_RD_INSTRUMENT_PENDING_RUNS = 'finance_rd_instrument_pending_runs';
export const FINANCE_RD_INSTRUMENT_LATER_RUNS = 'finance_rd_instrument_later_runs';
export const FINANCE_RD_INSTRUMENT_EDITION_LIST = 'finance_rd_instrument_edition_list';
export const FINANCE_RD_INSTRUMENT_RUN_LIST = 'finance_rd_instrument_run_list';
export const FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS = 'finance_rd_instrument_account_options';
export const FINANCE_RD_ASSET_PERIOD_OPTIONS = 'finance_rd_asset_period_options';
export const FINANCE_RD_ASSET_DIMENSION_OPTIONS = 'finance_rd_asset_dimension_options';
export const FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS = 'finance_rd_invoice_workspace_accounts';
export const FINANCE_RD_BANK_CSV_MAPPING_LIST = 'finance_rd_bank_csv_mapping_list';
export const FINANCE_RD_WORKSPACE_CHART_LIST = 'finance_rd_workspace_chart_list';
export const FINANCE_RD_RECORD_ACCOUNT_LIST = 'finance_rd_record_account_list';
export const FINANCE_RD_RECORD_PERIOD_LIST = 'finance_rd_record_period_list';
export const FINANCE_RD_COMPANY_TOOL_LIST = 'finance_rd_company_tool_list';
export const FINANCE_GUARD_AI_POLICY_ENABLED = 'finance_guard_ai_policy_enabled';
export const FINANCE_GUARD_AI_POLICY_VERSION = 'finance_guard_ai_policy_version';
export const FINANCE_GUARD_AI_LEASE = 'finance_guard_ai_lease';
export const FINANCE_GUARD_AI_PROPOSAL_EDITABLE = 'finance_guard_ai_proposal_editable';
export const FINANCE_GUARD_AI_PROPOSAL_READY = 'finance_guard_ai_proposal_ready';
export const FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION = 'finance_guard_business_contract_status_version';
export const FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION = 'finance_guard_business_billing_run_version';
export const FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT = 'finance_guard_business_billing_run_draft';
export const FINANCE_GUARD_ENGINE_RUN_VERSION = 'finance_guard_engine_run_version';
export const FINANCE_GUARD_REPORTING_REVISION = 'finance_guard_reporting_revision';
export const FINANCE_GUARD_REPORTING_PROFILE = 'finance_guard_reporting_profile';
export const FINANCE_GUARD_STATEMENT_EDITION_NEW = 'finance_guard_statement_edition_new';
export const FINANCE_GUARD_YEAR_DRAFT_JOURNALS = 'finance_guard_year_draft_journals';
export const FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION = 'finance_guard_intercompany_pair_version';
export const FINANCE_GUARD_POSTING_CHART_ACTIVE = 'finance_guard_posting_chart_active';
export const FINANCE_GUARD_OPENING_JOURNAL_ABSENT = 'finance_guard_opening_journal_absent';
export const FINANCE_GUARD_TAX_CORRECTION_FAMILY = 'finance_guard_tax_correction_family';
export const FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE = 'finance_guard_tax_source_version_invoice';
export const FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING = 'finance_guard_tax_source_version_billing';
export const FINANCE_GUARD_INSTRUMENT_BANK_MATCH = 'finance_guard_instrument_bank_match';

/** r11 fixed native Finance read and guard kinds. */
export const FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE = 'finance_rd_supplier_correction_original_probe';
export const FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT = 'finance_rd_supplier_correction_created_receipt';
export const FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW = 'finance_rd_supplier_correction_payment_row';
export const FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY = 'finance_rd_supplier_correction_receipt_replay';
export const FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE = 'finance_rd_supplier_correction_bank_probe';
export const FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE = 'finance_rd_supplier_correction_pending_probe';
export const FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT = 'finance_rd_supplier_correction_captured_payment';
export const FINANCE_RD_AI_SOURCE_INVOICE_CHART = 'finance_rd_ai_source_invoice_chart';
export const FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS = 'finance_rd_ai_source_invoice_accounts';
export const FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS = 'finance_rd_ai_source_compatible_payments';
export const FINANCE_RD_AI_SOURCE_PERIOD_VERSION = 'finance_rd_ai_source_period_version';
export const FINANCE_RD_AI_SOURCE_REPORT_CHART = 'finance_rd_ai_source_report_chart';
export const FINANCE_RD_ASSET_CARRYING_RUNS = 'finance_rd_asset_carrying_runs';
export const FINANCE_RD_ASSET_CARRYING_OPENING_RULE = 'finance_rd_asset_carrying_opening_rule';
export const FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING = 'finance_rd_asset_carrying_mapped_opening';
export const FINANCE_RD_INVOICE_WORK_ROWS = 'finance_rd_invoice_work_rows';
export const FINANCE_RD_INVOICE_PAYMENT_POINT = 'finance_rd_invoice_payment_point';
export const FINANCE_RD_INVOICE_RELEASED_PAYMENTS = 'finance_rd_invoice_released_payments';
export const FINANCE_RD_HOSPITALITY_TAX_DOCUMENT = 'finance_rd_hospitality_tax_document';
export const FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS = 'finance_rd_hospitality_tax_documents';
export const FINANCE_RD_INVOICE_LINE_PARTY = 'finance_rd_invoice_line_party';
export const FINANCE_RD_INVOICE_LINE_BILLING_CONTENT = 'finance_rd_invoice_line_billing_content';
export const FINANCE_RD_COMPANY_TOOL_ENABLED = 'finance_rd_company_tool_enabled';
export const FINANCE_RD_ASSET_JOURNAL_IDS = 'finance_rd_asset_journal_ids';
export const FINANCE_RD_ASSET_FINANCIAL_INVALID = 'finance_rd_asset_financial_invalid';
export const FINANCE_RD_COMMERCE_EDITED_PARTY_KIND = 'finance_rd_commerce_edited_party_kind';
export const FINANCE_RD_COMMERCE_POSTING_CHARTS = 'finance_rd_commerce_posting_charts';
export const FINANCE_RD_COMMERCE_POSTING_ACCOUNTS = 'finance_rd_commerce_posting_accounts';
export const FINANCE_RD_STARTER_CHART_EXISTS = 'finance_rd_starter_chart_exists';
export const FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT = 'finance_rd_pms_import_receivable_count';
export const FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE = 'finance_rd_pms_import_account_balance';
export const FINANCE_RD_BETA_AI_USAGE_COUNT = 'finance_rd_beta_ai_usage_count';
export const FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS = 'finance_rd_customer_receipt_allocations';
export const FINANCE_RD_APPROVED_SALES_DEFAULTS = 'finance_rd_approved_sales_defaults';
export const FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE = 'finance_rd_crm_attachment_customer_image';
export const FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT = 'finance_rd_asset_unit_command_receipt';
export const FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT = 'finance_rd_expense_native_snapshot';
export const FINANCE_RD_ACCRUAL_ACCOUNT_PAIR = 'finance_rd_accrual_account_pair';
export const FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP = 'finance_rd_group_ownership_source_overlap';
export const FINANCE_RD_DUE_DRAFT_ROW = 'finance_rd_due_draft_row';
export const FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION = 'finance_guard_tax_identity_approved_version';
export const FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION = 'finance_guard_tax_identity_draft_version';
export const FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY = 'finance_guard_tax_identity_active_party';
export const FINANCE_GUARD_TAX_IDENTITY_PREVIOUS = 'finance_guard_tax_identity_previous';
export const FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT = 'finance_guard_tax_identity_one_current';
export const FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT = 'finance_guard_hospitality_tax_document_current';
export const FINANCE_GUARD_COMPANY_TOOL_VERSION = 'finance_guard_company_tool_version';
export const FINANCE_GUARD_STARTER_CHART_ABSENT = 'finance_guard_starter_chart_absent';
export const FINANCE_GUARD_INTERCOMPANY_VERSION = 'finance_guard_intercompany_version';
export const FINANCE_GUARD_MARKETING_POSTED_EXPENSE = 'finance_guard_marketing_posted_expense';
export const FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION = 'finance_guard_group_ownership_draft_version';
export const FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION = 'finance_guard_due_draft_schedule_version';
export const FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED = 'finance_guard_supplier_bill_draft_unposted';
export const FINANCE_GUARD_INVOICE_PAYMENT_VERSION = 'finance_guard_invoice_payment_version';

/** r12 fixed native Finance read and guard kinds. */
export const FINANCE_RD_ASSET_OPTIONS_ACCOUNTS = 'finance_rd_asset_options_accounts';
export const FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS = 'finance_rd_asset_disposal_accounts';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS = 'finance_rd_withholding_workspace_assessments';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT = 'finance_rd_withholding_workspace_assessments_payment';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS = 'finance_rd_withholding_workspace_documents';
export const FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT = 'finance_rd_withholding_workspace_documents_payment';
export const FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN = 'finance_rd_tax_register_source_commerce_return';
export const FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION = 'finance_rd_refund_obligation_point_obligation';
export const FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER = 'finance_rd_refund_bank_duplicate_marker';
export const FINANCE_RD_PLAN_ACTUAL = 'finance_rd_plan_actual';
export const FINANCE_RD_PLAN_LEDGER = 'finance_rd_plan_ledger';
export const FINANCE_RD_PLAN_BUDGET_SOURCE = 'finance_rd_plan_budget_source';
export const FINANCE_RD_PAYROLL_REMITTANCE_CREDITS = 'finance_rd_payroll_remittance_credits';
export const FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION = 'finance_rd_payroll_remittance_bank_transaction';
export const FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT = 'finance_rd_payroll_remittance_bank_account';
export const FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE = 'finance_rd_payroll_other_journal_image';
export const FINANCE_RD_PAYROLL_OTHER_CHARTS = 'finance_rd_payroll_other_charts';
export const FINANCE_RD_PAYROLL_OTHER_ACCOUNTS = 'finance_rd_payroll_other_accounts';
export const FINANCE_RD_PAYROLL_OTHER_PERIODS = 'finance_rd_payroll_other_periods';
export const FINANCE_RD_PAYROLL_OTHER_MONEY = 'finance_rd_payroll_other_money';
export const FINANCE_RD_PAYROLL_OTHER_SCALES = 'finance_rd_payroll_other_scales';
export const FINANCE_RD_PAYROLL_OTHER_RATES = 'finance_rd_payroll_other_rates';
export const FINANCE_RD_PAYROLL_OTHER_RULES = 'finance_rd_payroll_other_rules';
export const FINANCE_RD_PAYROLL_OTHER_MAPPINGS = 'finance_rd_payroll_other_mappings';
export const FINANCE_RD_PAYROLL_OTHER_REMITTANCES = 'finance_rd_payroll_other_remittances';
export const FINANCE_RD_PAYROLL_OTHER_JOURNAL_SOURCE = 'finance_rd_payroll_other_journal';
export const FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE = 'finance_rd_payroll_other_bank_evidence';
export const FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL = 'finance_rd_commerce_return_invoice_control';
export const FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL = 'finance_rd_commerce_return_transaction_total';
export const FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES = 'finance_rd_commerce_return_journal_lines';
export const FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS = 'finance_rd_landed_cost_credit_accounts';
export const FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT = 'finance_rd_landed_cost_credit_account';
export const FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL = 'finance_rd_owned_reversal_source_journal';
export const FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL = 'finance_rd_landed_cost_receipt_journal';
export const FINANCE_RD_TRANSIT_OPEN_PERIODS = 'finance_rd_transit_open_periods';
export const FINANCE_RD_TRANSIT_LOSS_ACCOUNTS = 'finance_rd_transit_loss_accounts';
export const FINANCE_RD_SALES_EDITOR_CUSTOMERS = 'finance_rd_sales_editor_customers';
export const FINANCE_RD_SALES_POSTING_DEFAULTS = 'finance_rd_sales_posting_defaults';
export const FINANCE_RD_SALES_POSTING_PARTIES = 'finance_rd_sales_posting_parties';
export const FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS = 'finance_rd_sales_line_invoice_accounts';
export const FINANCE_RD_PMS_ROLLOUT_FINANCE_READY = 'finance_rd_pms_rollout_finance_ready';
export const FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER = 'finance_rd_invoice_payment_native_marker';
export const FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA = 'finance_rd_service_no_charge_schema';
export const FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS = 'finance_rd_supplier_payment_batch_invoice_ids';
export const FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS = 'finance_rd_expansion_work_close_periods';
export const FINANCE_RD_GROUP_EDITION_CONTENT = 'finance_rd_group_edition_content';
export const FINANCE_RD_POS_STARTUP_CHART = 'finance_rd_pos_startup_chart';
export const FINANCE_RD_POS_STARTUP_ACCOUNTS = 'finance_rd_pos_startup_accounts';
export const FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT = 'finance_rd_record_presentation_journal_point';
export const FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL = 'finance_rd_document_service_parts_journal';
export const FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH = 'finance_guard_payroll_remittance_bank_match';
export const FINANCE_GUARD_COMMERCE_RETURN_BALANCED = 'finance_guard_commerce_return_balanced';
export const FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM = 'finance_guard_commerce_payment_slip_checksum';
export const FINANCE_RD_TAX_SIGNATURE_APPROVAL = 'finance_rd_tax_signature_approval';

/** Customer 360 prerequisite kinds. */
export const FINANCE_RD_CUSTOMER_PARTY_DIRECTORY = 'finance_rd_customer_party_directory';
export const FINANCE_RD_CUSTOMER_PARTY = 'finance_rd_customer_party';
export const FINANCE_RD_ATTACHMENT_PURCHASE_SCOPE = 'finance_rd_attachment_purchase_scope';

/** Executive metric projection kinds (collapsed distinct statements). */
export const FINANCE_RD_EXEC_METRIC_OPEN_INVOICE_STATUS = 'finance_rd_exec_metric_open_invoice_status';
export const FINANCE_RD_EXEC_METRIC_OPEN_INVOICE_MONTH = 'finance_rd_exec_metric_open_invoice_month';
export const FINANCE_RD_EXEC_METRIC_INVOICED_SALES_MONTH = 'finance_rd_exec_metric_invoiced_sales_month';
export const FINANCE_RD_EXEC_METRIC_INVOICED_SALES_STATUS = 'finance_rd_exec_metric_invoiced_sales_status';
export const FINANCE_RD_EXEC_METRIC_CASH_RECEIPTS_MONTH = 'finance_rd_exec_metric_cash_receipts_month';
export const FINANCE_RD_EXEC_METRIC_CASH_RECEIPTS_POSTED = 'finance_rd_exec_metric_cash_receipts_posted';
export const FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_OPEN = 'finance_rd_exec_metric_close_blockers_open';
export const FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_MONTH = 'finance_rd_exec_metric_close_blockers_month';
export const FINANCE_RD_EXEC_METRIC_CLOSE_BLOCKERS_STATUS = 'finance_rd_exec_metric_close_blockers_status';
export const FINANCE_RD_EXEC_METRIC_ACTIVE_CUSTOMERS = 'finance_rd_exec_metric_active_customers';


/** Attachment image kinds (one closed variant per `financeAttachmentReadTables` target). */
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BILLING_CORRECTION = 'finance_rd_attachment_image_finance_billing_correction';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BUSINESS_BILL = 'finance_rd_attachment_image_finance_business_bill';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_PLAN_EDITION = 'finance_rd_attachment_image_finance_plan_edition';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BOOK_RULE = 'finance_rd_attachment_image_finance_book_rule';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BOOK_ADJUSTMENT = 'finance_rd_attachment_image_finance_book_adjustment';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BANK_MATCH_GROUP = 'finance_rd_attachment_image_finance_bank_match_group';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_COLLECTION_CASE = 'finance_rd_attachment_image_finance_collection_case';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BUSINESS_CONTRACT = 'finance_rd_attachment_image_finance_business_contract';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_RECOGNITION_RUN = 'finance_rd_attachment_image_finance_recognition_run';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_INSTRUMENT = 'finance_rd_attachment_image_finance_instrument';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_INSTRUMENT_RUN = 'finance_rd_attachment_image_finance_instrument_run';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_ASSET_POLICY = 'finance_rd_attachment_image_finance_asset_policy';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_ASSET_POLICY_RUN = 'finance_rd_attachment_image_finance_asset_policy_run';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_GROUP_REPORT = 'finance_rd_attachment_image_finance_group_report';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_OWNERSHIP_INTEREST = 'finance_rd_attachment_image_finance_ownership_interest';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_ACQUISITION = 'finance_rd_attachment_image_finance_acquisition';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_INTERCOMPANY_PAIR = 'finance_rd_attachment_image_finance_intercompany_pair';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_JOURNAL = 'finance_rd_attachment_image_finance_journal';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BANK_STATEMENT = 'finance_rd_attachment_image_finance_bank_statement';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_BANK_TRANSACTION = 'finance_rd_attachment_image_finance_bank_transaction';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_PERIOD = 'finance_rd_attachment_image_finance_period';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_ACCRUAL_SCHEDULE = 'finance_rd_attachment_image_finance_accrual_schedule';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_ASSET = 'finance_rd_attachment_image_finance_asset';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_LEASE = 'finance_rd_attachment_image_finance_lease';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_LOAN = 'finance_rd_attachment_image_finance_loan';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_REVENUE_CONTRACT = 'finance_rd_attachment_image_finance_revenue_contract';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_PAYMENT = 'finance_rd_attachment_image_finance_payment';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_REFUND_OBLIGATION = 'finance_rd_attachment_image_finance_refund_obligation';
export const FINANCE_RD_ATTACHMENT_IMAGE_FINANCE_SUPPLIER_BATCH = 'finance_rd_attachment_image_finance_supplier_batch';

/** Document post-source existence kinds (commercePostSource variants). */
export const FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_SALES = 'finance_rd_document_post_source_invoice_sales';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_INVENTORY = 'finance_rd_document_post_source_invoice_inventory';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_INVOICE_SERVICE = 'finance_rd_document_post_source_invoice_service';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SALES_DEFAULT = 'finance_rd_document_post_source_journal_sales_default';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SALES_ORDINARY = 'finance_rd_document_post_source_journal_sales_ordinary';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_INVENTORY_DEFAULT = 'finance_rd_document_post_source_journal_inventory_default';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_INVENTORY_ORDINARY = 'finance_rd_document_post_source_journal_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_ASSETS = 'finance_rd_document_post_source_journal_assets';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_JOURNAL_SERVICE = 'finance_rd_document_post_source_journal_service';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_SALES_DEFAULT = 'finance_rd_document_post_source_payment_sales_default';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_SALES_ORDINARY = 'finance_rd_document_post_source_payment_sales_ordinary';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_INVENTORY_DEFAULT = 'finance_rd_document_post_source_payment_inventory_default';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_PAYMENT_INVENTORY_ORDINARY = 'finance_rd_document_post_source_payment_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_REFUND_SALES = 'finance_rd_document_post_source_refund_sales';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_REFUND_INVENTORY = 'finance_rd_document_post_source_refund_inventory';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_SUPPLIER_BATCH_SALES = 'finance_rd_document_post_source_supplier_batch_sales';
export const FINANCE_RD_DOCUMENT_POST_SOURCE_SUPPLIER_BATCH_INVENTORY = 'finance_rd_document_post_source_supplier_batch_inventory';

/** Document owner assertion kinds (financeDocumentSourceGuards variants). */
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_POS = 'finance_rd_document_owner_guard_invoice_pos';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_HOTEL = 'finance_rd_document_owner_guard_invoice_hotel';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_FALSE = 'finance_rd_document_owner_guard_invoice_false';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_SALES = 'finance_rd_document_owner_guard_invoice_sales';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_INVENTORY = 'finance_rd_document_owner_guard_invoice_inventory';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_INVOICE_SERVICE = 'finance_rd_document_owner_guard_invoice_service';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_POS = 'finance_rd_document_owner_guard_journal_pos';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_HOTEL = 'finance_rd_document_owner_guard_journal_hotel';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSET_RECOGNITION = 'finance_rd_document_owner_guard_journal_asset_recognition';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSET_DISPOSAL = 'finance_rd_document_owner_guard_journal_asset_disposal';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_PAYROLL = 'finance_rd_document_owner_guard_journal_payroll';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SALES_DEFAULT = 'finance_rd_document_owner_guard_journal_sales_default';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SALES_ORDINARY = 'finance_rd_document_owner_guard_journal_sales_ordinary';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_INVENTORY_DEFAULT = 'finance_rd_document_owner_guard_journal_inventory_default';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_INVENTORY_ORDINARY = 'finance_rd_document_owner_guard_journal_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_ASSETS = 'finance_rd_document_owner_guard_journal_assets';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_PRODUCTION_COSTING = 'finance_rd_document_owner_guard_journal_production_costing';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_JOURNAL_SERVICE = 'finance_rd_document_owner_guard_journal_service';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_POS = 'finance_rd_document_owner_guard_payment_pos';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_HOTEL = 'finance_rd_document_owner_guard_payment_hotel';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_FALSE = 'finance_rd_document_owner_guard_payment_false';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SALES_DEFAULT = 'finance_rd_document_owner_guard_payment_sales_default';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SALES_ORDINARY = 'finance_rd_document_owner_guard_payment_sales_ordinary';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_INVENTORY_DEFAULT = 'finance_rd_document_owner_guard_payment_inventory_default';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_INVENTORY_ORDINARY = 'finance_rd_document_owner_guard_payment_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_PAYMENT_SERVICE = 'finance_rd_document_owner_guard_payment_service';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_FALSE = 'finance_rd_document_owner_guard_refund_false';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_SALES = 'finance_rd_document_owner_guard_refund_sales';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_REFUND_INVENTORY = 'finance_rd_document_owner_guard_refund_inventory';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_FALSE = 'finance_rd_document_owner_guard_supplier_batch_false';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_SALES = 'finance_rd_document_owner_guard_supplier_batch_sales';
export const FINANCE_RD_DOCUMENT_OWNER_GUARD_SUPPLIER_BATCH_INVENTORY = 'finance_rd_document_owner_guard_supplier_batch_inventory';

/** Document history foundation-probe kinds (requireFinanceDocumentHistory variants). */
export const FINANCE_RD_DOCUMENT_HISTORY_INVOICE_POS = 'finance_rd_document_history_invoice_pos';
export const FINANCE_RD_DOCUMENT_HISTORY_INVOICE_HOTEL = 'finance_rd_document_history_invoice_hotel';
export const FINANCE_RD_DOCUMENT_HISTORY_INVOICE_FALSE = 'finance_rd_document_history_invoice_false';
export const FINANCE_RD_DOCUMENT_HISTORY_INVOICE_SALES = 'finance_rd_document_history_invoice_sales';
export const FINANCE_RD_DOCUMENT_HISTORY_INVOICE_INVENTORY = 'finance_rd_document_history_invoice_inventory';
export const FINANCE_RD_DOCUMENT_HISTORY_INVOICE_SERVICE = 'finance_rd_document_history_invoice_service';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_POS = 'finance_rd_document_history_journal_pos';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_HOTEL = 'finance_rd_document_history_journal_hotel';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSET_RECOGNITION = 'finance_rd_document_history_journal_asset_recognition';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSET_DISPOSAL = 'finance_rd_document_history_journal_asset_disposal';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_PAYROLL = 'finance_rd_document_history_journal_payroll';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SALES_ORDINARY = 'finance_rd_document_history_journal_sales_ordinary';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SALES_DEFAULT = 'finance_rd_document_history_journal_sales_default';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_INVENTORY_ORDINARY = 'finance_rd_document_history_journal_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_INVENTORY_DEFAULT = 'finance_rd_document_history_journal_inventory_default';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_ASSETS = 'finance_rd_document_history_journal_assets';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_PRODUCTION_COSTING = 'finance_rd_document_history_journal_production_costing';
export const FINANCE_RD_DOCUMENT_HISTORY_JOURNAL_SERVICE = 'finance_rd_document_history_journal_service';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_POS = 'finance_rd_document_history_payment_pos';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_HOTEL = 'finance_rd_document_history_payment_hotel';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_FALSE = 'finance_rd_document_history_payment_false';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SALES_ORDINARY = 'finance_rd_document_history_payment_sales_ordinary';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SALES_DEFAULT = 'finance_rd_document_history_payment_sales_default';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_INVENTORY_ORDINARY = 'finance_rd_document_history_payment_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_INVENTORY_DEFAULT = 'finance_rd_document_history_payment_inventory_default';
export const FINANCE_RD_DOCUMENT_HISTORY_PAYMENT_SERVICE = 'finance_rd_document_history_payment_service';
export const FINANCE_RD_DOCUMENT_HISTORY_REFUND_FALSE = 'finance_rd_document_history_refund_false';
export const FINANCE_RD_DOCUMENT_HISTORY_REFUND_SALES = 'finance_rd_document_history_refund_sales';
export const FINANCE_RD_DOCUMENT_HISTORY_REFUND_INVENTORY = 'finance_rd_document_history_refund_inventory';
export const FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_FALSE = 'finance_rd_document_history_supplier_batch_false';
export const FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_SALES = 'finance_rd_document_history_supplier_batch_sales';
export const FINANCE_RD_DOCUMENT_HISTORY_SUPPLIER_BATCH_INVENTORY = 'finance_rd_document_history_supplier_batch_inventory';

/** Document product-record probe kinds (financeProductDocumentRecord variants). */
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_ACCOUNTING = 'finance_rd_document_product_invoice_accounting';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_POS = 'finance_rd_document_product_invoice_pos';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_HOTEL = 'finance_rd_document_product_invoice_hotel';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_FALSE = 'finance_rd_document_product_invoice_false';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_PAYROLL = 'finance_rd_document_product_invoice_payroll';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_SALES = 'finance_rd_document_product_invoice_sales';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_INVENTORY = 'finance_rd_document_product_invoice_inventory';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_ASSETS = 'finance_rd_document_product_invoice_assets';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_PRODUCTION_COSTING = 'finance_rd_document_product_invoice_production_costing';
export const FINANCE_RD_DOCUMENT_PRODUCT_INVOICE_SERVICE = 'finance_rd_document_product_invoice_service';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ACCOUNTING = 'finance_rd_document_product_journal_accounting';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_POS = 'finance_rd_document_product_journal_pos';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_HOTEL = 'finance_rd_document_product_journal_hotel';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSET_RECOGNITION = 'finance_rd_document_product_journal_asset_recognition';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSET_DISPOSAL = 'finance_rd_document_product_journal_asset_disposal';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PAYROLL = 'finance_rd_document_product_journal_payroll';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_ORDINARY = 'finance_rd_document_product_journal_sales_ordinary';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_DEFAULT = 'finance_rd_document_product_journal_sales_default';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_INVENTORY_ORDINARY = 'finance_rd_document_product_journal_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_INVENTORY_DEFAULT = 'finance_rd_document_product_journal_inventory_default';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_ASSETS = 'finance_rd_document_product_journal_assets';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PRODUCTION_COSTING = 'finance_rd_document_product_journal_production_costing';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SERVICE = 'finance_rd_document_product_journal_service';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_BANKING = 'finance_rd_document_product_payment_banking';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_POS = 'finance_rd_document_product_payment_pos';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_HOTEL = 'finance_rd_document_product_payment_hotel';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_FALSE = 'finance_rd_document_product_payment_false';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_PAYROLL = 'finance_rd_document_product_payment_payroll';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SALES_ORDINARY = 'finance_rd_document_product_payment_sales_ordinary';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SALES_DEFAULT = 'finance_rd_document_product_payment_sales_default';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_INVENTORY_ORDINARY = 'finance_rd_document_product_payment_inventory_ordinary';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_INVENTORY_DEFAULT = 'finance_rd_document_product_payment_inventory_default';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_ASSETS = 'finance_rd_document_product_payment_assets';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_PRODUCTION_COSTING = 'finance_rd_document_product_payment_production_costing';
export const FINANCE_RD_DOCUMENT_PRODUCT_PAYMENT_SERVICE = 'finance_rd_document_product_payment_service';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_BANKING = 'finance_rd_document_product_refund_banking';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_POS = 'finance_rd_document_product_refund_pos';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_HOTEL = 'finance_rd_document_product_refund_hotel';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_FALSE = 'finance_rd_document_product_refund_false';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_PAYROLL = 'finance_rd_document_product_refund_payroll';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_SALES = 'finance_rd_document_product_refund_sales';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_INVENTORY = 'finance_rd_document_product_refund_inventory';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_ASSETS = 'finance_rd_document_product_refund_assets';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_PRODUCTION_COSTING = 'finance_rd_document_product_refund_production_costing';
export const FINANCE_RD_DOCUMENT_PRODUCT_REFUND_SERVICE = 'finance_rd_document_product_refund_service';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_BANKING = 'finance_rd_document_product_supplier_batch_banking';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_POS = 'finance_rd_document_product_supplier_batch_pos';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_HOTEL = 'finance_rd_document_product_supplier_batch_hotel';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_FALSE = 'finance_rd_document_product_supplier_batch_false';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_PAYROLL = 'finance_rd_document_product_supplier_batch_payroll';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_SALES = 'finance_rd_document_product_supplier_batch_sales';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_INVENTORY = 'finance_rd_document_product_supplier_batch_inventory';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_ASSETS = 'finance_rd_document_product_supplier_batch_assets';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_PRODUCTION_COSTING = 'finance_rd_document_product_supplier_batch_production_costing';
export const FINANCE_RD_DOCUMENT_PRODUCT_SUPPLIER_BATCH_SERVICE = 'finance_rd_document_product_supplier_batch_service';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SERVICE_INITIAL = 'finance_rd_document_product_journal_service_initial';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_POS_INITIAL = 'finance_rd_document_product_journal_pos_initial';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_PRODUCTION_COSTING_INITIAL = 'finance_rd_document_product_journal_production_costing_initial';
export const FINANCE_RD_DOCUMENT_PRODUCT_JOURNAL_SALES_INITIAL = 'finance_rd_document_product_journal_sales_initial';
export const FINANCE_RD_SUPPLIER_MONEY_REF_COMPANY_MONEY_SETTINGS = 'finance_rd_supplier_money_ref_company_money_settings';
export const FINANCE_RD_SUPPLIER_MONEY_REF_COMPANY_CURRENCY_SCALES = 'finance_rd_supplier_money_ref_company_currency_scales';
export const FINANCE_RD_SUPPLIER_MONEY_REF_COMPANY_FX_RATES = 'finance_rd_supplier_money_ref_company_fx_rates';
export const FINANCE_RD_SUPPLIER_MONEY_REF_FINANCE_CHARTS = 'finance_rd_supplier_money_ref_finance_charts';
export const FINANCE_RD_SUPPLIER_MONEY_REF_FINANCE_ACCOUNTS = 'finance_rd_supplier_money_ref_finance_accounts';
export const FINANCE_RD_SUPPLIER_MONEY_REF_FINANCE_PERIODS = 'finance_rd_supplier_money_ref_finance_periods';
export const FINANCE_RD_SUPPLIER_MONEY_REF_FINANCE_BOOK_RULES = 'finance_rd_supplier_money_ref_finance_book_rules';
export const FINANCE_RD_SUPPLIER_MONEY_REF_BOOK_ACCOUNT_MAPPINGS = 'finance_rd_supplier_money_ref_book_account_mappings';
export const FINANCE_RD_SUPPLIER_MONEY_SOURCE_BATCH = 'finance_rd_supplier_money_source_batch';
export const FINANCE_RD_SUPPLIER_MONEY_SOURCE_INVOICE = 'finance_rd_supplier_money_source_invoice';
export const FINANCE_RD_SUPPLIER_MONEY_SOURCE_PAYMENT = 'finance_rd_supplier_money_source_payment';
export const FINANCE_RD_SUPPLIER_MONEY_SOURCE_BANK = 'finance_rd_supplier_money_source_bank';
export const FINANCE_RD_SUPPLIER_MONEY_SOURCE_STATEMENT = 'finance_rd_supplier_money_source_statement';
export const FINANCE_RD_SUPPLIER_MONEY_RECEIPT = 'finance_rd_supplier_money_receipt';
export const FINANCE_RD_SUPPLIER_MONEY_SNAPSHOTS = 'finance_rd_supplier_money_snapshots';
export const FINANCE_RD_SUPPLIER_MONEY_JOURNALS = 'finance_rd_supplier_money_journals';
export const FINANCE_RD_SUPPLIER_MONEY_JOURNAL_LINES = 'finance_rd_supplier_money_journal_lines';
export const FINANCE_RD_SUPPLIER_MONEY_EVENTS = 'finance_rd_supplier_money_events';
export const FINANCE_RD_SUPPLIER_MONEY_BOOKS = 'finance_rd_supplier_money_books';
export const FINANCE_RD_SUPPLIER_MONEY_RECEIPTS = 'finance_rd_supplier_money_receipts';

/** Attachment owner-fact reads (`readOwner1`): one kind per finance target. */
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BILLING_CORRECTION = 'finance_rd_attachment_fact_finance_billing_correction';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BUSINESS_BILL = 'finance_rd_attachment_fact_finance_business_bill';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_PLAN_EDITION = 'finance_rd_attachment_fact_finance_plan_edition';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BOOK_RULE = 'finance_rd_attachment_fact_finance_book_rule';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BOOK_ADJUSTMENT = 'finance_rd_attachment_fact_finance_book_adjustment';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_MATCH_GROUP = 'finance_rd_attachment_fact_finance_bank_match_group';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_COLLECTION_CASE = 'finance_rd_attachment_fact_finance_collection_case';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BUSINESS_CONTRACT = 'finance_rd_attachment_fact_finance_business_contract';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_RECOGNITION_RUN = 'finance_rd_attachment_fact_finance_recognition_run';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_INSTRUMENT = 'finance_rd_attachment_fact_finance_instrument';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_INSTRUMENT_RUN = 'finance_rd_attachment_fact_finance_instrument_run';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET_POLICY = 'finance_rd_attachment_fact_finance_asset_policy';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET_POLICY_RUN = 'finance_rd_attachment_fact_finance_asset_policy_run';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_GROUP_REPORT = 'finance_rd_attachment_fact_finance_group_report';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_OWNERSHIP_INTEREST = 'finance_rd_attachment_fact_finance_ownership_interest';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_ACQUISITION = 'finance_rd_attachment_fact_finance_acquisition';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_INTERCOMPANY_PAIR = 'finance_rd_attachment_fact_finance_intercompany_pair';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_JOURNAL = 'finance_rd_attachment_fact_finance_journal';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_STATEMENT = 'finance_rd_attachment_fact_finance_bank_statement';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_BANK_TRANSACTION = 'finance_rd_attachment_fact_finance_bank_transaction';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_PERIOD = 'finance_rd_attachment_fact_finance_period';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_ACCRUAL_SCHEDULE = 'finance_rd_attachment_fact_finance_accrual_schedule';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_ASSET = 'finance_rd_attachment_fact_finance_asset';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_TAX_IDENTITY = 'finance_rd_attachment_fact_finance_tax_identity';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_LEASE = 'finance_rd_attachment_fact_finance_lease';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_LOAN = 'finance_rd_attachment_fact_finance_loan';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_REVENUE_CONTRACT = 'finance_rd_attachment_fact_finance_revenue_contract';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_PAYMENT = 'finance_rd_attachment_fact_finance_payment';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_REFUND_OBLIGATION = 'finance_rd_attachment_fact_finance_refund_obligation';
export const FINANCE_RD_ATTACHMENT_FACT_FINANCE_SUPPLIER_BATCH = 'finance_rd_attachment_fact_finance_supplier_batch';

/** Finance one-site slice (run-20261209-g5-lead-r2) read kinds. */
export const FINANCE_RD_SERVICE_INITIAL_STOCK_JOURNAL_MARKED = 'finance_rd_service_initial_stock_journal_marked';
export const FINANCE_RD_POS_INITIAL_STOCK_JOURNAL_MARKED = 'finance_rd_pos_initial_stock_journal_marked';
export const FINANCE_RD_MANUFACTURING_INITIAL_STOCK_JOURNAL_MARKED = 'finance_rd_manufacturing_initial_stock_journal_marked';
export const FINANCE_RD_SALES_POSTING_SETUP_PRODUCT_ENTRY = 'finance_rd_sales_posting_setup_product_entry';
export const FINANCE_RD_PAYROLL_POSTING_PREREQUISITES_PRODUCT_ENTRY = 'finance_rd_payroll_posting_prerequisites_product_entry';
export const FINANCE_RD_SUPPLY_PACKAGE_OBLIGATIONS = 'finance_rd_supply_package_obligations';
export const FINANCE_RD_SALES_PACKAGE_OBLIGATIONS = 'finance_rd_sales_package_obligations';
export const FINANCE_RD_SALES_ECOMMERCE_PACKAGE_OBLIGATIONS = 'finance_rd_sales_ecommerce_package_obligations';
export const FINANCE_RD_PEOPLE_PACKAGE_OBLIGATIONS = 'finance_rd_people_package_obligations';
export const FINANCE_RD_MANUFACTURING_PACKAGE_OBLIGATIONS = 'finance_rd_manufacturing_package_obligations';
export const FINANCE_RD_PACKAGE_OBLIGATIONS_FULL_WITH_SERVICE_NO_CHARGE = 'finance_rd_package_obligations_full_with_service_no_charge';
export const FINANCE_RD_PACKAGE_OBLIGATIONS_FULL_WITHOUT_SERVICE_NO_CHARGE = 'finance_rd_package_obligations_full_without_service_no_charge';
export const FINANCE_RD_PACKAGE_OBLIGATIONS_ADVANCED = 'finance_rd_package_obligations_advanced';

/** Legal-setup fragment-template kinds (run-20261209-g5-lead-r2 follow-up). */
export const FINANCE_RD_LEGAL_SETUP_ENTRY = 'finance_rd_legal_setup_entry';
export const FINANCE_RD_LEGAL_SETUP_ENTRY_PROD = 'finance_rd_legal_setup_entry_prod';
export const FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_BUILT = 'finance_rd_legal_setup_entry_prod_built';
export const FINANCE_RD_LEGAL_SETUP_ENTRY_PROD_ENG = 'finance_rd_legal_setup_entry_prod_eng';
