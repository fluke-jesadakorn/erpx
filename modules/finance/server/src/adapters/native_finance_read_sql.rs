//! Owner-owned caller-unit read plans for Finance. Generated from the retired
//! TypeScript SELECT literals with the exact positional payloads; the axum
//! command-plan route resolves the kind here and returns the statement for the
//! caller to prepare and execute on its own already-open serializable unit.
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

/// Native successor of the TypeScript `finance-expansion-records` asset-policy
/// single-row read. The owner plans this literal; the caller executes it on its
/// open unit with the same `[companyId, id]` binds.
pub const RD_ASSET_POLICY_ROW: &str = "finance_rd_asset_policy_row";
const SQL_RD_ASSET_POLICY_ROW: &str =
    "SELECT * FROM finance_asset_policy_editions WHERE company_id=? AND id=?";
const READ_ASSET_POLICY_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_ROW,
    sql: SQL_RD_ASSET_POLICY_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-expansion-records` asset-policy
/// runs array read. Same owner statement and `[companyId, id]` binds.
pub const RD_ASSET_POLICY_RUNS: &str = "finance_rd_asset_policy_runs";
const SQL_RD_ASSET_POLICY_RUNS: &str =
    "SELECT * FROM finance_asset_policy_runs WHERE company_id=? AND policy_id=? ORDER BY ordinal,id";
const READ_ASSET_POLICY_RUNS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_RUNS,
    sql: SQL_RD_ASSET_POLICY_RUNS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-expansion-records` instrument
/// edition single-row read. The owner plans this literal; the caller executes
/// it on its open unit with the same `[companyId, id]` binds.
pub const RD_INSTRUMENT_EDITION: &str = "finance_rd_instrument_edition";
const SQL_RD_INSTRUMENT_EDITION: &str =
    "SELECT * FROM finance_instrument_editions WHERE company_id=? AND id=?";
const READ_INSTRUMENT_EDITION: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_EDITION,
    sql: SQL_RD_INSTRUMENT_EDITION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-expansion-records` instrument
/// runs array read. Same owner statement and `[companyId, id]` binds.
pub const RD_INSTRUMENT_RUNS: &str = "finance_rd_instrument_runs";
const SQL_RD_INSTRUMENT_RUNS: &str =
    "SELECT * FROM finance_instrument_runs WHERE company_id=? AND instrument_id=? ORDER BY ordinal,id";
const READ_INSTRUMENT_RUNS: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_RUNS,
    sql: SQL_RD_INSTRUMENT_RUNS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-record-details` collection-case
/// row read. The owner plans this joined literal with its `[companyId, id]`
/// binds; the caller runs it on its open unit and takes the first row.
pub const RD_COLLECTION_CASE_ROW: &str = "finance_rd_collection_case_row";
const SQL_RD_COLLECTION_CASE_ROW: &str = "SELECT c.*,i.version current_invoice_version,CASE WHEN EXISTS(SELECT 1 FROM finance_collection_cases child WHERE child.parent_case_id=c.id) THEN 0 ELSE 1 END is_current FROM finance_collection_cases c JOIN finance_invoices i ON i.id=c.invoice_id AND i.company_id=c.company_id WHERE c.company_id=? AND c.id=?";
const READ_COLLECTION_CASE_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_CASE_ROW,
    sql: SQL_RD_COLLECTION_CASE_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-record-details` business-bill
/// row read. The owner plans this joined literal with its `[id, companyId]`
/// binds; the caller runs it on its open unit and takes the first row.
pub const RD_BUSINESS_BILL_ROW: &str = "finance_rd_business_bill_row";
const SQL_RD_BUSINESS_BILL_ROW: &str = "SELECT b.*,COALESCE(b.contract_content_json,c.content_json) effective_contract_content_json,i.invoice_number,i.version current_invoice_version,COALESCE(i.status,b.no_charge_status) invoice_status,CASE WHEN EXISTS(SELECT 1 FROM finance_business_billing_runs child WHERE child.parent_run_id=b.id) THEN 0 ELSE 1 END is_current FROM finance_business_billing_runs b JOIN finance_business_contracts c ON c.id=b.contract_id AND c.company_id=b.company_id LEFT JOIN finance_invoices i ON i.id=b.invoice_id WHERE b.id=? AND b.company_id=?";
const READ_BUSINESS_BILL_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_BUSINESS_BILL_ROW,
    sql: SQL_RD_BUSINESS_BILL_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `entrypoint-queries` period-end-date list. The
/// caller binds `[companyId]` on its open unit.
pub const RD_PERIOD_END_DATES: &str = "finance_rd_period_end_dates";
const SQL_RD_PERIOD_END_DATES: &str =
    "SELECT id,end_date FROM finance_periods WHERE company_id=? ORDER BY start_date DESC";
const READ_PERIOD_END_DATES: NativeReadStatement = NativeReadStatement {
    kind: RD_PERIOD_END_DATES,
    sql: SQL_RD_PERIOD_END_DATES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the `entrypoint-queries` full period list. The caller
/// binds `[companyId]` on its open unit.
pub const RD_ALL_PERIODS: &str = "finance_rd_all_periods";
const SQL_RD_ALL_PERIODS: &str =
    "SELECT * FROM finance_periods WHERE company_id=? ORDER BY start_date DESC";
const READ_ALL_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_ALL_PERIODS,
    sql: SQL_RD_ALL_PERIODS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired `supplier-payment-repository` batch row read.
/// The caller binds `[id, companyId]` on its open unit.
pub const RD_SUPPLIER_BATCH_ROW: &str = "finance_rd_supplier_batch_row";
const SQL_RD_SUPPLIER_BATCH_ROW: &str = "SELECT \"id\",\"company_id\",\"currency\",\"bank_account_id\",\"planned_date\",\"status\",\"created_by\",\"approved_by\",\"approval_reason\",\"exported_by\",\"export_command_id\",\"export_hash\",\"version\",\"created_at\",\"updated_at\" FROM finance_supplier_batches WHERE id=? AND company_id=?";
const READ_SUPPLIER_BATCH_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_ROW,
    sql: SQL_RD_SUPPLIER_BATCH_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired supplier instruction row read.
pub const RD_SUPPLIER_INSTRUCTION_ROW: &str = "finance_rd_supplier_instruction_row";
const SQL_RD_SUPPLIER_INSTRUCTION_ROW: &str = "SELECT i.* FROM finance_supplier_instructions i JOIN finance_supplier_batches b ON b.id=i.batch_id WHERE i.id=? AND b.company_id=?";
const READ_SUPPLIER_INSTRUCTION_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_INSTRUCTION_ROW,
    sql: SQL_RD_SUPPLIER_INSTRUCTION_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the capped supplier-batch console list read.
pub const RD_SUPPLIER_BATCH_LIST: &str = "finance_rd_supplier_batch_list";
const SQL_RD_SUPPLIER_BATCH_LIST: &str = concat!(
    "SELECT b.*,(SELECT count(*) FROM finance_supplier_instructions i WHERE i.batch_id=b.id AND i.status IN ('reserved','exported','unknown')) pending_count,",
    "(SELECT count(*) FROM finance_supplier_instructions i JOIN finance_invoices f ON f.id=i.invoice_id WHERE i.batch_id=b.id AND i.status='failed' AND f.outstanding_minor>0) failed_count,",
    "(SELECT count(*) FROM finance_supplier_instructions i WHERE i.batch_id=b.id AND i.status='unknown') unknown_count ",
    "FROM finance_supplier_batches b WHERE b.company_id=? AND ",
    "(NOT ? OR (EXISTS(SELECT 1 FROM finance_supplier_instructions owned_item WHERE owned_item.batch_id=b.id) AND NOT EXISTS(SELECT 1 FROM finance_supplier_instructions owned_item WHERE owned_item.batch_id=b.id AND NOT EXISTS(SELECT 1 FROM (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owned_source WHERE owned_source.id=owned_item.invoice_id AND owned_source.company_id=b.company_id)))) ",
    "ORDER BY b.updated_at DESC LIMIT 200"
);
const READ_SUPPLIER_BATCH_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_LIST,
    sql: SQL_RD_SUPPLIER_BATCH_LIST,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the uncapped supplier-batch work list read.
pub const RD_SUPPLIER_BATCH_WORK_LIST: &str = "finance_rd_supplier_batch_work_list";
const SQL_RD_SUPPLIER_BATCH_WORK_LIST: &str = concat!(
    "SELECT b.*,(SELECT count(*) FROM finance_supplier_instructions i WHERE i.batch_id=b.id AND i.status IN ('reserved','exported','unknown')) pending_count,",
    "(SELECT count(*) FROM finance_supplier_instructions i JOIN finance_invoices f ON f.id=i.invoice_id WHERE i.batch_id=b.id AND i.status='failed' AND f.outstanding_minor>0) failed_count,",
    "(SELECT count(*) FROM finance_supplier_instructions i WHERE i.batch_id=b.id AND i.status='unknown') unknown_count ",
    "FROM finance_supplier_batches b WHERE b.company_id=? AND ",
    "(NOT ? OR (EXISTS(SELECT 1 FROM finance_supplier_instructions owned_item WHERE owned_item.batch_id=b.id) AND NOT EXISTS(SELECT 1 FROM finance_supplier_instructions owned_item WHERE owned_item.batch_id=b.id AND NOT EXISTS(SELECT 1 FROM (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owned_source WHERE owned_source.id=owned_item.invoice_id AND owned_source.company_id=b.company_id)))) ",
    "ORDER BY b.updated_at DESC"
);
const READ_SUPPLIER_BATCH_WORK_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_WORK_LIST,
    sql: SQL_RD_SUPPLIER_BATCH_WORK_LIST,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the workspace instruction list for one batch.
pub const RD_SUPPLIER_BATCH_ITEMS: &str = "finance_rd_supplier_batch_items";
const SQL_RD_SUPPLIER_BATCH_ITEMS: &str = "SELECT s.*,i.invoice_number,i.currency FROM finance_supplier_instructions s JOIN finance_invoices i ON i.id=s.invoice_id WHERE s.batch_id=? ORDER BY s.id";
const READ_SUPPLIER_BATCH_ITEMS: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_ITEMS,
    sql: SQL_RD_SUPPLIER_BATCH_ITEMS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the unbounded payable invoice picker read.
pub const RD_SUPPLIER_BATCH_INVOICES: &str = "finance_rd_supplier_batch_invoices";
const SQL_RD_SUPPLIER_BATCH_INVOICES: &str = "SELECT i.*,p.name party_name,i.outstanding_minor-COALESCE((SELECT SUM(s.amount_minor) FROM finance_supplier_instructions s WHERE s.invoice_id=i.id AND s.status IN ('reserved','exported','unknown')),0) available_minor FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.company_id=? AND i.kind='payable' AND i.source_type IN ('standalone','commerce_fulfillment') AND i.status IN ('posted','partially_paid') AND (NOT ? OR EXISTS(SELECT 1 FROM (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owner_invoice WHERE owner_invoice.id=i.id AND owner_invoice.company_id=i.company_id)) ORDER BY i.due_date,i.id LIMIT 200";
const READ_SUPPLIER_BATCH_INVOICES: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_INVOICES,
    sql: SQL_RD_SUPPLIER_BATCH_INVOICES,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the invoiceId-narrowed payable picker read.
pub const RD_SUPPLIER_BATCH_INVOICE: &str = "finance_rd_supplier_batch_invoice";
const SQL_RD_SUPPLIER_BATCH_INVOICE: &str = "SELECT i.*,p.name party_name,i.outstanding_minor-COALESCE((SELECT SUM(s.amount_minor) FROM finance_supplier_instructions s WHERE s.invoice_id=i.id AND s.status IN ('reserved','exported','unknown')),0) available_minor FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.company_id=? AND i.kind='payable' AND i.source_type IN ('standalone','commerce_fulfillment') AND i.status IN ('posted','partially_paid') AND (NOT ? OR EXISTS(SELECT 1 FROM (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owner_invoice WHERE owner_invoice.id=i.id AND owner_invoice.company_id=i.company_id)) AND i.id=? ORDER BY i.due_date,i.id LIMIT 200";
const READ_SUPPLIER_BATCH_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_INVOICE,
    sql: SQL_RD_SUPPLIER_BATCH_INVOICE,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the cash ledger list in the supplier workspace.
pub const RD_SUPPLIER_BATCH_ACCOUNTS: &str = "finance_rd_supplier_batch_accounts";
const SQL_RD_SUPPLIER_BATCH_ACCOUNTS: &str = "SELECT a.id,a.code,a.name,a.currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.category='asset' AND a.status='active' AND a.id=(SELECT cash_account_id FROM commerce_settings WHERE company_id=a.company_id) AND c.status='active' AND a.currency=c.base_currency ORDER BY a.code";
const READ_SUPPLIER_BATCH_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_ACCOUNTS,
    sql: SQL_RD_SUPPLIER_BATCH_ACCOUNTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the open-period list in the supplier workspace.
pub const RD_SUPPLIER_BATCH_PERIODS: &str = "finance_rd_supplier_batch_periods";
const SQL_RD_SUPPLIER_BATCH_PERIODS: &str = "SELECT id,name FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date";
const READ_SUPPLIER_BATCH_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_PERIODS,
    sql: SQL_RD_SUPPLIER_BATCH_PERIODS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the candidate bank-debit read. `can_pay` is enforced by
/// the caller before this plan is requested; `source_only` is bound so an
/// included Supply buyer only sees debits matching an exported instruction.
pub const RD_SUPPLIER_BATCH_BANK: &str = "finance_rd_supplier_batch_bank";
const SQL_RD_SUPPLIER_BATCH_BANK: &str = "SELECT t.*,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.company_id=? AND s.bank_account=? AND t.match_status IN ('unmatched','proposed') AND (NOT ? OR (t.currency=? AND t.transaction_date>=? AND EXISTS(SELECT 1 FROM finance_supplier_instructions instruction WHERE instruction.batch_id=? AND instruction.status IN ('exported','unknown') AND t.amount_minor=-instruction.amount_minor))) ORDER BY t.transaction_date DESC LIMIT 200";
const READ_SUPPLIER_BATCH_BANK: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_BANK,
    sql: SQL_RD_SUPPLIER_BATCH_BANK,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` approved-profile
/// point read. The caller binds `[companyId, chartId, date]` on its open unit.
pub const RD_TAX_PROFILE: &str = "finance_rd_tax_profile";
const SQL_RD_TAX_PROFILE: &str = "SELECT * FROM finance_accounting_profiles WHERE company_id=? AND statutory_chart_id=? AND status='approved' AND effective_date<=?";
const READ_TAX_PROFILE: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_PROFILE,
    sql: SQL_RD_TAX_PROFILE,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` PP30 package point
/// read. The caller binds `[id, companyId]` on its open unit.
pub const RD_TAX_PACKAGE: &str = "finance_rd_tax_package";
const SQL_RD_TAX_PACKAGE: &str = "SELECT * FROM finance_statutory_packages WHERE id=? AND company_id=? AND form_code='PP30' AND filing_month IS NOT NULL";
const READ_TAX_PACKAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_PACKAGE,
    sql: SQL_RD_TAX_PACKAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` VAT-correction point
/// read. The caller binds `[id, companyId]` on its open unit.
pub const RD_TAX_CORRECTION: &str = "finance_rd_tax_correction";
const SQL_RD_TAX_CORRECTION: &str =
    "SELECT * FROM finance_vat_corrections WHERE id=? AND company_id=?";
const READ_TAX_CORRECTION: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_CORRECTION,
    sql: SQL_RD_TAX_CORRECTION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` tax-entry point read.
/// The caller binds `[id, companyId]` on its open unit.
pub const RD_TAX_ENTRY: &str = "finance_rd_tax_entry";
const SQL_RD_TAX_ENTRY: &str = "SELECT * FROM finance_tax_entries WHERE id=? AND company_id=?";
const READ_TAX_ENTRY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_ENTRY,
    sql: SQL_RD_TAX_ENTRY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` approved previous
/// entry point read. The caller binds `[id, companyId]` on its open unit.
pub const RD_TAX_PREVIOUS_ENTRY: &str = "finance_rd_tax_previous_entry";
const SQL_RD_TAX_PREVIOUS_ENTRY: &str =
    "SELECT * FROM finance_current_tax_entries WHERE id=? AND company_id=? AND status='approved'";
const READ_TAX_PREVIOUS_ENTRY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_PREVIOUS_ENTRY,
    sql: SQL_RD_TAX_PREVIOUS_ENTRY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` original invoice VAT
/// entry point read. The caller binds `[companyId, sourceId]` on its open unit.
pub const RD_TAX_ORIGINAL_ENTRY: &str = "finance_rd_tax_original_entry";
const SQL_RD_TAX_ORIGINAL_ENTRY: &str = "SELECT * FROM finance_current_tax_entries WHERE company_id=? AND source_type='invoice' AND source_id=? AND status='approved'";
const READ_TAX_ORIGINAL_ENTRY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_ORIGINAL_ENTRY,
    sql: SQL_RD_TAX_ORIGINAL_ENTRY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` pending-correction
/// family point read. The caller binds `[companyId, familyId]` on its open unit.
pub const RD_TAX_PENDING_FAMILY: &str = "finance_rd_tax_pending_family";
const SQL_RD_TAX_PENDING_FAMILY: &str = "SELECT 1 FROM finance_vat_corrections WHERE company_id=? AND family_source_id=? AND status='prepared'";
const READ_TAX_PENDING_FAMILY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_PENDING_FAMILY,
    sql: SQL_RD_TAX_PENDING_FAMILY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` approved-profile list
/// read. The caller binds `[companyId]` on its open unit.
pub const RD_TAX_PROFILES: &str = "finance_rd_tax_profiles";
const SQL_RD_TAX_PROFILES: &str =
    "SELECT * FROM finance_accounting_profiles WHERE company_id=? AND status='approved'";
const READ_TAX_PROFILES: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_PROFILES,
    sql: SQL_RD_TAX_PROFILES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` chart existence point
/// read. The caller binds `[chartId, companyId]` on its open unit.
pub const RD_TAX_CHART: &str = "finance_rd_tax_chart";
const SQL_RD_TAX_CHART: &str = "SELECT 1 FROM finance_charts WHERE id=? AND company_id=?";
const READ_TAX_CHART: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_CHART,
    sql: SQL_RD_TAX_CHART,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` current-entry point
/// read. The caller binds `[companyId, sourceType, sourceId]` on its open unit.
pub const RD_TAX_CURRENT_ENTRY: &str = "finance_rd_tax_current_entry";
const SQL_RD_TAX_CURRENT_ENTRY: &str = "SELECT id FROM finance_current_tax_entries WHERE company_id=? AND source_type=? AND source_id=? AND status='approved'";
const READ_TAX_CURRENT_ENTRY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_CURRENT_ENTRY,
    sql: SQL_RD_TAX_CURRENT_ENTRY,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` pending-correction
/// count read. The caller binds `[companyId, chartId, endDate]` on its open unit.
/// Only the read is native; the TS assertion guard and the surrounding lock
/// remain in the owner adapter.
pub const RD_TAX_PENDING_CORRECTION_COUNT: &str = "finance_rd_tax_pending_correction_count";
const SQL_RD_TAX_PENDING_CORRECTION_COUNT: &str = "SELECT COUNT(*) FROM finance_vat_corrections c JOIN finance_tax_entries t ON t.id=c.root_entry_id WHERE c.company_id=? AND c.chart_id=? AND c.status='prepared' AND t.accounting_date<=?";
const READ_TAX_PENDING_CORRECTION_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_PENDING_CORRECTION_COUNT,
    sql: SQL_RD_TAX_PENDING_CORRECTION_COUNT,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the retired `finance-tax-register` close-profile point
/// read. The caller binds `[companyId, endDate]` on its open unit.
pub const RD_TAX_CLOSE_PROFILE: &str = "finance_rd_tax_close_profile";
const SQL_RD_TAX_CLOSE_PROFILE: &str = "SELECT id,statutory_chart_id,effective_date FROM finance_accounting_profiles WHERE company_id=? AND status='approved' AND effective_date<=?";
const READ_TAX_CLOSE_PROFILE: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_CLOSE_PROFILE,
    sql: SQL_RD_TAX_CLOSE_PROFILE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired `finance-bank-automation` imported-file
/// duplicate probe. The owner plans the exact joined literal; the caller binds
/// `[companyId, bankAccountId, fileHash]` on its open unit and takes the first
/// row. No TypeScript SQL remains for this kind.
pub const RD_BANK_IMPORTED_FILE: &str = "finance_rd_bank_imported_file";
const SQL_RD_BANK_IMPORTED_FILE: &str = "SELECT s.statement_number FROM finance_bank_import_files f JOIN finance_bank_statements s ON s.id=f.statement_id AND s.company_id=f.company_id WHERE f.company_id=? AND f.bank_account_id=? AND f.file_hash=?";
const READ_BANK_IMPORTED_FILE: NativeReadStatement = NativeReadStatement {
    kind: RD_BANK_IMPORTED_FILE,
    sql: SQL_RD_BANK_IMPORTED_FILE,
    bind_count: 3,
    scope: "holding",
};

/// Native successors of the six static `finance-tax-identities` point and list
/// reads. Each plan is byte-identical to the retired TS literal; the caller
/// binds the same positional payload on its open unit and applies the existing
/// first-row / all-rows projection.
pub const RD_TAX_IDENTITY_ACTIVE_PARTY: &str = "finance_rd_tax_identity_active_party";
const SQL_RD_TAX_IDENTITY_ACTIVE_PARTY: &str = "SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND status='active' AND person_id IS NULL";
const READ_TAX_IDENTITY_ACTIVE_PARTY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_IDENTITY_ACTIVE_PARTY,
    sql: SQL_RD_TAX_IDENTITY_ACTIVE_PARTY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_TAX_IDENTITY_PREDECESSOR: &str = "finance_rd_tax_identity_predecessor";
const SQL_RD_TAX_IDENTITY_PREDECESSOR: &str = "SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND party_id IS NOT DISTINCT FROM ?::text AND status='approved'";
const READ_TAX_IDENTITY_PREDECESSOR: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_IDENTITY_PREDECESSOR,
    sql: SQL_RD_TAX_IDENTITY_PREDECESSOR,
    bind_count: 3,
    scope: "holding",
};

pub const RD_TAX_IDENTITY_ROW: &str = "finance_rd_tax_identity_row";
const SQL_RD_TAX_IDENTITY_ROW: &str = "SELECT * FROM finance_tax_identities WHERE id=? AND company_id=?";
const READ_TAX_IDENTITY_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_IDENTITY_ROW,
    sql: SQL_RD_TAX_IDENTITY_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_TAX_IDENTITY_REVIEWED: &str = "finance_rd_tax_identity_reviewed";
const SQL_RD_TAX_IDENTITY_REVIEWED: &str = "SELECT * FROM finance_tax_identities WHERE id=? AND company_id=? AND party_id IS NOT DISTINCT FROM ?::text AND status='approved' AND effective_from<=? AND effective_to>=? AND rule_pack_version=?";
const READ_TAX_IDENTITY_REVIEWED: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_IDENTITY_REVIEWED,
    sql: SQL_RD_TAX_IDENTITY_REVIEWED,
    bind_count: 6,
    scope: "holding",
};

pub const RD_TAX_IDENTITY_LIST: &str = "finance_rd_tax_identity_list";
const SQL_RD_TAX_IDENTITY_LIST: &str = "SELECT id,party_id,legal_name,tax_id,address,branch_code,entity_kind,vat_registered,vat_registration_evidence,effective_from,effective_to,previous_identity_id,signer_name,signer_authority,signature_link_id,signature_sha256,rule_pack_version,evidence_ref,status,created_by,reviewed_by,version FROM finance_tax_identities WHERE company_id=? ORDER BY created_at DESC";
const READ_TAX_IDENTITY_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_IDENTITY_LIST,
    sql: SQL_RD_TAX_IDENTITY_LIST,
    bind_count: 1,
    scope: "holding",
};

pub const RD_TAX_IDENTITY_PARTY_LIST: &str = "finance_rd_tax_identity_party_list";
const SQL_RD_TAX_IDENTITY_PARTY_LIST: &str = "SELECT id,name,kind FROM finance_parties WHERE company_id=? AND status='active' AND person_id IS NULL ORDER BY name";
const READ_TAX_IDENTITY_PARTY_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_IDENTITY_PARTY_LIST,
    sql: SQL_RD_TAX_IDENTITY_PARTY_LIST,
    bind_count: 1,
    scope: "holding",
};

/// Native successors of the static `finance-assets` point and list reads.
/// Each plan is byte-identical to the retired TS literal; lock-bearing owner
/// statements and assertion guards stay in the caller's transaction.
pub const RD_ASSET_ACCOUNT_ROWS: &str = "finance_rd_asset_account_rows";
const SQL_RD_ASSET_ACCOUNT_ROWS: &str = "SELECT id,chart_id,category FROM finance_accounts WHERE company_id=? AND status='active' AND id IN (?,?,?)";
const READ_ASSET_ACCOUNT_ROWS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_ACCOUNT_ROWS,
    sql: SQL_RD_ASSET_ACCOUNT_ROWS,
    bind_count: 4,
    scope: "holding",
};

pub const RD_ASSET_EVENT_LIST: &str = "finance_rd_asset_event_list";
const SQL_RD_ASSET_EVENT_LIST: &str = "SELECT * FROM finance_asset_events WHERE asset_id=? ORDER BY created_at,id";
const READ_ASSET_EVENT_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_EVENT_LIST,
    sql: SQL_RD_ASSET_EVENT_LIST,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_DISPOSAL_LIST: &str = "finance_rd_asset_disposal_list";
const SQL_RD_ASSET_DISPOSAL_LIST: &str = "SELECT * FROM finance_asset_disposals WHERE asset_id=? ORDER BY created_at,id";
const READ_ASSET_DISPOSAL_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_DISPOSAL_LIST,
    sql: SQL_RD_ASSET_DISPOSAL_LIST,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_REVIEWED_POLICY: &str = "finance_rd_asset_reviewed_policy";
const SQL_RD_ASSET_REVIEWED_POLICY: &str = "SELECT 1 FROM finance_asset_policy_editions WHERE asset_id=? AND status IN ('active','superseded')";
const READ_ASSET_REVIEWED_POLICY: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_REVIEWED_POLICY,
    sql: SQL_RD_ASSET_REVIEWED_POLICY,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_DEPRECIATION_HISTORY: &str = "finance_rd_asset_depreciation_history";
const SQL_RD_ASSET_DEPRECIATION_HISTORY: &str = "SELECT ordinal,amount_minor FROM finance_asset_depreciations WHERE asset_id=? ORDER BY ordinal";
const READ_ASSET_DEPRECIATION_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_DEPRECIATION_HISTORY,
    sql: SQL_RD_ASSET_DEPRECIATION_HISTORY,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_LATEST_DEPRECIATION: &str = "finance_rd_asset_latest_depreciation";
const SQL_RD_ASSET_LATEST_DEPRECIATION: &str = "SELECT MAX(entry_date) date FROM finance_asset_depreciations WHERE asset_id=?";
const READ_ASSET_LATEST_DEPRECIATION: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_LATEST_DEPRECIATION,
    sql: SQL_RD_ASSET_LATEST_DEPRECIATION,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_RETAINED_POLICY_HASH: &str = "finance_rd_asset_retained_policy_hash";
const SQL_RD_ASSET_RETAINED_POLICY_HASH: &str = "SELECT policy_source_hash FROM finance_asset_disposals WHERE id=?";
const READ_ASSET_RETAINED_POLICY_HASH: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_RETAINED_POLICY_HASH,
    sql: SQL_RD_ASSET_RETAINED_POLICY_HASH,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_DIMENSION_VALUES: &str = "finance_rd_asset_dimension_values";
const SQL_RD_ASSET_DIMENSION_VALUES: &str = "SELECT dimension_id,code,name FROM finance_dimension_values WHERE company_id=? AND status='active' ORDER BY code";
const READ_ASSET_DIMENSION_VALUES: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_DIMENSION_VALUES,
    sql: SQL_RD_ASSET_DIMENSION_VALUES,
    bind_count: 1,
    scope: "holding",
};

/// Native successors of the static `finance-reporting` point and list reads.
/// Lock-bearing revision statements and command assertions stay in the
/// caller's transaction; only the read plans cross the owner boundary.
pub const RD_REPORT_REVISION: &str = "finance_rd_report_revision";
const SQL_RD_REPORT_REVISION: &str = "SELECT revision FROM finance_reporting_revisions WHERE chart_id=?";
const READ_REPORT_REVISION: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_REVISION,
    sql: SQL_RD_REPORT_REVISION,
    bind_count: 1,
    scope: "holding",
};

pub const RD_REPORT_PROFILE: &str = "finance_rd_report_profile";
const SQL_RD_REPORT_PROFILE: &str = "SELECT * FROM finance_accounting_profiles WHERE company_id=? AND statutory_chart_id=? AND status='approved' AND standard='TFRS for NPAEs' AND effective_date<=?";
const READ_REPORT_PROFILE: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_PROFILE,
    sql: SQL_RD_REPORT_PROFILE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_REPORT_PACKAGE_LIST: &str = "finance_rd_report_package_list";
const SQL_RD_REPORT_PACKAGE_LIST: &str = "SELECT id,start_date,end_date,comparative_start_date,comparative_end_date,edition,previous_package_id,status,version,prepared_by,reviewed_by,source_fingerprint,created_at FROM finance_statement_packages WHERE company_id=? AND chart_id=? ORDER BY end_date DESC,edition DESC";
const READ_REPORT_PACKAGE_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_PACKAGE_LIST,
    sql: SQL_RD_REPORT_PACKAGE_LIST,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_CLOSING_LIST: &str = "finance_rd_report_closing_list";
const SQL_RD_REPORT_CLOSING_LIST: &str = "SELECT * FROM finance_year_closings WHERE company_id=? AND chart_id=? ORDER BY end_date DESC,created_at DESC";
const READ_REPORT_CLOSING_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_CLOSING_LIST,
    sql: SQL_RD_REPORT_CLOSING_LIST,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_ACCOUNT_LIST: &str = "finance_rd_report_account_list";
const SQL_RD_REPORT_ACCOUNT_LIST: &str = "SELECT id,code,name,category,status FROM finance_accounts WHERE company_id=? AND chart_id=? ORDER BY code,id";
const READ_REPORT_ACCOUNT_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_ACCOUNT_LIST,
    sql: SQL_RD_REPORT_ACCOUNT_LIST,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_STATEMENT_HISTORY: &str = "finance_rd_report_statement_history";
const SQL_RD_REPORT_STATEMENT_HISTORY: &str = "SELECT * FROM finance_statement_events WHERE package_id=? ORDER BY package_version";
const READ_REPORT_STATEMENT_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_STATEMENT_HISTORY,
    sql: SQL_RD_REPORT_STATEMENT_HISTORY,
    bind_count: 1,
    scope: "holding",
};

pub const RD_REPORT_PREVIOUS_PACKAGE: &str = "finance_rd_report_previous_package";
const SQL_RD_REPORT_PREVIOUS_PACKAGE: &str = "SELECT id FROM finance_statement_packages WHERE id=? AND company_id=? AND chart_id=? AND start_date=? AND end_date=? AND status='issued'";
const READ_REPORT_PREVIOUS_PACKAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_PREVIOUS_PACKAGE,
    sql: SQL_RD_REPORT_PREVIOUS_PACKAGE,
    bind_count: 5,
    scope: "holding",
};

pub const RD_REPORT_NEXT_EDITION: &str = "finance_rd_report_next_edition";
const SQL_RD_REPORT_NEXT_EDITION: &str = "SELECT COALESCE(MAX(edition),0)+1 edition FROM finance_statement_packages WHERE chart_id=? AND start_date=? AND end_date=?";
const READ_REPORT_NEXT_EDITION: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_NEXT_EDITION,
    sql: SQL_RD_REPORT_NEXT_EDITION,
    bind_count: 3,
    scope: "holding",
};

/// Static reporting chart reads retired from `finance-reporting.ts`. The chart
/// payload keeps the exact Organization Company display-name join the TS
/// adapter used; the existence probe keeps the exact two-bind chart lookup.
pub const RD_REPORT_CHART: &str = "finance_rd_report_chart";
const SQL_RD_REPORT_CHART: &str = "SELECT c.id,c.name,c.base_currency,c.status,n.display_name company_name FROM finance_charts c JOIN organization_nodes n ON n.id=c.company_id WHERE c.id=? AND c.company_id=?";
const READ_REPORT_CHART: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_CHART,
    sql: SQL_RD_REPORT_CHART,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_CHART_EXISTS: &str = "finance_rd_report_chart_exists";
const SQL_RD_REPORT_CHART_EXISTS: &str = "SELECT id FROM finance_charts WHERE id=? AND company_id=?";
const READ_REPORT_CHART_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_CHART_EXISTS,
    sql: SQL_RD_REPORT_CHART_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_EXISTING_CLOSING: &str = "finance_rd_report_existing_closing";
const SQL_RD_REPORT_EXISTING_CLOSING: &str = "SELECT id FROM finance_year_closings WHERE company_id=? AND chart_id=? AND start_date=? AND end_date=? AND status IN ('draft','posted')";
const READ_REPORT_EXISTING_CLOSING: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_EXISTING_CLOSING,
    sql: SQL_RD_REPORT_EXISTING_CLOSING,
    bind_count: 4,
    scope: "holding",
};

pub const RD_REPORT_PERIOD: &str = "finance_rd_report_period";
const SQL_RD_REPORT_PERIOD: &str = "SELECT id,start_date,end_date,state FROM finance_periods WHERE id=? AND company_id=?";
const READ_REPORT_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_PERIOD,
    sql: SQL_RD_REPORT_PERIOD,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_PACKAGE: &str = "finance_rd_report_package";
const SQL_RD_REPORT_PACKAGE: &str = "SELECT * FROM finance_statement_packages WHERE id=? AND company_id=?";
const READ_REPORT_PACKAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_PACKAGE,
    sql: SQL_RD_REPORT_PACKAGE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_YEAR_CLOSING: &str = "finance_rd_report_year_closing";
const SQL_RD_REPORT_YEAR_CLOSING: &str = "SELECT * FROM finance_year_closings WHERE id=? AND company_id=?";
const READ_REPORT_YEAR_CLOSING: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_YEAR_CLOSING,
    sql: SQL_RD_REPORT_YEAR_CLOSING,
    bind_count: 2,
    scope: "holding",
};

pub const RD_REPORT_EQUITY_ACCOUNT: &str = "finance_rd_report_equity_account";
const SQL_RD_REPORT_EQUITY_ACCOUNT: &str = "SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND category='equity' AND status='active' AND currency=?";
const READ_REPORT_EQUITY_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_REPORT_EQUITY_ACCOUNT,
    sql: SQL_RD_REPORT_EQUITY_ACCOUNT,
    bind_count: 4,
    scope: "holding",
};

/// Native successors of the static `finance-withholding` point/list reads.
/// Assertion guards and lock-bearing owner statements stay in the caller's
/// transaction; only these byte-identical read plans cross the boundary.
pub const RD_WITHHOLDING_BANK_ACCOUNT: &str = "finance_rd_withholding_bank_account";
const SQL_RD_WITHHOLDING_BANK_ACCOUNT: &str = "SELECT a.id,a.version,a.chart_id,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id AND c.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND a.status='active' AND a.control_kind='bank' AND a.currency='THB'";
const READ_WITHHOLDING_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_BANK_ACCOUNT,
    sql: SQL_RD_WITHHOLDING_BANK_ACCOUNT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_LIABILITY_ACCOUNT: &str = "finance_rd_withholding_liability_account";
const SQL_RD_WITHHOLDING_LIABILITY_ACCOUNT: &str = "SELECT id,version,chart_id FROM finance_accounts WHERE id=? AND company_id=? AND category='liability' AND control_kind='none' AND status='active' AND currency='THB'";
const READ_WITHHOLDING_LIABILITY_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_LIABILITY_ACCOUNT,
    sql: SQL_RD_WITHHOLDING_LIABILITY_ACCOUNT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_INVOICE: &str = "finance_rd_withholding_invoice";
const SQL_RD_WITHHOLDING_INVOICE: &str = "SELECT i.*,j.chart_id,j.status journal_status,j.version journal_version FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=?";
const READ_WITHHOLDING_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_INVOICE,
    sql: SQL_RD_WITHHOLDING_INVOICE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_CONFIGURED_OWNER: &str = "finance_rd_withholding_configured_owner";
const SQL_RD_WITHHOLDING_CONFIGURED_OWNER: &str = "SELECT 1 FROM finance_tax_identities WHERE company_id=? AND party_id IS NULL AND status='approved' AND effective_from<=? AND effective_to>=?";
const READ_WITHHOLDING_CONFIGURED_OWNER: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_CONFIGURED_OWNER,
    sql: SQL_RD_WITHHOLDING_CONFIGURED_OWNER,
    bind_count: 3,
    scope: "holding",
};

pub const RD_WITHHOLDING_APPROVED_ASSESSMENT: &str = "finance_rd_withholding_approved_assessment";
const SQL_RD_WITHHOLDING_APPROVED_ASSESSMENT: &str = "SELECT * FROM finance_withholding_assessments WHERE id=? AND company_id=? AND payment_id=? AND status='approved'";
const READ_WITHHOLDING_APPROVED_ASSESSMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_APPROVED_ASSESSMENT,
    sql: SQL_RD_WITHHOLDING_APPROVED_ASSESSMENT,
    bind_count: 3,
    scope: "holding",
};

pub const RD_WITHHOLDING_CONSUMED_ASSESSMENT: &str = "finance_rd_withholding_consumed_assessment";
const SQL_RD_WITHHOLDING_CONSUMED_ASSESSMENT: &str = "SELECT id,version,form_kind FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='consumed'";
const READ_WITHHOLDING_CONSUMED_ASSESSMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_CONSUMED_ASSESSMENT,
    sql: SQL_RD_WITHHOLDING_CONSUMED_ASSESSMENT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_PAYMENT_DOCUMENTS: &str = "finance_rd_withholding_payment_documents";
const SQL_RD_WITHHOLDING_PAYMENT_DOCUMENTS: &str = "SELECT id FROM finance_issued_thai_documents WHERE payment_id=? AND company_id=? AND document_kind='withholding_certificate'";
const READ_WITHHOLDING_PAYMENT_DOCUMENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_PAYMENT_DOCUMENTS,
    sql: SQL_RD_WITHHOLDING_PAYMENT_DOCUMENTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_WORKSPACE_IDENTITIES: &str = "finance_rd_withholding_workspace_identities";
const SQL_RD_WITHHOLDING_WORKSPACE_IDENTITIES: &str = "SELECT id,party_id,legal_name,tax_id,status,version FROM finance_tax_identities WHERE company_id=? AND status='approved' ORDER BY legal_name";
const READ_WITHHOLDING_WORKSPACE_IDENTITIES: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_WORKSPACE_IDENTITIES,
    sql: SQL_RD_WITHHOLDING_WORKSPACE_IDENTITIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successors of the static `finance-withholding-remittance` point and
/// list reads. Assertions and FOR UPDATE owner statements stay in the caller's
/// transaction; only these byte-identical read plans cross the boundary.
pub const RD_WITHHOLDING_REMIT_PACKAGE: &str = "finance_rd_withholding_remit_package";
const SQL_RD_WITHHOLDING_REMIT_PACKAGE: &str = "SELECT * FROM finance_withholding_packages WHERE id=? AND company_id=?";
const READ_WITHHOLDING_REMIT_PACKAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_PACKAGE,
    sql: SQL_RD_WITHHOLDING_REMIT_PACKAGE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_DOCUMENT: &str = "finance_rd_withholding_remit_document";
const SQL_RD_WITHHOLDING_REMIT_DOCUMENT: &str = "SELECT snapshot_json,document_number,export_sha256 FROM finance_issued_thai_documents WHERE id=? AND company_id=?";
const READ_WITHHOLDING_REMIT_DOCUMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_DOCUMENT,
    sql: SQL_RD_WITHHOLDING_REMIT_DOCUMENT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_JOURNAL_VALUE: &str = "finance_rd_withholding_remit_journal_value";
const SQL_RD_WITHHOLDING_REMIT_JOURNAL_VALUE: &str = "SELECT COALESCE(SUM(credit_minor-debit_minor),0) value FROM finance_journal_lines WHERE journal_id=? AND account_id=?";
const READ_WITHHOLDING_REMIT_JOURNAL_VALUE: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_JOURNAL_VALUE,
    sql: SQL_RD_WITHHOLDING_REMIT_JOURNAL_VALUE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_BANK_TXN: &str = "finance_rd_withholding_remit_bank_txn";
const SQL_RD_WITHHOLDING_REMIT_BANK_TXN: &str = "SELECT t.*,s.bank_account,a.chart_id,a.version account_version,a.control_kind,a.status account_status,c.base_currency FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id JOIN finance_accounts a ON a.id=s.bank_account JOIN finance_charts c ON c.id=a.chart_id WHERE t.id=? AND t.company_id=?";
const READ_WITHHOLDING_REMIT_BANK_TXN: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_BANK_TXN,
    sql: SQL_RD_WITHHOLDING_REMIT_BANK_TXN,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_PACKAGE_EDITION: &str = "finance_rd_withholding_remit_package_edition";
const SQL_RD_WITHHOLDING_REMIT_PACKAGE_EDITION: &str = "SELECT id,edition FROM finance_withholding_packages WHERE company_id=? AND month=? AND form_kind=? ORDER BY edition DESC LIMIT 1";
const READ_WITHHOLDING_REMIT_PACKAGE_EDITION: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_PACKAGE_EDITION,
    sql: SQL_RD_WITHHOLDING_REMIT_PACKAGE_EDITION,
    bind_count: 3,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_ROW: &str = "finance_rd_withholding_remit_row";
const SQL_RD_WITHHOLDING_REMIT_ROW: &str = "SELECT r.*,p.chart_id,p.month,p.form_kind,j.entry_date FROM finance_withholding_remittances r JOIN finance_withholding_packages p ON p.id=r.package_id JOIN finance_journals j ON j.id=r.journal_id WHERE r.id=? AND r.company_id=?";
const READ_WITHHOLDING_REMIT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_ROW,
    sql: SQL_RD_WITHHOLDING_REMIT_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_PACKAGE_LIST: &str = "finance_rd_withholding_remit_package_list";
const SQL_RD_WITHHOLDING_REMIT_PACKAGE_LIST: &str = "SELECT p.*,r.id remittance_id,r.version remittance_version,r.status remittance_status,r.bank_transaction_id FROM finance_withholding_packages p LEFT JOIN finance_withholding_remittances r ON r.package_id=p.id WHERE p.company_id=? ORDER BY p.month DESC,p.edition DESC";
const READ_WITHHOLDING_REMIT_PACKAGE_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_PACKAGE_LIST,
    sql: SQL_RD_WITHHOLDING_REMIT_PACKAGE_LIST,
    bind_count: 1,
    scope: "holding",
};

pub const RD_WITHHOLDING_REMIT_BANK_CANDIDATES: &str = "finance_rd_withholding_remit_bank_candidates";
const SQL_RD_WITHHOLDING_REMIT_BANK_CANDIDATES: &str = "SELECT t.id,t.version,t.transaction_date,t.external_id,t.amount_minor,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id JOIN finance_accounts a ON a.id=s.bank_account WHERE t.company_id=? AND t.currency='THB' AND t.match_status IN ('unmatched','proposed') AND a.control_kind='bank' ORDER BY t.transaction_date DESC";
const READ_WITHHOLDING_REMIT_BANK_CANDIDATES: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMIT_BANK_CANDIDATES,
    sql: SQL_RD_WITHHOLDING_REMIT_BANK_CANDIDATES,
    bind_count: 1,
    scope: "holding",
};

/// Native successors of the static `finance-planning` point/list reads.
/// Ledger/advisory-lock statements and dynamic journal projections stay in the
/// caller's transaction; only these byte-identical read plans cross the boundary.
pub const RD_PLAN_ACCOUNTS: &str = "finance_rd_plan_accounts";
const SQL_RD_PLAN_ACCOUNTS: &str = "SELECT id,code,name,category FROM finance_accounts WHERE chart_id=? AND company_id=? AND status='active'";
const READ_PLAN_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_ACCOUNTS,
    sql: SQL_RD_PLAN_ACCOUNTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_DIMENSION: &str = "finance_rd_plan_dimension";
const SQL_RD_PLAN_DIMENSION: &str = "SELECT 1 FROM finance_dimension_definitions d JOIN finance_dimension_values v ON v.dimension_id=d.id WHERE d.company_id=? AND d.code=? AND d.status='active' AND v.code=? AND v.status='active'";
const READ_PLAN_DIMENSION: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_DIMENSION,
    sql: SQL_RD_PLAN_DIMENSION,
    bind_count: 3,
    scope: "holding",
};

pub const RD_PLAN_BANK_ACCOUNT: &str = "finance_rd_plan_bank_account";
const SQL_RD_PLAN_BANK_ACCOUNT: &str = "SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND control_kind='bank'";
const READ_PLAN_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_BANK_ACCOUNT,
    sql: SQL_RD_PLAN_BANK_ACCOUNT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_EDITIONS: &str = "finance_rd_plan_editions";
const SQL_RD_PLAN_EDITIONS: &str = "SELECT * FROM finance_plan_editions WHERE company_id=? AND chart_id=? ORDER BY created_at DESC,id";
const READ_PLAN_EDITIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_EDITIONS,
    sql: SQL_RD_PLAN_EDITIONS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_SNAPSHOTS: &str = "finance_rd_plan_snapshots";
const SQL_RD_PLAN_SNAPSHOTS: &str = "SELECT s.id,s.definition_id,s.start_date,s.end_date,s.source_hash,s.created_at,p.name FROM finance_report_snapshots s JOIN finance_plan_editions p ON p.id=s.definition_id WHERE s.company_id=? AND p.chart_id=? ORDER BY s.created_at DESC LIMIT 200";
const READ_PLAN_SNAPSHOTS: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_SNAPSHOTS,
    sql: SQL_RD_PLAN_SNAPSHOTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_CATEGORY: &str = "finance_rd_plan_category";
const SQL_RD_PLAN_CATEGORY: &str = "SELECT category FROM finance_accounts WHERE id=?";
const READ_PLAN_CATEGORY: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_CATEGORY,
    sql: SQL_RD_PLAN_CATEGORY,
    bind_count: 1,
    scope: "holding",
};

pub const RD_PLAN_EXPORT_ROW: &str = "finance_rd_plan_export_row";
const SQL_RD_PLAN_EXPORT_ROW: &str = "SELECT result_json,export_content,export_sha256 FROM finance_report_snapshots WHERE id=? AND company_id=?";
const READ_PLAN_EXPORT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_EXPORT_ROW,
    sql: SQL_RD_PLAN_EXPORT_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_SOURCE_SNAPSHOT: &str = "finance_rd_plan_source_snapshot";
const SQL_RD_PLAN_SOURCE_SNAPSHOT: &str = "SELECT s.*,p.content_json,p.chart_id FROM finance_report_snapshots s JOIN finance_plan_editions p ON p.id=s.definition_id WHERE s.id=? AND s.company_id=? AND p.company_id=?";
const READ_PLAN_SOURCE_SNAPSHOT: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_SOURCE_SNAPSHOT,
    sql: SQL_RD_PLAN_SOURCE_SNAPSHOT,
    bind_count: 3,
    scope: "holding",
};

/// Native successors of the static `finance-business-contracts` point/list
/// reads. Command assertion guards and owner-write statements stay in caller
/// transactions; only these byte-identical read plans cross the boundary.
pub const RD_CONTRACT_CUSTOMER: &str = "finance_rd_contract_customer";
const SQL_RD_CONTRACT_CUSTOMER: &str = "SELECT id,version FROM finance_parties WHERE id=? AND company_id=? AND status='active' AND kind='customer' AND currency=? AND person_id IS NULL";
const READ_CONTRACT_CUSTOMER: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_CUSTOMER,
    sql: SQL_RD_CONTRACT_CUSTOMER,
    bind_count: 3,
    scope: "holding",
};

pub const RD_CONTRACT_DIMENSIONS: &str = "finance_rd_contract_dimensions";
const SQL_RD_CONTRACT_DIMENSIONS: &str = "SELECT id,code,required FROM finance_dimension_definitions WHERE company_id=? AND status='active' ORDER BY code";
const READ_CONTRACT_DIMENSIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_DIMENSIONS,
    sql: SQL_RD_CONTRACT_DIMENSIONS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_DIMENSION_VALUE: &str = "finance_rd_contract_dimension_value";
const SQL_RD_CONTRACT_DIMENSION_VALUE: &str = "SELECT 1 FROM finance_dimension_values WHERE company_id=? AND dimension_id=? AND code=? AND status='active'";
const READ_CONTRACT_DIMENSION_VALUE: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_DIMENSION_VALUE,
    sql: SQL_RD_CONTRACT_DIMENSION_VALUE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_CONTRACT_TAX_CODE: &str = "finance_rd_contract_tax_code";
const SQL_RD_CONTRACT_TAX_CODE: &str = "SELECT id,code,rate_micros,effective_from,effective_to FROM finance_tax_codes WHERE company_id=? AND status='active' AND (code=? OR id=?) AND rate_micros=70000 AND effective_from<=? AND (effective_to IS NULL OR effective_to>=?) ORDER BY effective_from DESC LIMIT 1";
const READ_CONTRACT_TAX_CODE: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_TAX_CODE,
    sql: SQL_RD_CONTRACT_TAX_CODE,
    bind_count: 5,
    scope: "holding",
};

pub const RD_CONTRACT_BILLING_RUN: &str = "finance_rd_contract_billing_run";
const SQL_RD_CONTRACT_BILLING_RUN: &str = "SELECT b.*,i.status original_invoice_status,i.version original_invoice_version,i.journal_id original_journal_id,i.posted_at original_posted_at FROM finance_business_billing_runs b LEFT JOIN finance_invoices i ON i.id=b.invoice_id WHERE b.id=? AND b.company_id=? AND b.contract_id=?";
const READ_CONTRACT_BILLING_RUN: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_BILLING_RUN,
    sql: SQL_RD_CONTRACT_BILLING_RUN,
    bind_count: 3,
    scope: "holding",
};

pub const RD_CONTRACT_BILLING_EXISTS: &str = "finance_rd_contract_billing_exists";
const SQL_RD_CONTRACT_BILLING_EXISTS: &str = "SELECT 1 FROM finance_business_billing_runs WHERE root_id=? AND billing_key=?";
const READ_CONTRACT_BILLING_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_BILLING_EXISTS,
    sql: SQL_RD_CONTRACT_BILLING_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_BILL_SOURCE: &str = "finance_rd_contract_bill_source";
const SQL_RD_CONTRACT_BILL_SOURCE: &str = "SELECT b.*,COALESCE(b.contract_content_json,c.content_json) content_json FROM finance_business_billing_runs b JOIN finance_business_contracts c ON c.id=b.contract_id WHERE b.id=? AND b.company_id=?";
const READ_CONTRACT_BILL_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_BILL_SOURCE,
    sql: SQL_RD_CONTRACT_BILL_SOURCE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_POSTED_CORRECTION: &str = "finance_rd_contract_posted_correction";
const SQL_RD_CONTRACT_POSTED_CORRECTION: &str = "SELECT 1 FROM finance_billing_corrections WHERE billing_run_id=? AND status='posted'";
const READ_CONTRACT_POSTED_CORRECTION: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_POSTED_CORRECTION,
    sql: SQL_RD_CONTRACT_POSTED_CORRECTION,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_POINT: &str = "finance_rd_contract_point";
const SQL_RD_CONTRACT_POINT: &str = "SELECT * FROM finance_business_contracts WHERE id=? AND company_id=?";
const READ_CONTRACT_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_POINT,
    sql: SQL_RD_CONTRACT_POINT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_CHART_POINT: &str = "finance_rd_contract_chart_point";
const SQL_RD_CONTRACT_CHART_POINT: &str = "SELECT id,base_currency,status FROM finance_charts WHERE id=? AND company_id=?";
const READ_CONTRACT_CHART_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_CHART_POINT,
    sql: SQL_RD_CONTRACT_CHART_POINT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_SECONDARY_RULE: &str = "finance_rd_contract_secondary_rule";
const SQL_RD_CONTRACT_SECONDARY_RULE: &str = "SELECT 1 FROM finance_book_rules WHERE company_id=? AND secondary_chart_id=? AND status='approved'";
const READ_CONTRACT_SECONDARY_RULE: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_SECONDARY_RULE,
    sql: SQL_RD_CONTRACT_SECONDARY_RULE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_BILLED_WINDOW: &str = "finance_rd_contract_billed_window";
const SQL_RD_CONTRACT_BILLED_WINDOW: &str = "SELECT 1 FROM finance_business_billing_runs WHERE root_id=? AND service_to>=?";
const READ_CONTRACT_BILLED_WINDOW: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_BILLED_WINDOW,
    sql: SQL_RD_CONTRACT_BILLED_WINDOW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_POSTED_CREDIT: &str = "finance_rd_contract_posted_credit";
const SQL_RD_CONTRACT_POSTED_CREDIT: &str = "SELECT * FROM finance_billing_corrections WHERE id=? AND company_id=? AND status='posted' AND reviewed_by=? AND replacement_bill_id=?";
const READ_CONTRACT_POSTED_CREDIT: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_POSTED_CREDIT,
    sql: SQL_RD_CONTRACT_POSTED_CREDIT,
    bind_count: 4,
    scope: "holding",
};

pub const RD_CONTRACT_CHILD_BILL: &str = "finance_rd_contract_child_bill";
const SQL_RD_CONTRACT_CHILD_BILL: &str = "SELECT 1 FROM finance_business_billing_runs WHERE parent_run_id=?";
const READ_CONTRACT_CHILD_BILL: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_CHILD_BILL,
    sql: SQL_RD_CONTRACT_CHILD_BILL,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_RECOGNITION_EXISTS: &str = "finance_rd_contract_recognition_exists";
const SQL_RD_CONTRACT_RECOGNITION_EXISTS: &str = "SELECT 1 FROM finance_recognition_runs WHERE billing_run_id=? AND status IN ('draft','posted')";
const READ_CONTRACT_RECOGNITION_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_RECOGNITION_EXISTS,
    sql: SQL_RD_CONTRACT_RECOGNITION_EXISTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_BILL_CONTRACT_ID: &str = "finance_rd_contract_bill_contract_id";
const SQL_RD_CONTRACT_BILL_CONTRACT_ID: &str = "SELECT contract_id FROM finance_business_billing_runs WHERE id=? AND company_id=?";
const READ_CONTRACT_BILL_CONTRACT_ID: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_BILL_CONTRACT_ID,
    sql: SQL_RD_CONTRACT_BILL_CONTRACT_ID,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_RECOGNITION_INVOICE: &str = "finance_rd_contract_recognition_invoice";
const SQL_RD_CONTRACT_RECOGNITION_INVOICE: &str = "SELECT i.id,i.status,i.line_revision,i.subtotal_minor,i.tax_minor,i.currency,i.debit_account_id,i.credit_account_id,j.id journal_id,j.version journal_version,j.status journal_status,j.entry_date posted_date FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=?";
const READ_CONTRACT_RECOGNITION_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_RECOGNITION_INVOICE,
    sql: SQL_RD_CONTRACT_RECOGNITION_INVOICE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_OPEN_PERIOD: &str = "finance_rd_contract_open_period";
const SQL_RD_CONTRACT_OPEN_PERIOD: &str = "SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_CONTRACT_OPEN_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_OPEN_PERIOD,
    sql: SQL_RD_CONTRACT_OPEN_PERIOD,
    bind_count: 4,
    scope: "holding",
};

pub const RD_CONTRACT_RECOGNITION_ITEM_EXISTS: &str = "finance_rd_contract_recognition_item_exists";
const SQL_RD_CONTRACT_RECOGNITION_ITEM_EXISTS: &str = "SELECT 1 FROM finance_recognition_runs WHERE billing_run_id=? AND item_key=? AND status IN ('draft','posted')";
const READ_CONTRACT_RECOGNITION_ITEM_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_RECOGNITION_ITEM_EXISTS,
    sql: SQL_RD_CONTRACT_RECOGNITION_ITEM_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_RECOGNITION_ROW: &str = "finance_rd_contract_recognition_row";
const SQL_RD_CONTRACT_RECOGNITION_ROW: &str = "SELECT * FROM finance_recognition_runs WHERE id=? AND company_id=?";
const READ_CONTRACT_RECOGNITION_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_RECOGNITION_ROW,
    sql: SQL_RD_CONTRACT_RECOGNITION_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_POSTED_RECOGNITION_ROW: &str = "finance_rd_contract_posted_recognition_row";
const SQL_RD_CONTRACT_POSTED_RECOGNITION_ROW: &str = "SELECT * FROM finance_recognition_runs WHERE id=? AND company_id=? AND status='posted'";
const READ_CONTRACT_POSTED_RECOGNITION_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_POSTED_RECOGNITION_ROW,
    sql: SQL_RD_CONTRACT_POSTED_RECOGNITION_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_ZERO_BILL_ROW: &str = "finance_rd_contract_zero_bill_row";
const SQL_RD_CONTRACT_ZERO_BILL_ROW: &str = "SELECT * FROM finance_business_billing_runs WHERE id=? AND company_id=? AND invoice_id IS NULL";
const READ_CONTRACT_ZERO_BILL_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_ZERO_BILL_ROW,
    sql: SQL_RD_CONTRACT_ZERO_BILL_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_PARENT_BILL_ROW: &str = "finance_rd_contract_parent_bill_row";
const SQL_RD_CONTRACT_PARENT_BILL_ROW: &str = "SELECT * FROM finance_business_billing_runs WHERE id=? AND company_id=?";
const READ_CONTRACT_PARENT_BILL_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_PARENT_BILL_ROW,
    sql: SQL_RD_CONTRACT_PARENT_BILL_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_CONTRACTS: &str = "finance_rd_contract_workspace_contracts";
const SQL_RD_CONTRACT_WORKSPACE_CONTRACTS: &str = "SELECT * FROM finance_business_contracts WHERE company_id=? ORDER BY created_at DESC LIMIT 200";
const READ_CONTRACT_WORKSPACE_CONTRACTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_CONTRACTS,
    sql: SQL_RD_CONTRACT_WORKSPACE_CONTRACTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_BILLS: &str = "finance_rd_contract_workspace_bills";
const SQL_RD_CONTRACT_WORKSPACE_BILLS: &str = "SELECT b.*,COALESCE(b.contract_content_json,c.content_json) effective_contract_content_json,COALESCE(i.status,b.no_charge_status) invoice_status,i.invoice_number,i.version current_invoice_version,CASE WHEN EXISTS(SELECT 1 FROM finance_business_billing_runs child WHERE child.parent_run_id=b.id) THEN 0 ELSE 1 END is_current FROM finance_business_billing_runs b JOIN finance_business_contracts c ON c.id=b.contract_id AND c.company_id=b.company_id LEFT JOIN finance_invoices i ON i.id=b.invoice_id WHERE b.company_id=? ORDER BY b.created_at DESC LIMIT 500";
const READ_CONTRACT_WORKSPACE_BILLS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_BILLS,
    sql: SQL_RD_CONTRACT_WORKSPACE_BILLS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_RECOGNITIONS: &str = "finance_rd_contract_workspace_recognitions";
const SQL_RD_CONTRACT_WORKSPACE_RECOGNITIONS: &str = "SELECT * FROM finance_recognition_runs WHERE company_id=? ORDER BY created_at DESC LIMIT 500";
const READ_CONTRACT_WORKSPACE_RECOGNITIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_RECOGNITIONS,
    sql: SQL_RD_CONTRACT_WORKSPACE_RECOGNITIONS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_ACCOUNTS: &str = "finance_rd_contract_workspace_accounts";
const SQL_RD_CONTRACT_WORKSPACE_ACCOUNTS: &str = "SELECT id,chart_id,code,name,category,currency,control_kind FROM finance_accounts WHERE company_id=? AND status='active' ORDER BY code";
const READ_CONTRACT_WORKSPACE_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_ACCOUNTS,
    sql: SQL_RD_CONTRACT_WORKSPACE_ACCOUNTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_CUSTOMERS: &str = "finance_rd_contract_workspace_customers";
const SQL_RD_CONTRACT_WORKSPACE_CUSTOMERS: &str = "SELECT id,name,currency FROM finance_parties WHERE company_id=? AND kind='customer' AND status='active' AND person_id IS NULL ORDER BY name";
const READ_CONTRACT_WORKSPACE_CUSTOMERS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_CUSTOMERS,
    sql: SQL_RD_CONTRACT_WORKSPACE_CUSTOMERS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_CHARTS: &str = "finance_rd_contract_workspace_charts";
const SQL_RD_CONTRACT_WORKSPACE_CHARTS: &str = "SELECT c.id,c.name,c.base_currency FROM finance_charts c WHERE c.company_id=? AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=c.company_id AND r.secondary_chart_id=c.id AND r.status='approved') ORDER BY c.name";
const READ_CONTRACT_WORKSPACE_CHARTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_CHARTS,
    sql: SQL_RD_CONTRACT_WORKSPACE_CHARTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_PERIODS: &str = "finance_rd_contract_workspace_periods";
const SQL_RD_CONTRACT_WORKSPACE_PERIODS: &str = "SELECT id,name,start_date,end_date FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date DESC";
const READ_CONTRACT_WORKSPACE_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_PERIODS,
    sql: SQL_RD_CONTRACT_WORKSPACE_PERIODS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONTRACT_WORKSPACE_CORRECTIONS: &str = "finance_rd_contract_workspace_corrections";
const SQL_RD_CONTRACT_WORKSPACE_CORRECTIONS: &str = "SELECT * FROM finance_billing_corrections WHERE company_id=? ORDER BY created_at DESC LIMIT 500";
const READ_CONTRACT_WORKSPACE_CORRECTIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONTRACT_WORKSPACE_CORRECTIONS,
    sql: SQL_RD_CONTRACT_WORKSPACE_CORRECTIONS,
    bind_count: 1,
    scope: "holding",
};

/// Native successors of the static `finance-invoice-read` point/list reads.
/// Owner-write helpers, assertion guards and dynamic field-invoice projections
/// stay in the caller's transaction; these plans are byte-identical reads.
pub const RD_INVOICE_REPORT_CHARTS: &str = "finance_rd_invoice_report_charts";
const SQL_RD_INVOICE_REPORT_CHARTS: &str = "SELECT id FROM finance_charts WHERE company_id=?";
const READ_INVOICE_REPORT_CHARTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_REPORT_CHARTS,
    sql: SQL_RD_INVOICE_REPORT_CHARTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INVOICE_ACCOUNTS: &str = "finance_rd_invoice_accounts";
const SQL_RD_INVOICE_ACCOUNTS: &str = "SELECT * FROM finance_accounts WHERE company_id=? AND chart_id=? ORDER BY code";
const READ_INVOICE_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_ACCOUNTS,
    sql: SQL_RD_INVOICE_ACCOUNTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE_LINE_HISTORY: &str = "finance_rd_invoice_line_history";
const SQL_RD_INVOICE_LINE_HISTORY: &str = "SELECT source_version,origin_kind,COUNT(*) line_count,SUM(subtotal_minor) subtotal_minor,SUM(tax_minor) tax_minor,MIN(created_at) created_at FROM finance_invoice_line_versions WHERE invoice_id=? AND company_id=? GROUP BY source_version,origin_kind ORDER BY source_version";
const READ_INVOICE_LINE_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_LINE_HISTORY,
    sql: SQL_RD_INVOICE_LINE_HISTORY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE_THAI_DOCUMENTS: &str = "finance_rd_invoice_thai_documents";
const SQL_RD_INVOICE_THAI_DOCUMENTS: &str = "SELECT id,document_number,document_kind,edition,issue_date FROM finance_issued_thai_documents WHERE invoice_id=? AND company_id=? ORDER BY edition";
const READ_INVOICE_THAI_DOCUMENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_THAI_DOCUMENTS,
    sql: SQL_RD_INVOICE_THAI_DOCUMENTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE_PAYMENT_REVERSAL: &str = "finance_rd_invoice_payment_reversal";
const SQL_RD_INVOICE_PAYMENT_REVERSAL: &str = "SELECT * FROM finance_payment_reversals WHERE payment_id=?";
const READ_INVOICE_PAYMENT_REVERSAL: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_PAYMENT_REVERSAL,
    sql: SQL_RD_INVOICE_PAYMENT_REVERSAL,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INVOICE_OPEN_PERIODS: &str = "finance_rd_invoice_open_periods";
const SQL_RD_INVOICE_OPEN_PERIODS: &str = "SELECT * FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date DESC";
const READ_INVOICE_OPEN_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_OPEN_PERIODS,
    sql: SQL_RD_INVOICE_OPEN_PERIODS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_SUPPLIER_BATCH_IMAGE: &str = "finance_rd_supplier_batch_image";
const SQL_RD_SUPPLIER_BATCH_IMAGE: &str = "SELECT jsonb_build_object('batch',to_jsonb(b)-'version'-'updated_at','instructions',(SELECT jsonb_agg(to_jsonb(i)-'version'-'updated_at' ORDER BY i.id) FROM finance_supplier_instructions i WHERE i.batch_id=b.id))::text image FROM finance_supplier_batches b WHERE b.id=? AND b.company_id=?";
const READ_SUPPLIER_BATCH_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_BATCH_IMAGE,
    sql: SQL_RD_SUPPLIER_BATCH_IMAGE,
    bind_count: 2,
    scope: "holding",
};

pub const FINANCE_RD_INVOICE_ACCOUNTS_IDS: &str = "finance_rd_invoice_accounts_ids";
const SQL_FINANCE_RD_INVOICE_ACCOUNTS_IDS: &str = "SELECT id,chart_id FROM finance_accounts WHERE company_id=? AND status='active' AND currency=? AND id = ANY(string_to_array(?::text,','))";
const READ_FINANCE_RD_INVOICE_ACCOUNTS_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_ACCOUNTS_IDS, sql: SQL_FINANCE_RD_INVOICE_ACCOUNTS_IDS, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_INVOICES_IDS: &str = "finance_rd_invoices_ids";
const SQL_FINANCE_RD_INVOICES_IDS: &str = "SELECT * FROM finance_invoices WHERE company_id=? AND id = ANY(string_to_array(?::text,','))";
const READ_FINANCE_RD_INVOICES_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICES_IDS, sql: SQL_FINANCE_RD_INVOICES_IDS, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS: &str = "finance_rd_confirmation_accounts_ids";
const SQL_FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS: &str = "SELECT id,chart_id,currency FROM finance_accounts WHERE company_id=? AND status='active' AND id = ANY(string_to_array(?::text,','))";
const READ_FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS, sql: SQL_FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_EXPORTED_PAYMENTS_IDS: &str = "finance_rd_exported_payments_ids";
const SQL_FINANCE_RD_EXPORTED_PAYMENTS_IDS: &str = "SELECT id,payment_number,payment_date,currency,outstanding_minor,withheld_minor,bank_account FROM finance_payments WHERE company_id=? AND status='released' AND id = ANY(string_to_array(?::text,',')) ORDER BY payment_number";
const READ_FINANCE_RD_EXPORTED_PAYMENTS_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXPORTED_PAYMENTS_IDS, sql: SQL_FINANCE_RD_EXPORTED_PAYMENTS_IDS, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO: &str = "finance_rd_sales_default_accounts_two";
const SQL_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO: &str = "SELECT a.*,c.status chart_status FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.chart_id=? AND a.currency=? AND a.id IN (?,?) FOR SHARE OF a,c";
const READ_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO, sql: SQL_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO, bind_count: 4, scope: "holding" };
pub const FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE: &str = "finance_rd_sales_default_accounts_three";
const SQL_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE: &str = "SELECT a.*,c.status chart_status FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.chart_id=? AND a.currency=? AND a.id IN (?,?,?) FOR SHARE OF a,c";
const READ_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE, sql: SQL_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE, bind_count: 5, scope: "holding" };
pub const FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES: &str = "finance_rd_pms_day_missing_direct_invoices";
const SQL_FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES: &str = "SELECT count(*) n FROM pos_sales s WHERE s.company_id=? AND s.branch_id=? AND s.business_date=? AND s.state='completed'\n      AND s.register_id IN (SELECT id FROM pos_registers WHERE property_id=?) AND s.invoice_id IS NOT NULL AND (NOT EXISTS(SELECT 1 FROM finance_invoices i WHERE i.id=s.invoice_id AND i.company_id=s.company_id AND i.source_type='pos' AND i.source_id=s.id AND i.total_minor=s.total_minor AND i.tax_minor=s.tax_minor AND i.currency=s.currency AND i.status='paid')\n        OR NOT EXISTS(SELECT 1 FROM pos_postings pp WHERE pp.company_id=s.company_id AND pp.source_key='sale:'||s.id))";
const READ_FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES, sql: SQL_FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES, bind_count: 4, scope: "holding" };
pub const FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS: &str = "finance_rd_pms_day_unmatched_transfers";
const SQL_FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS: &str = "SELECT count(*) n FROM pos_payments p JOIN pos_sales s ON s.id=p.sale_id\n    WHERE s.company_id=? AND s.branch_id=? AND s.business_date=? AND p.method='transfer' AND p.state='succeeded'\n      AND s.register_id IN (SELECT id FROM pos_registers WHERE property_id=?) AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t WHERE t.company_id=s.company_id AND t.matched_type='payment'\n        AND t.matched_id=p.finance_payment_id AND t.match_status='matched' AND t.external_id=p.reference\n        AND t.amount_minor=p.amount_minor AND t.currency=s.currency)";
const READ_FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS, sql: SQL_FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS, bind_count: 4, scope: "holding" };
pub const FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS: &str = "finance_rd_pms_day_unmatched_hotel_transfers";
const SQL_FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS: &str = "SELECT count(*) n FROM pms_transfer_requests r WHERE r.company_id=? AND r.property_id=? AND r.business_date=? AND r.state='verified'\n    AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements b ON b.id=t.statement_id\n      WHERE t.id=r.bank_transaction_id AND t.company_id=r.company_id AND t.match_status='matched' AND t.matched_type='payment'\n        AND t.matched_id=r.finance_payment_id AND t.external_id=r.reference AND t.amount_minor=r.amount_minor AND t.currency=r.currency\n        AND b.bank_account=(SELECT p.config_json::jsonb->'accounts'->>'bank' FROM pms_properties p WHERE p.id=r.property_id))";
const READ_FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS, sql: SQL_FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_PMS_DAY_STOCK_LEDGER: &str = "finance_rd_pms_day_stock_ledger";
const SQL_FINANCE_RD_PMS_DAY_STOCK_LEDGER: &str = "SELECT COALESCE(SUM(l.debit_minor-l.credit_minor),0) n FROM finance_journal_lines l\n    JOIN finance_journals j ON j.id=l.journal_id\n    WHERE j.company_id=? AND j.entry_date=? AND j.source_type='pos' AND j.status='posted'\n      AND l.dimension_json::jsonb->>'branchId'=?\n      AND l.account_id IN (SELECT DISTINCT s.accounts_json::jsonb->>'inventory' FROM pos_sales s WHERE s.company_id=j.company_id AND s.branch_id=?) AND EXISTS(SELECT 1 FROM pos_registers r WHERE r.property_id=? AND (EXISTS(SELECT 1 FROM pos_sales s WHERE s.register_id=r.id AND s.company_id=j.company_id AND (s.id=j.source_id OR EXISTS(SELECT 1 FROM pos_lines li WHERE li.sale_id=s.id AND li.fulfillment_id=j.source_id) OR EXISTS(SELECT 1 FROM pos_refunds rf WHERE rf.sale_id=s.id AND rf.id=j.source_id))) OR EXISTS(SELECT 1 FROM pos_shifts sh WHERE sh.register_id=r.id AND sh.id=j.source_id AND sh.company_id=j.company_id)))";
const READ_FINANCE_RD_PMS_DAY_STOCK_LEDGER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_DAY_STOCK_LEDGER, sql: SQL_FINANCE_RD_PMS_DAY_STOCK_LEDGER, bind_count: 5, scope: "holding" };
pub const FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED: &str = "finance_rd_document_initial_stock_marked";
const SQL_FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED: &str = "SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND (EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=d.company_id WHERE b.secondary_journal_id=d.id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_initialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) source ON source.id=root.id AND source.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT book.primary_journal_id,d.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=d.id AND book.company_id=d.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_manufacturingInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT book.primary_journal_id,d.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=d.id AND book.company_id=d.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_posInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT book.primary_journal_id,d.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=d.id AND book.company_id=d.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_serviceInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id))";
const READ_FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED, sql: SQL_FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD: &str = "finance_rd_document_service_stock_guard";
const SQL_FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD: &str = "SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT book.primary_journal_id,d.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=d.id AND book.company_id=d.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount' source_proof\n FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id\n JOIN inventory_count_lines line ON line.count_id=c.id\n JOIN (SELECT receipt.command_id,receipt.record_id company_id,receipt.request_hash,receipt.result_json::jsonb->'_servicePartsPostingSetup' source_proof,receipt.result_json::jsonb->'_servicePartsPostingSetup'->'mapping' mapping\n FROM command_receipts receipt WHERE to_regclass('commerce_service_parts_posting_sources') IS NOT NULL\n AND receipt.operation IN ('commerce.service-parts-posting-setup.initialize','commerce.service-parts-posting-setup.confirm-existing')\n AND receipt.authority_json::jsonb->>'companyId'=receipt.record_id AND receipt.result_json::jsonb->>'id'=receipt.record_id AND receipt.result_json::jsonb->>'version'='1'\n AND receipt.result_json::jsonb->>'status'=CASE receipt.operation WHEN 'commerce.service-parts-posting-setup.initialize' THEN 'configured' ELSE 'confirmed-existing' END\n AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'kind'='service-parts-posting-setup' AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'companyId'=receipt.record_id AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'commandId'=receipt.command_id AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->'mapping'->>'company_id'=receipt.record_id) goods ON goods.command_id=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'serviceSetupCommandId' AND goods.company_id=c.company_id AND goods.request_hash=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'serviceSetupRequestHash'\n AND goods.mapping->>'chart_id'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'chartId' AND goods.mapping->>'inventory_account_id'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'inventoryAccountId' AND goods.mapping->>'currency'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'currency' \n WHERE to_regclass('inventory_service_initial_physical_sources') IS NOT NULL AND NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_posInitialPhysicalStockCount') AND jsonb_exists(receipt.result_json::jsonb,'_serviceInitialPhysicalStockCount') AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'kind'='service-initial-physical-stock-count'\n AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'companyId'=c.company_id\n AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id\n AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'\n AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL\n AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0\n WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)\n AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2\n AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)\n AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)\n AND EXISTS(SELECT 1 FROM (WITH terminals AS(\n SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,\n event.reviewed_version+1 terminal_version,command.command_id\n FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id\n JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id\n AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id\n AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text\n WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END\n UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id\n FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id\n JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id\n AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id\n AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text\n WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END\n ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(\n WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION\n SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,\n source.expected_target_version previous_version,source.expected_target_version+1 next_version,\n command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image\n FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'\n JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id\n AND command.authority_json::jsonb->>'companyId'=source.company_id\n WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND\n ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'\n AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)\n OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'\n AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version\n AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id\n AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')\n WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND TRUE AND TRUE AND TRUE";
const READ_FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD, sql: SQL_FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_DOCUMENT_POS_STOCK_GUARD: &str = "finance_rd_document_pos_stock_guard";
const SQL_FINANCE_RD_DOCUMENT_POS_STOCK_GUARD: &str = "SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT book.primary_journal_id,d.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=d.id AND book.company_id=d.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_posInitialPhysicalStockCount' source_proof\n FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id\n JOIN inventory_count_lines line ON line.count_id=c.id\n JOIN command_receipts goods ON goods.command_id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posSetupCommandId' AND goods.record_id=c.company_id AND goods.operation='commerce.pos-posting-setup.initialize' AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'status'='configured' AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posSetupRequestHash'\n JOIN pos_receipts bootstrap ON bootstrap.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapReceiptId' AND bootstrap.company_id=c.company_id AND bootstrap.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapRequestHash'\n JOIN pos_audit bootstrap_audit ON bootstrap_audit.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapAuditId' AND bootstrap_audit.company_id=c.company_id AND bootstrap_audit.record_id=c.company_id AND bootstrap_audit.operation='settings.bootstrap' AND bootstrap_audit.branch_id IS NULL AND bootstrap_audit.details_json::jsonb->'result'=bootstrap.result_json::jsonb AND bootstrap.result_json::jsonb->>'id'=c.company_id AND bootstrap.result_json::jsonb->>'warehouseId'=c.warehouse_id\n JOIN pos_receipts approval ON approval.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalReceiptId' AND approval.company_id=c.company_id AND approval.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalRequestHash'\n JOIN pos_audit approval_audit ON approval_audit.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalAuditId' AND approval_audit.company_id=c.company_id AND approval_audit.record_id=c.company_id AND approval_audit.operation='accounting.approve' AND approval_audit.branch_id IS NULL AND approval_audit.actor_id<>bootstrap_audit.actor_id AND approval_audit.details_json::jsonb->'result'=approval.result_json::jsonb AND approval.result_json::jsonb->>'id'=c.company_id AND approval.result_json::jsonb->>'state'='approved'\n WHERE to_regclass('inventory_pos_initial_physical_sources') IS NOT NULL AND jsonb_exists(receipt.result_json::jsonb,'_posInitialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount')\n AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'kind'='pos-initial-physical-stock-count' AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'companyId'=c.company_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id\n AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1' AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0\n WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)\n AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2\n AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)\n AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)\n AND EXISTS(SELECT 1 FROM (WITH terminals AS(\n SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,\n event.reviewed_version+1 terminal_version,command.command_id\n FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id\n JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id\n AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id\n AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text\n WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END\n UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id\n FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id\n JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id\n AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id\n AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text\n WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END\n ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(\n WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION\n SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,\n source.expected_target_version previous_version,source.expected_target_version+1 next_version,\n command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image\n FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'\n JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id\n AND command.authority_json::jsonb->>'companyId'=source.company_id\n WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND\n ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'\n AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)\n OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'\n AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version\n AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id\n AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')\n WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND TRUE AND TRUE AND TRUE";
const READ_FINANCE_RD_DOCUMENT_POS_STOCK_GUARD: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOCUMENT_POS_STOCK_GUARD, sql: SQL_FINANCE_RD_DOCUMENT_POS_STOCK_GUARD, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD: &str = "finance_rd_document_manufacturing_stock_guard";
const SQL_FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD: &str = "SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT book.primary_journal_id,d.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=d.id AND book.company_id=d.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount' source_proof\n FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id\n JOIN inventory_count_lines line ON line.count_id=c.id\n JOIN (SELECT r.* FROM command_receipts r WHERE\n (r.operation='commerce.manufacturing-posting-setup.initialize' AND r.result_json::jsonb->>'id'=r.record_id AND r.result_json::jsonb->>'status'='configured' AND r.result_json::jsonb->>'version'='1' AND r.authority_json::jsonb->>'companyId'=r.record_id)\n OR (r.operation='commerce.manufacturing-posting-setup.confirm-existing' AND jsonb_exists(r.result_json::jsonb,'_manufacturingExistingPostingSetup')\n AND r.authority_json::jsonb->>'companyId'=r.record_id AND r.result_json::jsonb->>'id'=r.record_id AND r.result_json::jsonb->>'status'='confirmed-existing' AND r.result_json::jsonb->>'version'='1'\n AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'kind'='manufacturing-existing-posting-setup'\n AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'companyId'=r.record_id\n AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'confirmationCommandId'=r.command_id\n AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'company_id'=r.record_id)) goods ON goods.command_id=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'manufacturingSetupCommandId' AND goods.record_id=c.company_id AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'manufacturingSetupRequestHash'\n AND (goods.operation='commerce.manufacturing-posting-setup.initialize' OR goods.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'chart_id'=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'chartId' AND goods.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'inventory_account_id'=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'inventoryAccountId')\n WHERE NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount') AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'kind'='manufacturing-initial-physical-stock-count'\n AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'companyId'=c.company_id\n AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id\n AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'\n AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL\n AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0\n WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)\n AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2\n AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)\n AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)\n AND EXISTS(SELECT 1 FROM (WITH terminals AS(\n SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,\n event.reviewed_version+1 terminal_version,command.command_id\n FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id\n JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id\n AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id\n AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text\n WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END\n UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id\n FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id\n JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id\n AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id\n AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text\n WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END\n ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(\n WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION\n SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,\n source.expected_target_version previous_version,source.expected_target_version+1 next_version,\n command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image\n FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'\n JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id\n AND command.authority_json::jsonb->>'companyId'=source.company_id\n WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND\n ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'\n AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)\n OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'\n AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version\n AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id\n AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')\n WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND TRUE AND TRUE AND TRUE";
const READ_FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD, sql: SQL_FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD: &str = "finance_rd_document_sales_stock_guard";
const SQL_FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD: &str = "SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND EXISTS(SELECT 1 FROM (SELECT journal.id,journal.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=journal.company_id WHERE b.secondary_journal_id=journal.id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_initialPhysicalStockCount' source_proof\n FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id\n JOIN inventory_count_lines line ON line.count_id=c.id\n JOIN command_receipts goods ON goods.command_id=receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'goodsSetupCommandId' AND goods.operation='commerce.sales-goods-posting-setup.initialize' AND goods.record_id=c.company_id AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'status'='configured' AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'goodsSetupRequestHash'\n WHERE jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'kind'='initial-physical-stock-count'\n AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'companyId'=c.company_id\n AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'countCommandId'=receipt.command_id\n AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'\n AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL\n AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0) source ON source.id=root.id AND source.company_id=root.company_id) AND TRUE AND TRUE AND TRUE";
const READ_FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD, sql: SQL_FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD, bind_count: 2, scope: "holding" };
pub const RD_SALES_GOODS_POSTING_HISTORY: &str = "finance_rd_sales_goods_posting_history";
const SQL_RD_SALES_GOODS_POSTING_HISTORY: &str = "WITH scope AS(SELECT ?::text company_id),fulfillments AS MATERIALIZED(SELECT actual.* FROM (SELECT f.id,f.invoice_id,o.company_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE o.kind='sales') actual WHERE actual.company_id=(SELECT company_id FROM scope)),invoices AS MATERIALIZED(SELECT invoice.* FROM finance_invoices invoice WHERE invoice.company_id=(SELECT company_id FROM scope) AND (EXISTS(SELECT 1 FROM fulfillments f WHERE f.invoice_id=invoice.id) OR invoice.source_type='commerce_fulfillment' AND EXISTS(SELECT 1 FROM fulfillments f WHERE f.id=invoice.source_id))),payments AS MATERIALIZED(SELECT p.* FROM finance_payments p WHERE p.company_id=(SELECT company_id FROM scope) AND EXISTS(SELECT 1 FROM finance_allocations a JOIN invoices i ON i.id=a.invoice_id WHERE a.payment_id=p.id AND a.company_id=p.company_id)),reversals AS MATERIALIZED(SELECT r.* FROM finance_payment_reversals r JOIN payments p ON p.id=r.payment_id),primary_journals AS MATERIALIZED(SELECT journal_id id FROM invoices WHERE journal_id IS NOT NULL UNION SELECT journal_id FROM payments WHERE journal_id IS NOT NULL UNION SELECT fx_journal_id FROM payments WHERE fx_journal_id IS NOT NULL UNION SELECT reversal_journal_id FROM reversals UNION SELECT fx_reversal_journal_id FROM reversals WHERE fx_reversal_journal_id IS NOT NULL),journals AS MATERIALIZED(SELECT id FROM primary_journals UNION SELECT b.secondary_journal_id FROM finance_book_postings b JOIN primary_journals p ON p.id=b.primary_journal_id WHERE b.company_id=(SELECT company_id FROM scope))\n SELECT 'invoice:'||i.id kind,to_jsonb(i)::text source FROM invoices i\n UNION ALL SELECT 'invoice-line:'||l.id,to_jsonb(l)::text FROM finance_invoice_line_versions l JOIN invoices i ON i.id=l.invoice_id AND i.company_id=l.company_id\n UNION ALL SELECT 'allocation:'||a.id,to_jsonb(a)::text FROM finance_allocations a JOIN invoices i ON i.id=a.invoice_id AND i.company_id=a.company_id\n UNION ALL SELECT 'payment:'||p.id,to_jsonb(p)::text FROM payments p\n UNION ALL SELECT 'reversal:'||r.id,to_jsonb(r)::text FROM reversals r\n UNION ALL SELECT 'receipt:'||r.id,to_jsonb(r)::text FROM finance_customer_receipts r JOIN payments p ON p.id=r.payment_id AND p.company_id=r.company_id\n UNION ALL SELECT 'journal:'||j.id,to_jsonb(j)::text FROM finance_journals j JOIN journals actual ON actual.id=j.id WHERE j.company_id=(SELECT company_id FROM scope)\n UNION ALL SELECT 'capture:'||c.id,to_jsonb(c)::text FROM finance_financial_events c JOIN journals actual ON actual.id=c.journal_id WHERE c.company_id=(SELECT company_id FROM scope)\n UNION ALL SELECT 'book:'||b.secondary_journal_id,to_jsonb(b)::text FROM finance_book_postings b JOIN primary_journals p ON p.id=b.primary_journal_id WHERE b.company_id=(SELECT company_id FROM scope)\n UNION ALL SELECT 'line:'||l.id,to_jsonb(l)::text FROM finance_journal_lines l JOIN journals actual ON actual.id=l.journal_id\n UNION ALL SELECT 'money:'||m.source_type||':'||m.source_id||':'||m.amount_kind,to_jsonb(m)::text FROM money_transaction_snapshots m WHERE m.company_id=(SELECT company_id FROM scope) AND (m.source_id IN(SELECT id FROM invoices) OR m.source_id IN(SELECT id FROM payments) OR m.source_id IN(SELECT id FROM journals))\n UNION ALL SELECT 'integrity',jsonb_build_object(\n 'fulfillmentInvoice',EXISTS(SELECT 1 FROM fulfillments f WHERE f.invoice_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM finance_invoices i WHERE i.id=f.invoice_id AND i.company_id=f.company_id AND i.kind='receivable')),\n 'invoiceLink',EXISTS(SELECT 1 FROM invoices i JOIN fulfillments f ON i.source_type='commerce_fulfillment' AND i.source_id=f.id WHERE f.invoice_id IS DISTINCT FROM i.id),\n 'invoiceJournal',EXISTS(SELECT 1 FROM invoices i WHERE i.journal_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=i.journal_id AND j.company_id=i.company_id)),\n 'invoiceLine',EXISTS(SELECT 1 FROM finance_invoice_line_versions l JOIN invoices i ON i.id=l.invoice_id WHERE l.company_id<>i.company_id),\n 'allocation',EXISTS(SELECT 1 FROM finance_allocations a JOIN invoices i ON i.id=a.invoice_id LEFT JOIN finance_payments p ON p.id=a.payment_id WHERE a.company_id<>i.company_id OR p.company_id IS DISTINCT FROM i.company_id),\n 'paymentJournal',EXISTS(SELECT 1 FROM payments p WHERE p.journal_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=p.journal_id AND j.company_id=p.company_id) OR p.fx_journal_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=p.fx_journal_id AND j.company_id=p.company_id)),\n 'reversalJournal',EXISTS(SELECT 1 FROM reversals r JOIN payments p ON p.id=r.payment_id WHERE NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=r.reversal_journal_id AND j.company_id=p.company_id) OR r.fx_reversal_journal_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=r.fx_reversal_journal_id AND j.company_id=p.company_id)),\n 'book',EXISTS(SELECT 1 FROM finance_book_postings b JOIN primary_journals p ON p.id=b.primary_journal_id WHERE b.company_id<>(SELECT company_id FROM scope) OR NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=b.secondary_journal_id AND j.company_id=b.company_id)),\n 'capture',EXISTS(SELECT 1 FROM finance_financial_events c JOIN journals actual ON actual.id=c.journal_id WHERE c.company_id<>(SELECT company_id FROM scope)))::text\n ORDER BY kind,source";
const READ_SALES_GOODS_POSTING_HISTORY: NativeReadStatement = NativeReadStatement { kind: RD_SALES_GOODS_POSTING_HISTORY, sql: SQL_RD_SALES_GOODS_POSTING_HISTORY, bind_count: 1, scope: "holding" };

pub const RD_SALES_GOODS_SETTINGS_IMAGE: &str = "finance_rd_sales_goods_settings_image";
const SQL_RD_SALES_GOODS_SETTINGS_IMAGE: &str = "SELECT 'settings' kind,to_jsonb(s)::text source FROM company_money_settings s WHERE s.company_id=? UNION ALL SELECT 'scale:'||s.currency,to_jsonb(s)::text FROM company_currency_scales s WHERE s.company_id=? UNION ALL SELECT 'rate:'||r.id,to_jsonb(r)::text FROM company_fx_rates r WHERE r.company_id=? ORDER BY kind";
const READ_SALES_GOODS_SETTINGS_IMAGE: NativeReadStatement = NativeReadStatement { kind: RD_SALES_GOODS_SETTINGS_IMAGE, sql: SQL_RD_SALES_GOODS_SETTINGS_IMAGE, bind_count: 3, scope: "holding" };

pub const RD_WORKSPACE_WORKBENCH_COUNTERS: &str = "finance_rd_workspace_workbench_counters";
const SQL_RD_WORKSPACE_WORKBENCH_COUNTERS: &str = "SELECT\n      (SELECT count(*) FROM finance_invoices WHERE company_id=? AND status='draft') draft_invoices,\n      (SELECT count(*) FROM finance_invoices WHERE company_id=? AND kind='receivable' AND status IN ('posted','partially_paid') AND outstanding_minor>0 AND due_date<?) overdue_receivables,\n      (SELECT COALESCE(sum(outstanding_minor),0) FROM finance_invoices WHERE company_id=? AND kind='receivable' AND status IN ('posted','partially_paid') AND outstanding_minor>0 AND due_date<?) overdue_receivable_minor,\n      (SELECT count(*) FROM finance_invoices WHERE company_id=? AND kind='payable' AND status IN ('posted','partially_paid') AND outstanding_minor>0 AND due_date<=?) due_payables,\n      (SELECT COALESCE(sum(outstanding_minor),0) FROM finance_invoices WHERE company_id=? AND kind='payable' AND status IN ('posted','partially_paid') AND outstanding_minor>0 AND due_date<=?) due_payable_minor,\n      (SELECT count(*) FROM finance_journals WHERE company_id=? AND status IN ('draft','in_review')) draft_journals,\n      ((SELECT count(*) FROM finance_payments WHERE company_id=? AND status NOT IN ('settled','voided') AND outstanding_minor>0)\n        + (SELECT count(*) FROM finance_supplier_batches b WHERE b.company_id=? AND b.status IN ('draft','approved','exported') AND (b.status IN ('draft','approved') OR EXISTS (SELECT 1 FROM finance_supplier_instructions i WHERE i.batch_id=b.id AND i.status IN ('exported','unknown','failed'))))\n        + (SELECT count(*) FROM finance_refund_obligations WHERE company_id=? AND status IN ('pending','approved') AND outstanding_minor>0)\n        + (SELECT count(*) FROM hr_payment_batches b WHERE b.company_id=? AND b.status IN ('draft','approved','exported','partially_settled'))) pending_payments,\n      (SELECT count(*) FROM finance_bank_transactions WHERE company_id=? AND match_status<>'matched') unmatched_bank,\n      (SELECT count(*) FROM expense_ai_proposals WHERE company_id=? AND state='ready') ready_ai_proposals,\n      (SELECT count(*) FROM finance_periods WHERE company_id=? AND state='closing') closing_periods,\n      (SELECT count(*) FROM finance_periods WHERE company_id=? AND state='open' AND end_date<?) expired_open_periods";
const READ_WORKSPACE_WORKBENCH_COUNTERS: NativeReadStatement = NativeReadStatement { kind: RD_WORKSPACE_WORKBENCH_COUNTERS, sql: SQL_RD_WORKSPACE_WORKBENCH_COUNTERS, bind_count: 19, scope: "holding" };

pub const RD_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY: &str = "finance_rd_customer_receipt_by_payment_company";
const SQL_RD_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY: &str = "SELECT id FROM finance_customer_receipts WHERE payment_id=? AND company_id=?";
const READ_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY: NativeReadStatement = NativeReadStatement { kind: RD_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY, sql: SQL_RD_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY, bind_count: 2, scope: "holding" };
pub const RD_CUSTOMER_RECEIPT_BY_PAYMENT: &str = "finance_rd_customer_receipt_by_payment";
const SQL_RD_CUSTOMER_RECEIPT_BY_PAYMENT: &str = "SELECT id FROM finance_customer_receipts WHERE payment_id=?";
const READ_CUSTOMER_RECEIPT_BY_PAYMENT: NativeReadStatement = NativeReadStatement { kind: RD_CUSTOMER_RECEIPT_BY_PAYMENT, sql: SQL_RD_CUSTOMER_RECEIPT_BY_PAYMENT, bind_count: 1, scope: "holding" };
pub const RD_SALES_DOCUMENT_NUMBER_RC: &str = "finance_rd_sales_document_number_rc";
const SQL_RD_SALES_DOCUMENT_NUMBER_RC: &str = "SELECT erpx_sales_document_number(?,'RC',?) number";
const READ_SALES_DOCUMENT_NUMBER_RC: NativeReadStatement = NativeReadStatement { kind: RD_SALES_DOCUMENT_NUMBER_RC, sql: SQL_RD_SALES_DOCUMENT_NUMBER_RC, bind_count: 2, scope: "holding" };

pub const RD_WITHHOLDING_MONTHLY_ROWS: &str = "finance_rd_withholding_monthly_rows";
const SQL_RD_WITHHOLDING_MONTHLY_ROWS: &str = "SELECT a.id,a.version,a.payment_id,a.payment_date,a.tax_minor,a.income_minor,a.source_fingerprint,a.source_snapshot_json,p.version payment_version,p.journal_id,j.entry_date confirmed_date,\n  (SELECT d.id FROM finance_issued_thai_documents d WHERE d.assessment_id=a.id AND NOT EXISTS(SELECT 1 FROM finance_thai_document_events e WHERE e.document_id=d.id AND e.action IN ('cancelled','superseded')) ORDER BY d.edition DESC LIMIT 1) document_id,\n  EXISTS(EXISTS(SELECT 1 FROM finance_withholding_remittance_items i JOIN finance_withholding_remittances r ON r.id=i.remittance_id WHERE i.assessment_id=a.id AND r.status='confirmed')) already_remitted\n  FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id AND p.company_id=a.company_id JOIN finance_journals j ON j.id=p.journal_id\n  WHERE a.company_id=? AND substring(j.entry_date,1,7)=? AND a.form_kind=? AND a.status='consumed' AND p.status='settled' AND a.tax_minor>0 AND j.status='posted' ORDER BY j.entry_date,a.id";
const READ_WITHHOLDING_MONTHLY_ROWS: NativeReadStatement = NativeReadStatement { kind: RD_WITHHOLDING_MONTHLY_ROWS, sql: SQL_RD_WITHHOLDING_MONTHLY_ROWS, bind_count: 3, scope: "holding" };

pub const RD_INITIAL_STOCK_COUNT_IMAGE: &str = "finance_rd_initial_stock_count_image";
const SQL_RD_INITIAL_STOCK_COUNT_IMAGE: &str = "SELECT jsonb_build_object('chart',to_jsonb(c),'inventory',to_jsonb(i),'variance',to_jsonb(a),'periods',COALESCE((SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM finance_periods p WHERE p.company_id=c.company_id AND p.state='open' AND p.start_date<=? AND p.end_date>=?),'[]'::jsonb))::text image FROM finance_charts c JOIN finance_accounts i ON i.id=? AND i.company_id=c.company_id AND i.chart_id=c.id AND i.currency=c.base_currency AND i.category='asset' AND i.control_kind='none' AND i.status='active' JOIN finance_accounts a ON a.id=? AND a.company_id=c.company_id AND a.chart_id=c.id AND a.currency=c.base_currency AND a.category='expense' AND a.code='5400' AND a.status='active' WHERE c.id=? AND c.company_id=? AND c.status='active'";
const READ_INITIAL_STOCK_COUNT_IMAGE: NativeReadStatement = NativeReadStatement { kind: RD_INITIAL_STOCK_COUNT_IMAGE, sql: SQL_RD_INITIAL_STOCK_COUNT_IMAGE, bind_count: 6, scope: "holding" };

pub const RD_DUE_SOURCE_BILLING: &str = "finance_rd_due_source_billing";
const SQL_RD_DUE_SOURCE_BILLING: &str = "SELECT * FROM finance_business_contracts WHERE id=? AND company_id=?";
const READ_DUE_SOURCE_BILLING: NativeReadStatement = NativeReadStatement { kind: RD_DUE_SOURCE_BILLING, sql: SQL_RD_DUE_SOURCE_BILLING, bind_count: 2, scope: "holding" };
pub const RD_DUE_SOURCE_RECOGNITION: &str = "finance_rd_due_source_recognition";
const SQL_RD_DUE_SOURCE_RECOGNITION: &str = "SELECT * FROM finance_business_billing_runs WHERE id=? AND company_id=?";
const READ_DUE_SOURCE_RECOGNITION: NativeReadStatement = NativeReadStatement { kind: RD_DUE_SOURCE_RECOGNITION, sql: SQL_RD_DUE_SOURCE_RECOGNITION, bind_count: 2, scope: "holding" };
pub const RD_DUE_SOURCE_ASSET: &str = "finance_rd_due_source_asset";
const SQL_RD_DUE_SOURCE_ASSET: &str = "SELECT * FROM finance_asset_policy_editions WHERE id=? AND company_id=?";
const READ_DUE_SOURCE_ASSET: NativeReadStatement = NativeReadStatement { kind: RD_DUE_SOURCE_ASSET, sql: SQL_RD_DUE_SOURCE_ASSET, bind_count: 2, scope: "holding" };
pub const RD_DUE_SOURCE_INSTRUMENT: &str = "finance_rd_due_source_instrument";
const SQL_RD_DUE_SOURCE_INSTRUMENT: &str = "SELECT * FROM finance_instrument_editions WHERE id=? AND company_id=?";
const READ_DUE_SOURCE_INSTRUMENT: NativeReadStatement = NativeReadStatement { kind: RD_DUE_SOURCE_INSTRUMENT, sql: SQL_RD_DUE_SOURCE_INSTRUMENT, bind_count: 2, scope: "holding" };

pub const RD_AI_QUOTA: &str = "finance_rd_ai_quota";
const SQL_RD_AI_QUOTA: &str = "SELECT (SELECT count(*) FROM (SELECT company_id,month FROM social_ai_usage UNION ALL SELECT company_id,month FROM expense_ai_usage UNION ALL SELECT company_id,month FROM (SELECT \"id\",\"company_id\",\"actor_id\",\"month\",\"state\",\"lease_until\",\"input_tokens\",\"output_tokens\",\"created_at\" FROM request_ai_usage) request_ai_usage UNION ALL SELECT company_id,month FROM finance_ai_usage UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM ai_workspace_turns UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM (SELECT \"id\",\"report_id\",\"company_id\",\"user_id\",\"assignment_id\",\"scope_key\",\"question\",\"input_json\",\"actor_json\",\"provider_json\",\"state\",\"proposal_json\",\"error\",\"lease_token\",\"lease_until\",\"attempts\",\"created_at\",\"updated_at\" FROM executive_generation_jobs) executive_generation_jobs) calls WHERE company_id=? AND month=?) used,COALESCE((SELECT ai_monthly_limit FROM beta_policy WHERE company_id=?),100) allowance,(SELECT count(*) FROM (SELECT company_id,business_date,month FROM finance_ai_usage UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE (SELECT timezone FROM finance_ai_policies WHERE company_id=expense_ai_proposals.company_id),'YYYY-MM-DD'),to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM expense_ai_proposals WHERE finance_policy_version IS NOT NULL) reservations WHERE company_id=? AND business_date=?) daily,(SELECT count(*) FROM (SELECT company_id,month FROM finance_ai_usage UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM expense_ai_proposals WHERE finance_policy_version IS NOT NULL) reservations WHERE company_id=? AND month=?) monthly";
const READ_AI_QUOTA: NativeReadStatement = NativeReadStatement { kind: RD_AI_QUOTA, sql: SQL_RD_AI_QUOTA, bind_count: 7, scope: "holding" };

pub const RD_WORKSPACE_REFUNDS: &str = "finance_rd_workspace_refunds";
const SQL_RD_WORKSPACE_REFUNDS: &str = "SELECT o.id,o.return_id,o.direction,COALESCE(r.return_date,c.entry_date) due_date,o.currency,o.status,o.outstanding_minor amount_minor\n      FROM finance_refund_obligations o LEFT JOIN commerce_returns r ON r.id=o.return_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id\n      WHERE o.company_id=? AND o.status IN ('pending','approved') AND o.outstanding_minor>0 ORDER BY COALESCE(r.return_date,c.entry_date),o.id";
const READ_WORKSPACE_REFUNDS: NativeReadStatement = NativeReadStatement { kind: RD_WORKSPACE_REFUNDS, sql: SQL_RD_WORKSPACE_REFUNDS, bind_count: 1, scope: "holding" };

pub const RD_WORKSPACE_PENDING_VAT: &str = "finance_rd_workspace_pending_vat";
const SQL_RD_WORKSPACE_PENDING_VAT: &str = "WITH scope AS (\n  SELECT company_id,statutory_chart_id,effective_date,?::text end_date FROM finance_accounting_profiles WHERE company_id=? AND status='approved'\n) SELECT COUNT(*) value FROM (\n  SELECT i.id FROM scope s JOIN finance_invoices i ON i.company_id=s.company_id JOIN finance_journals j ON j.id=i.journal_id\n  WHERE j.chart_id=s.statutory_chart_id AND j.status IN ('posted','reversed') AND j.entry_date BETWEEN s.effective_date AND s.end_date AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=i.company_id AND t.source_type='invoice' AND t.source_id=i.id AND t.status='approved')\n  UNION ALL SELECT r.id FROM scope s JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r ON r.company_id=s.company_id JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=r.credit_journal_id\n  WHERE r.status='posted' AND j.chart_id=s.statutory_chart_id AND j.status='posted' AND j.entry_date BETWEEN s.effective_date AND s.end_date AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='commerce_return' AND t.source_id=r.id AND t.status='approved')\n  UNION ALL SELECT r.id FROM scope s JOIN finance_billing_corrections r ON r.company_id=s.company_id JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=r.credit_journal_id\n  WHERE r.status='posted' AND j.chart_id=s.statutory_chart_id AND j.status='posted' AND j.entry_date BETWEEN s.effective_date AND s.end_date AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='billing_credit' AND t.source_id=r.id AND t.status='approved')\n  UNION ALL SELECT c.id FROM scope s JOIN finance_vat_corrections c ON c.company_id=s.company_id AND c.chart_id=s.statutory_chart_id\n    JOIN finance_tax_entries t ON t.id=c.root_entry_id WHERE c.status='prepared' AND t.accounting_date<=s.end_date\n) pending";
const READ_WORKSPACE_PENDING_VAT: NativeReadStatement = NativeReadStatement { kind: RD_WORKSPACE_PENDING_VAT, sql: SQL_RD_WORKSPACE_PENDING_VAT, bind_count: 2, scope: "holding" };

pub const RD_DUE_DRAFT_KIND: &str = "finance_rd_due_draft_kind";
const SQL_RD_DUE_DRAFT_KIND: &str = "SELECT kind FROM finance_due_drafts WHERE id=? AND company_id=?";
const READ_DUE_DRAFT_KIND: NativeReadStatement = NativeReadStatement { kind: RD_DUE_DRAFT_KIND, sql: SQL_RD_DUE_DRAFT_KIND, bind_count: 2, scope: "holding" };
pub const RD_INVOICE_ASSET_ACCOUNTS: &str = "finance_rd_invoice_asset_accounts";
const SQL_RD_INVOICE_ASSET_ACCOUNTS: &str = "SELECT a.id,a.chart_id,a.code,a.name,a.currency,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.category='asset' AND a.control_kind IN ('none','bank') AND a.status='active' AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved') ORDER BY CASE WHEN a.control_kind='bank' THEN 0 ELSE 1 END,a.code,a.id";
const READ_INVOICE_ASSET_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: RD_INVOICE_ASSET_ACCOUNTS, sql: SQL_RD_INVOICE_ASSET_ACCOUNTS, bind_count: 1, scope: "holding" };

pub const RD_PLAN_EDITION_PARENT: &str = "finance_rd_plan_edition_parent";
const SQL_RD_PLAN_EDITION_PARENT: &str = "SELECT * FROM finance_plan_editions WHERE id=? AND company_id=? AND chart_id=? AND kind=? AND status='approved'";
const READ_PLAN_EDITION_PARENT: NativeReadStatement = NativeReadStatement { kind: RD_PLAN_EDITION_PARENT, sql: SQL_RD_PLAN_EDITION_PARENT, bind_count: 4, scope: "holding" };

pub const RD_ASSET_OPENING_BALANCE: &str = "finance_rd_asset_opening_balance";
const SQL_RD_ASSET_OPENING_BALANCE: &str = "SELECT l.account_id AS \"accountId\",l.dimension_json AS dimensions,SUM(l.base_debit_minor-l.base_credit_minor) AS minor FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<? GROUP BY l.account_id,l.dimension_json HAVING SUM(l.base_debit_minor-l.base_credit_minor)<>0 ORDER BY l.account_id,l.dimension_json";
const READ_ASSET_OPENING_BALANCE: NativeReadStatement = NativeReadStatement { kind: RD_ASSET_OPENING_BALANCE, sql: SQL_RD_ASSET_OPENING_BALANCE, bind_count: 3, scope: "holding" };

pub const RD_AI_PROPOSAL_POINT: &str = "finance_rd_ai_proposal_point";
const SQL_RD_AI_PROPOSAL_POINT: &str = "SELECT * FROM finance_ai_proposals WHERE id=? AND company_id=?";
const READ_AI_PROPOSAL_POINT: NativeReadStatement = NativeReadStatement { kind: RD_AI_PROPOSAL_POINT, sql: SQL_RD_AI_PROPOSAL_POINT, bind_count: 2, scope: "holding" };
pub const RD_AI_PROPOSAL_DRAFT: &str = "finance_rd_ai_proposal_draft";
const SQL_RD_AI_PROPOSAL_DRAFT: &str = "SELECT * FROM finance_ai_proposals WHERE id=? AND company_id=? AND kind='invoice_review' AND source_id=?";
const READ_AI_PROPOSAL_DRAFT: NativeReadStatement = NativeReadStatement { kind: RD_AI_PROPOSAL_DRAFT, sql: SQL_RD_AI_PROPOSAL_DRAFT, bind_count: 3, scope: "holding" };
pub const RD_AI_PROPOSAL_INVOICE: &str = "finance_rd_ai_proposal_invoice";
const SQL_RD_AI_PROPOSAL_INVOICE: &str = "SELECT * FROM finance_ai_proposals WHERE id=? AND company_id=? AND kind='invoice_review'";
const READ_AI_PROPOSAL_INVOICE: NativeReadStatement = NativeReadStatement { kind: RD_AI_PROPOSAL_INVOICE, sql: SQL_RD_AI_PROPOSAL_INVOICE, bind_count: 2, scope: "holding" };

pub const RD_THAI_DOCUMENT_EVENTS: &str = "finance_rd_thai_document_events";
const SQL_RD_THAI_DOCUMENT_EVENTS: &str = "SELECT * FROM finance_thai_document_events WHERE document_id=? AND company_id=? ORDER BY created_at,id";
const READ_THAI_DOCUMENT_EVENTS: NativeReadStatement = NativeReadStatement { kind: RD_THAI_DOCUMENT_EVENTS, sql: SQL_RD_THAI_DOCUMENT_EVENTS, bind_count: 2, scope: "holding" };
pub const RD_THAI_DOCUMENT_CHANGES: &str = "finance_rd_thai_document_changes";
const SQL_RD_THAI_DOCUMENT_CHANGES: &str = "SELECT * FROM finance_thai_document_changes WHERE document_id=? AND company_id=? ORDER BY created_at,id";
const READ_THAI_DOCUMENT_CHANGES: NativeReadStatement = NativeReadStatement { kind: RD_THAI_DOCUMENT_CHANGES, sql: SQL_RD_THAI_DOCUMENT_CHANGES, bind_count: 2, scope: "holding" };
pub const RD_SALES_DOCUMENT_NUMBER_INV: &str = "finance_rd_sales_document_number_inv";
const SQL_RD_SALES_DOCUMENT_NUMBER_INV: &str = "SELECT erpx_sales_document_number(?,'INV',?) number";
const READ_SALES_DOCUMENT_NUMBER_INV: NativeReadStatement = NativeReadStatement { kind: RD_SALES_DOCUMENT_NUMBER_INV, sql: SQL_RD_SALES_DOCUMENT_NUMBER_INV, bind_count: 2, scope: "holding" };

pub const RD_MONEY_INVOICE_SNAPSHOT_EXISTS: &str = "finance_rd_money_invoice_snapshot_exists";
const SQL_RD_MONEY_INVOICE_SNAPSHOT_EXISTS: &str = "SELECT 1 FROM money_transaction_snapshots WHERE company_id=? AND source_type='finance_invoice' AND source_id=? AND amount_kind=?";
const READ_MONEY_INVOICE_SNAPSHOT_EXISTS: NativeReadStatement = NativeReadStatement { kind: RD_MONEY_INVOICE_SNAPSHOT_EXISTS, sql: SQL_RD_MONEY_INVOICE_SNAPSHOT_EXISTS, bind_count: 3, scope: "holding" };
pub const RD_MONEY_PAYMENT_SNAPSHOT_EXISTS: &str = "finance_rd_money_payment_snapshot_exists";
const SQL_RD_MONEY_PAYMENT_SNAPSHOT_EXISTS: &str = "SELECT 1 FROM money_transaction_snapshots WHERE company_id=? AND source_type='finance_payment' AND source_id=? AND amount_kind=?";
const READ_MONEY_PAYMENT_SNAPSHOT_EXISTS: NativeReadStatement = NativeReadStatement { kind: RD_MONEY_PAYMENT_SNAPSHOT_EXISTS, sql: SQL_RD_MONEY_PAYMENT_SNAPSHOT_EXISTS, bind_count: 3, scope: "holding" };
pub const RD_ADJUSTMENT_ACCOUNTS: &str = "finance_rd_adjustment_accounts";
const SQL_RD_ADJUSTMENT_ACCOUNTS: &str = "SELECT id,category FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND currency=? AND id IN (?,?)";
const READ_ADJUSTMENT_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: RD_ADJUSTMENT_ACCOUNTS, sql: SQL_RD_ADJUSTMENT_ACCOUNTS, bind_count: 5, scope: "holding" };

pub const RD_CONSOLIDATION_PROPOSED_PENDING: &str = "finance_rd_consolidation_proposed_pending";
const SQL_RD_CONSOLIDATION_PROPOSED_PENDING: &str = "SELECT 1 FROM finance_consolidation_eliminations WHERE run_id=? AND status='proposed' LIMIT 1";
const READ_CONSOLIDATION_PROPOSED_PENDING: NativeReadStatement = NativeReadStatement { kind: RD_CONSOLIDATION_PROPOSED_PENDING, sql: SQL_RD_CONSOLIDATION_PROPOSED_PENDING, bind_count: 1, scope: "holding" };
pub const RD_CONSOLIDATION_UNPOSTED_PENDING: &str = "finance_rd_consolidation_unposted_pending";
const SQL_RD_CONSOLIDATION_UNPOSTED_PENDING: &str = "SELECT 1 FROM finance_consolidation_eliminations WHERE run_id=? AND status<>'posted' LIMIT 1";
const READ_CONSOLIDATION_UNPOSTED_PENDING: NativeReadStatement = NativeReadStatement { kind: RD_CONSOLIDATION_UNPOSTED_PENDING, sql: SQL_RD_CONSOLIDATION_UNPOSTED_PENDING, bind_count: 1, scope: "holding" };

pub const RD_GROUP_ENTITIES_PAIR: &str = "finance_rd_group_entities_pair";
const SQL_RD_GROUP_ENTITIES_PAIR: &str = "SELECT * FROM finance_group_entities WHERE holding_id=? AND company_id IN (?,?) AND status='active' ORDER BY company_id";
const READ_GROUP_ENTITIES_PAIR: NativeReadStatement = NativeReadStatement { kind: RD_GROUP_ENTITIES_PAIR, sql: SQL_RD_GROUP_ENTITIES_PAIR, bind_count: 3, scope: "holding" };
pub const RD_GROUP_ENTITIES_ACTIVE: &str = "finance_rd_group_entities_active";
const SQL_RD_GROUP_ENTITIES_ACTIVE: &str = "SELECT * FROM finance_group_entities WHERE holding_id=? AND status='active' ORDER BY reporting_name,id";
const READ_GROUP_ENTITIES_ACTIVE: NativeReadStatement = NativeReadStatement { kind: RD_GROUP_ENTITIES_ACTIVE, sql: SQL_RD_GROUP_ENTITIES_ACTIVE, bind_count: 1, scope: "holding" };
/// Native successor of the intercompany pair read `finance_rd_group_entity_holding_company`.
pub const FINANCE_RD_GROUP_ENTITY_HOLDING_COMPANY: &str = "finance_rd_group_entity_holding_company";
const SQL_READ_GROUP_ENTITY_HOLDING_COMPANY: &str = r#"SELECT * FROM finance_group_entities WHERE holding_id=? AND company_id=? AND status='active'"#;
const READ_GROUP_ENTITY_HOLDING_COMPANY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ENTITY_HOLDING_COMPANY, sql: SQL_READ_GROUP_ENTITY_HOLDING_COMPANY, bind_count: 2, scope: "holding" };

/// Native successor of the intercompany pair read `finance_rd_intercompany_pair_point`.
pub const FINANCE_RD_INTERCOMPANY_PAIR_POINT: &str = "finance_rd_intercompany_pair_point";
const SQL_READ_INTERCOMPANY_PAIR_POINT: &str = r#"SELECT * FROM finance_intercompany_document_pairs WHERE id=? AND holding_id=? AND company_id=?"#;
const READ_INTERCOMPANY_PAIR_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_PAIR_POINT, sql: SQL_READ_INTERCOMPANY_PAIR_POINT, bind_count: 3, scope: "holding" };

/// Native successor of the intercompany pair read `finance_rd_intercompany_pair_point_enforced`.
pub const FINANCE_RD_INTERCOMPANY_PAIR_POINT_ENFORCED: &str = "finance_rd_intercompany_pair_point_enforced";
const SQL_READ_INTERCOMPANY_PAIR_POINT_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_intercompany_document_pairs WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_document_pairs.source_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_document_pairs.target_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND id=? AND holding_id=? AND company_id=?"#;
const READ_INTERCOMPANY_PAIR_POINT_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_PAIR_POINT_ENFORCED, sql: SQL_READ_INTERCOMPANY_PAIR_POINT_ENFORCED, bind_count: 3, scope: "holding" };

/// Native successor of the intercompany pair read `finance_rd_intercompany_pair_workspace`.
pub const FINANCE_RD_INTERCOMPANY_PAIR_WORKSPACE: &str = "finance_rd_intercompany_pair_workspace";
const SQL_READ_INTERCOMPANY_PAIR_WORKSPACE: &str = r#"SELECT * FROM finance_intercompany_document_pairs WHERE holding_id=? AND company_id=? ORDER BY created_at DESC,id LIMIT 200"#;
const READ_INTERCOMPANY_PAIR_WORKSPACE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_PAIR_WORKSPACE, sql: SQL_READ_INTERCOMPANY_PAIR_WORKSPACE, bind_count: 2, scope: "holding" };

/// Native successor of the intercompany pair read `finance_rd_intercompany_pair_workspace_enforced`.
pub const FINANCE_RD_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED: &str = "finance_rd_intercompany_pair_workspace_enforced";
const SQL_READ_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_intercompany_document_pairs WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_document_pairs.source_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_document_pairs.target_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND holding_id=? AND company_id=? ORDER BY created_at DESC,id LIMIT 200"#;
const READ_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED, sql: SQL_READ_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED, bind_count: 2, scope: "holding" };
/// Native successor of the intercompany transaction read `finance_rd_intercompany_point`.
pub const FINANCE_RD_INTERCOMPANY_POINT: &str = "finance_rd_intercompany_point";
const SQL_READ_INTERCOMPANY_POINT: &str = r#"SELECT * FROM finance_intercompany_transactions WHERE id=? AND holding_id=?"#;
const READ_INTERCOMPANY_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_POINT, sql: SQL_READ_INTERCOMPANY_POINT, bind_count: 2, scope: "holding" };

/// Native successor of the intercompany transaction read `finance_rd_intercompany_point_enforced`.
pub const FINANCE_RD_INTERCOMPANY_POINT_ENFORCED: &str = "finance_rd_intercompany_point_enforced";
const SQL_READ_INTERCOMPANY_POINT_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_intercompany_transactions WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.source_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.target_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND id=? AND holding_id=?"#;
const READ_INTERCOMPANY_POINT_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_POINT_ENFORCED, sql: SQL_READ_INTERCOMPANY_POINT_ENFORCED, bind_count: 2, scope: "holding" };

/// Native successor of the intercompany transaction read `finance_rd_intercompany_workspace`.
pub const FINANCE_RD_INTERCOMPANY_WORKSPACE: &str = "finance_rd_intercompany_workspace";
const SQL_READ_INTERCOMPANY_WORKSPACE: &str = r#"SELECT * FROM finance_intercompany_transactions WHERE holding_id=? ORDER BY created_at DESC,id DESC LIMIT 200"#;
const READ_INTERCOMPANY_WORKSPACE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_WORKSPACE, sql: SQL_READ_INTERCOMPANY_WORKSPACE, bind_count: 1, scope: "holding" };

/// Native successor of the intercompany transaction read `finance_rd_intercompany_workspace_enforced`.
pub const FINANCE_RD_INTERCOMPANY_WORKSPACE_ENFORCED: &str = "finance_rd_intercompany_workspace_enforced";
const SQL_READ_INTERCOMPANY_WORKSPACE_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_intercompany_transactions WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.source_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.target_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND holding_id=? ORDER BY created_at DESC,id DESC LIMIT 200"#;
const READ_INTERCOMPANY_WORKSPACE_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_WORKSPACE_ENFORCED, sql: SQL_READ_INTERCOMPANY_WORKSPACE_ENFORCED, bind_count: 1, scope: "holding" };
/// Native successor of the group ownership read `finance_rd_group_ownership_row`.
pub const FINANCE_RD_GROUP_OWNERSHIP_ROW: &str = "finance_rd_group_ownership_row";
const SQL_READ_GROUP_OWNERSHIP_ROW: &str = r#"SELECT * FROM finance_ownership_interests WHERE id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_OWNERSHIP_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_OWNERSHIP_ROW, sql: SQL_READ_GROUP_OWNERSHIP_ROW, bind_count: 3, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_ownership_row_enforced`.
pub const FINANCE_RD_GROUP_OWNERSHIP_ROW_ENFORCED: &str = "finance_rd_group_ownership_row_enforced";
const SQL_READ_GROUP_OWNERSHIP_ROW_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_ownership_interests WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=finance_ownership_interests.investor_entity_id) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=finance_ownership_interests.investee_entity_id) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_OWNERSHIP_ROW_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_OWNERSHIP_ROW_ENFORCED, sql: SQL_READ_GROUP_OWNERSHIP_ROW_ENFORCED, bind_count: 3, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_acquisition_row`.
pub const FINANCE_RD_GROUP_ACQUISITION_ROW: &str = "finance_rd_group_acquisition_row";
const SQL_READ_GROUP_ACQUISITION_ROW: &str = r#"SELECT * FROM finance_acquisitions WHERE id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_ACQUISITION_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ACQUISITION_ROW, sql: SQL_READ_GROUP_ACQUISITION_ROW, bind_count: 3, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_acquisition_row_enforced`.
pub const FINANCE_RD_GROUP_ACQUISITION_ROW_ENFORCED: &str = "finance_rd_group_acquisition_row_enforced";
const SQL_READ_GROUP_ACQUISITION_ROW_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_acquisitions WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=(SELECT o.investor_entity_id FROM finance_ownership_interests o WHERE o.id=finance_acquisitions.ownership_id)) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=finance_acquisitions.investee_entity_id) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_ACQUISITION_ROW_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ACQUISITION_ROW_ENFORCED, sql: SQL_READ_GROUP_ACQUISITION_ROW_ENFORCED, bind_count: 3, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_ownership_list`.
pub const FINANCE_RD_GROUP_OWNERSHIP_LIST: &str = "finance_rd_group_ownership_list";
const SQL_READ_GROUP_OWNERSHIP_LIST: &str = r#"SELECT o.*,i.company_id investor_company,v.company_id investee_company,i.reporting_name investor_name,v.reporting_name investee_name FROM finance_ownership_interests o JOIN finance_group_entities i ON i.id=o.investor_entity_id JOIN finance_group_entities v ON v.id=o.investee_entity_id WHERE o.holding_id=? AND o.company_id=? ORDER BY o.created_at DESC,o.id LIMIT 200"#;
const READ_GROUP_OWNERSHIP_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_OWNERSHIP_LIST, sql: SQL_READ_GROUP_OWNERSHIP_LIST, bind_count: 2, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_ownership_list_enforced`.
pub const FINANCE_RD_GROUP_OWNERSHIP_LIST_ENFORCED: &str = "finance_rd_group_ownership_list_enforced";
const SQL_READ_GROUP_OWNERSHIP_LIST_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT o.*,i.company_id investor_company,v.company_id investee_company,i.reporting_name investor_name,v.reporting_name investee_name FROM finance_ownership_interests o JOIN finance_group_entities i ON i.id=o.investor_entity_id JOIN finance_group_entities v ON v.id=o.investee_entity_id WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=o.investor_entity_id) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=o.investee_entity_id) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND o.holding_id=? AND o.company_id=? ORDER BY o.created_at DESC,o.id LIMIT 200"#;
const READ_GROUP_OWNERSHIP_LIST_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_OWNERSHIP_LIST_ENFORCED, sql: SQL_READ_GROUP_OWNERSHIP_LIST_ENFORCED, bind_count: 2, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_acquisition_list`.
pub const FINANCE_RD_GROUP_ACQUISITION_LIST: &str = "finance_rd_group_acquisition_list";
const SQL_READ_GROUP_ACQUISITION_LIST: &str = r#"SELECT a.*,e.reporting_name investee_name FROM finance_acquisitions a JOIN finance_group_entities e ON e.id=a.investee_entity_id WHERE a.holding_id=? AND a.company_id=? ORDER BY a.created_at DESC,a.id LIMIT 200"#;
const READ_GROUP_ACQUISITION_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ACQUISITION_LIST, sql: SQL_READ_GROUP_ACQUISITION_LIST, bind_count: 2, scope: "holding" };

/// Native successor of the group ownership read `finance_rd_group_acquisition_list_enforced`.
pub const FINANCE_RD_GROUP_ACQUISITION_LIST_ENFORCED: &str = "finance_rd_group_acquisition_list_enforced";
const SQL_READ_GROUP_ACQUISITION_LIST_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT a.*,e.reporting_name investee_name FROM finance_acquisitions a JOIN finance_group_entities e ON e.id=a.investee_entity_id WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=(SELECT o.investor_entity_id FROM finance_ownership_interests o WHERE o.id=a.ownership_id)) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT (SELECT e.company_id FROM finance_group_entities e WHERE e.id=a.investee_entity_id) AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND a.holding_id=? AND a.company_id=? ORDER BY a.created_at DESC,a.id LIMIT 200"#;
const READ_GROUP_ACQUISITION_LIST_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ACQUISITION_LIST_ENFORCED, sql: SQL_READ_GROUP_ACQUISITION_LIST_ENFORCED, bind_count: 2, scope: "holding" };
/// Native successor of the group edition source read `finance_rd_group_edition_source_periods`.
pub const FINANCE_RD_GROUP_EDITION_SOURCE_PERIODS: &str = "finance_rd_group_edition_source_periods";
const SQL_READ_GROUP_EDITION_SOURCE_PERIODS: &str = r#"SELECT id,start_date,end_date,state,close_version FROM finance_periods WHERE company_id=? AND id = ANY(string_to_array(?::text,',')) ORDER BY start_date,id"#;
const READ_GROUP_EDITION_SOURCE_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_SOURCE_PERIODS, sql: SQL_READ_GROUP_EDITION_SOURCE_PERIODS, bind_count: 2, scope: "holding" };

/// Native successor of the group edition source read `finance_rd_group_edition_source_lines`.
pub const FINANCE_RD_GROUP_EDITION_SOURCE_LINES: &str = "finance_rd_group_edition_source_lines";
const SQL_READ_GROUP_EDITION_SOURCE_LINES: &str = r#"SELECT l.id,l.account_id,l.debit_minor,l.credit_minor,l.base_debit_minor,l.base_credit_minor,l.dimension_json,j.id journal_id,j.version,j.entry_date,j.status,j.source_type,CASE WHEN (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) THEN 1 ELSE 0 END is_fiscal_close,j.source_id,j.currency,j.memo,a.code,a.name,a.category,a.version account_version FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts a ON a.id=l.account_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? ORDER BY j.entry_date,j.id,l.ordinal LIMIT 100001"#;
const READ_GROUP_EDITION_SOURCE_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_SOURCE_LINES, sql: SQL_READ_GROUP_EDITION_SOURCE_LINES, bind_count: 3, scope: "holding" };

/// Native successor of the group edition source read `finance_rd_group_edition_source_pair`.
pub const FINANCE_RD_GROUP_EDITION_SOURCE_PAIR: &str = "finance_rd_group_edition_source_pair";
const SQL_READ_GROUP_EDITION_SOURCE_PAIR: &str = r#"SELECT * FROM finance_intercompany_document_pairs WHERE id=? AND holding_id=? AND status='confirmed'"#;
const READ_GROUP_EDITION_SOURCE_PAIR: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_SOURCE_PAIR, sql: SQL_READ_GROUP_EDITION_SOURCE_PAIR, bind_count: 2, scope: "holding" };

/// Native successor of the group edition source read `finance_rd_group_edition_source_acquisition`.
pub const FINANCE_RD_GROUP_EDITION_SOURCE_ACQUISITION: &str = "finance_rd_group_edition_source_acquisition";
const SQL_READ_GROUP_EDITION_SOURCE_ACQUISITION: &str = r#"SELECT * FROM finance_acquisitions WHERE id=? AND holding_id=? AND company_id=? AND status='approved' AND currency=? AND acquisition_date<=?"#;
const READ_GROUP_EDITION_SOURCE_ACQUISITION: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_SOURCE_ACQUISITION, sql: SQL_READ_GROUP_EDITION_SOURCE_ACQUISITION, bind_count: 5, scope: "holding" };

/// Native successor of the group edition source read `finance_rd_group_edition_source_effect`.
pub const FINANCE_RD_GROUP_EDITION_SOURCE_EFFECT: &str = "finance_rd_group_edition_source_effect";
const SQL_READ_GROUP_EDITION_SOURCE_EFFECT: &str = r#"SELECT * FROM finance_acquisitions WHERE id=? AND holding_id=? AND investee_entity_id=? AND status IN ('approved','impaired') AND acquisition_date<=? AND currency=? AND calculation_run_id=?"#;
const READ_GROUP_EDITION_SOURCE_EFFECT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_SOURCE_EFFECT, sql: SQL_READ_GROUP_EDITION_SOURCE_EFFECT, bind_count: 6, scope: "holding" };
/// Native successor of the group edition read `finance_rd_group_edition_point`.
pub const FINANCE_RD_GROUP_EDITION_POINT: &str = "finance_rd_group_edition_point";
const SQL_READ_GROUP_EDITION_POINT: &str = r#"SELECT * FROM finance_group_report_editions r WHERE id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_EDITION_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_POINT, sql: SQL_READ_GROUP_EDITION_POINT, bind_count: 3, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_point_enforced`.
pub const FINANCE_RD_GROUP_EDITION_POINT_ENFORCED: &str = "finance_rd_group_edition_point_enforced";
const SQL_READ_GROUP_EDITION_POINT_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_group_report_editions r WHERE (jsonb_typeof(r.content_json::jsonb->'entities')='array' AND jsonb_array_length(r.content_json::jsonb->'entities')>=2 AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(r.content_json::jsonb->'entities') source WHERE jsonb_typeof(source->'companyId') IS DISTINCT FROM 'string' OR NOT ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT source->>'companyId' AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)))) AND id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_EDITION_POINT_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_POINT_ENFORCED, sql: SQL_READ_GROUP_EDITION_POINT_ENFORCED, bind_count: 3, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_list`.
pub const FINANCE_RD_GROUP_EDITION_LIST: &str = "finance_rd_group_edition_list";
const SQL_READ_GROUP_EDITION_LIST: &str = r#"SELECT * FROM finance_group_report_editions r WHERE holding_id=? AND company_id=? ORDER BY created_at DESC,id LIMIT 100"#;
const READ_GROUP_EDITION_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_LIST, sql: SQL_READ_GROUP_EDITION_LIST, bind_count: 2, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_list_enforced`.
pub const FINANCE_RD_GROUP_EDITION_LIST_ENFORCED: &str = "finance_rd_group_edition_list_enforced";
const SQL_READ_GROUP_EDITION_LIST_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_group_report_editions r WHERE (jsonb_typeof(r.content_json::jsonb->'entities')='array' AND jsonb_array_length(r.content_json::jsonb->'entities')>=2 AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(r.content_json::jsonb->'entities') source WHERE jsonb_typeof(source->'companyId') IS DISTINCT FROM 'string' OR NOT ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT source->>'companyId' AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)))) AND holding_id=? AND company_id=? ORDER BY created_at DESC,id LIMIT 100"#;
const READ_GROUP_EDITION_LIST_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_LIST_ENFORCED, sql: SQL_READ_GROUP_EDITION_LIST_ENFORCED, bind_count: 2, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_charts`.
pub const FINANCE_RD_GROUP_EDITION_CHARTS: &str = "finance_rd_group_edition_charts";
const SQL_READ_GROUP_EDITION_CHARTS: &str = r#"SELECT c.*,e.reporting_name FROM finance_charts c JOIN finance_group_entities e ON e.company_id=c.company_id AND e.holding_id=? AND e.status='active' WHERE c.status='active' ORDER BY e.reporting_name,c.name,c.id"#;
const READ_GROUP_EDITION_CHARTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_CHARTS, sql: SQL_READ_GROUP_EDITION_CHARTS, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_charts_enforced`.
pub const FINANCE_RD_GROUP_EDITION_CHARTS_ENFORCED: &str = "finance_rd_group_edition_charts_enforced";
const SQL_READ_GROUP_EDITION_CHARTS_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT c.*,e.reporting_name FROM finance_charts c JOIN finance_group_entities e ON e.company_id=c.company_id AND e.holding_id=? AND e.status='active' WHERE ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT c.company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND c.status='active' ORDER BY e.reporting_name,c.name,c.id"#;
const READ_GROUP_EDITION_CHARTS_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_CHARTS_ENFORCED, sql: SQL_READ_GROUP_EDITION_CHARTS_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_periods`.
pub const FINANCE_RD_GROUP_EDITION_PERIODS: &str = "finance_rd_group_edition_periods";
const SQL_READ_GROUP_EDITION_PERIODS: &str = r#"SELECT p.* FROM finance_periods p JOIN finance_group_entities e ON e.company_id=p.company_id AND e.holding_id=? AND e.status='active' WHERE p.state='closed' ORDER BY p.start_date,p.id"#;
const READ_GROUP_EDITION_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_PERIODS, sql: SQL_READ_GROUP_EDITION_PERIODS, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_periods_enforced`.
pub const FINANCE_RD_GROUP_EDITION_PERIODS_ENFORCED: &str = "finance_rd_group_edition_periods_enforced";
const SQL_READ_GROUP_EDITION_PERIODS_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT p.* FROM finance_periods p JOIN finance_group_entities e ON e.company_id=p.company_id AND e.holding_id=? AND e.status='active' WHERE ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT p.company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND p.state='closed' ORDER BY p.start_date,p.id"#;
const READ_GROUP_EDITION_PERIODS_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_PERIODS_ENFORCED, sql: SQL_READ_GROUP_EDITION_PERIODS_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_accounts`.
pub const FINANCE_RD_GROUP_EDITION_ACCOUNTS: &str = "finance_rd_group_edition_accounts";
const SQL_READ_GROUP_EDITION_ACCOUNTS: &str = r#"SELECT a.*,e.reporting_name FROM finance_accounts a JOIN finance_group_entities e ON e.company_id=a.company_id AND e.holding_id=? AND e.status='active' ORDER BY e.reporting_name,a.code,a.id"#;
const READ_GROUP_EDITION_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_ACCOUNTS, sql: SQL_READ_GROUP_EDITION_ACCOUNTS, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_accounts_enforced`.
pub const FINANCE_RD_GROUP_EDITION_ACCOUNTS_ENFORCED: &str = "finance_rd_group_edition_accounts_enforced";
const SQL_READ_GROUP_EDITION_ACCOUNTS_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT a.*,e.reporting_name FROM finance_accounts a JOIN finance_group_entities e ON e.company_id=a.company_id AND e.holding_id=? AND e.status='active' WHERE ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT a.company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) ORDER BY e.reporting_name,a.code,a.id"#;
const READ_GROUP_EDITION_ACCOUNTS_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_ACCOUNTS_ENFORCED, sql: SQL_READ_GROUP_EDITION_ACCOUNTS_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_journals`.
pub const FINANCE_RD_GROUP_EDITION_JOURNALS: &str = "finance_rd_group_edition_journals";
const SQL_READ_GROUP_EDITION_JOURNALS: &str = r#"SELECT j.id journal_id,j.company_id,j.chart_id,j.entry_date,j.currency,j.source_type,j.source_id,j.memo,e.reporting_name,a.id account_id,a.code,a.name,a.category,SUM(l.debit_minor-l.credit_minor) amount_minor FROM finance_journals j JOIN finance_group_entities e ON e.company_id=j.company_id AND e.holding_id=? AND e.status='active' JOIN finance_journal_lines l ON l.journal_id=j.id JOIN finance_accounts a ON a.id=l.account_id WHERE j.status='posted' GROUP BY j.id,e.reporting_name,a.id HAVING SUM(l.debit_minor-l.credit_minor)<>0 ORDER BY j.entry_date DESC,j.id,a.code LIMIT 1000"#;
const READ_GROUP_EDITION_JOURNALS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_JOURNALS, sql: SQL_READ_GROUP_EDITION_JOURNALS, bind_count: 1, scope: "holding" };

/// Native successor of the group edition read `finance_rd_group_edition_journals_enforced`.
pub const FINANCE_RD_GROUP_EDITION_JOURNALS_ENFORCED: &str = "finance_rd_group_edition_journals_enforced";
const SQL_READ_GROUP_EDITION_JOURNALS_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT j.id journal_id,j.company_id,j.chart_id,j.entry_date,j.currency,j.source_type,j.source_id,j.memo,e.reporting_name,a.id account_id,a.code,a.name,a.category,SUM(l.debit_minor-l.credit_minor) amount_minor FROM finance_journals j JOIN finance_group_entities e ON e.company_id=j.company_id AND e.holding_id=? AND e.status='active' JOIN finance_journal_lines l ON l.journal_id=j.id JOIN finance_accounts a ON a.id=l.account_id WHERE ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT j.company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND j.status='posted' GROUP BY j.id,e.reporting_name,a.id HAVING SUM(l.debit_minor-l.credit_minor)<>0 ORDER BY j.entry_date DESC,j.id,a.code LIMIT 1000"#;
const READ_GROUP_EDITION_JOURNALS_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_JOURNALS_ENFORCED, sql: SQL_READ_GROUP_EDITION_JOURNALS_ENFORCED, bind_count: 1, scope: "holding" };
/// Native successor of the consolidation read `finance_rd_consolidation_run_list`.
pub const FINANCE_RD_CONSOLIDATION_RUN_LIST: &str = "finance_rd_consolidation_run_list";
const SQL_READ_CONSOLIDATION_RUN_LIST: &str = r#"SELECT * FROM finance_consolidation_runs r WHERE holding_id=? ORDER BY as_of_date DESC,created_at DESC LIMIT 50"#;
const READ_CONSOLIDATION_RUN_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_RUN_LIST, sql: SQL_READ_CONSOLIDATION_RUN_LIST, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_run_list_enforced`.
pub const FINANCE_RD_CONSOLIDATION_RUN_LIST_ENFORCED: &str = "finance_rd_consolidation_run_list_enforced";
const SQL_READ_CONSOLIDATION_RUN_LIST_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_consolidation_runs r WHERE (jsonb_typeof(r.source_snapshot_json::jsonb->'companies')='array' AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(r.source_snapshot_json::jsonb->'companies') source WHERE jsonb_typeof(source->'companyId') IS DISTINCT FROM 'string' OR NOT ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT source->>'companyId' AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)))) AND holding_id=? ORDER BY as_of_date DESC,created_at DESC LIMIT 50"#;
const READ_CONSOLIDATION_RUN_LIST_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_RUN_LIST_ENFORCED, sql: SQL_READ_CONSOLIDATION_RUN_LIST_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_elim_holding`.
pub const FINANCE_RD_CONSOLIDATION_ELIM_HOLDING: &str = "finance_rd_consolidation_elim_holding";
const SQL_READ_CONSOLIDATION_ELIM_HOLDING: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_consolidation_eliminations WHERE (EXISTS(SELECT 1 FROM finance_consolidation_runs purchased_run WHERE purchased_run.id=finance_consolidation_eliminations.run_id AND (TRUE))) AND run_id IN (SELECT id FROM finance_consolidation_runs WHERE holding_id=?) ORDER BY created_at,id"#;
const READ_CONSOLIDATION_ELIM_HOLDING: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ELIM_HOLDING, sql: SQL_READ_CONSOLIDATION_ELIM_HOLDING, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_elim_holding_enforced`.
pub const FINANCE_RD_CONSOLIDATION_ELIM_HOLDING_ENFORCED: &str = "finance_rd_consolidation_elim_holding_enforced";
const SQL_READ_CONSOLIDATION_ELIM_HOLDING_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_consolidation_eliminations WHERE (EXISTS(SELECT 1 FROM finance_consolidation_runs purchased_run WHERE purchased_run.id=finance_consolidation_eliminations.run_id AND (jsonb_typeof(purchased_run.source_snapshot_json::jsonb->'companies')='array' AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(purchased_run.source_snapshot_json::jsonb->'companies') source WHERE jsonb_typeof(source->'companyId') IS DISTINCT FROM 'string' OR NOT ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT source->>'companyId' AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)))))) AND run_id IN (SELECT id FROM finance_consolidation_runs WHERE holding_id=?) ORDER BY created_at,id"#;
const READ_CONSOLIDATION_ELIM_HOLDING_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ELIM_HOLDING_ENFORCED, sql: SQL_READ_CONSOLIDATION_ELIM_HOLDING_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_accounts_chart`.
pub const FINANCE_RD_CONSOLIDATION_ACCOUNTS_CHART: &str = "finance_rd_consolidation_accounts_chart";
const SQL_READ_CONSOLIDATION_ACCOUNTS_CHART: &str = r#"SELECT a.id,a.company_id,a.chart_id,a.code,a.name,a.currency,c.base_currency
      FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id
      JOIN finance_group_entities e ON e.company_id=a.company_id AND e.holding_id=? AND e.status='active'
      WHERE a.status='active' AND c.status='active' ORDER BY a.company_id,a.code"#;
const READ_CONSOLIDATION_ACCOUNTS_CHART: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ACCOUNTS_CHART, sql: SQL_READ_CONSOLIDATION_ACCOUNTS_CHART, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_accounts_chart_enforced`.
pub const FINANCE_RD_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED: &str = "finance_rd_consolidation_accounts_chart_enforced";
const SQL_READ_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT a.id,a.company_id,a.chart_id,a.code,a.name,a.currency,c.base_currency
      FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id
      JOIN finance_group_entities e ON e.company_id=a.company_id AND e.holding_id=? AND e.status='active'
      WHERE ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT a.company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND a.status='active' AND c.status='active' ORDER BY a.company_id,a.code"#;
const READ_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED, sql: SQL_READ_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_accounts_ids`.
pub const FINANCE_RD_CONSOLIDATION_ACCOUNTS_IDS: &str = "finance_rd_consolidation_accounts_ids";
const SQL_READ_CONSOLIDATION_ACCOUNTS_IDS: &str = r#"SELECT a.id,a.company_id,a.chart_id,a.code,a.name,a.currency,c.base_currency
    FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id
    JOIN finance_group_entities e ON e.company_id=a.company_id AND e.holding_id=? AND e.status='active'
    WHERE a.id = ANY(string_to_array(?::text,',')) AND a.status='active' AND c.status='active'"#;
const READ_CONSOLIDATION_ACCOUNTS_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ACCOUNTS_IDS, sql: SQL_READ_CONSOLIDATION_ACCOUNTS_IDS, bind_count: 2, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_accounts_ids_enforced`.
pub const FINANCE_RD_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED: &str = "finance_rd_consolidation_accounts_ids_enforced";
const SQL_READ_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT a.id,a.company_id,a.chart_id,a.code,a.name,a.currency,c.base_currency
    FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id
    JOIN finance_group_entities e ON e.company_id=a.company_id AND e.holding_id=? AND e.status='active'
    WHERE ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT a.company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND a.id = ANY(string_to_array(?::text,',')) AND a.status='active' AND c.status='active'"#;
const READ_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED, sql: SQL_READ_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED, bind_count: 2, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_intercompany_list`.
pub const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_LIST: &str = "finance_rd_consolidation_intercompany_list";
const SQL_READ_CONSOLIDATION_INTERCOMPANY_LIST: &str = r#"SELECT id,source_company_id,target_company_id,reference,currency,amount_minor,status,version FROM finance_intercompany_transactions WHERE holding_id=? AND status IN ('settled','eliminated') ORDER BY id"#;
const READ_CONSOLIDATION_INTERCOMPANY_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_INTERCOMPANY_LIST, sql: SQL_READ_CONSOLIDATION_INTERCOMPANY_LIST, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_intercompany_list_enforced`.
pub const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED: &str = "finance_rd_consolidation_intercompany_list_enforced";
const SQL_READ_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT id,source_company_id,target_company_id,reference,currency,amount_minor,status,version FROM finance_intercompany_transactions WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.source_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.target_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND holding_id=? AND status IN ('settled','eliminated') ORDER BY id"#;
const READ_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED, sql: SQL_READ_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_run_by_id`.
pub const FINANCE_RD_CONSOLIDATION_RUN_BY_ID: &str = "finance_rd_consolidation_run_by_id";
const SQL_READ_CONSOLIDATION_RUN_BY_ID: &str = r#"SELECT * FROM finance_consolidation_runs r WHERE id=? AND holding_id=?"#;
const READ_CONSOLIDATION_RUN_BY_ID: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_RUN_BY_ID, sql: SQL_READ_CONSOLIDATION_RUN_BY_ID, bind_count: 2, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_run_by_id_enforced`.
pub const FINANCE_RD_CONSOLIDATION_RUN_BY_ID_ENFORCED: &str = "finance_rd_consolidation_run_by_id_enforced";
const SQL_READ_CONSOLIDATION_RUN_BY_ID_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_consolidation_runs r WHERE (jsonb_typeof(r.source_snapshot_json::jsonb->'companies')='array' AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(r.source_snapshot_json::jsonb->'companies') source WHERE jsonb_typeof(source->'companyId') IS DISTINCT FROM 'string' OR NOT ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT source->>'companyId' AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)))) AND id=? AND holding_id=?"#;
const READ_CONSOLIDATION_RUN_BY_ID_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_RUN_BY_ID_ENFORCED, sql: SQL_READ_CONSOLIDATION_RUN_BY_ID_ENFORCED, bind_count: 2, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_intercompany_row`.
pub const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_ROW: &str = "finance_rd_consolidation_intercompany_row";
const SQL_READ_CONSOLIDATION_INTERCOMPANY_ROW: &str = r#"SELECT id,status,currency,amount_minor,source_company_id,target_company_id FROM finance_intercompany_transactions WHERE id=? AND holding_id=? AND status IN ('settled','eliminated')"#;
const READ_CONSOLIDATION_INTERCOMPANY_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_INTERCOMPANY_ROW, sql: SQL_READ_CONSOLIDATION_INTERCOMPANY_ROW, bind_count: 2, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_intercompany_row_enforced`.
pub const FINANCE_RD_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED: &str = "finance_rd_consolidation_intercompany_row_enforced";
const SQL_READ_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT id,status,currency,amount_minor,source_company_id,target_company_id FROM finance_intercompany_transactions WHERE (((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.source_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)) AND ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT finance_intercompany_transactions.target_company_id AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock))) AND id=? AND holding_id=? AND status IN ('settled','eliminated')"#;
const READ_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED, sql: SQL_READ_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED, bind_count: 2, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_elim_run`.
pub const FINANCE_RD_CONSOLIDATION_ELIM_RUN: &str = "finance_rd_consolidation_elim_run";
const SQL_READ_CONSOLIDATION_ELIM_RUN: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_consolidation_eliminations WHERE (EXISTS(SELECT 1 FROM finance_consolidation_runs purchased_run WHERE purchased_run.id=finance_consolidation_eliminations.run_id AND (TRUE))) AND run_id=? ORDER BY created_at,id"#;
const READ_CONSOLIDATION_ELIM_RUN: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ELIM_RUN, sql: SQL_READ_CONSOLIDATION_ELIM_RUN, bind_count: 1, scope: "holding" };

/// Native successor of the consolidation read `finance_rd_consolidation_elim_run_enforced`.
pub const FINANCE_RD_CONSOLIDATION_ELIM_RUN_ENFORCED: &str = "finance_rd_consolidation_elim_run_enforced";
const SQL_READ_CONSOLIDATION_ELIM_RUN_ENFORCED: &str = r#"WITH finance_group_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT * FROM finance_consolidation_eliminations WHERE (EXISTS(SELECT 1 FROM finance_consolidation_runs purchased_run WHERE purchased_run.id=finance_consolidation_eliminations.run_id AND (jsonb_typeof(purchased_run.source_snapshot_json::jsonb->'companies')='array' AND NOT EXISTS(SELECT 1 FROM jsonb_array_elements(purchased_run.source_snapshot_json::jsonb->'companies') source WHERE jsonb_typeof(source->'companyId') IS DISTINCT FROM 'string' OR NOT ((SELECT ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=group_purchase.company_id AND starts_at<=finance_group_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=group_purchase.company_id AND retained_at<=finance_group_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) FROM (SELECT source->>'companyId' AS company_id) group_purchase CROSS JOIN finance_group_purchase_clock)))))) AND run_id=? ORDER BY created_at,id"#;
const READ_CONSOLIDATION_ELIM_RUN_ENFORCED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CONSOLIDATION_ELIM_RUN_ENFORCED, sql: SQL_READ_CONSOLIDATION_ELIM_RUN_ENFORCED, bind_count: 1, scope: "holding" };
/// Native successor of the hospitality tax invoice view read.
pub const FINANCE_RD_HOSPITALITY_TAX_INVOICE_VIEW: &str = "finance_rd_hospitality_tax_invoice_view";
const SQL_READ_HOSPITALITY_TAX_INVOICE_VIEW: &str = r#"SELECT i.id,i.company_id,i.source_type,i.source_id,i.currency,i.total_minor,i.tax_minor,i.status,
    CASE WHEN i.source_type='pos' THEN s.branch_id WHEN i.source_type='pms' THEN p.branch_id ELSE NULL END branch_id
    FROM finance_invoices i
    LEFT JOIN (SELECT "id","company_id","branch_id","register_id","shift_id","number","currency","business_date","party_id","table_id","guests","service_mode","state","subtotal_minor","tax_minor","discount_minor","total_minor","invoice_id","created_by","created_at","updated_at","version","discount_approved_by","discount_reason","accounts_json","discount_requested_by","issuer_json" FROM pos_sales) s ON i.source_type='pos' AND s.id=i.source_id AND s.invoice_id=i.id AND s.company_id=i.company_id AND s.state='completed'
    LEFT JOIN (SELECT "id","property_id","guest_account_id","kind","finance_id","snapshot_json","created_at" FROM pms_documents) d ON i.source_type='pms' AND d.finance_id=i.id AND d.kind='invoice' AND d.guest_account_id=i.source_id
    LEFT JOIN (SELECT "id","company_id","branch_id","name","business_date","state","config_json","version","created_by","updated_at" FROM pms_properties) p ON p.id=d.property_id AND p.company_id=i.company_id
    WHERE i.id=? AND i.company_id=?"#;
const READ_HOSPITALITY_TAX_INVOICE_VIEW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_HOSPITALITY_TAX_INVOICE_VIEW, sql: SQL_READ_HOSPITALITY_TAX_INVOICE_VIEW, bind_count: 2, scope: "holding" };
/// Native successor of the inventory-count functional currency read.
pub const FINANCE_RD_COUNT_FUNCTIONAL_CURRENCY: &str = "finance_rd_count_functional_currency";
const SQL_READ_COUNT_FUNCTIONAL_CURRENCY: &str = r#"SELECT c.base_currency currency FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id WHERE s.company_id=?"#;
const READ_COUNT_FUNCTIONAL_CURRENCY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COUNT_FUNCTIONAL_CURRENCY, sql: SQL_READ_COUNT_FUNCTIONAL_CURRENCY, bind_count: 1, scope: "holding" };
/// Native successor of the inventory-count variance posting config read.
pub const FINANCE_RD_COUNT_VARIANCE_CONFIG: &str = "finance_rd_count_variance_config";
const SQL_READ_COUNT_VARIANCE_CONFIG: &str = r#"SELECT s.*,c.base_currency currency,a.id variance_account_id FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id JOIN finance_accounts a ON a.chart_id=s.chart_id AND a.company_id=s.company_id AND a.currency=c.base_currency AND a.code='5400' AND a.category='expense' AND a.status='active' WHERE s.company_id=?"#;
const READ_COUNT_VARIANCE_CONFIG: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COUNT_VARIANCE_CONFIG, sql: SQL_READ_COUNT_VARIANCE_CONFIG, bind_count: 1, scope: "holding" };
/// Native successor of the landed-cost posted receipt read.
pub const FINANCE_RD_LANDED_COST_POSTED_RECEIPT: &str = "finance_rd_landed_cost_posted_receipt";
const SQL_READ_LANDED_COST_POSTED_RECEIPT: &str = r#"SELECT f.id,f.number,f.fulfillment_date,f.created_at,o.number order_number,o.branch_id,o.warehouse_id,c.base_currency currency,s.chart_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id JOIN commerce_settings s ON s.company_id=o.company_id JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id JOIN finance_journals j ON j.id=f.journal_id WHERE f.id=? AND o.company_id=? AND o.kind='purchase' AND j.status='posted' AND (?::text IS NULL OR o.branch_id=?)"#;
const READ_LANDED_COST_POSTED_RECEIPT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LANDED_COST_POSTED_RECEIPT, sql: SQL_READ_LANDED_COST_POSTED_RECEIPT, bind_count: 4, scope: "holding" };
/// Native successor of the landed-cost source receipt read.
pub const FINANCE_RD_LANDED_COST_SOURCE_RECEIPT: &str = "finance_rd_landed_cost_source_receipt";
const SQL_READ_LANDED_COST_SOURCE_RECEIPT: &str = r#"SELECT f.*,o.company_id,o.branch_id,o.warehouse_id,o.kind order_kind,j.status journal_status,c.base_currency currency,s.chart_id,s.inventory_account_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id JOIN finance_journals j ON j.id=f.journal_id JOIN commerce_settings s ON s.company_id=o.company_id JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id WHERE f.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?)"#;
const READ_LANDED_COST_SOURCE_RECEIPT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LANDED_COST_SOURCE_RECEIPT, sql: SQL_READ_LANDED_COST_SOURCE_RECEIPT, bind_count: 4, scope: "holding" };
/// Native successor of the journal active-account id array read.
pub const FINANCE_RD_JOURNAL_ACTIVE_ACCOUNT_IDS: &str = "finance_rd_journal_active_account_ids";
const SQL_READ_JOURNAL_ACTIVE_ACCOUNT_IDS: &str = r#"SELECT id FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND id = ANY(string_to_array(?::text,','))"#;
const READ_JOURNAL_ACTIVE_ACCOUNT_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_JOURNAL_ACTIVE_ACCOUNT_IDS, sql: SQL_READ_JOURNAL_ACTIVE_ACCOUNT_IDS, bind_count: 3, scope: "holding" };
/// Native successor of the group purchase source read `finance_rd_group_entity_ids`.
pub const FINANCE_RD_GROUP_ENTITY_IDS: &str = "finance_rd_group_entity_ids";
const SQL_READ_GROUP_ENTITY_IDS: &str = r#"SELECT company_id FROM finance_group_entities WHERE holding_id=? AND id = ANY(string_to_array(?::text,','))"#;
const READ_GROUP_ENTITY_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ENTITY_IDS, sql: SQL_READ_GROUP_ENTITY_IDS, bind_count: 2, scope: "holding" };

/// Native successor of the group purchase source read `finance_rd_group_entity_active`.
pub const FINANCE_RD_GROUP_ENTITY_ACTIVE: &str = "finance_rd_group_entity_active";
const SQL_READ_GROUP_ENTITY_ACTIVE: &str = r#"SELECT company_id FROM finance_group_entities WHERE holding_id=? AND status='active'"#;
const READ_GROUP_ENTITY_ACTIVE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_ENTITY_ACTIVE, sql: SQL_READ_GROUP_ENTITY_ACTIVE, bind_count: 1, scope: "holding" };

/// Native successor of the group purchase source read `finance_rd_group_purchase_ownership_row`.
pub const FINANCE_RD_GROUP_PURCHASE_OWNERSHIP_ROW: &str = "finance_rd_group_purchase_ownership_row";
const SQL_READ_GROUP_PURCHASE_OWNERSHIP_ROW: &str = r#"SELECT investor_entity_id,investee_entity_id FROM finance_ownership_interests WHERE id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_PURCHASE_OWNERSHIP_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_PURCHASE_OWNERSHIP_ROW, sql: SQL_READ_GROUP_PURCHASE_OWNERSHIP_ROW, bind_count: 3, scope: "holding" };

/// Native successor of the group purchase source read `finance_rd_group_purchase_acquisition_row`.
pub const FINANCE_RD_GROUP_PURCHASE_ACQUISITION_ROW: &str = "finance_rd_group_purchase_acquisition_row";
const SQL_READ_GROUP_PURCHASE_ACQUISITION_ROW: &str = r#"SELECT o.investor_entity_id,o.investee_entity_id FROM finance_acquisitions a JOIN finance_ownership_interests o ON o.id=a.ownership_id WHERE a.id=? AND a.holding_id=? AND a.company_id=?"#;
const READ_GROUP_PURCHASE_ACQUISITION_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_PURCHASE_ACQUISITION_ROW, sql: SQL_READ_GROUP_PURCHASE_ACQUISITION_ROW, bind_count: 3, scope: "holding" };

/// Native successor of the group purchase source read `finance_rd_group_purchase_pair_companies`.
pub const FINANCE_RD_GROUP_PURCHASE_PAIR_COMPANIES: &str = "finance_rd_group_purchase_pair_companies";
const SQL_READ_GROUP_PURCHASE_PAIR_COMPANIES: &str = r#"SELECT source_company_id,target_company_id FROM finance_intercompany_document_pairs WHERE id=? AND holding_id=?"#;
const READ_GROUP_PURCHASE_PAIR_COMPANIES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_PURCHASE_PAIR_COMPANIES, sql: SQL_READ_GROUP_PURCHASE_PAIR_COMPANIES, bind_count: 2, scope: "holding" };

/// Native successor of the group purchase source read `finance_rd_group_purchase_intercompany_companies`.
pub const FINANCE_RD_GROUP_PURCHASE_INTERCOMPANY_COMPANIES: &str = "finance_rd_group_purchase_intercompany_companies";
const SQL_READ_GROUP_PURCHASE_INTERCOMPANY_COMPANIES: &str = r#"SELECT source_company_id,target_company_id FROM finance_intercompany_transactions WHERE id=? AND holding_id=?"#;
const READ_GROUP_PURCHASE_INTERCOMPANY_COMPANIES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_PURCHASE_INTERCOMPANY_COMPANIES, sql: SQL_READ_GROUP_PURCHASE_INTERCOMPANY_COMPANIES, bind_count: 2, scope: "holding" };
/// Native successor of the PMS command read `finance_rd_pms_receipt_credits`.
pub const FINANCE_RD_PMS_RECEIPT_CREDITS: &str = "finance_rd_pms_receipt_credits";
const SQL_READ_PMS_RECEIPT_CREDITS: &str = r#"
          WITH sources AS MATERIALIZED (SELECT * FROM jsonb_to_recordset(?::jsonb)
            AS x("entryId" text,date text,"journalId" text))
          SELECT s."entryId",SUM(l.debit_minor)::text amount FROM sources s
          JOIN finance_journals j ON j.id=s."journalId" AND j.company_id=?
            AND j.chart_id=? AND j.currency=? AND j.source_type='pms'
            AND j.source_id=? AND j.memo=s."entryId"||':credit-balance'
            AND j.entry_date=s.date AND j.status='posted' AND j.is_opening=0
          JOIN finance_charts c ON c.id=j.chart_id AND c.company_id=j.company_id AND c.base_currency=j.currency
          JOIN finance_journal_lines l ON l.journal_id=j.id
          LEFT JOIN finance_accounts a ON a.id=l.account_id
          GROUP BY s."entryId",j.id
          HAVING COUNT(*)=2 AND SUM(l.debit_minor)=SUM(l.credit_minor)
            AND SUM(l.debit_minor)>0 AND SUM(l.base_debit_minor)=SUM(l.debit_minor)
            AND SUM(l.base_credit_minor)=SUM(l.credit_minor)
            AND BOOL_AND(COALESCE(a.company_id=j.company_id AND a.chart_id=j.chart_id AND a.currency=j.currency
              AND ((l.account_id=? AND a.category='asset' AND l.debit_minor>0 AND l.credit_minor=0)
              OR (l.account_id=? AND a.category='liability' AND l.credit_minor>0 AND l.debit_minor=0)),false))
            AND BOOL_AND(COALESCE(l.dimension_json::jsonb->>'propertyId'=?
              AND l.dimension_json::jsonb->>'branchId'=?
              AND l.dimension_json::jsonb->>'recordId'=s."entryId",false))"#;
const READ_PMS_RECEIPT_CREDITS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_RECEIPT_CREDITS, sql: SQL_READ_PMS_RECEIPT_CREDITS, bind_count: 9, scope: "holding" };

/// Native successor of the PMS command read `finance_rd_pms_journal_lines`.
pub const FINANCE_RD_PMS_JOURNAL_LINES: &str = "finance_rd_pms_journal_lines";
const SQL_READ_PMS_JOURNAL_LINES: &str = r#",SUM(l.credit_minor) credit FROM finance_journal_lines l JOIN (SELECT property_id,journal_id FROM (SELECT "id","property_id","source_key","record_id","journal_id","business_date" FROM pms_postings) pms_postings UNION SELECT property_id,opening_journal_id FROM (SELECT "id","company_id","property_id","cutover_date","property_version","definition_json","report_json","state","created_by","approved_by","opening_journal_id","version","created_at","updated_at" FROM pms_import_batches) pms_import_batches WHERE state='applied' AND opening_journal_id IS NOT NULL) p ON p.journal_id=l.journal_id JOIN finance_journals j ON j.id=l.journal_id WHERE p.property_id=? AND j.status='posted' GROUP BY l.account_id"#;
const READ_PMS_JOURNAL_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_JOURNAL_LINES, sql: SQL_READ_PMS_JOURNAL_LINES, bind_count: 1, scope: "holding" };

/// Native successor of the PMS command read `finance_rd_pms_bank_transactions`.
pub const FINANCE_RD_PMS_BANK_TRANSACTIONS: &str = "finance_rd_pms_bank_transactions";
const SQL_READ_PMS_BANK_TRANSACTIONS: &str = r#",t.external_id,t.amount_minor,t.currency,t.version
        FROM finance_bank_transactions t JOIN finance_bank_statements b ON b.id=t.statement_id
        WHERE t.company_id=? AND b.bank_account=? AND t.currency=? AND t.amount_minor>0 AND t.match_status IN ('unmatched','proposed')
        ORDER BY t.transaction_date DESC,t.id LIMIT 100"#;
const READ_PMS_BANK_TRANSACTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_BANK_TRANSACTIONS, sql: SQL_READ_PMS_BANK_TRANSACTIONS, bind_count: 3, scope: "holding" };

/// Native successor of the PMS command read `finance_rd_pms_revenue_account`.
pub const FINANCE_RD_PMS_REVENUE_ACCOUNT: &str = "finance_rd_pms_revenue_account";
const SQL_READ_PMS_REVENUE_ACCOUNT: &str = r#"SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category='revenue' AND status='active'"#;
const READ_PMS_REVENUE_ACCOUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_REVENUE_ACCOUNT, sql: SQL_READ_PMS_REVENUE_ACCOUNT, bind_count: 4, scope: "holding" };
/// Native successor of the PMS finance overview read `finance_rd_pms_overview_ledger`.
pub const FINANCE_RD_PMS_OVERVIEW_LEDGER: &str = "finance_rd_pms_overview_ledger";
const SQL_READ_PMS_OVERVIEW_LEDGER: &str = r#"
      COALESCE(sum(l.debit_minor-l.credit_minor) FILTER (WHERE l.account_id=p.config_json::jsonb->'accounts'->>'receivable'),0) receivable,
      COALESCE(sum(l.credit_minor-l.debit_minor) FILTER (WHERE l.account_id=p.config_json::jsonb->'accounts'->>'advance'),0) advance,
      COALESCE(sum(l.credit_minor-l.debit_minor) FILTER (WHERE l.account_id=p.config_json::jsonb->'accounts'->>'deposit'),0) deposit,
      COALESCE(sum(l.credit_minor-l.debit_minor) FILTER (WHERE l.account_id=p.config_json::jsonb->'onlineAccounting'->>'refundPayable'),0) refund_payable,
      COALESCE(sum(l.credit_minor-l.debit_minor) FILTER (WHERE l.account_id=p.config_json::jsonb->'onlineAccounting'->>'unallocated'),0) unallocated,
      COALESCE(sum(l.debit_minor-l.credit_minor) FILTER (WHERE l.account_id IN (p.config_json::jsonb->'accounts'->>'bank',p.config_json::jsonb->'accounts'->>'cash')),0) received,
      COALESCE(sum(l.debit_minor),0) debit,COALESCE(sum(l.credit_minor),0) credit
    FROM (SELECT "id","company_id","branch_id","name","business_date","state","config_json","version","created_by","updated_at" FROM pms_properties) p LEFT JOIN (SELECT property_id,journal_id FROM (SELECT "id","property_id","source_key","record_id","journal_id","business_date" FROM pms_postings) pms_postings
      UNION SELECT property_id,opening_journal_id FROM (SELECT "id","company_id","property_id","cutover_date","property_version","definition_json","report_json","state","created_by","approved_by","opening_journal_id","version","created_at","updated_at" FROM pms_import_batches) pms_import_batches WHERE state='applied' AND opening_journal_id IS NOT NULL) pp ON pp.property_id=p.id
    LEFT JOIN finance_journals j ON j.id=pp.journal_id AND j.company_id=p.company_id AND j.status='posted'
    LEFT JOIN finance_journal_lines l ON l.journal_id=j.id
    WHERE p.company_id=? AND (?::text IS NULL OR p.branch_id=?) AND (?::text IS NULL OR p.id=?) GROUP BY p.id,p.config_json"#;
const READ_PMS_OVERVIEW_LEDGER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_OVERVIEW_LEDGER, sql: SQL_READ_PMS_OVERVIEW_LEDGER, bind_count: 5, scope: "holding" };

/// Native successor of the PMS finance overview read `finance_rd_pms_overview_exceptions`.
pub const FINANCE_RD_PMS_OVERVIEW_EXCEPTIONS: &str = "finance_rd_pms_overview_exceptions";
const SQL_READ_PMS_OVERVIEW_EXCEPTIONS: &str = r#",r.data_json::jsonb->>'guestAccountId' guest_account_id,
      r.data_json::jsonb->>'description' description,r.data_json::jsonb->>'kind' kind,
      (r.data_json::jsonb->>'total')::bigint total
    FROM (SELECT "id","property_id","kind","data_json","version","updated_at" FROM pms_records) r JOIN (SELECT "id","company_id","branch_id","name","business_date","state","config_json","version","created_by","updated_at" FROM pms_properties) p ON p.id=r.property_id WHERE p.company_id=?
    AND (?::text IS NULL OR p.branch_id=?) AND (?::text IS NULL OR p.id=?) AND r.kind='entry'
    AND (r.data_json::jsonb->>'total')::bigint<>0
    AND NOT EXISTS(SELECT 1 FROM (SELECT "batch_id","source_key","property_id","guest_account_id","entry_id","pocket","amount_minor","finance_payment_id","finance_invoice_id" FROM pms_import_balances) ib JOIN (SELECT "id","company_id","property_id","cutover_date","property_version","definition_json","report_json","state","created_by","approved_by","opening_journal_id","version","created_at","updated_at" FROM pms_import_batches) b ON b.id=ib.batch_id
      JOIN finance_journals j ON j.id=b.opening_journal_id AND j.status='posted'
      WHERE ib.entry_id=r.id AND ib.property_id=r.property_id AND b.state='applied')
    AND NOT EXISTS(SELECT 1 FROM (SELECT "id","property_id","source_key","record_id","journal_id","business_date" FROM pms_postings) pp JOIN finance_journals j ON j.id=pp.journal_id AND j.status='posted'
      WHERE pp.property_id=r.property_id AND pp.record_id=r.id)
    ORDER BY r.updated_at DESC,r.id LIMIT 100"#;
const READ_PMS_OVERVIEW_EXCEPTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_OVERVIEW_EXCEPTIONS, sql: SQL_READ_PMS_OVERVIEW_EXCEPTIONS, bind_count: 5, scope: "holding" };

/// Native successor of the PMS finance overview read `finance_rd_pms_overview_documents`.
pub const FINANCE_RD_PMS_OVERVIEW_DOCUMENTS: &str = "finance_rd_pms_overview_documents";
const SQL_READ_PMS_OVERVIEW_DOCUMENTS: &str = r#",d.guest_account_id,d.kind,d.finance_id,d.created_at,
      COALESCE(i.journal_id,pay.journal_id,d.snapshot_json::jsonb->>'openingJournalId') journal_id,
      CASE WHEN pay.id IS NOT NULL THEN 'payments' ELSE 'invoices' END finance_kind
    FROM (SELECT "id","property_id","guest_account_id","kind","finance_id","snapshot_json","created_at" FROM pms_documents) d JOIN (SELECT "id","company_id","branch_id","name","business_date","state","config_json","version","created_by","updated_at" FROM pms_properties) p ON p.id=d.property_id
    LEFT JOIN finance_invoices i ON i.id=d.finance_id AND i.company_id=p.company_id
    LEFT JOIN finance_payments pay ON pay.id=d.finance_id AND pay.company_id=p.company_id
    WHERE p.company_id=? AND (?::text IS NULL OR p.branch_id=?) AND (?::text IS NULL OR p.id=?)
    ORDER BY d.created_at DESC,d.id LIMIT 100"#;
const READ_PMS_OVERVIEW_DOCUMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_OVERVIEW_DOCUMENTS, sql: SQL_READ_PMS_OVERVIEW_DOCUMENTS, bind_count: 5, scope: "holding" };
/// Native successor of the sales reversal read `finance_rd_sales_reversal_source`.
pub const FINANCE_RD_SALES_REVERSAL_SOURCE: &str = "finance_rd_sales_reversal_source";
const SQL_READ_SALES_REVERSAL_SOURCE: &str = r#"SELECT original.invoice_id,original.status,original.created_by,original.image
 FROM (SELECT p.id,p.company_id,p.party_id,p.currency,p.amount_minor,p.bank_account,p.journal_id,p.created_by,p.status,invoice.id invoice_id,
 jsonb_build_array(to_jsonb(receipt),to_jsonb(created),to_jsonb(allocation),
 jsonb_build_array(p.id,p.company_id,p.party_id,p.kind,p.currency,p.amount_minor,p.bank_account,p.journal_id,p.created_by,p.created_at),
 jsonb_build_array(invoice.id,invoice.company_id,invoice.party_id,invoice.kind,invoice.currency,invoice.total_minor,invoice.source_type,invoice.source_id))::text image
 FROM finance_payments p JOIN finance_customer_receipts receipt ON receipt.payment_id=p.id AND receipt.company_id=p.company_id AND receipt.currency=p.currency AND receipt.amount_minor=p.amount_minor AND receipt.issued_by=p.created_by
 JOIN finance_allocations allocation ON allocation.payment_id=p.id AND allocation.company_id=p.company_id AND allocation.amount_minor=p.amount_minor
 JOIN finance_invoices invoice ON invoice.id=allocation.invoice_id AND invoice.company_id=p.company_id AND invoice.party_id=p.party_id AND invoice.currency=p.currency AND invoice.kind='receivable'
 JOIN command_receipts created ON created.record_id=invoice.id AND created.operation='commerce.invoice.settle' AND created.actor_id=p.created_by AND created.authority_json::jsonb->>'companyId'=p.company_id AND created.result_json::jsonb->>'paymentId'=p.id
 JOIN finance_journals journal ON journal.id=p.journal_id AND journal.company_id=p.company_id AND journal.source_type='commerce_payment' AND journal.source_id=p.id AND journal.currency=p.currency AND journal.status IN ('posted','reversed')
 JOIN finance_financial_events captured ON captured.journal_id=journal.id AND captured.company_id=p.company_id AND captured.source_type='commerce_payment' AND captured.source_id=p.id AND captured.legacy_snapshot=0
 JOIN money_transaction_snapshots money ON money.company_id=p.company_id AND money.source_type='finance_payment' AND money.source_id=p.id AND money.amount_kind='settled' AND money.currency=p.currency AND money.currency_scale=2 AND money.amount_units=p.amount_minor
 WHERE p.kind='receipt' AND p.amount_minor>0 AND ((p.status='settled' AND journal.status='posted') OR (p.status='voided' AND journal.status='reversed'))
 AND receipt.snapshot_json::jsonb->>'paymentId'=p.id AND receipt.snapshot_json::jsonb->>'journalId'=p.journal_id
 AND jsonb_array_length(receipt.snapshot_json::jsonb->'allocations')=1
 AND receipt.snapshot_json::jsonb->'allocations' @> jsonb_build_array(jsonb_build_object('invoiceId',invoice.id,'amountMinor',allocation.amount_minor::text))
 AND captured.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=journal.id)
 AND NOT EXISTS(SELECT 1 FROM finance_allocations other WHERE other.payment_id=p.id AND other.id<>allocation.id)) original JOIN (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='receivable' WHERE o.kind='sales') owned ON owned.id=original.invoice_id AND owned.company_id=original.company_id
 WHERE original.id=? AND original.company_id=? AND (original.status='settled' OR EXISTS(SELECT 1 FROM (SELECT payment.id,payment.company_id,payment.journal_id original_journal_id,reversal.reversal_journal_id,reversal.fx_reversal_journal_id,command.command_id reverse_command_id
 FROM finance_payments payment JOIN finance_payment_reversals reversal ON reversal.payment_id=payment.id
 JOIN command_receipts command ON command.operation='finance.payment.reverse' AND command.record_id=payment.id AND command.actor_id=reversal.reversed_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'id'=payment.id AND command.result_json::jsonb->>'status'='voided' AND command.result_json::jsonb->>'reversalJournalId'=reversal.reversal_journal_id
 JOIN finance_journals original ON original.id=payment.journal_id AND original.company_id=payment.company_id AND original.status='reversed'
 JOIN finance_journals correction ON correction.id=reversal.reversal_journal_id AND correction.company_id=payment.company_id AND correction.chart_id=original.chart_id AND correction.currency=original.currency AND correction.source_type='payment_reversal' AND correction.source_id=payment.id AND correction.status='posted'
 JOIN finance_financial_events original_capture ON original_capture.journal_id=original.id AND original_capture.company_id=payment.company_id AND original_capture.source_type=original.source_type AND original_capture.source_id IS NOT DISTINCT FROM original.source_id AND original_capture.legacy_snapshot=0
 JOIN finance_financial_events correction_capture ON correction_capture.journal_id=correction.id AND correction_capture.company_id=payment.company_id AND correction_capture.source_type='payment_reversal' AND correction_capture.source_id=payment.id AND correction_capture.legacy_snapshot=0
 WHERE payment.status='voided' AND original.reversed_by=reversal.reversed_by AND original.reversed_at=reversal.reversed_at
 AND original_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=original.id)
 AND correction_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)>=2
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)=(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND NOT EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction.id AND mirror.ordinal=line.ordinal WHERE line.journal_id=original.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor,mirror.dimension_json) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor,line.dimension_json)))
 AND NOT EXISTS(SELECT 1 FROM finance_book_postings original_book LEFT JOIN finance_book_postings correction_book ON correction_book.primary_journal_id=correction.id AND correction_book.rule_id=original_book.rule_id AND correction_book.company_id=payment.company_id
 LEFT JOIN finance_journals original_secondary ON original_secondary.id=original_book.secondary_journal_id LEFT JOIN finance_journals correction_secondary ON correction_secondary.id=correction_book.secondary_journal_id
 LEFT JOIN finance_book_rules rule ON rule.id=original_book.rule_id WHERE original_book.primary_journal_id=original.id AND (original_book.company_id<>payment.company_id OR correction_book.secondary_journal_id IS NULL OR original_secondary.company_id IS DISTINCT FROM payment.company_id OR original_secondary.chart_id IS DISTINCT FROM correction_secondary.chart_id OR original_secondary.source_type IS DISTINCT FROM 'book_projection' OR original_secondary.source_id IS DISTINCT FROM original.id OR original_secondary.status IS DISTINCT FROM 'reversed' OR original_secondary.reversed_by IS DISTINCT FROM original.reversed_by OR original_secondary.reversed_at IS DISTINCT FROM original.reversed_at OR correction_secondary.source_type IS DISTINCT FROM 'book_projection' OR correction_secondary.source_id IS DISTINCT FROM correction.id OR correction_secondary.status IS DISTINCT FROM 'posted' OR rule.status IS DISTINCT FROM 'approved' OR rule.company_id IS DISTINCT FROM payment.company_id OR rule.primary_chart_id IS DISTINCT FROM original.chart_id OR rule.secondary_chart_id IS DISTINCT FROM original_secondary.chart_id OR rule.prepared_by IS NOT DISTINCT FROM rule.reviewed_by
 OR (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original_secondary.id)<>(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction_secondary.id)
 OR EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction_secondary.id AND mirror.ordinal=line.ordinal LEFT JOIN finance_book_account_mappings mapping ON mapping.rule_id=rule.id AND mapping.primary_account_id=(SELECT account_id FROM finance_journal_lines primary_line WHERE primary_line.journal_id=original.id AND primary_line.ordinal=line.ordinal)
 WHERE line.journal_id=original_secondary.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR mapping.secondary_account_id IS DISTINCT FROM line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor)))))) reversal WHERE reversal.id=original.id AND reversal.company_id=original.company_id))"#;
const READ_SALES_REVERSAL_SOURCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_REVERSAL_SOURCE, sql: SQL_READ_SALES_REVERSAL_SOURCE, bind_count: 2, scope: "holding" };

/// Native successor of the sales reversal read `finance_rd_sales_reversal_receipt`.
pub const FINANCE_RD_SALES_REVERSAL_RECEIPT: &str = "finance_rd_sales_reversal_receipt";
const SQL_READ_SALES_REVERSAL_RECEIPT: &str = r#"SELECT 1 FROM command_receipts WHERE command_id=? AND operation='finance.payment.reverse' AND actor_id=? AND authority_json::jsonb->>'companyId'=?"#;
const READ_SALES_REVERSAL_RECEIPT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_REVERSAL_RECEIPT, sql: SQL_READ_SALES_REVERSAL_RECEIPT, bind_count: 3, scope: "holding" };

/// Native successor of the sales reversal read `finance_rd_sales_reversal_exists`.
pub const FINANCE_RD_SALES_REVERSAL_EXISTS: &str = "finance_rd_sales_reversal_exists";
const SQL_READ_SALES_REVERSAL_EXISTS: &str = r#"SELECT 1 FROM (SELECT payment.id,payment.company_id,payment.journal_id original_journal_id,reversal.reversal_journal_id,reversal.fx_reversal_journal_id,command.command_id reverse_command_id
 FROM finance_payments payment JOIN finance_payment_reversals reversal ON reversal.payment_id=payment.id
 JOIN command_receipts command ON command.operation='finance.payment.reverse' AND command.record_id=payment.id AND command.actor_id=reversal.reversed_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'id'=payment.id AND command.result_json::jsonb->>'status'='voided' AND command.result_json::jsonb->>'reversalJournalId'=reversal.reversal_journal_id
 JOIN finance_journals original ON original.id=payment.journal_id AND original.company_id=payment.company_id AND original.status='reversed'
 JOIN finance_journals correction ON correction.id=reversal.reversal_journal_id AND correction.company_id=payment.company_id AND correction.chart_id=original.chart_id AND correction.currency=original.currency AND correction.source_type='payment_reversal' AND correction.source_id=payment.id AND correction.status='posted'
 JOIN finance_financial_events original_capture ON original_capture.journal_id=original.id AND original_capture.company_id=payment.company_id AND original_capture.source_type=original.source_type AND original_capture.source_id IS NOT DISTINCT FROM original.source_id AND original_capture.legacy_snapshot=0
 JOIN finance_financial_events correction_capture ON correction_capture.journal_id=correction.id AND correction_capture.company_id=payment.company_id AND correction_capture.source_type='payment_reversal' AND correction_capture.source_id=payment.id AND correction_capture.legacy_snapshot=0
 WHERE payment.status='voided' AND original.reversed_by=reversal.reversed_by AND original.reversed_at=reversal.reversed_at
 AND original_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=original.id)
 AND correction_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)>=2
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)=(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND NOT EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction.id AND mirror.ordinal=line.ordinal WHERE line.journal_id=original.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor,mirror.dimension_json) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor,line.dimension_json)))
 AND NOT EXISTS(SELECT 1 FROM finance_book_postings original_book LEFT JOIN finance_book_postings correction_book ON correction_book.primary_journal_id=correction.id AND correction_book.rule_id=original_book.rule_id AND correction_book.company_id=payment.company_id
 LEFT JOIN finance_journals original_secondary ON original_secondary.id=original_book.secondary_journal_id LEFT JOIN finance_journals correction_secondary ON correction_secondary.id=correction_book.secondary_journal_id
 LEFT JOIN finance_book_rules rule ON rule.id=original_book.rule_id WHERE original_book.primary_journal_id=original.id AND (original_book.company_id<>payment.company_id OR correction_book.secondary_journal_id IS NULL OR original_secondary.company_id IS DISTINCT FROM payment.company_id OR original_secondary.chart_id IS DISTINCT FROM correction_secondary.chart_id OR original_secondary.source_type IS DISTINCT FROM 'book_projection' OR original_secondary.source_id IS DISTINCT FROM original.id OR original_secondary.status IS DISTINCT FROM 'reversed' OR original_secondary.reversed_by IS DISTINCT FROM original.reversed_by OR original_secondary.reversed_at IS DISTINCT FROM original.reversed_at OR correction_secondary.source_type IS DISTINCT FROM 'book_projection' OR correction_secondary.source_id IS DISTINCT FROM correction.id OR correction_secondary.status IS DISTINCT FROM 'posted' OR rule.status IS DISTINCT FROM 'approved' OR rule.company_id IS DISTINCT FROM payment.company_id OR rule.primary_chart_id IS DISTINCT FROM original.chart_id OR rule.secondary_chart_id IS DISTINCT FROM original_secondary.chart_id OR rule.prepared_by IS NOT DISTINCT FROM rule.reviewed_by
 OR (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original_secondary.id)<>(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction_secondary.id)
 OR EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction_secondary.id AND mirror.ordinal=line.ordinal LEFT JOIN finance_book_account_mappings mapping ON mapping.rule_id=rule.id AND mapping.primary_account_id=(SELECT account_id FROM finance_journal_lines primary_line WHERE primary_line.journal_id=original.id AND primary_line.ordinal=line.ordinal)
 WHERE line.journal_id=original_secondary.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR mapping.secondary_account_id IS DISTINCT FROM line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor)))))) actual WHERE actual.id=? AND actual.company_id=?"#;
const READ_SALES_REVERSAL_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_REVERSAL_EXISTS, sql: SQL_READ_SALES_REVERSAL_EXISTS, bind_count: 2, scope: "holding" };
/// Native successor of the supplier correction read `finance_rd_supplier_correction_source`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_SOURCE: &str = "finance_rd_supplier_correction_source";
const SQL_READ_SUPPLIER_CORRECTION_SOURCE: &str = r#"SELECT original.*,jsonb_build_array(to_jsonb(original),to_jsonb(invoice),to_jsonb(bank))::text image FROM (SELECT payment.id,payment.company_id,payment.party_id,payment.currency,payment.amount_minor,payment.bank_account,payment.status,payment.journal_id,allocation.invoice_id,instruction.bank_transaction_id,instruction.id instruction_id,batch.id batch_id
 FROM finance_payments payment JOIN finance_supplier_instructions instruction ON instruction.payment_id=payment.id AND instruction.status='confirmed'
 JOIN finance_supplier_batches batch ON batch.id=instruction.batch_id AND batch.company_id=payment.company_id AND batch.currency=payment.currency AND batch.status='exported'
 JOIN finance_allocations allocation ON allocation.payment_id=payment.id AND allocation.company_id=payment.company_id AND allocation.invoice_id=instruction.invoice_id AND allocation.amount_minor=payment.amount_minor AND allocation.base_invoice_minor=payment.amount_minor AND allocation.base_payment_minor=payment.amount_minor
 JOIN finance_invoices invoice ON invoice.id=allocation.invoice_id AND invoice.company_id=payment.company_id AND invoice.party_id=payment.party_id AND invoice.currency=payment.currency AND invoice.kind='payable'
 JOIN finance_journals journal ON journal.id=payment.journal_id AND journal.company_id=payment.company_id AND journal.currency=payment.currency AND journal.source_type='supplier_batch' AND journal.source_id=instruction.id AND journal.status IN ('posted','reversed')
 JOIN finance_charts chart ON chart.id=journal.chart_id AND chart.company_id=payment.company_id AND chart.base_currency=payment.currency
 JOIN command_receipts command ON command.record_id=instruction.id AND command.operation='finance.supplier_batch.confirm' AND command.actor_id=instruction.resolved_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'paymentId'=payment.id AND command.result_json::jsonb->>'journalId'=payment.journal_id
 WHERE payment.kind='payment' AND payment.status IN ('settled','voided') AND payment.amount_minor=instruction.amount_minor AND payment.amount_minor>0 AND payment.bank_account=batch.bank_account_id AND payment.created_by=batch.created_by AND payment.approved_by=batch.approved_by AND payment.released_by=batch.exported_by AND instruction.resolved_by=batch.exported_by
 AND NOT EXISTS(SELECT 1 FROM finance_allocations other WHERE other.payment_id=payment.id AND other.id<>allocation.id)) original JOIN (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owned ON owned.id=original.invoice_id AND owned.company_id=original.company_id JOIN finance_invoices invoice ON invoice.id=original.invoice_id JOIN finance_bank_transactions bank ON bank.id=original.bank_transaction_id AND bank.company_id=original.company_id WHERE original.id=? AND original.company_id=? AND (original.status='settled' OR EXISTS(SELECT 1 FROM (SELECT payment.id,payment.company_id,payment.journal_id original_journal_id,reversal.reversal_journal_id,reversal.fx_reversal_journal_id,command.command_id reverse_command_id
 FROM finance_payments payment JOIN finance_payment_reversals reversal ON reversal.payment_id=payment.id
 JOIN command_receipts command ON command.operation='finance.payment.reverse' AND command.record_id=payment.id AND command.actor_id=reversal.reversed_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'id'=payment.id AND command.result_json::jsonb->>'status'='voided' AND command.result_json::jsonb->>'reversalJournalId'=reversal.reversal_journal_id
 JOIN finance_journals original ON original.id=payment.journal_id AND original.company_id=payment.company_id AND original.status='reversed'
 JOIN finance_journals correction ON correction.id=reversal.reversal_journal_id AND correction.company_id=payment.company_id AND correction.chart_id=original.chart_id AND correction.currency=original.currency AND correction.source_type='payment_reversal' AND correction.source_id=payment.id AND correction.status='posted'
 JOIN finance_financial_events original_capture ON original_capture.journal_id=original.id AND original_capture.company_id=payment.company_id AND original_capture.source_type=original.source_type AND original_capture.source_id IS NOT DISTINCT FROM original.source_id AND original_capture.legacy_snapshot=0
 JOIN finance_financial_events correction_capture ON correction_capture.journal_id=correction.id AND correction_capture.company_id=payment.company_id AND correction_capture.source_type='payment_reversal' AND correction_capture.source_id=payment.id AND correction_capture.legacy_snapshot=0
 WHERE payment.status='voided' AND original.reversed_by=reversal.reversed_by AND original.reversed_at=reversal.reversed_at
 AND original_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=original.id)
 AND correction_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)>=2
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)=(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND NOT EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction.id AND mirror.ordinal=line.ordinal WHERE line.journal_id=original.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor,mirror.dimension_json) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor,line.dimension_json)))
 AND NOT EXISTS(SELECT 1 FROM finance_book_postings original_book LEFT JOIN finance_book_postings correction_book ON correction_book.primary_journal_id=correction.id AND correction_book.rule_id=original_book.rule_id AND correction_book.company_id=payment.company_id
 LEFT JOIN finance_journals original_secondary ON original_secondary.id=original_book.secondary_journal_id LEFT JOIN finance_journals correction_secondary ON correction_secondary.id=correction_book.secondary_journal_id
 LEFT JOIN finance_book_rules rule ON rule.id=original_book.rule_id WHERE original_book.primary_journal_id=original.id AND (original_book.company_id<>payment.company_id OR correction_book.secondary_journal_id IS NULL OR original_secondary.company_id IS DISTINCT FROM payment.company_id OR original_secondary.chart_id IS DISTINCT FROM correction_secondary.chart_id OR original_secondary.source_type IS DISTINCT FROM 'book_projection' OR original_secondary.source_id IS DISTINCT FROM original.id OR original_secondary.status IS DISTINCT FROM 'reversed' OR original_secondary.reversed_by IS DISTINCT FROM original.reversed_by OR original_secondary.reversed_at IS DISTINCT FROM original.reversed_at OR correction_secondary.source_type IS DISTINCT FROM 'book_projection' OR correction_secondary.source_id IS DISTINCT FROM correction.id OR correction_secondary.status IS DISTINCT FROM 'posted' OR rule.status IS DISTINCT FROM 'approved' OR rule.company_id IS DISTINCT FROM payment.company_id OR rule.primary_chart_id IS DISTINCT FROM original.chart_id OR rule.secondary_chart_id IS DISTINCT FROM original_secondary.chart_id OR rule.prepared_by IS NOT DISTINCT FROM rule.reviewed_by
 OR (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original_secondary.id)<>(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction_secondary.id)
 OR EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction_secondary.id AND mirror.ordinal=line.ordinal LEFT JOIN finance_book_account_mappings mapping ON mapping.rule_id=rule.id AND mapping.primary_account_id=(SELECT account_id FROM finance_journal_lines primary_line WHERE primary_line.journal_id=original.id AND primary_line.ordinal=line.ordinal)
 WHERE line.journal_id=original_secondary.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR mapping.secondary_account_id IS DISTINCT FROM line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor)))))) reversal WHERE reversal.id=original.id AND reversal.company_id=original.company_id))"#;
const READ_SUPPLIER_CORRECTION_SOURCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_SOURCE, sql: SQL_READ_SUPPLIER_CORRECTION_SOURCE, bind_count: 2, scope: "holding" };

/// Native successor of the supplier correction read `finance_rd_supplier_correction_candidates`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_CANDIDATES: &str = "finance_rd_supplier_correction_candidates";
const SQL_READ_SUPPLIER_CORRECTION_CANDIDATES: &str = r#"SELECT DISTINCT original.id,original.amount_minor,original.bank_account,source_payment.payment_number,account.code||' · '||account.name bank_account_label,bank.external_id bank_reference,(account.status='active' AND bank.match_status IN ('unmatched','proposed') AND invoice.status IN ('posted','partially_paid') AND invoice.outstanding_minor>=original.amount_minor AND NOT EXISTS(SELECT 1 FROM command_receipts created JOIN finance_payments payment ON payment.id=created.record_id AND payment.status<>'voided' WHERE created.operation='finance.payment.create' AND created.authority_json::jsonb->>'companyId'=original.company_id AND created.result_json::jsonb->>'correctionPaymentId'=original.id)) eligible FROM (SELECT payment.id,payment.company_id,payment.party_id,payment.currency,payment.amount_minor,payment.bank_account,payment.status,payment.journal_id,allocation.invoice_id,instruction.bank_transaction_id,instruction.id instruction_id,batch.id batch_id
 FROM finance_payments payment JOIN finance_supplier_instructions instruction ON instruction.payment_id=payment.id AND instruction.status='confirmed'
 JOIN finance_supplier_batches batch ON batch.id=instruction.batch_id AND batch.company_id=payment.company_id AND batch.currency=payment.currency AND batch.status='exported'
 JOIN finance_allocations allocation ON allocation.payment_id=payment.id AND allocation.company_id=payment.company_id AND allocation.invoice_id=instruction.invoice_id AND allocation.amount_minor=payment.amount_minor AND allocation.base_invoice_minor=payment.amount_minor AND allocation.base_payment_minor=payment.amount_minor
 JOIN finance_invoices invoice ON invoice.id=allocation.invoice_id AND invoice.company_id=payment.company_id AND invoice.party_id=payment.party_id AND invoice.currency=payment.currency AND invoice.kind='payable'
 JOIN finance_journals journal ON journal.id=payment.journal_id AND journal.company_id=payment.company_id AND journal.currency=payment.currency AND journal.source_type='supplier_batch' AND journal.source_id=instruction.id AND journal.status IN ('posted','reversed')
 JOIN finance_charts chart ON chart.id=journal.chart_id AND chart.company_id=payment.company_id AND chart.base_currency=payment.currency
 JOIN command_receipts command ON command.record_id=instruction.id AND command.operation='finance.supplier_batch.confirm' AND command.actor_id=instruction.resolved_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'paymentId'=payment.id AND command.result_json::jsonb->>'journalId'=payment.journal_id
 WHERE payment.kind='payment' AND payment.status IN ('settled','voided') AND payment.amount_minor=instruction.amount_minor AND payment.amount_minor>0 AND payment.bank_account=batch.bank_account_id AND payment.created_by=batch.created_by AND payment.approved_by=batch.approved_by AND payment.released_by=batch.exported_by AND instruction.resolved_by=batch.exported_by
 AND NOT EXISTS(SELECT 1 FROM finance_allocations other WHERE other.payment_id=payment.id AND other.id<>allocation.id)) original JOIN (SELECT payment.id,payment.company_id,payment.journal_id original_journal_id,reversal.reversal_journal_id,reversal.fx_reversal_journal_id,command.command_id reverse_command_id
 FROM finance_payments payment JOIN finance_payment_reversals reversal ON reversal.payment_id=payment.id
 JOIN command_receipts command ON command.operation='finance.payment.reverse' AND command.record_id=payment.id AND command.actor_id=reversal.reversed_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'id'=payment.id AND command.result_json::jsonb->>'status'='voided' AND command.result_json::jsonb->>'reversalJournalId'=reversal.reversal_journal_id
 JOIN finance_journals original ON original.id=payment.journal_id AND original.company_id=payment.company_id AND original.status='reversed'
 JOIN finance_journals correction ON correction.id=reversal.reversal_journal_id AND correction.company_id=payment.company_id AND correction.chart_id=original.chart_id AND correction.currency=original.currency AND correction.source_type='payment_reversal' AND correction.source_id=payment.id AND correction.status='posted'
 JOIN finance_financial_events original_capture ON original_capture.journal_id=original.id AND original_capture.company_id=payment.company_id AND original_capture.source_type=original.source_type AND original_capture.source_id IS NOT DISTINCT FROM original.source_id AND original_capture.legacy_snapshot=0
 JOIN finance_financial_events correction_capture ON correction_capture.journal_id=correction.id AND correction_capture.company_id=payment.company_id AND correction_capture.source_type='payment_reversal' AND correction_capture.source_id=payment.id AND correction_capture.legacy_snapshot=0
 WHERE payment.status='voided' AND original.reversed_by=reversal.reversed_by AND original.reversed_at=reversal.reversed_at
 AND original_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=original.id)
 AND correction_capture.evidence_json::jsonb->'lines'=(SELECT jsonb_agg(to_jsonb(line) ORDER BY line.ordinal) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)>=2
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original.id)=(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction.id)
 AND NOT EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction.id AND mirror.ordinal=line.ordinal WHERE line.journal_id=original.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor,mirror.dimension_json) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor,line.dimension_json)))
 AND NOT EXISTS(SELECT 1 FROM finance_book_postings original_book LEFT JOIN finance_book_postings correction_book ON correction_book.primary_journal_id=correction.id AND correction_book.rule_id=original_book.rule_id AND correction_book.company_id=payment.company_id
 LEFT JOIN finance_journals original_secondary ON original_secondary.id=original_book.secondary_journal_id LEFT JOIN finance_journals correction_secondary ON correction_secondary.id=correction_book.secondary_journal_id
 LEFT JOIN finance_book_rules rule ON rule.id=original_book.rule_id WHERE original_book.primary_journal_id=original.id AND (original_book.company_id<>payment.company_id OR correction_book.secondary_journal_id IS NULL OR original_secondary.company_id IS DISTINCT FROM payment.company_id OR original_secondary.chart_id IS DISTINCT FROM correction_secondary.chart_id OR original_secondary.source_type IS DISTINCT FROM 'book_projection' OR original_secondary.source_id IS DISTINCT FROM original.id OR original_secondary.status IS DISTINCT FROM 'reversed' OR original_secondary.reversed_by IS DISTINCT FROM original.reversed_by OR original_secondary.reversed_at IS DISTINCT FROM original.reversed_at OR correction_secondary.source_type IS DISTINCT FROM 'book_projection' OR correction_secondary.source_id IS DISTINCT FROM correction.id OR correction_secondary.status IS DISTINCT FROM 'posted' OR rule.status IS DISTINCT FROM 'approved' OR rule.company_id IS DISTINCT FROM payment.company_id OR rule.primary_chart_id IS DISTINCT FROM original.chart_id OR rule.secondary_chart_id IS DISTINCT FROM original_secondary.chart_id OR rule.prepared_by IS NOT DISTINCT FROM rule.reviewed_by
 OR (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=original_secondary.id)<>(SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=correction_secondary.id)
 OR EXISTS(SELECT 1 FROM finance_journal_lines line LEFT JOIN finance_journal_lines mirror ON mirror.journal_id=correction_secondary.id AND mirror.ordinal=line.ordinal LEFT JOIN finance_book_account_mappings mapping ON mapping.rule_id=rule.id AND mapping.primary_account_id=(SELECT account_id FROM finance_journal_lines primary_line WHERE primary_line.journal_id=original.id AND primary_line.ordinal=line.ordinal)
 WHERE line.journal_id=original_secondary.id AND (mirror.id IS NULL OR mirror.account_id<>line.account_id OR mapping.secondary_account_id IS DISTINCT FROM line.account_id OR (mirror.debit_minor,mirror.credit_minor,mirror.base_debit_minor,mirror.base_credit_minor) IS DISTINCT FROM (line.credit_minor,line.debit_minor,line.base_credit_minor,line.base_debit_minor)))))) reversal ON reversal.id=original.id AND reversal.company_id=original.company_id JOIN (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owner_invoice ON owner_invoice.id=original.invoice_id AND owner_invoice.company_id=original.company_id JOIN finance_bank_transactions bank ON bank.id=original.bank_transaction_id AND bank.company_id=original.company_id JOIN finance_invoices invoice ON invoice.id=original.invoice_id AND invoice.company_id=original.company_id JOIN finance_payments source_payment ON source_payment.id=original.id AND source_payment.company_id=original.company_id JOIN finance_accounts account ON account.id=original.bank_account AND account.company_id=original.company_id WHERE original.invoice_id=? AND original.company_id=? ORDER BY source_payment.payment_number,original.id"#;
const READ_SUPPLIER_CORRECTION_CANDIDATES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_CANDIDATES, sql: SQL_READ_SUPPLIER_CORRECTION_CANDIDATES, bind_count: 2, scope: "holding" };

/// Native successor of the supplier correction read `finance_rd_supplier_correction_prepared`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_PREPARED: &str = "finance_rd_supplier_correction_prepared";
const SQL_READ_SUPPLIER_CORRECTION_PREPARED: &str = r#"SELECT DISTINCT payment.id,payment.payment_number,payment.status,created.result_json::jsonb->>'correctionPaymentId' original_id FROM command_receipts created JOIN finance_payments payment ON payment.id=created.record_id AND payment.company_id=? AND payment.created_by=created.actor_id JOIN finance_payments original ON original.id=created.result_json::jsonb->>'correctionPaymentId' AND original.company_id=payment.company_id WHERE created.operation='finance.payment.create' AND created.result_json::jsonb->>'id'=payment.id AND created.authority_json::jsonb->>'companyId'=? AND created.result_json::jsonb->>'settlementInvoiceId'=? AND original.id = ANY(string_to_array(?::text,',')) AND payment.status<>'voided' AND payment.kind='payment' AND payment.party_id=original.party_id AND payment.currency=original.currency AND payment.bank_account=original.bank_account AND payment.amount_minor=original.amount_minor AND NOT EXISTS(SELECT 1 FROM finance_allocations allocation WHERE allocation.payment_id=payment.id AND (allocation.company_id<>payment.company_id OR allocation.invoice_id<>?)) ORDER BY payment.payment_number,payment.id"#;
const READ_SUPPLIER_CORRECTION_PREPARED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_PREPARED, sql: SQL_READ_SUPPLIER_CORRECTION_PREPARED, bind_count: 5, scope: "holding" };
/// Native successor of the ledger reference read `finance_rd_ledger_account_references`.
pub const FINANCE_RD_LEDGER_ACCOUNT_REFERENCES: &str = "finance_rd_ledger_account_references";
const SQL_READ_LEDGER_ACCOUNT_REFERENCES: &str = r#"SELECT * FROM finance_accounts WHERE chart_id=? AND company_id=? ORDER BY code"#;
const READ_LEDGER_ACCOUNT_REFERENCES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LEDGER_ACCOUNT_REFERENCES, sql: SQL_READ_LEDGER_ACCOUNT_REFERENCES, bind_count: 2, scope: "holding" };

/// Native successor of the ledger reference read `finance_rd_ledger_period_references`.
pub const FINANCE_RD_LEDGER_PERIOD_REFERENCES: &str = "finance_rd_ledger_period_references";
const SQL_READ_LEDGER_PERIOD_REFERENCES: &str = r#"SELECT * FROM finance_periods WHERE company_id=? ORDER BY start_date DESC"#;
const READ_LEDGER_PERIOD_REFERENCES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LEDGER_PERIOD_REFERENCES, sql: SQL_READ_LEDGER_PERIOD_REFERENCES, bind_count: 1, scope: "holding" };
/// Native successor of the ledger journal read `finance_rd_ledger_journals_paged`.
pub const FINANCE_RD_LEDGER_JOURNALS_PAGED: &str = "finance_rd_ledger_journals_paged";
const SQL_READ_LEDGER_JOURNALS_PAGED: &str = r#"WITH finance_ledger_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT j.*,j.created_at::text page_key,COALESCE((SELECT SUM(debit_minor) FROM finance_journal_lines WHERE journal_id=j.id),0) debit,
        COALESCE((SELECT SUM(credit_minor) FROM finance_journal_lines WHERE journal_id=j.id),0) credit,(SELECT COUNT(*) FROM finance_journal_lines WHERE journal_id=j.id) line_count FROM finance_journals j
        WHERE j.chart_id=? AND j.company_id=? AND (? IN ('','all') OR j.status=?) AND (SELECT (NOT (EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=j.id AND initial_finance_document.company_id=j.company_id AND (EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=initial_finance_document.company_id WHERE b.secondary_journal_id=initial_finance_document.id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_initialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT book.primary_journal_id,initial_finance_document.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=initial_finance_document.id AND book.company_id=initial_finance_document.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_manufacturingInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT book.primary_journal_id,initial_finance_document.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=initial_finance_document.id AND book.company_id=initial_finance_document.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_posInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT book.primary_journal_id,initial_finance_document.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=initial_finance_document.id AND book.company_id=initial_finance_document.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_serviceInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id)))) OR (?::boolean AND (CASE WHEN EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_serviceInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) THEN (EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN (SELECT receipt.command_id,receipt.record_id company_id,receipt.request_hash,receipt.result_json::jsonb->'_servicePartsPostingSetup' source_proof,receipt.result_json::jsonb->'_servicePartsPostingSetup'->'mapping' mapping
 FROM command_receipts receipt WHERE to_regclass('commerce_service_parts_posting_sources') IS NOT NULL
 AND receipt.operation IN ('commerce.service-parts-posting-setup.initialize','commerce.service-parts-posting-setup.confirm-existing')
 AND receipt.authority_json::jsonb->>'companyId'=receipt.record_id AND receipt.result_json::jsonb->>'id'=receipt.record_id AND receipt.result_json::jsonb->>'version'='1'
 AND receipt.result_json::jsonb->>'status'=CASE receipt.operation WHEN 'commerce.service-parts-posting-setup.initialize' THEN 'configured' ELSE 'confirmed-existing' END
 AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'kind'='service-parts-posting-setup' AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'companyId'=receipt.record_id AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'commandId'=receipt.command_id AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->'mapping'->>'company_id'=receipt.record_id) goods ON goods.command_id=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'serviceSetupCommandId' AND goods.company_id=c.company_id AND goods.request_hash=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'serviceSetupRequestHash'
 AND goods.mapping->>'chart_id'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'chartId' AND goods.mapping->>'inventory_account_id'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'inventoryAccountId' AND goods.mapping->>'currency'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'currency' 
 WHERE to_regclass('inventory_service_initial_physical_sources') IS NOT NULL AND NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_posInitialPhysicalStockCount') AND jsonb_exists(receipt.result_json::jsonb,'_serviceInitialPhysicalStockCount') AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'kind'='service-initial-physical-stock-count'
 AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'companyId'=c.company_id
 AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'
 AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL
 AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0
 WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)
 AND EXISTS(SELECT 1 FROM (WITH terminals AS(
 SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,
 event.reviewed_version+1 terminal_version,command.command_id
 FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id
 AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id
 FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id
 AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(
 WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION
 SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,
 source.expected_target_version previous_version,source.expected_target_version+1 next_version,
 command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image
 FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'
 JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id
 AND command.authority_json::jsonb->>'companyId'=source.company_id
 WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND
 ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'
 AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)
 OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'
 AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version
 AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id
 AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')
 WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='service' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='service-parts-assets' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='service' AND parent.package_version IN (1)))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='service' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) WHEN EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_posInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) THEN (EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_posInitialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN command_receipts goods ON goods.command_id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posSetupCommandId' AND goods.record_id=c.company_id AND goods.operation='commerce.pos-posting-setup.initialize' AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'status'='configured' AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posSetupRequestHash'
 JOIN pos_receipts bootstrap ON bootstrap.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapReceiptId' AND bootstrap.company_id=c.company_id AND bootstrap.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapRequestHash'
 JOIN pos_audit bootstrap_audit ON bootstrap_audit.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapAuditId' AND bootstrap_audit.company_id=c.company_id AND bootstrap_audit.record_id=c.company_id AND bootstrap_audit.operation='settings.bootstrap' AND bootstrap_audit.branch_id IS NULL AND bootstrap_audit.details_json::jsonb->'result'=bootstrap.result_json::jsonb AND bootstrap.result_json::jsonb->>'id'=c.company_id AND bootstrap.result_json::jsonb->>'warehouseId'=c.warehouse_id
 JOIN pos_receipts approval ON approval.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalReceiptId' AND approval.company_id=c.company_id AND approval.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalRequestHash'
 JOIN pos_audit approval_audit ON approval_audit.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalAuditId' AND approval_audit.company_id=c.company_id AND approval_audit.record_id=c.company_id AND approval_audit.operation='accounting.approve' AND approval_audit.branch_id IS NULL AND approval_audit.actor_id<>bootstrap_audit.actor_id AND approval_audit.details_json::jsonb->'result'=approval.result_json::jsonb AND approval.result_json::jsonb->>'id'=c.company_id AND approval.result_json::jsonb->>'state'='approved'
 WHERE to_regclass('inventory_pos_initial_physical_sources') IS NOT NULL AND jsonb_exists(receipt.result_json::jsonb,'_posInitialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount')
 AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'kind'='pos-initial-physical-stock-count' AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'companyId'=c.company_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1' AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0
 WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)
 AND EXISTS(SELECT 1 FROM (WITH terminals AS(
 SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,
 event.reviewed_version+1 terminal_version,command.command_id
 FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id
 AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id
 FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id
 AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(
 WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION
 SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,
 source.expected_target_version previous_version,source.expected_target_version+1 next_version,
 command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image
 FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'
 JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id
 AND command.authority_json::jsonb->>'companyId'=source.company_id
 WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND
 ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'
 AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)
 OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'
 AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version
 AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id
 AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')
 WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) WHEN EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_manufacturingInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) THEN (EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN (SELECT r.* FROM command_receipts r WHERE
 (r.operation='commerce.manufacturing-posting-setup.initialize' AND r.result_json::jsonb->>'id'=r.record_id AND r.result_json::jsonb->>'status'='configured' AND r.result_json::jsonb->>'version'='1' AND r.authority_json::jsonb->>'companyId'=r.record_id)
 OR (r.operation='commerce.manufacturing-posting-setup.confirm-existing' AND jsonb_exists(r.result_json::jsonb,'_manufacturingExistingPostingSetup')
 AND r.authority_json::jsonb->>'companyId'=r.record_id AND r.result_json::jsonb->>'id'=r.record_id AND r.result_json::jsonb->>'status'='confirmed-existing' AND r.result_json::jsonb->>'version'='1'
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'kind'='manufacturing-existing-posting-setup'
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'companyId'=r.record_id
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'confirmationCommandId'=r.command_id
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'company_id'=r.record_id)) goods ON goods.command_id=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'manufacturingSetupCommandId' AND goods.record_id=c.company_id AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'manufacturingSetupRequestHash'
 AND (goods.operation='commerce.manufacturing-posting-setup.initialize' OR goods.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'chart_id'=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'chartId' AND goods.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'inventory_account_id'=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'inventoryAccountId')
 WHERE NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount') AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'kind'='manufacturing-initial-physical-stock-count'
 AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'companyId'=c.company_id
 AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'
 AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL
 AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0
 WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)
 AND EXISTS(SELECT 1 FROM (WITH terminals AS(
 SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,
 event.reviewed_version+1 terminal_version,command.command_id
 FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id
 AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id
 FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id
 AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(
 WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION
 SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,
 source.expected_target_version previous_version,source.expected_target_version+1 next_version,
 command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image
 FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'
 JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id
 AND command.authority_json::jsonb->>'companyId'=source.company_id
 WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND
 ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'
 AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)
 OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'
 AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version
 AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id
 AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')
 WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) ELSE EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=j.id AND initial_finance_document.company_id=j.company_id AND EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=initial_finance_document.company_id WHERE b.secondary_journal_id=initial_finance_document.id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_initialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN command_receipts goods ON goods.command_id=receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'goodsSetupCommandId' AND goods.operation='commerce.sales-goods-posting-setup.initialize' AND goods.record_id=c.company_id AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'status'='configured' AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'goodsSetupRequestHash'
 WHERE jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'kind'='initial-physical-stock-count'
 AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'companyId'=c.company_id
 AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'
 AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL
 AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) END))) FROM finance_ledger_clock)"#;
const READ_LEDGER_JOURNALS_PAGED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LEDGER_JOURNALS_PAGED, sql: SQL_READ_LEDGER_JOURNALS_PAGED, bind_count: 5, scope: "holding" };

/// Native successor of the ledger journal read `finance_rd_ledger_journals`.
pub const FINANCE_RD_LEDGER_JOURNALS: &str = "finance_rd_ledger_journals";
const SQL_READ_LEDGER_JOURNALS: &str = r#"WITH finance_ledger_clock AS MATERIALIZED(SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT j.*,COALESCE(SUM(l.debit_minor),0) debit,COALESCE(SUM(l.credit_minor),0) credit,COUNT(l.id) line_count FROM finance_journals j LEFT JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.chart_id=? AND j.company_id=? AND (SELECT (NOT (EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=j.id AND initial_finance_document.company_id=j.company_id AND (EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=initial_finance_document.company_id WHERE b.secondary_journal_id=initial_finance_document.id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_initialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT book.primary_journal_id,initial_finance_document.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=initial_finance_document.id AND book.company_id=initial_finance_document.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_manufacturingInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT book.primary_journal_id,initial_finance_document.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=initial_finance_document.id AND book.company_id=initial_finance_document.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_posInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) OR EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT book.primary_journal_id,initial_finance_document.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=initial_finance_document.id AND book.company_id=initial_finance_document.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_serviceInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id)))) OR (?::boolean AND (CASE WHEN EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_serviceInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) THEN (EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN (SELECT receipt.command_id,receipt.record_id company_id,receipt.request_hash,receipt.result_json::jsonb->'_servicePartsPostingSetup' source_proof,receipt.result_json::jsonb->'_servicePartsPostingSetup'->'mapping' mapping
 FROM command_receipts receipt WHERE to_regclass('commerce_service_parts_posting_sources') IS NOT NULL
 AND receipt.operation IN ('commerce.service-parts-posting-setup.initialize','commerce.service-parts-posting-setup.confirm-existing')
 AND receipt.authority_json::jsonb->>'companyId'=receipt.record_id AND receipt.result_json::jsonb->>'id'=receipt.record_id AND receipt.result_json::jsonb->>'version'='1'
 AND receipt.result_json::jsonb->>'status'=CASE receipt.operation WHEN 'commerce.service-parts-posting-setup.initialize' THEN 'configured' ELSE 'confirmed-existing' END
 AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'kind'='service-parts-posting-setup' AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'companyId'=receipt.record_id AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->>'commandId'=receipt.command_id AND receipt.result_json::jsonb->'_servicePartsPostingSetup'->'mapping'->>'company_id'=receipt.record_id) goods ON goods.command_id=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'serviceSetupCommandId' AND goods.company_id=c.company_id AND goods.request_hash=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'serviceSetupRequestHash'
 AND goods.mapping->>'chart_id'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'chartId' AND goods.mapping->>'inventory_account_id'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'inventoryAccountId' AND goods.mapping->>'currency'=receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'currency' 
 WHERE to_regclass('inventory_service_initial_physical_sources') IS NOT NULL AND NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_posInitialPhysicalStockCount') AND jsonb_exists(receipt.result_json::jsonb,'_serviceInitialPhysicalStockCount') AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'kind'='service-initial-physical-stock-count'
 AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'companyId'=c.company_id
 AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_serviceInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'
 AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL
 AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0
 WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)
 AND EXISTS(SELECT 1 FROM (WITH terminals AS(
 SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,
 event.reviewed_version+1 terminal_version,command.command_id
 FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id
 AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id
 FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id
 AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(
 WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION
 SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,
 source.expected_target_version previous_version,source.expected_target_version+1 next_version,
 command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image
 FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'
 JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id
 AND command.authority_json::jsonb->>'companyId'=source.company_id
 WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND
 ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'
 AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)
 OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'
 AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version
 AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id
 AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')
 WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='service' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='service-parts-assets' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='service' AND parent.package_version IN (1)))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='service' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) WHEN EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_posInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) THEN (EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_posInitialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN command_receipts goods ON goods.command_id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posSetupCommandId' AND goods.record_id=c.company_id AND goods.operation='commerce.pos-posting-setup.initialize' AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'status'='configured' AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posSetupRequestHash'
 JOIN pos_receipts bootstrap ON bootstrap.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapReceiptId' AND bootstrap.company_id=c.company_id AND bootstrap.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapRequestHash'
 JOIN pos_audit bootstrap_audit ON bootstrap_audit.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posBootstrapAuditId' AND bootstrap_audit.company_id=c.company_id AND bootstrap_audit.record_id=c.company_id AND bootstrap_audit.operation='settings.bootstrap' AND bootstrap_audit.branch_id IS NULL AND bootstrap_audit.details_json::jsonb->'result'=bootstrap.result_json::jsonb AND bootstrap.result_json::jsonb->>'id'=c.company_id AND bootstrap.result_json::jsonb->>'warehouseId'=c.warehouse_id
 JOIN pos_receipts approval ON approval.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalReceiptId' AND approval.company_id=c.company_id AND approval.request_hash=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalRequestHash'
 JOIN pos_audit approval_audit ON approval_audit.id=receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'posApprovalAuditId' AND approval_audit.company_id=c.company_id AND approval_audit.record_id=c.company_id AND approval_audit.operation='accounting.approve' AND approval_audit.branch_id IS NULL AND approval_audit.actor_id<>bootstrap_audit.actor_id AND approval_audit.details_json::jsonb->'result'=approval.result_json::jsonb AND approval.result_json::jsonb->>'id'=c.company_id AND approval.result_json::jsonb->>'state'='approved'
 WHERE to_regclass('inventory_pos_initial_physical_sources') IS NOT NULL AND jsonb_exists(receipt.result_json::jsonb,'_posInitialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND NOT jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount')
 AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'kind'='pos-initial-physical-stock-count' AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'companyId'=c.company_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_posInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1' AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0
 WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)
 AND EXISTS(SELECT 1 FROM (WITH terminals AS(
 SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,
 event.reviewed_version+1 terminal_version,command.command_id
 FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id
 AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id
 FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id
 AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(
 WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION
 SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,
 source.expected_target_version previous_version,source.expected_target_version+1 next_version,
 command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image
 FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'
 JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id
 AND command.authority_json::jsonb->>'companyId'=source.company_id
 WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND
 ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'
 AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)
 OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'
 AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version
 AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id
 AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')
 WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) WHEN EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT c.company_id,c.journal_id id FROM inventory_counts c JOIN (SELECT record_id id,authority_json::jsonb->>'companyId' company_id FROM command_receipts WHERE operation='inventory.count.create' AND jsonb_exists(result_json::jsonb,'_manufacturingInitialPhysicalStockCount')) marker ON marker.id=c.id WHERE c.journal_id IS NOT NULL) marker ON marker.id=root.id AND marker.company_id=root.company_id) THEN (EXISTS(SELECT 1 FROM (SELECT j.id,j.company_id UNION SELECT book.primary_journal_id,j.company_id FROM finance_book_postings book WHERE book.secondary_journal_id=j.id AND book.company_id=j.company_id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN (SELECT r.* FROM command_receipts r WHERE
 (r.operation='commerce.manufacturing-posting-setup.initialize' AND r.result_json::jsonb->>'id'=r.record_id AND r.result_json::jsonb->>'status'='configured' AND r.result_json::jsonb->>'version'='1' AND r.authority_json::jsonb->>'companyId'=r.record_id)
 OR (r.operation='commerce.manufacturing-posting-setup.confirm-existing' AND jsonb_exists(r.result_json::jsonb,'_manufacturingExistingPostingSetup')
 AND r.authority_json::jsonb->>'companyId'=r.record_id AND r.result_json::jsonb->>'id'=r.record_id AND r.result_json::jsonb->>'status'='confirmed-existing' AND r.result_json::jsonb->>'version'='1'
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'kind'='manufacturing-existing-posting-setup'
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'companyId'=r.record_id
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->>'confirmationCommandId'=r.command_id
 AND r.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'company_id'=r.record_id)) goods ON goods.command_id=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'manufacturingSetupCommandId' AND goods.record_id=c.company_id AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'manufacturingSetupRequestHash'
 AND (goods.operation='commerce.manufacturing-posting-setup.initialize' OR goods.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'chart_id'=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'chartId' AND goods.result_json::jsonb->'_manufacturingExistingPostingSetup'->'mapping'->>'inventory_account_id'=receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'inventoryAccountId')
 WHERE NOT jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND jsonb_exists(receipt.result_json::jsonb,'_manufacturingInitialPhysicalStockCount') AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'kind'='manufacturing-initial-physical-stock-count'
 AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'companyId'=c.company_id
 AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_manufacturingInitialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'
 AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL
 AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0
 WHERE c.net_value_minor>0 AND c.net_value_minor=(SELECT sum(line.counted_value_minor-line.snapshot_value_minor) FROM inventory_count_lines line WHERE line.count_id=c.id)
 AND (SELECT count(*) FROM finance_journal_lines line WHERE line.journal_id=j.id)=2
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'inventoryAccountId' AND line.debit_minor=c.net_value_minor AND line.credit_minor=0)
 AND EXISTS(SELECT 1 FROM finance_journal_lines line WHERE line.journal_id=j.id AND line.account_id=source.source_proof->>'varianceAccountId' AND line.credit_minor=c.net_value_minor AND line.debit_minor=0)
 AND EXISTS(SELECT 1 FROM (WITH terminals AS(
 SELECT 'count'::text kind,count.id,count.company_id,count.status,count.version,
 event.reviewed_version+1 terminal_version,command.command_id
 FROM inventory_counts count JOIN inventory_count_decisions event ON event.count_id=count.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=count.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.count.'||event.action AND command.authority_json::jsonb->>'companyId'=count.company_id
 AND command.result_json::jsonb->>'status'=count.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE count.status IN ('posted','cancelled','rejected') AND event.action=CASE count.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 UNION ALL SELECT 'landed-cost',cost.id,cost.company_id,cost.status,cost.version,event.reviewed_version+1,command.command_id
 FROM inventory_landed_costs cost JOIN inventory_landed_cost_events event ON event.landed_cost_id=cost.id
 JOIN command_receipts command ON command.command_id=event.command_id AND command.record_id=cost.id AND command.actor_id=event.actor_id
 AND command.operation='inventory.landed_cost.'||event.action AND command.authority_json::jsonb->>'companyId'=cost.company_id
 AND command.result_json::jsonb->>'status'=cost.status AND command.result_json::jsonb->>'version'=(event.reviewed_version+1)::text
 WHERE cost.status IN ('posted','cancelled','rejected') AND event.action=CASE cost.status WHEN 'posted' THEN 'post' WHEN 'rejected' THEN 'reject' ELSE 'cancel' END
 ) SELECT terminal.* FROM terminals terminal WHERE terminal.terminal_version<=terminal.version AND EXISTS(
 WITH RECURSIVE versions(version) AS(SELECT terminal.terminal_version UNION
 SELECT binding.next_version FROM versions JOIN (SELECT source.company_id,source.target_type,source.target_id,
 source.expected_target_version previous_version,source.expected_target_version+1 next_version,
 command.command_id,to_jsonb(event) event_image,to_jsonb(source) set_image
 FROM attachment_sets source JOIN attachment_events event ON event.company_id=source.company_id AND event.set_id=source.id AND event.action='set.bound'
 JOIN command_receipts command ON command.command_id=source.bound_command_id AND command.record_id=source.target_id AND command.actor_id=event.actor_id
 AND command.authority_json::jsonb->>'companyId'=source.company_id
 WHERE source.state='bound' AND event.details_json::jsonb->>'bindingId'=source.target_id AND
 ((command.operation='attachment.record.bind' AND source.component_kind='record' AND event.details_json::jsonb->>'bindingType'='record_document'
 AND command.result_json::jsonb->>'setId'=source.id AND command.result_json::jsonb->>'version'=(source.expected_target_version+1)::text)
 OR(command.operation='attachment.compatibility.bind' AND event.details_json::jsonb->>'bindingType'='legacy_upload_adapter'
 AND command.result_json::jsonb->>'attachmentSetId'=source.id AND command.result_json::jsonb->>'ownerVersion'=(source.expected_target_version+1)::text))) binding ON binding.previous_version=versions.version
 AND binding.company_id=terminal.company_id AND binding.target_id=terminal.id
 AND (terminal.kind='count' AND binding.target_type IN ('stock_count','inventory_stock_count') OR terminal.kind='landed-cost' AND binding.target_type='landed_cost')
 WHERE binding.next_version<=terminal.version) SELECT 1 FROM versions WHERE version=terminal.version)) terminal WHERE terminal.kind='count' AND terminal.id=c.id AND terminal.company_id=c.company_id AND terminal.status=c.status AND terminal.version=c.version)) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=j.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=j.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) ELSE EXISTS(SELECT 1 FROM finance_journals initial_finance_document WHERE initial_finance_document.id=j.id AND initial_finance_document.company_id=j.company_id AND EXISTS(SELECT 1 FROM (SELECT initial_finance_document.id,initial_finance_document.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=initial_finance_document.company_id WHERE b.secondary_journal_id=initial_finance_document.id) root JOIN (SELECT source.company_id,c.journal_id id FROM (SELECT c.id,c.company_id,c.branch_id,c.warehouse_id,line.product_id,receipt.command_id source_command_id,receipt.result_json::jsonb->'_initialPhysicalStockCount' source_proof
 FROM inventory_counts c JOIN command_receipts receipt ON receipt.operation='inventory.count.create' AND receipt.record_id=c.id AND c.id='count-'||receipt.command_id AND receipt.actor_id=c.created_by AND receipt.authority_json::jsonb->>'companyId'=c.company_id
 JOIN inventory_count_lines line ON line.count_id=c.id
 JOIN command_receipts goods ON goods.command_id=receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'goodsSetupCommandId' AND goods.operation='commerce.sales-goods-posting-setup.initialize' AND goods.record_id=c.company_id AND goods.authority_json::jsonb->>'companyId'=c.company_id AND goods.result_json::jsonb->>'id'=c.company_id AND goods.result_json::jsonb->>'status'='configured' AND goods.result_json::jsonb->>'version'='1' AND goods.request_hash=receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'goodsSetupRequestHash'
 WHERE jsonb_exists(receipt.result_json::jsonb,'_initialPhysicalStockCount') AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'kind'='initial-physical-stock-count'
 AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'countId'=c.id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'companyId'=c.company_id
 AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'branchId'=c.branch_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'warehouseId'=c.warehouse_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'productId'=line.product_id AND receipt.result_json::jsonb->'_initialPhysicalStockCount'->>'countCommandId'=receipt.command_id
 AND receipt.result_json::jsonb->>'id'=c.id AND receipt.result_json::jsonb->>'status'='draft' AND receipt.result_json::jsonb->>'version'='1'
 AND line.snapshot_quantity_milli=0 AND line.snapshot_value_minor=0 AND line.snapshot_version=0 AND c.quality_hold_id IS NULL
 AND (SELECT count(*) FROM inventory_count_lines actual WHERE actual.count_id=c.id)=1) source JOIN inventory_counts c ON c.id=source.id AND c.company_id=source.company_id AND c.status='posted' JOIN finance_journals j ON j.id=c.journal_id AND j.company_id=c.company_id AND j.chart_id=source.source_proof->>'chartId' AND j.currency=source.source_proof->>'currency' AND j.source_type='stock_count' AND j.source_id=c.id AND j.status='posted' AND j.is_opening=0) source ON source.id=root.id AND source.company_id=root.company_id) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pos' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='pms' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1)) OR (EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='manufacturing' AND purchase.package_version=1))) AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=initial_finance_document.company_id AND starts_at<=finance_ledger_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=initial_finance_document.company_id AND retained_at<=finance_ledger_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1))) AND TRUE AND TRUE AND TRUE) END))) FROM finance_ledger_clock) GROUP BY j.id ORDER BY j.created_at DESC,j.id"#;
const READ_LEDGER_JOURNALS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LEDGER_JOURNALS, sql: SQL_READ_LEDGER_JOURNALS, bind_count: 3, scope: "holding" };
/// Native successor of the workflow document read `finance_rd_workflow_document_invoice`.
pub const FINANCE_RD_WORKFLOW_DOCUMENT_INVOICE: &str = "finance_rd_workflow_document_invoice";
const SQL_READ_WORKFLOW_DOCUMENT_INVOICE: &str = r#"SELECT * FROM finance_invoices WHERE id=? AND company_id=?"#;
const READ_WORKFLOW_DOCUMENT_INVOICE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_DOCUMENT_INVOICE, sql: SQL_READ_WORKFLOW_DOCUMENT_INVOICE, bind_count: 2, scope: "holding" };

/// Native successor of the workflow document read `finance_rd_workflow_document_journal`.
pub const FINANCE_RD_WORKFLOW_DOCUMENT_JOURNAL: &str = "finance_rd_workflow_document_journal";
const SQL_READ_WORKFLOW_DOCUMENT_JOURNAL: &str = r#"SELECT * FROM finance_journals WHERE id=? AND company_id=?"#;
const READ_WORKFLOW_DOCUMENT_JOURNAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_DOCUMENT_JOURNAL, sql: SQL_READ_WORKFLOW_DOCUMENT_JOURNAL, bind_count: 2, scope: "holding" };

/// Native successor of the workflow document read `finance_rd_workflow_page_invoice`.
pub const FINANCE_RD_WORKFLOW_PAGE_INVOICE: &str = "finance_rd_workflow_page_invoice";
const SQL_READ_WORKFLOW_PAGE_INVOICE: &str = r#"SELECT * FROM finance_invoices WHERE company_id=? AND id>? ORDER BY id LIMIT 100"#;
const READ_WORKFLOW_PAGE_INVOICE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_PAGE_INVOICE, sql: SQL_READ_WORKFLOW_PAGE_INVOICE, bind_count: 2, scope: "holding" };

/// Native successor of the workflow document read `finance_rd_workflow_page_journal`.
pub const FINANCE_RD_WORKFLOW_PAGE_JOURNAL: &str = "finance_rd_workflow_page_journal";
const SQL_READ_WORKFLOW_PAGE_JOURNAL: &str = r#"SELECT * FROM finance_journals WHERE company_id=? AND id>? ORDER BY id LIMIT 100"#;
const READ_WORKFLOW_PAGE_JOURNAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_PAGE_JOURNAL, sql: SQL_READ_WORKFLOW_PAGE_JOURNAL, bind_count: 2, scope: "holding" };

/// Native successor of the workflow document read `finance_rd_workflow_reference_invoice`.
pub const FINANCE_RD_WORKFLOW_REFERENCE_INVOICE: &str = "finance_rd_workflow_reference_invoice";
const SQL_READ_WORKFLOW_REFERENCE_INVOICE: &str = r#"SELECT * FROM finance_invoices WHERE company_id=? AND NOT erpx_finance_field_invoice_owned(id,company_id) ORDER BY updated_at DESC"#;
const READ_WORKFLOW_REFERENCE_INVOICE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_REFERENCE_INVOICE, sql: SQL_READ_WORKFLOW_REFERENCE_INVOICE, bind_count: 1, scope: "holding" };

/// Native successor of the workflow document read `finance_rd_workflow_reference_journal`.
pub const FINANCE_RD_WORKFLOW_REFERENCE_JOURNAL: &str = "finance_rd_workflow_reference_journal";
const SQL_READ_WORKFLOW_REFERENCE_JOURNAL: &str = r#"SELECT * FROM finance_journals WHERE company_id=? AND NOT erpx_finance_field_journal_owned(id,company_id) ORDER BY created_at DESC"#;
const READ_WORKFLOW_REFERENCE_JOURNAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_REFERENCE_JOURNAL, sql: SQL_READ_WORKFLOW_REFERENCE_JOURNAL, bind_count: 1, scope: "holding" };
/// Native successor of the tax signature read `finance_rd_tax_signature_identity_image`.
pub const FINANCE_RD_TAX_SIGNATURE_IDENTITY_IMAGE: &str = "finance_rd_tax_signature_identity_image";
const SQL_READ_TAX_SIGNATURE_IDENTITY_IMAGE: &str = r#"SELECT (to_jsonb(identity))::text image FROM finance_tax_identities identity WHERE identity.id=? AND identity.company_id=?"#;
const READ_TAX_SIGNATURE_IDENTITY_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SIGNATURE_IDENTITY_IMAGE, sql: SQL_READ_TAX_SIGNATURE_IDENTITY_IMAGE, bind_count: 2, scope: "holding" };

/// Native successor of the tax signature read `finance_rd_tax_signature_approval_image`.
pub const FINANCE_RD_TAX_SIGNATURE_APPROVAL_IMAGE: &str = "finance_rd_tax_signature_approval_image";
const SQL_READ_TAX_SIGNATURE_APPROVAL_IMAGE: &str = r#"SELECT (to_jsonb(identity)-ARRAY['status','reviewed_by','review_reason','reviewed_at','signature_link_id','signature_sha256','signature_media_type','signature_data_uri','version','updated_at']::text[])::text image FROM finance_tax_identities identity WHERE identity.id=? AND identity.company_id=?"#;
const READ_TAX_SIGNATURE_APPROVAL_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SIGNATURE_APPROVAL_IMAGE, sql: SQL_READ_TAX_SIGNATURE_APPROVAL_IMAGE, bind_count: 2, scope: "holding" };

/// Native successor of the tax signature read `finance_rd_tax_signature_identity_version`.
pub const FINANCE_RD_TAX_SIGNATURE_IDENTITY_VERSION: &str = "finance_rd_tax_signature_identity_version";
const SQL_READ_TAX_SIGNATURE_IDENTITY_VERSION: &str = r#"SELECT version FROM finance_tax_identities WHERE id=? AND company_id=?"#;
const READ_TAX_SIGNATURE_IDENTITY_VERSION: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SIGNATURE_IDENTITY_VERSION, sql: SQL_READ_TAX_SIGNATURE_IDENTITY_VERSION, bind_count: 2, scope: "holding" };

/// Native successor of the tax signature read `finance_rd_tax_signature_actor_scope`.
pub const FINANCE_RD_TAX_SIGNATURE_ACTOR_SCOPE: &str = "finance_rd_tax_signature_actor_scope";
const SQL_READ_TAX_SIGNATURE_ACTOR_SCOPE: &str = r#"SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)"#;
const READ_TAX_SIGNATURE_ACTOR_SCOPE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SIGNATURE_ACTOR_SCOPE, sql: SQL_READ_TAX_SIGNATURE_ACTOR_SCOPE, bind_count: 19, scope: "holding" };

/// Native successor of the tax signature read `finance_rd_tax_signature_actor_scope_context`.
pub const FINANCE_RD_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT: &str = "finance_rd_tax_signature_actor_scope_context";
const SQL_READ_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT: &str = r#"SELECT 1 FROM(SELECT ?::text company_id,?::text branch_id,?::text department_id)workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=workforce_actor_scope.company_id AND (?::integer IS NULL OR g.version=?) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND (?::integer IS NULL OR role.published_revision=?)))
 AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=? AND company_id=? AND user_id=?)
 AND (?::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=? AND user_id=?),0)=?)
 AND (?::bigint IS NULL OR ?::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=? AND c.company_id=? AND c.user_id=? AND c.assignment_id=? AND c.revision=? AND c.assignment_version=? AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)"#;
const READ_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT, sql: SQL_READ_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT, bind_count: 25, scope: "holding" };
/// Native successor of the refund bank read `finance_rd_refund_bank_plain`.
pub const FINANCE_RD_REFUND_BANK_PLAIN: &str = "finance_rd_refund_bank_plain";
const SQL_READ_REFUND_BANK_PLAIN: &str = r#"SELECT t.*,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.company_id=? AND t.currency=? AND t.match_status IN ('unmatched','proposed') ORDER BY t.transaction_date DESC LIMIT 200"#;
const READ_REFUND_BANK_PLAIN: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_BANK_PLAIN, sql: SQL_READ_REFUND_BANK_PLAIN, bind_count: 2, scope: "holding" };

/// Native successor of the refund bank read `finance_rd_refund_bank_relevant`.
pub const FINANCE_RD_REFUND_BANK_RELEVANT: &str = "finance_rd_refund_bank_relevant";
const SQL_READ_REFUND_BANK_RELEVANT: &str = r#"SELECT t.*,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.company_id=? AND t.currency=? AND t.match_status IN ('unmatched','proposed') AND s.bank_account = ANY(string_to_array(?::text,',')) AND t.amount_minor*? BETWEEN 1 AND ? ORDER BY t.transaction_date DESC LIMIT 200"#;
const READ_REFUND_BANK_RELEVANT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_BANK_RELEVANT, sql: SQL_READ_REFUND_BANK_RELEVANT, bind_count: 5, scope: "holding" };
/// Native successor of the refund obligation read `finance_rd_refund_obligation_work`.
pub const FINANCE_RD_REFUND_OBLIGATION_WORK: &str = "finance_rd_refund_obligation_work";
const SQL_READ_REFUND_OBLIGATION_WORK: &str = r#"WITH refund_work_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint now_ms) SELECT o.*,COALESCE(r.number,c.number) return_number,p.name party_name,r.order_id,COALESCE(r.requested_by,c.prepared_by) return_requested_by,(SELECT COUNT(*) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status='unknown') uncertain_count,(SELECT COUNT(*) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status IN ('exported','unknown') AND i.prepared_by<>?) reviewable_exceptions FROM finance_refund_obligations o LEFT JOIN (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r ON r.id=o.return_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id JOIN finance_parties p ON p.id=o.party_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) AND (SELECT (((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=o.company_id AND starts_at<=refund_work_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=o.company_id AND retained_at<=refund_work_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))) OR EXISTS(SELECT 1 FROM finance_refund_obligations d WHERE d.id=o.id AND d.company_id=o.company_id AND ((((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=o.company_id AND starts_at<=refund_work_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=o.company_id AND retained_at<=refund_work_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='sales' AND purchase.package_version=1))) AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id) root JOIN (SELECT b.company_id,b.id FROM finance_refund_obligations b JOIN (SELECT r.* FROM commerce_returns r JOIN commerce_orders o ON o.id=r.order_id AND o.company_id=r.company_id AND o.kind='sales' JOIN commerce_fulfillments f ON f.id=r.fulfillment_id AND f.order_id=o.id AND f.invoice_id=r.invoice_id JOIN (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='receivable' WHERE o.kind='sales') owned_invoice ON owned_invoice.id=r.invoice_id AND owned_invoice.company_id=r.company_id WHERE r.kind='customer_return' AND r.status IN ('approved','posted')) r ON r.id=b.return_id AND r.company_id=b.company_id AND r.invoice_id=b.invoice_id AND r.credit_journal_id=b.source_credit_journal_id WHERE r.status='posted' AND b.billing_correction_id IS NULL) owner_source ON owner_source.id=root.id AND owner_source.company_id=root.company_id)) OR (((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=o.company_id AND starts_at<=refund_work_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=o.company_id AND retained_at<=refund_work_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='supply' AND purchase.package_version=1))) AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id) root JOIN (SELECT b.company_id,b.id FROM finance_refund_obligations b JOIN (SELECT r.* FROM commerce_returns r JOIN commerce_orders o ON o.id=r.order_id AND o.company_id=r.company_id AND o.kind='purchase' JOIN commerce_fulfillments f ON f.id=r.fulfillment_id AND f.order_id=o.id AND f.invoice_id=r.invoice_id JOIN (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') owned_invoice ON owned_invoice.id=r.invoice_id AND owned_invoice.company_id=r.company_id WHERE r.kind='supplier_return' AND r.status IN ('approved','posted')) r ON r.id=b.return_id AND r.company_id=b.company_id AND r.invoice_id=b.invoice_id AND r.credit_journal_id=b.source_credit_journal_id WHERE r.status='posted' AND b.billing_correction_id IS NULL) owner_source ON owner_source.id=root.id AND owner_source.company_id=root.company_id))))) FROM refund_work_clock) ORDER BY o.updated_at DESC"#;
const READ_REFUND_OBLIGATION_WORK: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_OBLIGATION_WORK, sql: SQL_READ_REFUND_OBLIGATION_WORK, bind_count: 6, scope: "holding" };

/// Native successor of the refund obligation read `finance_rd_refund_obligation_all`.
pub const FINANCE_RD_REFUND_OBLIGATION_ALL: &str = "finance_rd_refund_obligation_all";
const SQL_READ_REFUND_OBLIGATION_ALL: &str = r#"SELECT o.*,COALESCE(r.number,c.number) return_number,p.name party_name,r.order_id,COALESCE(r.requested_by,c.prepared_by) return_requested_by,(SELECT COUNT(*) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status='unknown') uncertain_count,(SELECT COUNT(*) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status IN ('exported','unknown') AND i.prepared_by<>?) reviewable_exceptions FROM finance_refund_obligations o LEFT JOIN (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r ON r.id=o.return_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id JOIN finance_parties p ON p.id=o.party_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) ORDER BY o.updated_at DESC"#;
const READ_REFUND_OBLIGATION_ALL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_OBLIGATION_ALL, sql: SQL_READ_REFUND_OBLIGATION_ALL, bind_count: 6, scope: "holding" };

/// Native successor of the refund obligation read `finance_rd_refund_obligation_page`.
pub const FINANCE_RD_REFUND_OBLIGATION_PAGE: &str = "finance_rd_refund_obligation_page";
const SQL_READ_REFUND_OBLIGATION_PAGE: &str = r#"SELECT o.*,COALESCE(r.number,c.number) return_number,p.name party_name,r.order_id,COALESCE(r.requested_by,c.prepared_by) return_requested_by,(SELECT COUNT(*) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status='unknown') uncertain_count,(SELECT COUNT(*) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status IN ('exported','unknown') AND i.prepared_by<>?) reviewable_exceptions FROM finance_refund_obligations o LEFT JOIN (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r ON r.id=o.return_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id JOIN finance_parties p ON p.id=o.party_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) ORDER BY o.updated_at DESC LIMIT 200"#;
const READ_REFUND_OBLIGATION_PAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_OBLIGATION_PAGE, sql: SQL_READ_REFUND_OBLIGATION_PAGE, bind_count: 6, scope: "holding" };
/// Native successor of the invoice bank read `finance_rd_invoice_bank_statements_paged`.
pub const FINANCE_RD_INVOICE_BANK_STATEMENTS_PAGED: &str = "finance_rd_invoice_bank_statements_paged";
const SQL_READ_INVOICE_BANK_STATEMENTS_PAGED: &str = r#"SELECT s.*,a.currency,c.base_currency,s.statement_date AS page_key FROM finance_bank_statements s JOIN finance_accounts a ON a.id=s.bank_account AND a.company_id=s.company_id JOIN finance_charts c ON c.id=a.chart_id AND c.company_id=s.company_id WHERE s.company_id=? AND (?='' OR a.chart_id=?)"#;
const READ_INVOICE_BANK_STATEMENTS_PAGED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_BANK_STATEMENTS_PAGED, sql: SQL_READ_INVOICE_BANK_STATEMENTS_PAGED, bind_count: 3, scope: "holding" };

/// Native successor of the invoice bank read `finance_rd_invoice_bank_statements`.
pub const FINANCE_RD_INVOICE_BANK_STATEMENTS: &str = "finance_rd_invoice_bank_statements";
const SQL_READ_INVOICE_BANK_STATEMENTS: &str = r#"SELECT s.*,a.currency,c.base_currency,s.statement_date AS page_key FROM finance_bank_statements s JOIN finance_accounts a ON a.id=s.bank_account AND a.company_id=s.company_id JOIN finance_charts c ON c.id=a.chart_id AND c.company_id=s.company_id WHERE s.company_id=? AND (?='' OR a.chart_id=?) ORDER BY s.statement_date DESC,s.id"#;
const READ_INVOICE_BANK_STATEMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_BANK_STATEMENTS, sql: SQL_READ_INVOICE_BANK_STATEMENTS, bind_count: 3, scope: "holding" };

/// Native successor of the invoice bank read `finance_rd_invoice_bank_transactions_paged`.
pub const FINANCE_RD_INVOICE_BANK_TRANSACTIONS_PAGED: &str = "finance_rd_invoice_bank_transactions_paged";
const SQL_READ_INVOICE_BANK_TRANSACTIONS_PAGED: &str = r#"SELECT t.*,s.bank_account,s.statement_number,t.transaction_date AS page_key FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id JOIN finance_accounts a ON a.id=s.bank_account AND a.company_id=t.company_id WHERE t.company_id=? AND (?='' OR a.chart_id=?) AND (?<>'unmatched' OR t.match_status<>'matched') AND (?='' OR strpos(lower(t.external_id||' '||COALESCE(t.description,'')),lower(?))>0)"#;
const READ_INVOICE_BANK_TRANSACTIONS_PAGED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_BANK_TRANSACTIONS_PAGED, sql: SQL_READ_INVOICE_BANK_TRANSACTIONS_PAGED, bind_count: 6, scope: "holding" };

/// Native successor of the invoice bank read `finance_rd_invoice_bank_transactions`.
pub const FINANCE_RD_INVOICE_BANK_TRANSACTIONS: &str = "finance_rd_invoice_bank_transactions";
const SQL_READ_INVOICE_BANK_TRANSACTIONS: &str = r#"SELECT t.*,s.bank_account,s.statement_number,t.transaction_date AS page_key FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id JOIN finance_accounts a ON a.id=s.bank_account AND a.company_id=t.company_id WHERE t.company_id=? AND (?='' OR a.chart_id=?) AND (?<>'unmatched' OR t.match_status<>'matched') AND (?='' OR strpos(lower(t.external_id||' '||COALESCE(t.description,'')),lower(?))>0) ORDER BY t.transaction_date DESC,t.id"#;
const READ_INVOICE_BANK_TRANSACTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_BANK_TRANSACTIONS, sql: SQL_READ_INVOICE_BANK_TRANSACTIONS, bind_count: 6, scope: "holding" };
/// Native successor of the invoice trial balance read.
pub const FINANCE_RD_INVOICE_TRIAL_BALANCE: &str = "finance_rd_invoice_trial_balance";
const SQL_READ_INVOICE_TRIAL_BALANCE: &str = r#"SELECT a.id,a.code,a.name,a.category,COALESCE(SUM(l.base_debit_minor),0) AS debit,COALESCE(SUM(l.base_credit_minor),0) AS credit FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts a ON a.id=l.account_id WHERE j.company_id=? AND j.status IN ('posted','reversed') AND (?::text IS NULL OR j.period_id=?) AND (NOT ?::boolean OR NOT ((j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))))) AND (?::text IS NULL OR j.chart_id=?) AND (?::date IS NULL OR j.entry_date>=?) AND (?::date IS NULL OR j.entry_date<=?) GROUP BY a.id,a.code,a.name,a.category ORDER BY a.code"#;
const READ_INVOICE_TRIAL_BALANCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_TRIAL_BALANCE, sql: SQL_READ_INVOICE_TRIAL_BALANCE, bind_count: 10, scope: "holding" };


















pub const RD_ACQUISITION_SOURCE_EFFECT: &str = "finance_rd_acquisition_source_effect";
const SQL_RD_ACQUISITION_SOURCE_EFFECT: &str = "SELECT 1 FROM finance_acquisitions WHERE company_id=? AND ownership_id=? AND acquisition_date=? AND currency=? AND source_hash IS NOT NULL AND status IN ('draft','approved','impaired') AND id NOT IN (?,?)";
const READ_ACQUISITION_SOURCE_EFFECT: NativeReadStatement = NativeReadStatement { kind: RD_ACQUISITION_SOURCE_EFFECT, sql: SQL_RD_ACQUISITION_SOURCE_EFFECT, bind_count: 6, scope: "holding" };

pub const RD_THAI_PARTY_FROM_PAYMENT: &str = "finance_rd_thai_party_from_payment";
const SQL_RD_THAI_PARTY_FROM_PAYMENT: &str = "SELECT party_id FROM finance_payments WHERE id=? AND company_id=?";
const READ_THAI_PARTY_FROM_PAYMENT: NativeReadStatement = NativeReadStatement { kind: RD_THAI_PARTY_FROM_PAYMENT, sql: SQL_RD_THAI_PARTY_FROM_PAYMENT, bind_count: 2, scope: "holding" };
pub const RD_THAI_PARTY_FROM_INVOICE: &str = "finance_rd_thai_party_from_invoice";
const SQL_RD_THAI_PARTY_FROM_INVOICE: &str = "SELECT party_id FROM finance_invoices WHERE id=? AND company_id=?";
const READ_THAI_PARTY_FROM_INVOICE: NativeReadStatement = NativeReadStatement { kind: RD_THAI_PARTY_FROM_INVOICE, sql: SQL_RD_THAI_PARTY_FROM_INVOICE, bind_count: 2, scope: "holding" };
pub const RD_THAI_PARTY_STATUS_PAYMENT: &str = "finance_rd_thai_party_status_payment";
const SQL_RD_THAI_PARTY_STATUS_PAYMENT: &str = "SELECT party_id,status FROM finance_payments WHERE id=? AND company_id=?";
const READ_THAI_PARTY_STATUS_PAYMENT: NativeReadStatement = NativeReadStatement { kind: RD_THAI_PARTY_STATUS_PAYMENT, sql: SQL_RD_THAI_PARTY_STATUS_PAYMENT, bind_count: 2, scope: "holding" };
pub const RD_THAI_PARTY_STATUS_INVOICE: &str = "finance_rd_thai_party_status_invoice";
const SQL_RD_THAI_PARTY_STATUS_INVOICE: &str = "SELECT party_id,status FROM finance_invoices WHERE id=? AND company_id=?";
const READ_THAI_PARTY_STATUS_INVOICE: NativeReadStatement = NativeReadStatement { kind: RD_THAI_PARTY_STATUS_INVOICE, sql: SQL_RD_THAI_PARTY_STATUS_INVOICE, bind_count: 2, scope: "holding" };

pub const RD_BANK_CASH_JOURNAL_LINE: &str = "finance_rd_bank_cash_journal_line";
const SQL_RD_BANK_CASH_JOURNAL_LINE: &str = "SELECT l.id,l.account_id,l.debit_minor,l.credit_minor,j.id journal_id,j.currency,j.status,j.version,j.entry_date FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE l.id=? AND j.company_id=? AND j.status='posted' AND j.is_opening=0 AND j.source_type NOT IN ('book_projection','book_opening','withholding_remittance','withholding_remittance_reversal','payroll_remittance','payroll_payment')\n  AND NOT EXISTS(SELECT 1 FROM pos_settlements s WHERE s.company_id=j.company_id AND s.journal_id=j.id)\n  AND NOT EXISTS(SELECT 1 FROM finance_bank_match_targets WHERE journal_line_id=l.id)\n  AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_payments p ON p.id=t.matched_id WHERE t.company_id=j.company_id AND t.match_status='matched' AND t.matched_type='payment' AND p.journal_id=j.id)\n  AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t WHERE t.company_id=j.company_id AND t.match_status='matched' AND t.matched_type='journal' AND t.matched_id=j.id)";
const READ_BANK_CASH_JOURNAL_LINE: NativeReadStatement = NativeReadStatement {
    kind: RD_BANK_CASH_JOURNAL_LINE,
    sql: SQL_RD_BANK_CASH_JOURNAL_LINE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_BANK_CSV_COLUMNS: &str = "finance_rd_bank_csv_columns";
const SQL_RD_BANK_CSV_COLUMNS: &str = "SELECT columns_json FROM finance_bank_csv_mappings WHERE id=? AND company_id=?";
const READ_BANK_CSV_COLUMNS: NativeReadStatement = NativeReadStatement {
    kind: RD_BANK_CSV_COLUMNS,
    sql: SQL_RD_BANK_CSV_COLUMNS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ACCOUNT_CURRENCY: &str = "finance_rd_account_currency";
const SQL_RD_ACCOUNT_CURRENCY: &str = "SELECT currency FROM finance_accounts WHERE id=? AND company_id=?";
const READ_ACCOUNT_CURRENCY: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCOUNT_CURRENCY,
    sql: SQL_RD_ACCOUNT_CURRENCY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_SUPPLIER_PURCHASE_OWNED: &str = "finance_rd_supplier_purchase_owned";
const SQL_RD_SUPPLIER_PURCHASE_OWNED: &str = "SELECT EXISTS(SELECT 1 FROM finance_supplier_instructions i WHERE i.batch_id=?) AND NOT EXISTS(SELECT 1 FROM finance_supplier_instructions i WHERE i.batch_id=? AND NOT EXISTS(SELECT 1 FROM (SELECT o.company_id,f.invoice_id id FROM commerce_orders o JOIN commerce_fulfillments f ON f.order_id=o.id JOIN finance_invoices i ON i.id=f.invoice_id AND i.company_id=o.company_id AND i.kind='payable' WHERE o.kind='purchase') p WHERE p.id=i.invoice_id AND p.company_id=?)) owned";
const READ_SUPPLIER_PURCHASE_OWNED: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_PURCHASE_OWNED,
    sql: SQL_RD_SUPPLIER_PURCHASE_OWNED,
    bind_count: 3,
    scope: "holding",
};

pub const RD_SUPPLIER_PAYMENT_NATIVE: &str = "finance_rd_supplier_payment_native";
const SQL_RD_SUPPLIER_PAYMENT_NATIVE: &str = "SELECT EXISTS(SELECT 1 FROM (SELECT payment.id,payment.company_id,payment.party_id,payment.currency,payment.amount_minor,payment.bank_account,payment.status,payment.journal_id,allocation.invoice_id,instruction.bank_transaction_id,instruction.id instruction_id,batch.id batch_id\n FROM finance_payments payment JOIN finance_supplier_instructions instruction ON instruction.payment_id=payment.id AND instruction.status='confirmed'\n JOIN finance_supplier_batches batch ON batch.id=instruction.batch_id AND batch.company_id=payment.company_id AND batch.currency=payment.currency AND batch.status='exported'\n JOIN finance_allocations allocation ON allocation.payment_id=payment.id AND allocation.company_id=payment.company_id AND allocation.invoice_id=instruction.invoice_id AND allocation.amount_minor=payment.amount_minor AND allocation.base_invoice_minor=payment.amount_minor AND allocation.base_payment_minor=payment.amount_minor\n JOIN finance_invoices invoice ON invoice.id=allocation.invoice_id AND invoice.company_id=payment.company_id AND invoice.party_id=payment.party_id AND invoice.currency=payment.currency AND invoice.kind='payable'\n JOIN finance_journals journal ON journal.id=payment.journal_id AND journal.company_id=payment.company_id AND journal.currency=payment.currency AND journal.source_type='supplier_batch' AND journal.source_id=instruction.id AND journal.status IN ('posted','reversed')\n JOIN finance_charts chart ON chart.id=journal.chart_id AND chart.company_id=payment.company_id AND chart.base_currency=payment.currency\n JOIN command_receipts command ON command.record_id=instruction.id AND command.operation='finance.supplier_batch.confirm' AND command.actor_id=instruction.resolved_by AND command.authority_json::jsonb->>'companyId'=payment.company_id AND command.result_json::jsonb->>'paymentId'=payment.id AND command.result_json::jsonb->>'journalId'=payment.journal_id\n WHERE payment.kind='payment' AND payment.status IN ('settled','voided') AND payment.amount_minor=instruction.amount_minor AND payment.amount_minor>0 AND payment.bank_account=batch.bank_account_id AND payment.created_by=batch.created_by AND payment.approved_by=batch.approved_by AND payment.released_by=batch.exported_by AND instruction.resolved_by=batch.exported_by\n AND NOT EXISTS(SELECT 1 FROM finance_allocations other WHERE other.payment_id=payment.id AND other.id<>allocation.id)) s WHERE s.id=? AND s.company_id=?) native";
const READ_SUPPLIER_PAYMENT_NATIVE: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_PAYMENT_NATIVE,
    sql: SQL_RD_SUPPLIER_PAYMENT_NATIVE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_SUPPLIER_INSTRUCTION_PAYMENT: &str = "finance_rd_supplier_instruction_payment";
const SQL_RD_SUPPLIER_INSTRUCTION_PAYMENT: &str = "SELECT to_jsonb(i)::text source FROM finance_supplier_instructions i JOIN finance_supplier_batches b ON b.id=i.batch_id WHERE i.payment_id=? AND b.company_id=?";
const READ_SUPPLIER_INSTRUCTION_PAYMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_INSTRUCTION_PAYMENT,
    sql: SQL_RD_SUPPLIER_INSTRUCTION_PAYMENT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_SUPPLIER_INSTRUCTION_BATCH: &str = "finance_rd_supplier_instruction_batch";
const SQL_RD_SUPPLIER_INSTRUCTION_BATCH: &str = "SELECT to_jsonb(i)::text source FROM finance_supplier_instructions i WHERE i.batch_id=? ORDER BY i.id";
const READ_SUPPLIER_INSTRUCTION_BATCH: NativeReadStatement = NativeReadStatement {
    kind: RD_SUPPLIER_INSTRUCTION_BATCH,
    sql: SQL_RD_SUPPLIER_INSTRUCTION_BATCH,
    bind_count: 1,
    scope: "holding",
};

pub const RD_PAYMENT_ALLOCATIONS: &str = "finance_rd_payment_allocations";
const SQL_RD_PAYMENT_ALLOCATIONS: &str = "SELECT to_jsonb(a)::text source FROM finance_allocations a WHERE a.company_id=? AND a.payment_id=? ORDER BY a.id";
const READ_PAYMENT_ALLOCATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_PAYMENT_ALLOCATIONS,
    sql: SQL_RD_PAYMENT_ALLOCATIONS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PAYMENT_REVERSALS: &str = "finance_rd_payment_reversals";
const SQL_RD_PAYMENT_REVERSALS: &str = "SELECT to_jsonb(r)::text source FROM finance_payment_reversals r WHERE r.payment_id=? ORDER BY r.id";
const READ_PAYMENT_REVERSALS: NativeReadStatement = NativeReadStatement {
    kind: RD_PAYMENT_REVERSALS,
    sql: SQL_RD_PAYMENT_REVERSALS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_TAX_FAMILY_EVIDENCE: &str = "finance_rd_tax_family_evidence";
const SQL_RD_TAX_FAMILY_EVIDENCE: &str = "SELECT jsonb_build_object(\n  'returns',COALESCE((SELECT jsonb_agg(jsonb_build_object('id',r.id,'version',r.version,'status',r.status,'journal',r.credit_journal_id) ORDER BY r.id) FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r WHERE r.company_id=? AND r.invoice_id=?),'[]'::jsonb),\n  'billingCredits',COALESCE((SELECT jsonb_agg(jsonb_build_object('id',r.id,'version',r.version,'status',r.status,'journal',r.credit_journal_id) ORDER BY r.id) FROM finance_billing_corrections r WHERE r.company_id=? AND r.invoice_id=?),'[]'::jsonb),\n  'entries',COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_current_tax_entries t WHERE t.company_id=? AND\n    ((t.source_type='invoice' AND t.source_id=?) OR (t.source_type='commerce_return' AND t.source_id IN (SELECT id FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) commerce_returns WHERE company_id=? AND invoice_id=?)) OR (t.source_type='billing_credit' AND t.source_id IN (SELECT id FROM finance_billing_corrections WHERE company_id=? AND invoice_id=?))))),'[]'::jsonb))::text value";
const READ_TAX_FAMILY_EVIDENCE: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_FAMILY_EVIDENCE,
    sql: SQL_RD_TAX_FAMILY_EVIDENCE,
    bind_count: 10,
    scope: "holding",
};

pub const RD_TAX_REGISTER_JSON: &str = "finance_rd_tax_register_json";
const SQL_RD_TAX_REGISTER_JSON: &str = "SELECT COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_current_tax_entries t WHERE t.company_id=? AND t.chart_id=? AND t.claim_month=?),'[]'::jsonb)::text value";
const READ_TAX_REGISTER_JSON: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_JSON,
    sql: SQL_RD_TAX_REGISTER_JSON,
    bind_count: 3,
    scope: "holding",
};

pub const RD_MANUFACTURING_EXISTING_POSTING_IMAGE: &str = "finance_rd_manufacturing_existing_posting_image";
const SQL_RD_MANUFACTURING_EXISTING_POSTING_IMAGE: &str = "WITH primary_journals AS MATERIALIZED(SELECT jsonb_array_elements_text(?::jsonb) id),owner_orders AS MATERIALIZED(SELECT jsonb_array_elements_text(?::jsonb) id),books AS MATERIALIZED(SELECT b.* FROM finance_book_postings b JOIN primary_journals p ON p.id=b.primary_journal_id),journals AS MATERIALIZED(SELECT id FROM primary_journals UNION SELECT secondary_journal_id FROM books)\n SELECT jsonb_build_object(\n 'journals',(SELECT jsonb_agg(to_jsonb(j) ORDER BY j.id) FROM finance_journals j JOIN journals actual ON actual.id=j.id),\n 'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.id) FROM finance_journal_lines l JOIN journals actual ON actual.id=l.journal_id),\n 'captures',(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM finance_financial_events c JOIN journals actual ON actual.id=c.journal_id),\n 'books',(SELECT jsonb_agg(to_jsonb(b) ORDER BY b.primary_journal_id,b.secondary_journal_id) FROM books b),\n 'money',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.source_type,m.source_id,m.amount_kind) FROM money_transaction_snapshots m WHERE m.company_id=? AND (m.source_id IN(SELECT id FROM journals) OR m.source_id IN(SELECT id FROM owner_orders)))\n )::text image,\n EXISTS(SELECT 1 FROM books b WHERE b.company_id<>? OR NOT EXISTS(SELECT 1 FROM finance_journals j WHERE j.id=b.secondary_journal_id AND j.company_id=b.company_id))\n OR EXISTS(SELECT 1 FROM finance_financial_events c JOIN journals actual ON actual.id=c.journal_id WHERE c.company_id<>?) invalid";
const READ_MANUFACTURING_EXISTING_POSTING_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_MANUFACTURING_EXISTING_POSTING_IMAGE,
    sql: SQL_RD_MANUFACTURING_EXISTING_POSTING_IMAGE,
    bind_count: 5,
    scope: "holding",
};

pub const RD_PAYROLL_JOURNAL_LINE_IMAGE: &str = "finance_rd_payroll_journal_line_image";
const SQL_RD_PAYROLL_JOURNAL_LINE_IMAGE: &str = "SELECT to_jsonb(l)::text image FROM finance_journal_lines l WHERE l.journal_id=? ORDER BY l.ordinal,l.id";
const READ_PAYROLL_JOURNAL_LINE_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_PAYROLL_JOURNAL_LINE_IMAGE,
    sql: SQL_RD_PAYROLL_JOURNAL_LINE_IMAGE,
    bind_count: 1,
    scope: "holding",
};

pub const RD_THAI_DOCUMENT_CHANGE_ROW: &str = "finance_rd_thai_document_change_row";
const SQL_RD_THAI_DOCUMENT_CHANGE_ROW: &str = "SELECT * FROM finance_thai_document_changes WHERE id=? AND company_id=?";
const READ_THAI_DOCUMENT_CHANGE_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_DOCUMENT_CHANGE_ROW,
    sql: SQL_RD_THAI_DOCUMENT_CHANGE_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_GROUP_CALC_RUN_PREPARED: &str = "finance_rd_group_calc_run_prepared";
const SQL_RD_GROUP_CALC_RUN_PREPARED: &str = "SELECT * FROM finance_calculation_runs WHERE id=? AND company_id=? AND holding_id=? AND status='prepared'";
const READ_GROUP_CALC_RUN_PREPARED: NativeReadStatement = NativeReadStatement {
    kind: RD_GROUP_CALC_RUN_PREPARED,
    sql: SQL_RD_GROUP_CALC_RUN_PREPARED,
    bind_count: 3,
    scope: "holding",
};

pub const RD_INTERCOMPANY_JOURNAL_POSTED: &str = "finance_rd_intercompany_journal_posted";
const SQL_RD_INTERCOMPANY_JOURNAL_POSTED: &str = "SELECT * FROM finance_journals WHERE id=? AND company_id=? AND status='posted' AND currency=?";
const READ_INTERCOMPANY_JOURNAL_POSTED: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_JOURNAL_POSTED,
    sql: SQL_RD_INTERCOMPANY_JOURNAL_POSTED,
    bind_count: 3,
    scope: "holding",
};

pub const RD_ASSETS_FINANCIAL_REFERENCE_IMAGE: &str = "finance_rd_assets_financial_reference_image";
const SQL_RD_ASSETS_FINANCIAL_REFERENCE_IMAGE: &str = "SELECT jsonb_build_object('charts',(SELECT jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM finance_charts c WHERE c.company_id=?),'accounts',(SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id) FROM finance_accounts a WHERE a.company_id=?),'periods',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM finance_periods p WHERE p.company_id=?),'dimensions',(SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM finance_dimension_definitions d WHERE d.company_id=?),'dimensionValues',(SELECT jsonb_agg(to_jsonb(v) ORDER BY v.dimension_id,v.code) FROM finance_dimension_values v WHERE v.company_id=?),'bookRules',(SELECT jsonb_agg(to_jsonb(b) ORDER BY b.id) FROM finance_book_rules b WHERE b.company_id=?),'bookMappings',(SELECT jsonb_agg(to_jsonb(m) ORDER BY m.rule_id,m.primary_account_id) FROM finance_book_account_mappings m JOIN finance_book_rules b ON b.id=m.rule_id WHERE b.company_id=?),'moneySettings',(SELECT to_jsonb(s) FROM company_money_settings s WHERE s.company_id=?),'scales',(SELECT jsonb_agg(to_jsonb(s) ORDER BY s.currency) FROM company_currency_scales s WHERE s.company_id=?),'rates',(SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM company_fx_rates r WHERE r.company_id=?))::text image";
const READ_ASSETS_FINANCIAL_REFERENCE_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSETS_FINANCIAL_REFERENCE_IMAGE,
    sql: SQL_RD_ASSETS_FINANCIAL_REFERENCE_IMAGE,
    bind_count: 10,
    scope: "holding",
};

pub const RD_SALES_SERVICE_REFERENCE_IMAGE: &str = "finance_rd_sales_service_reference_image";
const SQL_RD_SALES_SERVICE_REFERENCE_IMAGE: &str = "SELECT jsonb_build_object('charts',COALESCE((SELECT jsonb_agg(to_jsonb(c) ORDER BY c.id) FROM finance_charts c WHERE c.company_id=?),'[]'::jsonb),'accounts',COALESCE((SELECT jsonb_agg(to_jsonb(a) ORDER BY a.id) FROM finance_accounts a WHERE a.company_id=?),'[]'::jsonb),'defaults',COALESCE((SELECT jsonb_agg(to_jsonb(d) ORDER BY d.id) FROM finance_sales_defaults d WHERE d.company_id=?),'[]'::jsonb),'settings',(SELECT to_jsonb(s) FROM company_money_settings s WHERE s.company_id=?),'scales',COALESCE((SELECT jsonb_agg(to_jsonb(s) ORDER BY s.currency) FROM company_currency_scales s WHERE s.company_id=?),'[]'::jsonb),'rates',COALESCE((SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM company_fx_rates r WHERE r.company_id=?),'[]'::jsonb))::text image";
const READ_SALES_SERVICE_REFERENCE_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_SALES_SERVICE_REFERENCE_IMAGE,
    sql: SQL_RD_SALES_SERVICE_REFERENCE_IMAGE,
    bind_count: 6,
    scope: "holding",
};

pub const RD_BOOK_ADJUSTMENT_ROW: &str = "finance_rd_book_adjustment_row";
const SQL_RD_BOOK_ADJUSTMENT_ROW: &str = "SELECT * FROM finance_book_adjustments WHERE id=? AND company_id=?";
const READ_BOOK_ADJUSTMENT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_ADJUSTMENT_ROW,
    sql: SQL_RD_BOOK_ADJUSTMENT_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_MONEY_SETTINGS_IMAGE: &str = "finance_rd_money_settings_image";
const SQL_RD_MONEY_SETTINGS_IMAGE: &str = "SELECT jsonb_build_object('chart',(SELECT to_jsonb(c) FROM finance_charts c WHERE c.id=? AND c.company_id=?),'settings',(SELECT to_jsonb(s) FROM company_money_settings s WHERE s.company_id=?),'scale',(SELECT to_jsonb(s) FROM company_currency_scales s WHERE s.company_id=? AND s.currency=?),'rates',COALESCE((SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id) FROM company_fx_rates r WHERE r.company_id=? AND r.currency=?),'[]'::jsonb))::text image";
const READ_MONEY_SETTINGS_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_SETTINGS_IMAGE,
    sql: SQL_RD_MONEY_SETTINGS_IMAGE,
    bind_count: 7,
    scope: "holding",
};

pub const RD_MONEY_TXN_SNAPSHOT_SOURCE: &str = "finance_rd_money_txn_snapshot_source";
const SQL_RD_MONEY_TXN_SNAPSHOT_SOURCE: &str = "SELECT s.company_id,s.source_type,s.source_id,s.amount_kind,s.transaction_date::text,s.currency,s.currency_scale,s.amount_units::text,s.usd_units::text,s.fx_rate_id,s.used_latest_fallback,s.captured_at,to_jsonb(s)::text source FROM money_transaction_snapshots s WHERE s.company_id=? AND s.source_type='commerce_product_revision' AND s.source_id=? ORDER BY s.amount_kind";
const READ_MONEY_TXN_SNAPSHOT_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_TXN_SNAPSHOT_SOURCE,
    sql: SQL_RD_MONEY_TXN_SNAPSHOT_SOURCE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_LEDGER_JOURNAL: &str = "finance_rd_ledger_journal";
const SQL_RD_LEDGER_JOURNAL: &str = "SELECT j.*,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=j.created_by AND p.company_id=j.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked account') created_by_name,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=j.posted_by AND p.company_id=j.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked account') posted_by_name FROM finance_journals j WHERE j.id=? AND j.company_id=?";
const READ_LEDGER_JOURNAL: NativeReadStatement = NativeReadStatement {
    kind: RD_LEDGER_JOURNAL,
    sql: SQL_RD_LEDGER_JOURNAL,
    bind_count: 2,
    scope: "holding",
};

pub const RD_LEDGER_JOURNAL_LINES: &str = "finance_rd_ledger_journal_lines";
const SQL_RD_LEDGER_JOURNAL_LINES: &str = "SELECT l.*,a.code,a.name FROM finance_journal_lines l JOIN finance_accounts a ON a.id=l.account_id WHERE l.journal_id=? ORDER BY l.ordinal";
const READ_LEDGER_JOURNAL_LINES: NativeReadStatement = NativeReadStatement {
    kind: RD_LEDGER_JOURNAL_LINES,
    sql: SQL_RD_LEDGER_JOURNAL_LINES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_LEDGER_DRAFT_HISTORY: &str = "finance_rd_ledger_draft_history";
const SQL_RD_LEDGER_DRAFT_HISTORY: &str = "SELECT * FROM finance_manual_draft_editions WHERE journal_id=? AND company_id=? ORDER BY journal_version";
const READ_LEDGER_DRAFT_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_LEDGER_DRAFT_HISTORY,
    sql: SQL_RD_LEDGER_DRAFT_HISTORY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ACTIVE_CHART_BASE_CURRENCY: &str = "finance_rd_active_chart_base_currency";
const SQL_RD_ACTIVE_CHART_BASE_CURRENCY: &str = "SELECT id,base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_ACTIVE_CHART_BASE_CURRENCY: NativeReadStatement = NativeReadStatement {
    kind: RD_ACTIVE_CHART_BASE_CURRENCY,
    sql: SQL_RD_ACTIVE_CHART_BASE_CURRENCY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ASSIGNMENT_VERSION: &str = "finance_rd_assignment_version";
const SQL_RD_ASSIGNMENT_VERSION: &str = "SELECT version FROM assignments WHERE id=? AND user_id=? AND company_id=? AND role=?";
const READ_ASSIGNMENT_VERSION: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSIGNMENT_VERSION,
    sql: SQL_RD_ASSIGNMENT_VERSION,
    bind_count: 4,
    scope: "holding",
};

pub const RD_CHART_IMAGE: &str = "finance_rd_chart_image";
const SQL_RD_CHART_IMAGE: &str = "SELECT * FROM finance_charts WHERE id=? AND company_id=?";
const READ_CHART_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_CHART_IMAGE,
    sql: SQL_RD_CHART_IMAGE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_THAI_DOCUMENT_POINT: &str = "finance_rd_thai_document_point";
const SQL_RD_THAI_DOCUMENT_POINT: &str = "SELECT * FROM finance_issued_thai_documents WHERE id=? AND company_id=?";
const READ_THAI_DOCUMENT_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_DOCUMENT_POINT,
    sql: SQL_RD_THAI_DOCUMENT_POINT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_EDITION_POINT: &str = "finance_rd_plan_edition_point";
const SQL_RD_PLAN_EDITION_POINT: &str = "SELECT * FROM finance_plan_editions WHERE id=? AND company_id=?";
const READ_PLAN_EDITION_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_EDITION_POINT,
    sql: SQL_RD_PLAN_EDITION_POINT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_PLAN_EDITION_APPROVED_POINT: &str = "finance_rd_plan_edition_approved_point";
const SQL_RD_PLAN_EDITION_APPROVED_POINT: &str = "SELECT * FROM finance_plan_editions WHERE id=? AND company_id=? AND kind=? AND status='approved'";
const READ_PLAN_EDITION_APPROVED_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_PLAN_EDITION_APPROVED_POINT,
    sql: SQL_RD_PLAN_EDITION_APPROVED_POINT,
    bind_count: 3,
    scope: "holding",
};

pub const RD_ENGINE_PERIOD_EXISTS: &str = "finance_rd_engine_period_exists";
const SQL_RD_ENGINE_PERIOD_EXISTS: &str = "SELECT 1 FROM finance_periods WHERE id=? AND company_id=?";
const READ_ENGINE_PERIOD_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_ENGINE_PERIOD_EXISTS,
    sql: SQL_RD_ENGINE_PERIOD_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ENGINE_CALCULATION_RUN: &str = "finance_rd_engine_calculation_run";
const SQL_RD_ENGINE_CALCULATION_RUN: &str = "SELECT * FROM finance_calculation_runs WHERE id=? AND company_id=?";
const READ_ENGINE_CALCULATION_RUN: NativeReadStatement = NativeReadStatement {
    kind: RD_ENGINE_CALCULATION_RUN,
    sql: SQL_RD_ENGINE_CALCULATION_RUN,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ENGINE_PERIOD: &str = "finance_rd_engine_period";
const SQL_RD_ENGINE_PERIOD: &str = "SELECT * FROM finance_periods WHERE id=? AND company_id=?";
const READ_ENGINE_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_ENGINE_PERIOD,
    sql: SQL_RD_ENGINE_PERIOD,
    bind_count: 2,
    scope: "holding",
};

pub const RD_OPEN_PERIOD_IDS: &str = "finance_rd_open_period_ids";
const SQL_RD_OPEN_PERIOD_IDS: &str = "SELECT id FROM finance_periods WHERE company_id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_OPEN_PERIOD_IDS: NativeReadStatement = NativeReadStatement {
    kind: RD_OPEN_PERIOD_IDS,
    sql: SQL_RD_OPEN_PERIOD_IDS,
    bind_count: 3,
    scope: "holding",
};

pub const RD_COMMAND_RECEIPT_RECORD_IMAGE: &str = "finance_rd_command_receipt_record_image";
const SQL_RD_COMMAND_RECEIPT_RECORD_IMAGE: &str = "SELECT r.record_id,to_jsonb(r)::text image FROM command_receipts r WHERE r.command_id=? AND r.operation=? AND r.actor_id=? AND r.authority_json::jsonb->>'companyId'=?";
const READ_COMMAND_RECEIPT_RECORD_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMAND_RECEIPT_RECORD_IMAGE,
    sql: SQL_RD_COMMAND_RECEIPT_RECORD_IMAGE,
    bind_count: 4,
    scope: "holding",
};

pub const RD_POSTING_RECEIPT_RECORD: &str = "finance_rd_posting_receipt_record";
const SQL_RD_POSTING_RECEIPT_RECORD: &str = "SELECT record_id FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_POSTING_RECEIPT_RECORD: NativeReadStatement = NativeReadStatement {
    kind: RD_POSTING_RECEIPT_RECORD,
    sql: SQL_RD_POSTING_RECEIPT_RECORD,
    bind_count: 4,
    scope: "holding",
};

pub const RD_POSTING_RECEIPT_IMAGE: &str = "finance_rd_posting_receipt_image";
const SQL_RD_POSTING_RECEIPT_IMAGE: &str = "SELECT to_jsonb(r)::text image,r.record_id FROM command_receipts r WHERE r.command_id=? AND r.operation=? AND r.actor_id=? AND r.authority_json::jsonb->>'companyId'=?";
const READ_POSTING_RECEIPT_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_POSTING_RECEIPT_IMAGE,
    sql: SQL_RD_POSTING_RECEIPT_IMAGE,
    bind_count: 4,
    scope: "holding",
};

pub const RD_FINANCE_RECEIPT_IMAGE: &str = "finance_rd_finance_receipt_image";
const SQL_RD_FINANCE_RECEIPT_IMAGE: &str = "SELECT to_jsonb(r)::text image FROM command_receipts r WHERE r.command_id=?";
const READ_FINANCE_RECEIPT_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_FINANCE_RECEIPT_IMAGE,
    sql: SQL_RD_FINANCE_RECEIPT_IMAGE,
    bind_count: 1,
    scope: "holding",
};

pub const RD_POSTING_PREREQ_PERIODS: &str = "finance_rd_posting_prereq_periods";
const SQL_RD_POSTING_PREREQ_PERIODS: &str = "SELECT p.id,p.name,p.start_date,p.end_date,p.state,p.close_version version,to_jsonb(p)::text source FROM finance_periods p WHERE p.company_id=? ORDER BY p.id";
const READ_POSTING_PREREQ_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_POSTING_PREREQ_PERIODS,
    sql: SQL_RD_POSTING_PREREQ_PERIODS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_POSTING_PREREQ_FX_RATES: &str = "finance_rd_posting_prereq_fx_rates";
const SQL_RD_POSTING_PREREQ_FX_RATES: &str = "SELECT r.id,r.currency,r.effective_date,r.currency_per_usd::text,r.confirmed_at,to_jsonb(r)::text source FROM company_fx_rates r WHERE r.company_id=? ORDER BY r.id";
const READ_POSTING_PREREQ_FX_RATES: NativeReadStatement = NativeReadStatement {
    kind: RD_POSTING_PREREQ_FX_RATES,
    sql: SQL_RD_POSTING_PREREQ_FX_RATES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_POSTING_PREREQ_MONEY_IMAGE: &str = "finance_rd_posting_prereq_money_image";
const SQL_RD_POSTING_PREREQ_MONEY_IMAGE: &str = "SELECT 'settings' kind,to_jsonb(s)::text source FROM company_money_settings s WHERE s.company_id=? UNION ALL SELECT 'scale:'||s.currency kind,to_jsonb(s)::text source FROM company_currency_scales s WHERE s.company_id=? ORDER BY kind";
const READ_POSTING_PREREQ_MONEY_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_POSTING_PREREQ_MONEY_IMAGE,
    sql: SQL_RD_POSTING_PREREQ_MONEY_IMAGE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_SETTLEMENT_INVOICE_SHARE: &str = "finance_rd_settlement_invoice_share";
const SQL_RD_SETTLEMENT_INVOICE_SHARE: &str = "SELECT * FROM finance_invoices WHERE id=? AND company_id=? FOR SHARE";
const READ_SETTLEMENT_INVOICE_SHARE: NativeReadStatement = NativeReadStatement {
    kind: RD_SETTLEMENT_INVOICE_SHARE,
    sql: SQL_RD_SETTLEMENT_INVOICE_SHARE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ACTIVE_ACCOUNT_CATEGORY_PROBE: &str = "finance_rd_active_account_category_probe";
const SQL_RD_ACTIVE_ACCOUNT_CATEGORY_PROBE: &str = "SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category=? AND status='active'";
const READ_ACTIVE_ACCOUNT_CATEGORY_PROBE: NativeReadStatement = NativeReadStatement {
    kind: RD_ACTIVE_ACCOUNT_CATEGORY_PROBE,
    sql: SQL_RD_ACTIVE_ACCOUNT_CATEGORY_PROBE,
    bind_count: 5,
    scope: "holding",
};

pub const RD_LEDGER_DIMENSIONS: &str = "finance_rd_ledger_dimensions";
const SQL_RD_LEDGER_DIMENSIONS: &str = "SELECT id,code,name,required FROM finance_dimension_definitions WHERE company_id=? AND status='active' ORDER BY code";
const READ_LEDGER_DIMENSIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_LEDGER_DIMENSIONS,
    sql: SQL_RD_LEDGER_DIMENSIONS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_LEDGER_DIMENSION_VALUES: &str = "finance_rd_ledger_dimension_values";
const SQL_RD_LEDGER_DIMENSION_VALUES: &str = "SELECT id,dimension_id,code,name FROM finance_dimension_values WHERE company_id=? AND status='active' ORDER BY code";
const READ_LEDGER_DIMENSION_VALUES: NativeReadStatement = NativeReadStatement {
    kind: RD_LEDGER_DIMENSION_VALUES,
    sql: SQL_RD_LEDGER_DIMENSION_VALUES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INVOICE_WORKSPACE_PARTIES: &str = "finance_rd_invoice_workspace_parties";
const SQL_RD_INVOICE_WORKSPACE_PARTIES: &str = "SELECT * FROM finance_parties WHERE company_id=? AND status='active' AND kind IN ('customer','supplier') AND person_id IS NULL ORDER BY name";
const READ_INVOICE_WORKSPACE_PARTIES: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_WORKSPACE_PARTIES,
    sql: SQL_RD_INVOICE_WORKSPACE_PARTIES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INVOICE_CHART_EXISTS: &str = "finance_rd_invoice_chart_exists";
const SQL_RD_INVOICE_CHART_EXISTS: &str = "SELECT 1 FROM finance_charts WHERE id=? AND company_id=?";
const READ_INVOICE_CHART_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_CHART_EXISTS,
    sql: SQL_RD_INVOICE_CHART_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE_PERIOD_EXISTS: &str = "finance_rd_invoice_period_exists";
const SQL_RD_INVOICE_PERIOD_EXISTS: &str = "SELECT 1 FROM finance_periods WHERE id=? AND company_id=?";
const READ_INVOICE_PERIOD_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_PERIOD_EXISTS,
    sql: SQL_RD_INVOICE_PERIOD_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE_PERIOD_DATES: &str = "finance_rd_invoice_period_dates";
const SQL_RD_INVOICE_PERIOD_DATES: &str = "SELECT start_date,end_date FROM finance_periods WHERE id=? AND company_id=?";
const READ_INVOICE_PERIOD_DATES: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_PERIOD_DATES,
    sql: SQL_RD_INVOICE_PERIOD_DATES,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE_OPEN_PERIOD_LIST: &str = "finance_rd_invoice_open_period_list";
const SQL_RD_INVOICE_OPEN_PERIOD_LIST: &str = "SELECT id,name,start_date,end_date FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date DESC";
const READ_INVOICE_OPEN_PERIOD_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_OPEN_PERIOD_LIST,
    sql: SQL_RD_INVOICE_OPEN_PERIOD_LIST,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INVOICE_STATEMENT_ROWS: &str = "finance_rd_invoice_statement_rows";
const SQL_RD_INVOICE_STATEMENT_ROWS: &str = "SELECT * FROM finance_bank_transactions WHERE statement_id=? AND company_id=? ORDER BY transaction_date,id LIMIT 31 OFFSET ?";
const READ_INVOICE_STATEMENT_ROWS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_STATEMENT_ROWS,
    sql: SQL_RD_INVOICE_STATEMENT_ROWS,
    bind_count: 3,
    scope: "holding",
};

pub const RD_INVOICE_OPEN_INVOICES: &str = "finance_rd_invoice_open_invoices";
const SQL_RD_INVOICE_OPEN_INVOICES: &str = "SELECT id,invoice_number,kind,outstanding_minor,status,version\n      FROM finance_invoices WHERE company_id=? AND party_id=? AND currency=? AND kind=? AND status IN ('posted','partially_paid') AND outstanding_minor>0 AND source_type!='expense_claim' AND (?::text IS NULL OR id=?)\n      ORDER BY due_date,invoice_number";
const READ_INVOICE_OPEN_INVOICES: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE_OPEN_INVOICES,
    sql: SQL_RD_INVOICE_OPEN_INVOICES,
    bind_count: 6,
    scope: "holding",
};


/// Native successors of the second static `finance-invoice-read` point/list
/// family. Field-invoice ownership helpers and transaction guards stay in TS.
/// The invoice list itself is native lane 7: the owner executes the statement
/// instead of planning it for a TypeScript caller.
pub const RD_INVOICE2_INVOICE_SNAPSHOT: &str = "finance_rd_invoice2_invoice_snapshot";
const SQL_RD_INVOICE2_INVOICE_SNAPSHOT: &str = "SELECT i.*,p.code AS party_code,p.name AS party_name,\n    s.usd_units::text AS snapshot_usd_units,s.amount_units::text AS snapshot_source_units,s.fx_rate_id AS snapshot_rate_id\n    FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id\n    LEFT JOIN money_transaction_snapshots s ON s.company_id=i.company_id AND s.source_type='finance_invoice' AND s.source_id=i.id AND s.amount_kind='total'\n    WHERE i.id=? AND i.company_id=?";
const READ_INVOICE2_INVOICE_SNAPSHOT: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_INVOICE_SNAPSHOT,
    sql: SQL_RD_INVOICE2_INVOICE_SNAPSHOT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE2_INVOICE_ALLOCATIONS: &str = "finance_rd_invoice2_invoice_allocations";
const SQL_RD_INVOICE2_INVOICE_ALLOCATIONS: &str = "SELECT a.id,a.payment_id,a.amount_minor,a.created_at,p.payment_number,p.status,p.payment_slip_id\n    FROM finance_allocations a JOIN finance_payments p ON p.id=a.payment_id\n    WHERE a.invoice_id=? AND a.company_id=? ORDER BY a.created_at";
const READ_INVOICE2_INVOICE_ALLOCATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_INVOICE_ALLOCATIONS,
    sql: SQL_RD_INVOICE2_INVOICE_ALLOCATIONS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE2_PAYMENTS: &str = "finance_rd_invoice2_payments";
const SQL_RD_INVOICE2_PAYMENTS: &str = "SELECT p.id,p.payment_number,p.kind,p.payment_date,p.currency,p.amount_minor,p.outstanding_minor,p.status,f.name AS party_name\n    FROM finance_payments p LEFT JOIN finance_parties f ON f.id=p.party_id\n    WHERE p.company_id=? ORDER BY p.payment_date DESC,p.payment_number DESC LIMIT ?";
const READ_INVOICE2_PAYMENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_PAYMENTS,
    sql: SQL_RD_INVOICE2_PAYMENTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE2_PAYMENT_ALLOCATIONS: &str = "finance_rd_invoice2_payment_allocations";
const SQL_RD_INVOICE2_PAYMENT_ALLOCATIONS: &str = "SELECT a.id,a.invoice_id,a.amount_minor,a.created_at,i.invoice_number,i.status\n    FROM finance_allocations a JOIN finance_invoices i ON i.id=a.invoice_id\n    WHERE a.payment_id=? AND a.company_id=? ORDER BY a.created_at";
const READ_INVOICE2_PAYMENT_ALLOCATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_PAYMENT_ALLOCATIONS,
    sql: SQL_RD_INVOICE2_PAYMENT_ALLOCATIONS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE2_BANK_CANDIDATES: &str = "finance_rd_invoice2_bank_candidates";
const SQL_RD_INVOICE2_BANK_CANDIDATES: &str = "SELECT t.id,t.transaction_date,t.external_id,t.description,t.amount_minor,t.currency,t.match_status,t.version,s.statement_number\n      FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id\n      WHERE t.company_id=? AND s.bank_account=? AND t.currency=? AND t.match_status IN ('unmatched','proposed') AND t.amount_minor=? AND t.transaction_date>=?\n      ORDER BY t.transaction_date DESC,t.external_id";
const READ_INVOICE2_BANK_CANDIDATES: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_BANK_CANDIDATES,
    sql: SQL_RD_INVOICE2_BANK_CANDIDATES,
    bind_count: 5,
    scope: "holding",
};

pub const RD_INVOICE2_BANK_ACCOUNTS: &str = "finance_rd_invoice2_bank_accounts";
const SQL_RD_INVOICE2_BANK_ACCOUNTS: &str = "SELECT a.id,a.code,a.name,a.category,a.currency,c.base_currency\n      FROM finance_accounts bank JOIN finance_charts c ON c.id=bank.chart_id JOIN finance_accounts a ON a.chart_id=c.id\n      WHERE bank.id=? AND bank.company_id=? AND a.company_id=bank.company_id AND a.status='active' AND a.currency=c.base_currency AND a.category IN ('other_income','other_expense')\n      ORDER BY a.code";
const READ_INVOICE2_BANK_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_BANK_ACCOUNTS,
    sql: SQL_RD_INVOICE2_BANK_ACCOUNTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INVOICE2_BANK_STATEMENT: &str = "finance_rd_invoice2_bank_statement";
const SQL_RD_INVOICE2_BANK_STATEMENT: &str = "SELECT s.*,a.currency,a.code,a.name,c.base_currency FROM finance_bank_statements s JOIN finance_accounts a ON a.id=s.bank_account AND a.company_id=s.company_id JOIN finance_charts c ON c.id=a.chart_id AND c.company_id=s.company_id WHERE s.id=? AND s.company_id=?";
const READ_INVOICE2_BANK_STATEMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_INVOICE2_BANK_STATEMENT,
    sql: SQL_RD_INVOICE2_BANK_STATEMENT,
    bind_count: 2,
    scope: "holding",
};


/// Native successors of the static `finance-ai` point/list reads. Owner-write
/// statements and assertion guards stay in caller transactions; these plans
/// are byte-identical reads with the exact positional payloads.
pub const RD_AI_POLICY: &str = "finance_rd_ai_policy";
const SQL_RD_AI_POLICY: &str = "SELECT * FROM finance_ai_policies WHERE company_id=?";
const READ_AI_POLICY: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_POLICY,
    sql: SQL_RD_AI_POLICY,
    bind_count: 1,
    scope: "holding",
};

pub const RD_AI_PROPOSAL_EXACT: &str = "finance_rd_ai_proposal_exact";
const SQL_RD_AI_PROPOSAL_EXACT: &str = "SELECT * FROM finance_ai_proposals WHERE company_id=? AND kind=? AND source_id=? AND source_hash=? AND provider_json=? AND policy_version=?";
const READ_AI_PROPOSAL_EXACT: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_PROPOSAL_EXACT,
    sql: SQL_RD_AI_PROPOSAL_EXACT,
    bind_count: 6,
    scope: "holding",
};

pub const RD_AI_CLAIMABLE: &str = "finance_rd_ai_claimable";
const SQL_RD_AI_CLAIMABLE: &str = "SELECT id FROM finance_ai_proposals WHERE attempts<3 AND (state='queued' OR (state='running' AND claim_until<?)) ORDER BY created_at,id LIMIT 2";
const READ_AI_CLAIMABLE: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_CLAIMABLE,
    sql: SQL_RD_AI_CLAIMABLE,
    bind_count: 1,
    scope: "holding",
};

pub const RD_AI_EVENTS: &str = "finance_rd_ai_events";
const SQL_RD_AI_EVENTS: &str = "SELECT proposal_id,action,evidence_json,created_at FROM finance_ai_events WHERE company_id=? AND proposal_id IS NOT NULL ORDER BY created_at DESC LIMIT 120";
const READ_AI_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_EVENTS,
    sql: SQL_RD_AI_EVENTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_AI_DUE_POLICIES: &str = "finance_rd_ai_due_policies";
const SQL_RD_AI_DUE_POLICIES: &str = "SELECT * FROM finance_ai_policies WHERE enabled AND next_scan_at<=? ORDER BY next_scan_at,company_id LIMIT 3";
const READ_AI_DUE_POLICIES: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_DUE_POLICIES,
    sql: SQL_RD_AI_DUE_POLICIES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_AI_BANK_CANDIDATES: &str = "finance_rd_ai_bank_candidates";
const SQL_RD_AI_BANK_CANDIDATES: &str = "SELECT id FROM finance_bank_transactions WHERE company_id=? AND match_status<>'matched' AND NOT EXISTS(SELECT 1 FROM finance_ai_proposals p WHERE p.company_id=finance_bank_transactions.company_id AND p.source_id=finance_bank_transactions.id AND p.kind='bank_match' AND p.policy_version=? AND p.source_version=finance_bank_transactions.version) ORDER BY transaction_date,id LIMIT 20";
const READ_AI_BANK_CANDIDATES: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_BANK_CANDIDATES,
    sql: SQL_RD_AI_BANK_CANDIDATES,
    bind_count: 2,
    scope: "holding",
};

pub const RD_AI_REPORT_CHARTS: &str = "finance_rd_ai_report_charts";
const SQL_RD_AI_REPORT_CHARTS: &str = "SELECT id FROM finance_charts WHERE company_id=? AND NOT EXISTS(SELECT 1 FROM finance_ai_proposals p WHERE p.company_id=finance_charts.company_id AND p.source_id=finance_charts.id AND p.kind='report_explanation' AND p.policy_version=? AND p.source_query_json::jsonb->>'endDate'=?) ORDER BY id LIMIT 5";
const READ_AI_REPORT_CHARTS: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_REPORT_CHARTS,
    sql: SQL_RD_AI_REPORT_CHARTS,
    bind_count: 3,
    scope: "holding",
};

pub const RD_AI_PROPOSAL_BY_SOURCE: &str = "finance_rd_ai_proposal_by_source";
const SQL_RD_AI_PROPOSAL_BY_SOURCE: &str = "SELECT id FROM finance_ai_proposals WHERE company_id=? AND kind=? AND source_id=? AND policy_version=? AND (?::boolean OR source_version=?) AND (?::text IS NULL OR source_query_json::jsonb->>'endDate'=?) LIMIT 1";
const READ_AI_PROPOSAL_BY_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_AI_PROPOSAL_BY_SOURCE,
    sql: SQL_RD_AI_PROPOSAL_BY_SOURCE,
    bind_count: 8,
    scope: "holding",
};


/// Native successors of the static `finance-asset-policies` point/list reads.
/// Every plan is byte-identical to the retired literal; owner writes and
/// assertion guards remain in the caller's transaction.
pub const RD_ASSET_POLICY_RULE: &str = "finance_rd_asset_policy_rule";
const SQL_RD_ASSET_POLICY_RULE: &str = "SELECT DISTINCT ON (secondary_chart_id) id,secondary_chart_id,effective_date FROM finance_book_rules WHERE company_id=? AND primary_chart_id=? AND status='approved' AND effective_date<=? ORDER BY secondary_chart_id,effective_date DESC";
const READ_ASSET_POLICY_RULE: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_RULE,
    sql: SQL_RD_ASSET_POLICY_RULE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_ASSET_POLICY_MAPPINGS: &str = "finance_rd_asset_policy_mappings";
const SQL_RD_ASSET_POLICY_MAPPINGS: &str = "SELECT primary_account_id,secondary_account_id FROM finance_book_account_mappings WHERE rule_id=? AND primary_account_id IN (?,?,?) ORDER BY primary_account_id";
const READ_ASSET_POLICY_MAPPINGS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_MAPPINGS,
    sql: SQL_RD_ASSET_POLICY_MAPPINGS,
    bind_count: 4,
    scope: "holding",
};

pub const RD_ASSET_POLICY_POSTED_RUNS: &str = "finance_rd_asset_policy_posted_runs";
const SQL_RD_ASSET_POLICY_POSTED_RUNS: &str = "SELECT * FROM finance_asset_policy_runs WHERE asset_id=? AND status='posted' ORDER BY ordinal";
const READ_ASSET_POLICY_POSTED_RUNS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_POSTED_RUNS,
    sql: SQL_RD_ASSET_POLICY_POSTED_RUNS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_POLICY_LEGACY: &str = "finance_rd_asset_policy_legacy";
const SQL_RD_ASSET_POLICY_LEGACY: &str = "SELECT 1 FROM finance_asset_policy_runs WHERE asset_id=? AND ((status='posted' AND ordinal>?) OR status='draft')";
const READ_ASSET_POLICY_LEGACY: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_LEGACY,
    sql: SQL_RD_ASSET_POLICY_LEGACY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ASSET_POLICY_WORKSPACE_ASSETS: &str = "finance_rd_asset_policy_workspace_assets";
const SQL_RD_ASSET_POLICY_WORKSPACE_ASSETS: &str = "SELECT a.*,c.chart_id,(SELECT count(*) FROM finance_asset_depreciations old WHERE old.asset_id=a.id)+(SELECT count(*) FROM finance_asset_policy_runs run WHERE run.asset_id=a.id AND run.status='posted') completed_depreciation_months FROM finance_assets a JOIN finance_accounts c ON c.id=a.account_id WHERE a.company_id=? AND a.status='in_service' ORDER BY asset_number";
const READ_ASSET_POLICY_WORKSPACE_ASSETS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_WORKSPACE_ASSETS,
    sql: SQL_RD_ASSET_POLICY_WORKSPACE_ASSETS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_POLICY_WORKSPACE_BOOKS: &str = "finance_rd_asset_policy_workspace_books";
const SQL_RD_ASSET_POLICY_WORKSPACE_BOOKS: &str = "SELECT c.id,c.name,r.primary_chart_id FROM finance_charts c LEFT JOIN (SELECT DISTINCT secondary_chart_id,primary_chart_id FROM finance_book_rules WHERE status='approved') r ON r.secondary_chart_id=c.id WHERE c.company_id=? AND c.status='active' ORDER BY c.id";
const READ_ASSET_POLICY_WORKSPACE_BOOKS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_WORKSPACE_BOOKS,
    sql: SQL_RD_ASSET_POLICY_WORKSPACE_BOOKS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_ASSET_POLICY_DISPOSAL: &str = "finance_rd_asset_policy_disposal";
const SQL_RD_ASSET_POLICY_DISPOSAL: &str = "SELECT * FROM finance_asset_policy_editions WHERE asset_id=? AND company_id=? AND status='active'";
const READ_ASSET_POLICY_DISPOSAL: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_DISPOSAL,
    sql: SQL_RD_ASSET_POLICY_DISPOSAL,
    bind_count: 2,
    scope: "holding",
};

pub const RD_ASSET_POLICY_GAIN_LOSS: &str = "finance_rd_asset_policy_gain_loss";
const SQL_RD_ASSET_POLICY_GAIN_LOSS: &str = "SELECT m.primary_account_id,m.secondary_account_id,a.version,a.status FROM finance_book_account_mappings m JOIN finance_accounts a ON a.id=m.secondary_account_id WHERE m.rule_id=? AND m.primary_account_id IN (?,?) ORDER BY m.primary_account_id";
const READ_ASSET_POLICY_GAIN_LOSS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_GAIN_LOSS,
    sql: SQL_RD_ASSET_POLICY_GAIN_LOSS,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the `finance-asset-policies` asset-by-id read. Caller
/// binds `[id, companyId]` and takes the first row.
pub const RD_ASSET_POLICY_ASSET: &str = "finance_rd_asset_policy_asset";
const SQL_RD_ASSET_POLICY_ASSET: &str = "SELECT a.*,c.chart_id FROM finance_assets a JOIN finance_accounts c ON c.id=a.account_id WHERE a.id=? AND a.company_id=?";
const READ_ASSET_POLICY_ASSET: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_ASSET,
    sql: SQL_RD_ASSET_POLICY_ASSET,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the draft-disposal probe. Caller binds `[assetId]`.
pub const RD_ASSET_POLICY_DISPOSAL_PENDING: &str = "finance_rd_asset_policy_disposal_pending";
const SQL_RD_ASSET_POLICY_DISPOSAL_PENDING: &str = "SELECT 1 FROM finance_asset_disposals WHERE asset_id=? AND status='draft'";
const READ_ASSET_POLICY_DISPOSAL_PENDING: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_DISPOSAL_PENDING,
    sql: SQL_RD_ASSET_POLICY_DISPOSAL_PENDING,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the policy-edition point read. Caller binds `[id, companyId]`.
pub const RD_ASSET_POLICY_EDITION_ROW: &str = "finance_rd_asset_policy_edition_row";
const SQL_RD_ASSET_POLICY_EDITION_ROW: &str = "SELECT * FROM finance_asset_policy_editions WHERE id=? AND company_id=?";
const READ_ASSET_POLICY_EDITION_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_EDITION_ROW,
    sql: SQL_RD_ASSET_POLICY_EDITION_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the legacy depreciation count. Caller binds `[assetId]`
/// and projects `n`.
pub const RD_ASSET_POLICY_LEGACY_COUNT: &str = "finance_rd_asset_policy_legacy_count";
const SQL_RD_ASSET_POLICY_LEGACY_COUNT: &str = "SELECT count(*) n FROM finance_asset_depreciations WHERE asset_id=?";
const READ_ASSET_POLICY_LEGACY_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_LEGACY_COUNT,
    sql: SQL_RD_ASSET_POLICY_LEGACY_COUNT,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the draft policy-run probe. Caller binds `[assetId]`.
pub const RD_ASSET_POLICY_RUN_PENDING: &str = "finance_rd_asset_policy_run_pending";
const SQL_RD_ASSET_POLICY_RUN_PENDING: &str = "SELECT 1 FROM finance_asset_policy_runs WHERE asset_id=? AND status='draft'";
const READ_ASSET_POLICY_RUN_PENDING: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_RUN_PENDING,
    sql: SQL_RD_ASSET_POLICY_RUN_PENDING,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the covered open-period probe. Caller binds
/// `[periodId, companyId, entryDate, entryDate2]`.
pub const RD_ASSET_POLICY_OPEN_PERIOD: &str = "finance_rd_asset_policy_open_period";
const SQL_RD_ASSET_POLICY_OPEN_PERIOD: &str = "SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_ASSET_POLICY_OPEN_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_OPEN_PERIOD,
    sql: SQL_RD_ASSET_POLICY_OPEN_PERIOD,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the policy-run point read. Caller binds `[id, companyId]`.
pub const RD_ASSET_POLICY_RUN_ROW: &str = "finance_rd_asset_policy_run_row";
const SQL_RD_ASSET_POLICY_RUN_ROW: &str = "SELECT * FROM finance_asset_policy_runs WHERE id=? AND company_id=?";
const READ_ASSET_POLICY_RUN_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_RUN_ROW,
    sql: SQL_RD_ASSET_POLICY_RUN_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the draft policy-edition probe. Caller binds `[assetId]`.
pub const RD_ASSET_POLICY_EDITION_PENDING: &str = "finance_rd_asset_policy_edition_pending";
const SQL_RD_ASSET_POLICY_EDITION_PENDING: &str = "SELECT 1 FROM finance_asset_policy_editions WHERE asset_id=? AND status='draft'";
const READ_ASSET_POLICY_EDITION_PENDING: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_EDITION_PENDING,
    sql: SQL_RD_ASSET_POLICY_EDITION_PENDING,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the capped policy-edition workspace list. Caller binds `[companyId]`.
pub const RD_ASSET_POLICY_WORKSPACE_POLICIES: &str = "finance_rd_asset_policy_workspace_policies";
const SQL_RD_ASSET_POLICY_WORKSPACE_POLICIES: &str = "SELECT * FROM finance_asset_policy_editions WHERE company_id=? ORDER BY created_at DESC LIMIT 500";
const READ_ASSET_POLICY_WORKSPACE_POLICIES: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_WORKSPACE_POLICIES,
    sql: SQL_RD_ASSET_POLICY_WORKSPACE_POLICIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the capped policy-run workspace list. Caller binds `[companyId]`.
pub const RD_ASSET_POLICY_WORKSPACE_RUNS: &str = "finance_rd_asset_policy_workspace_runs";
const SQL_RD_ASSET_POLICY_WORKSPACE_RUNS: &str = "SELECT * FROM finance_asset_policy_runs WHERE company_id=? ORDER BY created_at DESC LIMIT 500";
const READ_ASSET_POLICY_WORKSPACE_RUNS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_WORKSPACE_RUNS,
    sql: SQL_RD_ASSET_POLICY_WORKSPACE_RUNS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the ascending open-period workspace list. Caller binds `[companyId]`.
pub const RD_ASSET_POLICY_WORKSPACE_PERIODS: &str = "finance_rd_asset_policy_workspace_periods";
const SQL_RD_ASSET_POLICY_WORKSPACE_PERIODS: &str = "SELECT id,name,start_date,end_date FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date";
const READ_ASSET_POLICY_WORKSPACE_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_WORKSPACE_PERIODS,
    sql: SQL_RD_ASSET_POLICY_WORKSPACE_PERIODS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the in-service disposal-asset read. Caller binds
/// `[assetId, companyId]` and takes the first row.
pub const RD_ASSET_POLICY_DISPOSAL_ASSET: &str = "finance_rd_asset_policy_disposal_asset";
const SQL_RD_ASSET_POLICY_DISPOSAL_ASSET: &str = "SELECT a.*,c.chart_id FROM finance_assets a JOIN finance_accounts c ON c.id=a.account_id WHERE a.id=? AND a.company_id=? AND a.status='in_service'";
const READ_ASSET_POLICY_DISPOSAL_ASSET: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_POLICY_DISPOSAL_ASSET,
    sql: SQL_RD_ASSET_POLICY_DISPOSAL_ASSET,
    bind_count: 2,
    scope: "holding",
};


/// Native successors of the static `finance` point/list reads. Owner-write
/// helpers, locks and assertion guards stay in caller transactions.
pub const RD_FIN_COMMAND_EXISTS: &str = "finance_rd_fin_command_exists";
const SQL_RD_FIN_COMMAND_EXISTS: &str = "SELECT 1 FROM finance_commands WHERE command_id=?";
const READ_FIN_COMMAND_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_COMMAND_EXISTS,
    sql: SQL_RD_FIN_COMMAND_EXISTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_FIN_CHART_ROW: &str = "finance_rd_fin_chart_row";
const SQL_RD_FIN_CHART_ROW: &str = "SELECT id,base_currency FROM finance_charts WHERE id=? AND company_id=?";
const READ_FIN_CHART_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_CHART_ROW,
    sql: SQL_RD_FIN_CHART_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN_ACCOUNT_ROW: &str = "finance_rd_fin_account_row";
const SQL_RD_FIN_ACCOUNT_ROW: &str = "SELECT id,status,version,is_control FROM finance_accounts WHERE id=? AND chart_id=? AND company_id=?";
const READ_FIN_ACCOUNT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_ACCOUNT_ROW,
    sql: SQL_RD_FIN_ACCOUNT_ROW,
    bind_count: 3,
    scope: "holding",
};

pub const RD_FIN_ACCOUNT_BY_CODE: &str = "finance_rd_fin_account_by_code";
const SQL_RD_FIN_ACCOUNT_BY_CODE: &str = "SELECT * FROM finance_accounts WHERE chart_id=? AND company_id=? AND code=?";
const READ_FIN_ACCOUNT_BY_CODE: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_ACCOUNT_BY_CODE,
    sql: SQL_RD_FIN_ACCOUNT_BY_CODE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_FIN_JOURNAL_DEBIT: &str = "finance_rd_fin_journal_debit";
const SQL_RD_FIN_JOURNAL_DEBIT: &str = "SELECT COALESCE(SUM(debit_minor),0) AS amount FROM finance_journal_lines WHERE journal_id=?";
const READ_FIN_JOURNAL_DEBIT: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_JOURNAL_DEBIT,
    sql: SQL_RD_FIN_JOURNAL_DEBIT,
    bind_count: 1,
    scope: "holding",
};

pub const RD_FIN_JOURNAL_ROW: &str = "finance_rd_fin_journal_row";
const SQL_RD_FIN_JOURNAL_ROW: &str = "SELECT * FROM finance_journals WHERE id=? AND company_id=?";
const READ_FIN_JOURNAL_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_JOURNAL_ROW,
    sql: SQL_RD_FIN_JOURNAL_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN_JOURNAL_LINES: &str = "finance_rd_fin_journal_lines";
const SQL_RD_FIN_JOURNAL_LINES: &str = "SELECT id,account_id,debit_minor,credit_minor,base_debit_minor,base_credit_minor,dimension_json,ordinal FROM finance_journal_lines WHERE journal_id=? ORDER BY ordinal";
const READ_FIN_JOURNAL_LINES: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_JOURNAL_LINES,
    sql: SQL_RD_FIN_JOURNAL_LINES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_FIN_OPEN_PERIOD: &str = "finance_rd_fin_open_period";
const SQL_RD_FIN_OPEN_PERIOD: &str = "SELECT * FROM finance_periods WHERE id=? AND company_id=? AND state='open'";
const READ_FIN_OPEN_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN_OPEN_PERIOD,
    sql: SQL_RD_FIN_OPEN_PERIOD,
    bind_count: 2,
    scope: "holding",
};


/// A second static `finance` point/list family. Owner writes, locks and
/// assertion guards stay in caller transactions.
pub const RD_FIN2_ACCOUNT_INVOICE: &str = "finance_rd_fin2_account_invoice";
const SQL_RD_FIN2_ACCOUNT_INVOICE: &str = "SELECT 1 FROM finance_invoices WHERE company_id=? AND outstanding_minor>0 AND status IN ('draft','posted','partially_paid') AND (debit_account_id=? OR credit_account_id=?) LIMIT 1";
const READ_FIN2_ACCOUNT_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_ACCOUNT_INVOICE,
    sql: SQL_RD_FIN2_ACCOUNT_INVOICE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_FIN2_BUSINESS_BILLED: &str = "finance_rd_fin2_business_billed";
const SQL_RD_FIN2_BUSINESS_BILLED: &str = "SELECT 1 FROM finance_business_billing_runs WHERE invoice_id=? AND company_id=?";
const READ_FIN2_BUSINESS_BILLED: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_BUSINESS_BILLED,
    sql: SQL_RD_FIN2_BUSINESS_BILLED,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN2_EDITABLE_INVOICE: &str = "finance_rd_fin2_editable_invoice";
const SQL_RD_FIN2_EDITABLE_INVOICE: &str = "SELECT line_mode FROM finance_invoices WHERE id=? AND company_id=? AND status='draft' AND version=? AND source_type='standalone'";
const READ_FIN2_EDITABLE_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_EDITABLE_INVOICE,
    sql: SQL_RD_FIN2_EDITABLE_INVOICE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_FIN2_POSTABLE_INVOICE: &str = "finance_rd_fin2_postable_invoice";
const SQL_RD_FIN2_POSTABLE_INVOICE: &str = "SELECT * FROM finance_invoices WHERE id=? AND company_id=? AND status='draft' AND source_type NOT IN ('opening_import','field_service')";
const READ_FIN2_POSTABLE_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_POSTABLE_INVOICE,
    sql: SQL_RD_FIN2_POSTABLE_INVOICE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN2_INVOICE_CHART: &str = "finance_rd_fin2_invoice_chart";
const SQL_RD_FIN2_INVOICE_CHART: &str = "SELECT a.chart_id,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id=? AND a.company_id=?";
const READ_FIN2_INVOICE_CHART: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_INVOICE_CHART,
    sql: SQL_RD_FIN2_INVOICE_CHART,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN2_SETTLED_MONEY: &str = "finance_rd_fin2_settled_money";
const SQL_RD_FIN2_SETTLED_MONEY: &str = "SELECT 1 AS present FROM money_transaction_snapshots WHERE company_id=? AND source_type='finance_payment' AND source_id=? AND amount_kind='settled'";
const READ_FIN2_SETTLED_MONEY: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_SETTLED_MONEY,
    sql: SQL_RD_FIN2_SETTLED_MONEY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN2_APPROVED_PAYMENT: &str = "finance_rd_fin2_approved_payment";
const SQL_RD_FIN2_APPROVED_PAYMENT: &str = "SELECT * FROM finance_payments WHERE id=? AND company_id=? AND status='approved'";
const READ_FIN2_APPROVED_PAYMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_APPROVED_PAYMENT,
    sql: SQL_RD_FIN2_APPROVED_PAYMENT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN2_FX_RUNS: &str = "finance_rd_fin2_fx_runs";
const SQL_RD_FIN2_FX_RUNS: &str = "SELECT r.*,c.name chart_name FROM finance_fx_revaluation_runs r JOIN finance_charts c ON c.id=r.chart_id WHERE r.company_id=? AND r.period_id=? ORDER BY r.created_at DESC";
const READ_FIN2_FX_RUNS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN2_FX_RUNS,
    sql: SQL_RD_FIN2_FX_RUNS,
    bind_count: 2,
    scope: "holding",
};


/// A third static `finance` point/list family. Owner writes, locks and
/// assertion guards stay in caller transactions.
pub const RD_FIN3_BANK_ACCOUNT: &str = "finance_rd_fin3_bank_account";
const SQL_RD_FIN3_BANK_ACCOUNT: &str = "SELECT a.id,a.chart_id,a.currency,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id=? AND a.company_id=? AND a.category='asset' AND a.control_kind='bank' AND a.status='active'";
const READ_FIN3_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_BANK_ACCOUNT,
    sql: SQL_RD_FIN3_BANK_ACCOUNT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN3_PAID_PAYMENT: &str = "finance_rd_fin3_paid_payment";
const SQL_RD_FIN3_PAID_PAYMENT: &str = "SELECT p.*,j.chart_id,j.status journal_status,j.journal_number,j.entry_date journal_entry_date FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id WHERE p.id=? AND p.company_id=?";
const READ_FIN3_PAID_PAYMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_PAID_PAYMENT,
    sql: SQL_RD_FIN3_PAID_PAYMENT,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN3_PAYMENT_ALLOCATIONS: &str = "finance_rd_fin3_payment_allocations";
const SQL_RD_FIN3_PAYMENT_ALLOCATIONS: &str = "SELECT a.*,i.total_minor,i.outstanding_minor,i.source_type FROM finance_allocations a JOIN finance_invoices i ON i.id=a.invoice_id WHERE a.payment_id=? AND a.company_id=? ORDER BY a.id";
const READ_FIN3_PAYMENT_ALLOCATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_PAYMENT_ALLOCATIONS,
    sql: SQL_RD_FIN3_PAYMENT_ALLOCATIONS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN3_CORRECTION_EXISTS: &str = "finance_rd_fin3_correction_exists";
const SQL_RD_FIN3_CORRECTION_EXISTS: &str = "SELECT 1 FROM finance_billing_corrections c JOIN finance_allocations a ON a.invoice_id=c.invoice_id WHERE a.payment_id=? AND c.company_id=? AND c.status='posted'";
const READ_FIN3_CORRECTION_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_CORRECTION_EXISTS,
    sql: SQL_RD_FIN3_CORRECTION_EXISTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN3_FX_RUN_PERIOD: &str = "finance_rd_fin3_fx_run_period";
const SQL_RD_FIN3_FX_RUN_PERIOD: &str = "SELECT r.*,p.state period_state,p.end_date FROM finance_fx_revaluation_runs r JOIN finance_periods p ON p.id=r.period_id WHERE r.id=? AND r.company_id=?";
const READ_FIN3_FX_RUN_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_FX_RUN_PERIOD,
    sql: SQL_RD_FIN3_FX_RUN_PERIOD,
    bind_count: 2,
    scope: "holding",
};

pub const RD_FIN3_PERIOD_BY_ID: &str = "finance_rd_fin3_period_by_id";
const SQL_RD_FIN3_PERIOD_BY_ID: &str = "SELECT * FROM finance_periods WHERE id=?";
const READ_FIN3_PERIOD_BY_ID: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_PERIOD_BY_ID,
    sql: SQL_RD_FIN3_PERIOD_BY_ID,
    bind_count: 1,
    scope: "holding",
};

pub const RD_FIN3_BOOK_MAPPING: &str = "finance_rd_fin3_book_mapping";
const SQL_RD_FIN3_BOOK_MAPPING: &str = "SELECT m.primary_account_id FROM finance_book_account_mappings m JOIN finance_book_rules r ON r.id=m.rule_id\n      WHERE r.company_id=? AND r.status='approved' AND m.secondary_account_id=? AND r.effective_date<=? ORDER BY r.effective_date DESC LIMIT 1";
const READ_FIN3_BOOK_MAPPING: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_BOOK_MAPPING,
    sql: SQL_RD_FIN3_BOOK_MAPPING,
    bind_count: 3,
    scope: "holding",
};

pub const RD_FIN3_OTHER_ACCOUNTS: &str = "finance_rd_fin3_other_accounts";
const SQL_RD_FIN3_OTHER_ACCOUNTS: &str = "SELECT a.id,a.chart_id,a.code,a.name,a.category,a.currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND a.currency=c.base_currency AND a.category IN ('other_income','other_expense') ORDER BY a.code";
const READ_FIN3_OTHER_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN3_OTHER_ACCOUNTS,
    sql: SQL_RD_FIN3_OTHER_ACCOUNTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_FIN4_CUSTOMER_PARTY: &str = "finance_rd_fin4_customer_party";
const SQL_RD_FIN4_CUSTOMER_PARTY: &str = "SELECT id FROM finance_parties WHERE id=? AND company_id=? AND kind='customer'";
const READ_FIN4_CUSTOMER_PARTY: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_CUSTOMER_PARTY,
    sql: SQL_RD_FIN4_CUSTOMER_PARTY,
    bind_count: 2,
    scope: "holding",
};
pub const RD_FIN4_REVENUE_CONTRACT_ROW: &str = "finance_rd_fin4_revenue_contract_row";
const SQL_RD_FIN4_REVENUE_CONTRACT_ROW: &str = "SELECT id FROM finance_revenue_contracts WHERE id=? AND company_id=?";
const READ_FIN4_REVENUE_CONTRACT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_REVENUE_CONTRACT_ROW,
    sql: SQL_RD_FIN4_REVENUE_CONTRACT_ROW,
    bind_count: 2,
    scope: "holding",
};
pub const RD_FIN4_PAYMENT_ROW: &str = "finance_rd_fin4_payment_row";
const SQL_RD_FIN4_PAYMENT_ROW: &str = "SELECT * FROM finance_payments WHERE id=? AND company_id=?";
const READ_FIN4_PAYMENT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_PAYMENT_ROW,
    sql: SQL_RD_FIN4_PAYMENT_ROW,
    bind_count: 2,
    scope: "holding",
};
pub const RD_FIN4_ACTIVE_CHART_ROW: &str = "finance_rd_fin4_active_chart_row";
const SQL_RD_FIN4_ACTIVE_CHART_ROW: &str = "SELECT id,base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_FIN4_ACTIVE_CHART_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_ACTIVE_CHART_ROW,
    sql: SQL_RD_FIN4_ACTIVE_CHART_ROW,
    bind_count: 2,
    scope: "holding",
};
pub const RD_FIN4_PERIOD_ROW: &str = "finance_rd_fin4_period_row";
const SQL_RD_FIN4_PERIOD_ROW: &str = "SELECT * FROM finance_periods WHERE id=? AND company_id=?";
const READ_FIN4_PERIOD_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_PERIOD_ROW,
    sql: SQL_RD_FIN4_PERIOD_ROW,
    bind_count: 2,
    scope: "holding",
};
pub const RD_FIN4_BANK_TXN_ROW: &str = "finance_rd_fin4_bank_txn_row";
const SQL_RD_FIN4_BANK_TXN_ROW: &str = "SELECT t.*,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=?";
const READ_FIN4_BANK_TXN_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_BANK_TXN_ROW,
    sql: SQL_RD_FIN4_BANK_TXN_ROW,
    bind_count: 2,
    scope: "holding",
};
pub const RD_FIN4_CONTROL_ACCOUNTS: &str = "finance_rd_fin4_control_accounts";
const SQL_RD_FIN4_CONTROL_ACCOUNTS: &str = "SELECT a.id,a.code,a.name,a.currency,a.control_kind,c.name chart_name,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND c.status='active' AND a.control_kind IN ('receivable','payable','bank') ORDER BY c.name,a.code";
const READ_FIN4_CONTROL_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_CONTROL_ACCOUNTS,
    sql: SQL_RD_FIN4_CONTROL_ACCOUNTS,
    bind_count: 1,
    scope: "holding",
};
pub const RD_FIN4_BANK_CLOSING: &str = "finance_rd_fin4_bank_closing";
const SQL_RD_FIN4_BANK_CLOSING: &str = "SELECT id,statement_number,statement_date,closing_minor,closing_fx_rate_micros,base_closing_minor,status FROM finance_bank_statements WHERE company_id=? AND bank_account=? AND statement_date<=? ORDER BY statement_date DESC,created_at DESC LIMIT 1";
const READ_FIN4_BANK_CLOSING: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_BANK_CLOSING,
    sql: SQL_RD_FIN4_BANK_CLOSING,
    bind_count: 3,
    scope: "holding",
};
pub const RD_FIN4_LEDGER_SIGNED: &str = "finance_rd_fin4_ledger_signed";
const SQL_RD_FIN4_LEDGER_SIGNED: &str = "SELECT COALESCE(SUM(l.base_debit_minor-l.base_credit_minor),0) value FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE j.company_id=? AND l.account_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=?";
const READ_FIN4_LEDGER_SIGNED: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN4_LEDGER_SIGNED,
    sql: SQL_RD_FIN4_LEDGER_SIGNED,
    bind_count: 3,
    scope: "holding",
};

/// Native successors of the static `finance` adapter point/list reads that
/// remained inline after the fin4 cutover. Each plan is byte-identical to the
/// retired literal; locks, assertions and owner-write statements stay in the
/// caller's transaction.
/// Native successor of the retired `getPayment` source-scoped bank receipt read. The caller binds `[paymentId, companyId]` and takes every row.
pub const RD_FIN5_PAYMENT_BANK_RECEIPTS: &str = "finance_rd_fin5_payment_bank_receipts";
const SQL_RD_FIN5_PAYMENT_BANK_RECEIPTS: &str = "SELECT t.id FROM finance_bank_transactions t JOIN command_receipts r ON r.record_id=t.statement_id AND r.operation='finance.bank.import' AND r.authority_json::jsonb->>'companyId'=t.company_id AND r.result_json::jsonb->>'settlementPaymentId'=? WHERE t.company_id=?";
const READ_FIN5_PAYMENT_BANK_RECEIPTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_PAYMENT_BANK_RECEIPTS,
    sql: SQL_RD_FIN5_PAYMENT_BANK_RECEIPTS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the configuration draft-account usage probe. The caller binds `[accountId, companyId]` and takes the first row.
pub const RD_FIN5_DRAFT_ACCOUNT_USAGE: &str = "finance_rd_fin5_draft_account_usage";
const SQL_RD_FIN5_DRAFT_ACCOUNT_USAGE: &str = "SELECT 1 FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE l.account_id=? AND j.company_id=? AND j.status='draft' LIMIT 1";
const READ_FIN5_DRAFT_ACCOUNT_USAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_DRAFT_ACCOUNT_USAGE,
    sql: SQL_RD_FIN5_DRAFT_ACCOUNT_USAGE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the configuration account-import chart currency read. The caller binds `[chartId, companyId]` and takes the first row.
pub const RD_FIN5_CHART_CURRENCY: &str = "finance_rd_fin5_chart_currency";
const SQL_RD_FIN5_CHART_CURRENCY: &str = "SELECT base_currency FROM finance_charts WHERE id=? AND company_id=?";
const READ_FIN5_CHART_CURRENCY: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_CHART_CURRENCY,
    sql: SQL_RD_FIN5_CHART_CURRENCY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the account-import structural-change probe. The caller binds the same account id six times and projects the `unused` column.
pub const RD_FIN5_ACCOUNT_UNUSED: &str = "finance_rd_fin5_account_unused";
const SQL_RD_FIN5_ACCOUNT_UNUSED: &str = "SELECT (NOT EXISTS(SELECT 1 FROM finance_journal_lines WHERE account_id=?) AND NOT EXISTS(SELECT 1 FROM finance_invoices WHERE debit_account_id=? OR credit_account_id=? OR tax_account_id=?) AND NOT EXISTS(SELECT 1 FROM finance_invoice_line_versions WHERE account_id=? OR tax_account_id=?)) unused";
const READ_FIN5_ACCOUNT_UNUSED: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_ACCOUNT_UNUSED,
    sql: SQL_RD_FIN5_ACCOUNT_UNUSED,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the payment confirmation source read. The caller binds `[paymentId, companyId]` and takes the first row.
pub const RD_FIN5_CONFIRMATION_PAYMENT: &str = "finance_rd_fin5_confirmation_payment";
const SQL_RD_FIN5_CONFIRMATION_PAYMENT: &str = "SELECT p.*,(SELECT r.result_json::jsonb->>'settlementInvoiceId' FROM command_receipts r WHERE r.record_id=p.id AND r.operation='finance.payment.create' AND r.authority_json::jsonb->>'companyId'=p.company_id ORDER BY r.created_at LIMIT 1) settlement_invoice_id FROM finance_payments p WHERE p.id=? AND p.company_id=?";
const READ_FIN5_CONFIRMATION_PAYMENT: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_CONFIRMATION_PAYMENT,
    sql: SQL_RD_FIN5_CONFIRMATION_PAYMENT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the payment realized-FX account read. The caller binds `[companyId, chartId, baseCurrency, gainAccountId, lossAccountId]`.
pub const RD_FIN5_REALIZED_FX_ACCOUNTS: &str = "finance_rd_fin5_realized_fx_accounts";
const SQL_RD_FIN5_REALIZED_FX_ACCOUNTS: &str = "SELECT id FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND currency=? AND ((id=? AND category='other_income') OR (id=? AND category='other_expense'))";
const READ_FIN5_REALIZED_FX_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_REALIZED_FX_ACCOUNTS,
    sql: SQL_RD_FIN5_REALIZED_FX_ACCOUNTS,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the bank-import account read. The caller binds `[accountId, companyId]` and takes the first row.
pub const RD_FIN5_BANK_ACCOUNT: &str = "finance_rd_fin5_bank_account";
const SQL_RD_FIN5_BANK_ACCOUNT: &str = "SELECT a.currency,a.control_kind,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id=? AND a.company_id=? AND a.category='asset' AND a.control_kind IN ('none','bank') AND a.status='active' AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved')";
const READ_FIN5_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_BANK_ACCOUNT,
    sql: SQL_RD_FIN5_BANK_ACCOUNT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the FX revaluation exposure row read. The caller binds the period end date three times, then `[companyId, chartId, baseCurrency, periodEndDate]`.
pub const RD_FIN5_FX_EXPOSURE_ROWS: &str = "finance_rd_fin5_fx_exposure_rows";
const SQL_RD_FIN5_FX_EXPOSURE_ROWS: &str = "SELECT i.id,i.kind,i.currency,i.total_minor,i.base_total_minor,i.fx_rate_micros,i.version,\n    CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END control_account_id,\n    i.total_minor-COALESCE((SELECT SUM(a.amount_minor) FROM finance_allocations a JOIN finance_payments p ON p.id=a.payment_id WHERE a.invoice_id=i.id AND p.status<>'voided' AND p.payment_date<=?),0) transaction_outstanding,\n    (CASE WHEN i.base_total_minor=0 AND i.total_minor>0 AND i.fx_rate_micros=1000000 THEN i.total_minor ELSE i.base_total_minor END)\n      -COALESCE((SELECT SUM(CASE WHEN a.base_invoice_minor=0 THEN a.amount_minor ELSE a.base_invoice_minor END) FROM finance_allocations a JOIN finance_payments p ON p.id=a.payment_id WHERE a.invoice_id=i.id AND p.status<>'voided' AND p.payment_date<=?),0)\n      +COALESCE((SELECT SUM(l.adjustment_minor) FROM finance_fx_revaluation_lines l JOIN finance_fx_revaluation_runs r ON r.id=l.run_id JOIN finance_periods rp ON rp.id=r.period_id WHERE l.invoice_id=i.id AND r.status='posted' AND rp.end_date<?),0) prior_base\n    FROM finance_invoices i JOIN finance_accounts a ON a.id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END\n    WHERE i.company_id=? AND a.chart_id=? AND i.currency<>? AND i.invoice_date<=? AND i.status IN ('posted','partially_paid','paid')\n    ORDER BY i.currency,i.invoice_number,i.id";
const READ_FIN5_FX_EXPOSURE_ROWS: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_FX_EXPOSURE_ROWS,
    sql: SQL_RD_FIN5_FX_EXPOSURE_ROWS,
    bind_count: 7,
    scope: "holding",
};

/// Native successor of the FX workspace currency list. The caller binds `[companyId, periodEndDate]`.
pub const RD_FIN5_FX_CURRENCIES: &str = "finance_rd_fin5_fx_currencies";
const SQL_RD_FIN5_FX_CURRENCIES: &str = "SELECT DISTINCT a.chart_id,c.name chart_name,c.base_currency,i.currency FROM finance_invoices i JOIN finance_accounts a ON a.id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END JOIN finance_charts c ON c.id=a.chart_id WHERE i.company_id=? AND i.currency<>c.base_currency AND i.invoice_date<=? AND i.status IN ('posted','partially_paid') AND i.outstanding_minor>0 ORDER BY c.name,i.currency";
const READ_FIN5_FX_CURRENCIES: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_FX_CURRENCIES,
    sql: SQL_RD_FIN5_FX_CURRENCIES,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the close subledger summary read. The caller binds `[companyId, periodEndDate, baseCurrency, periodId, kind, sourceAccountId]` and takes the first row.
pub const RD_FIN5_CLOSE_SUBLEDGER: &str = "finance_rd_fin5_close_subledger";
const SQL_RD_FIN5_CLOSE_SUBLEDGER: &str = "WITH history_cutoff AS (\n  SELECT ?::text company_id, ?::text as_of\n), historical_invoice_balances AS (\n  SELECT i.*, a.chart_id,\n    COALESCE(j.entry_date,i.invoice_date) recognition_date,\n    i.total_minor\n      - COALESCE(settlements.transaction_minor,0)\n      - COALESCE(credits.transaction_minor,0)\n      - COALESCE(billing_credits.transaction_minor,0)\n      - COALESCE(opening_reversal.transaction_minor,0)\n      + COALESCE(refunds.transaction_minor,0) historical_outstanding_minor,\n    (CASE WHEN i.base_total_minor=0 AND i.fx_rate_micros=1000000 THEN i.total_minor ELSE i.base_total_minor END)\n      - COALESCE(settlements.base_minor,0)\n      - COALESCE(credits.base_minor,0)\n      - COALESCE(billing_credits.base_minor,0)\n      - COALESCE(opening_reversal.base_minor,0)\n      + COALESCE(refunds.base_minor,0)\n      + COALESCE(revaluation.base_minor,0) historical_base_outstanding_minor,\n    (j.id IS NULL OR COALESCE(settlements.legacy_payment_evidence,false)) legacy_date_evidence\n  FROM finance_invoices i\n  JOIN history_cutoff h ON h.company_id=i.company_id\n  JOIN finance_accounts a ON a.id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END AND a.company_id=i.company_id\n  LEFT JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id\n  LEFT JOIN LATERAL (\n    SELECT SUM(x.amount_minor) transaction_minor,BOOL_OR(pj.id IS NULL) legacy_payment_evidence,\n      SUM(CASE WHEN x.base_invoice_minor=0 AND i.fx_rate_micros=1000000 THEN x.amount_minor ELSE x.base_invoice_minor END) base_minor\n    FROM finance_allocations x\n    JOIN finance_payments p ON p.id=x.payment_id AND p.company_id=i.company_id\n    LEFT JOIN finance_journals pj ON pj.id=p.journal_id AND pj.company_id=i.company_id\n    LEFT JOIN finance_payment_reversals pr ON pr.payment_id=p.id\n    LEFT JOIN finance_journals rj ON rj.id=pr.reversal_journal_id AND rj.company_id=i.company_id\n    WHERE x.invoice_id=i.id AND COALESCE(pj.entry_date,p.payment_date)<=h.as_of\n      AND (pj.status IN ('posted','reversed') OR (pj.id IS NULL AND p.status='settled'))\n      AND (rj.id IS NULL OR rj.entry_date>h.as_of)\n  ) settlements ON true\n  LEFT JOIN LATERAL (\n    SELECT SUM(r.total_minor) transaction_minor,\n      SUM((SELECT COALESCE(SUM(CASE WHEN i.kind='receivable' THEN l.base_credit_minor-l.base_debit_minor ELSE l.base_debit_minor-l.base_credit_minor END),0)\n        FROM finance_journal_lines l WHERE (l.journal_id=cj.id OR l.journal_id IN (\n          SELECT fj.id FROM finance_journals fj WHERE fj.id=r.fx_journal_id AND fj.company_id=i.company_id\n            AND fj.status IN ('posted','reversed') AND fj.entry_date<=h.as_of)) AND l.account_id=a.id)) base_minor\n    FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r\n    JOIN finance_journals cj ON cj.id=r.credit_journal_id AND cj.company_id=i.company_id\n    WHERE r.invoice_id=i.id AND cj.status IN ('posted','reversed') AND cj.entry_date<=h.as_of\n  ) credits ON true\n  LEFT JOIN LATERAL (\n    SELECT SUM(c.total_minor) transaction_minor,\n      SUM((SELECT COALESCE(SUM(l.base_credit_minor-l.base_debit_minor),0) FROM finance_journal_lines l WHERE l.journal_id=cj.id AND l.account_id=a.id)) base_minor\n    FROM finance_billing_corrections c JOIN finance_journals cj ON cj.id=c.credit_journal_id AND cj.company_id=i.company_id\n    WHERE c.invoice_id=i.id AND c.company_id=i.company_id AND c.status='posted' AND cj.status='posted' AND cj.entry_date<=h.as_of\n  ) billing_credits ON true\n  LEFT JOIN LATERAL (\n    SELECT SUM(CASE WHEN rj.id IS NOT NULL THEN i.total_minor ELSE 0 END) transaction_minor,\n      SUM(CASE WHEN rj.id IS NULL THEN 0 WHEN i.base_total_minor=0 AND i.fx_rate_micros=1000000 THEN i.total_minor ELSE i.base_total_minor END) base_minor\n    FROM finance_journals rj WHERE rj.company_id=i.company_id AND rj.source_type='reversal'\n      AND rj.source_id=j.id AND rj.status IN ('posted','reversed') AND rj.entry_date<=h.as_of\n      AND i.source_type='opening_import'\n  ) opening_reversal ON true\n  LEFT JOIN LATERAL (\n    SELECT SUM(p.amount_minor) transaction_minor,\n      SUM((SELECT COALESCE(SUM(CASE WHEN i.kind='receivable' THEN l.base_debit_minor-l.base_credit_minor ELSE l.base_credit_minor-l.base_debit_minor END),0)\n        FROM finance_journal_lines l WHERE (l.journal_id=pj.id OR l.journal_id=rfj.id) AND l.account_id=a.id)) base_minor\n    FROM finance_refund_obligations o JOIN finance_refund_instructions ri ON ri.obligation_id=o.id\n    JOIN finance_payments p ON p.id=ri.payment_id AND p.company_id=i.company_id\n    JOIN finance_journals pj ON pj.id=p.journal_id AND pj.company_id=i.company_id\n    LEFT JOIN finance_journals rfj ON rfj.id=ri.fx_journal_id AND rfj.company_id=i.company_id AND rfj.status IN ('posted','reversed') AND rfj.entry_date<=h.as_of\n    WHERE o.invoice_id=i.id AND pj.status IN ('posted','reversed') AND pj.entry_date<=h.as_of\n  ) refunds ON true\n  LEFT JOIN LATERAL (\n    SELECT SUM(l.adjustment_minor) base_minor FROM finance_fx_revaluation_lines l\n    JOIN finance_fx_revaluation_runs r ON r.id=l.run_id AND r.company_id=i.company_id\n    JOIN finance_periods rp ON rp.id=r.period_id\n    WHERE l.invoice_id=i.id AND r.status='posted' AND rp.end_date<=h.as_of\n  ) revaluation ON true\n  WHERE COALESCE(j.entry_date,i.invoice_date)<=h.as_of\n    AND (j.status IN ('posted','reversed') OR (j.id IS NULL AND i.status IN ('posted','partially_paid','paid')))\n)\n      SELECT COALESCE(SUM(i.historical_base_outstanding_minor),0) value,COUNT(*) invoice_count,\n        COUNT(*) FILTER(WHERE i.currency<>? AND i.historical_outstanding_minor>0 AND NOT EXISTS(\n          SELECT 1 FROM finance_fx_revaluation_lines l JOIN finance_fx_revaluation_runs r ON r.id=l.run_id\n          WHERE l.invoice_id=i.id AND r.period_id=? AND r.status='posted')) foreign_open_count,\n        COUNT(*) FILTER(WHERE i.legacy_date_evidence) legacy_date_count\n      FROM historical_invoice_balances i WHERE i.kind=? AND\n        CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END=?";
const READ_FIN5_CLOSE_SUBLEDGER: NativeReadStatement = NativeReadStatement {
    kind: RD_FIN5_CLOSE_SUBLEDGER,
    sql: SQL_RD_FIN5_CLOSE_SUBLEDGER,
    bind_count: 6,
    scope: "holding",
};

/// Native successors of the fixed `finance-tax-register` workspace reads that
/// remained inline after the tax point/count cutover. Each plan is
/// byte-identical to the retired literal; assertion guards and the
/// reconciliation/missing-source fragments they share stay in the caller.
/// Native successor of the VAT reconciliation evidence rows. The caller binds the same `[companyId, chartId, start, end]` payload four times.
pub const RD_TAX_REGISTER_RECONCILIATION_ROWS: &str = "finance_rd_tax_register_reconciliation_rows";
const SQL_RD_TAX_REGISTER_RECONCILIATION_ROWS: &str = "WITH tax_accounts AS (\n      SELECT DISTINCT i.tax_account_id id,CASE WHEN i.kind='receivable' THEN 'output' ELSE 'input' END direction\n      FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.company_id=? AND j.chart_id=? AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    ) SELECT a.id,a.direction,ac.code,ac.name,\n      COALESCE((SELECT SUM(CASE WHEN a.direction='output' THEN l.base_credit_minor-l.base_debit_minor ELSE l.base_debit_minor-l.base_credit_minor END)\n        FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE l.account_id=a.id AND j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date BETWEEN ? AND ?),0) ledger_minor,\n      COALESCE((SELECT SUM(t.tax_minor) FROM finance_current_tax_entries t WHERE t.tax_account_id=a.id AND t.company_id=? AND t.chart_id=? AND t.direction=a.direction AND t.status='approved' AND t.accounting_date BETWEEN ? AND ?),0) register_minor,\n      COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_current_tax_entries t WHERE t.tax_account_id=a.id AND t.company_id=? AND t.chart_id=? AND t.direction=a.direction AND t.status='approved' AND t.accounting_date BETWEEN ? AND ?),'[]'::jsonb)::text register_evidence_json\n      FROM tax_accounts a JOIN finance_accounts ac ON ac.id=a.id ORDER BY a.id,a.direction";
const READ_TAX_REGISTER_RECONCILIATION_ROWS: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_RECONCILIATION_ROWS,
    sql: SQL_RD_TAX_REGISTER_RECONCILIATION_ROWS,
    bind_count: 16,
    scope: "holding",
};

/// Native successor of the VAT missing-source count. The caller binds the same `[companyId, chartId, start, end]` payload three times and projects `count`.
pub const RD_TAX_REGISTER_MISSING_SOURCES: &str = "finance_rd_tax_register_missing_sources";
const SQL_RD_TAX_REGISTER_MISSING_SOURCES: &str = "SELECT COUNT(*) FROM (SELECT i.id FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id\n    WHERE i.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=i.company_id AND t.source_type='invoice' AND t.source_id=i.id AND t.status='approved')\n    UNION ALL SELECT r.id FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=r.credit_journal_id\n    WHERE r.company_id=? AND j.chart_id=? AND r.status='posted' AND j.status='posted' AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='commerce_return' AND t.source_id=r.id AND t.status='approved')\n    UNION ALL SELECT r.id FROM finance_billing_corrections r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=r.credit_journal_id\n    WHERE r.company_id=? AND j.chart_id=? AND r.status='posted' AND j.status='posted' AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='billing_credit' AND t.source_id=r.id AND t.status='approved')) pending";
const READ_TAX_REGISTER_MISSING_SOURCES: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_MISSING_SOURCES,
    sql: SQL_RD_TAX_REGISTER_MISSING_SOURCES,
    bind_count: 12,
    scope: "holding",
};

/// Native successor of the VAT correction replacement-entry list. The caller binds `[correctionId]`.
pub const RD_TAX_REGISTER_REPLACEMENT_ENTRIES: &str = "finance_rd_tax_register_replacement_entries";
const SQL_RD_TAX_REGISTER_REPLACEMENT_ENTRIES: &str = "SELECT * FROM finance_tax_entries WHERE correction_id=? ORDER BY id";
const READ_TAX_REGISTER_REPLACEMENT_ENTRIES: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_REPLACEMENT_ENTRIES,
    sql: SQL_RD_TAX_REGISTER_REPLACEMENT_ENTRIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the VAT workspace current-entry list. The caller binds `[companyId, chartId, filingMonth]`.
pub const RD_TAX_REGISTER_WORKSPACE_ENTRIES: &str = "finance_rd_tax_register_workspace_entries";
const SQL_RD_TAX_REGISTER_WORKSPACE_ENTRIES: &str = "SELECT * FROM finance_current_tax_entries WHERE company_id=? AND chart_id=? AND claim_month=? ORDER BY tax_point_date,id LIMIT 1000";
const READ_TAX_REGISTER_WORKSPACE_ENTRIES: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_WORKSPACE_ENTRIES,
    sql: SQL_RD_TAX_REGISTER_WORKSPACE_ENTRIES,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the VAT workspace source-candidate list. The caller binds `[companyId, chartId]` three times.
pub const RD_TAX_REGISTER_WORKSPACE_CANDIDATES: &str = "finance_rd_tax_register_workspace_candidates";
const SQL_RD_TAX_REGISTER_WORKSPACE_CANDIDATES: &str = "SELECT * FROM (SELECT i.id,i.version,i.invoice_number,i.invoice_date,i.kind,i.subtotal_minor,i.tax_minor,j.entry_date accounting_date,p.name party_name,'invoice' source_type\n      FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id JOIN finance_parties p ON p.id=i.party_id\n      WHERE i.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND i.currency='THB' AND i.tax_account_id IS NOT NULL\n      AND NOT EXISTS(SELECT 1 FROM finance_tax_entries t WHERE t.company_id=i.company_id AND t.source_type='invoice' AND t.source_id=i.id AND t.status<>'rejected')\n      UNION ALL SELECT r.id,r.version,r.number,r.return_date,i.kind,-r.subtotal_minor,-r.tax_minor,j.entry_date,p.name,'commerce_return'\n      FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_parties p ON p.id=i.party_id JOIN finance_journals j ON j.id=r.credit_journal_id\n      WHERE r.company_id=? AND j.chart_id=? AND r.status='posted' AND j.status='posted' AND i.currency='THB' AND i.tax_account_id IS NOT NULL\n      AND NOT EXISTS(SELECT 1 FROM finance_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='commerce_return' AND t.source_id=r.id AND t.status<>'rejected')\n      UNION ALL SELECT r.id,r.version,r.number,r.entry_date,i.kind,-r.subtotal_minor,-r.tax_minor,j.entry_date,p.name,'billing_credit'\n      FROM finance_billing_corrections r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_parties p ON p.id=i.party_id JOIN finance_journals j ON j.id=r.credit_journal_id\n      WHERE r.company_id=? AND j.chart_id=? AND r.status='posted' AND j.status='posted' AND i.currency='THB' AND i.tax_account_id IS NOT NULL\n      AND NOT EXISTS(SELECT 1 FROM finance_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='billing_credit' AND t.source_id=r.id AND t.status<>'rejected')) candidates\n      ORDER BY accounting_date,id LIMIT 100";
const READ_TAX_REGISTER_WORKSPACE_CANDIDATES: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_WORKSPACE_CANDIDATES,
    sql: SQL_RD_TAX_REGISTER_WORKSPACE_CANDIDATES,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the VAT workspace package list. The caller binds `[companyId, chartId, filingMonth]`.
pub const RD_TAX_REGISTER_WORKSPACE_PACKAGES: &str = "finance_rd_tax_register_workspace_packages";
const SQL_RD_TAX_REGISTER_WORKSPACE_PACKAGES: &str = "SELECT * FROM finance_statutory_packages WHERE company_id=? AND chart_id=? AND filing_month=? AND form_code='PP30' ORDER BY created_at DESC LIMIT 50";
const READ_TAX_REGISTER_WORKSPACE_PACKAGES: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_WORKSPACE_PACKAGES,
    sql: SQL_RD_TAX_REGISTER_WORKSPACE_PACKAGES,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the VAT workspace correction list. The caller binds `[companyId, chartId]`.
pub const RD_TAX_REGISTER_WORKSPACE_CORRECTIONS: &str = "finance_rd_tax_register_workspace_corrections";
const SQL_RD_TAX_REGISTER_WORKSPACE_CORRECTIONS: &str = "SELECT c.*,t.document_reference FROM finance_vat_corrections c JOIN finance_tax_entries t ON t.id=c.root_entry_id WHERE c.company_id=? AND c.chart_id=? ORDER BY (c.status='prepared') DESC,c.created_at DESC,c.id LIMIT 100";
const READ_TAX_REGISTER_WORKSPACE_CORRECTIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_WORKSPACE_CORRECTIONS,
    sql: SQL_RD_TAX_REGISTER_WORKSPACE_CORRECTIONS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the VAT correction detail rows. The caller binds `[correctionId, companyId, rootEntryId]`.
pub const RD_TAX_REGISTER_CORRECTION_DETAIL_ROWS: &str = "finance_rd_tax_register_correction_detail_rows";
const SQL_RD_TAX_REGISTER_CORRECTION_DETAIL_ROWS: &str = "SELECT t.*,to_jsonb(p)::text previous_json FROM finance_tax_entries t JOIN finance_tax_entries p ON p.id=t.replaces_entry_id WHERE t.correction_id=? AND t.company_id=? ORDER BY (t.replaces_entry_id=?) DESC,t.id";
const READ_TAX_REGISTER_CORRECTION_DETAIL_ROWS: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_CORRECTION_DETAIL_ROWS,
    sql: SQL_RD_TAX_REGISTER_CORRECTION_DETAIL_ROWS,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the VAT entry source history. The caller binds `[companyId, sourceType, sourceId]`.
pub const RD_TAX_REGISTER_ENTRY_HISTORY: &str = "finance_rd_tax_register_entry_history";
const SQL_RD_TAX_REGISTER_ENTRY_HISTORY: &str = "SELECT * FROM finance_tax_entries WHERE company_id=? AND source_type=? AND source_id=? ORDER BY created_at,id LIMIT 1000";
const READ_TAX_REGISTER_ENTRY_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_ENTRY_HISTORY,
    sql: SQL_RD_TAX_REGISTER_ENTRY_HISTORY,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the VAT package event list. The caller binds `[packageId]`.
pub const RD_TAX_REGISTER_PACKAGE_EVENTS: &str = "finance_rd_tax_register_package_events";
const SQL_RD_TAX_REGISTER_PACKAGE_EVENTS: &str = "SELECT * FROM finance_statutory_package_events WHERE package_id=? ORDER BY version";
const READ_TAX_REGISTER_PACKAGE_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_PACKAGE_EVENTS,
    sql: SQL_RD_TAX_REGISTER_PACKAGE_EVENTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired company-money scale read. Caller binds `[companyId, currency]`.
pub const RD_MONEY_SCALE: &str = "finance_rd_money_scale";
const SQL_RD_MONEY_SCALE: &str =
    "SELECT scale FROM company_currency_scales WHERE company_id=? AND currency=?";
const READ_MONEY_SCALE: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_SCALE,
    sql: SQL_RD_MONEY_SCALE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired company-money settings read. Caller binds `[companyId]`.
pub const RD_MONEY_SETTINGS: &str = "finance_rd_money_settings";
const SQL_RD_MONEY_SETTINGS: &str =
    "SELECT default_currency FROM company_money_settings WHERE company_id=?";
const READ_MONEY_SETTINGS: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_SETTINGS,
    sql: SQL_RD_MONEY_SETTINGS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired company-money display-preference read. Caller binds `[companyId, userId]`.
pub const RD_MONEY_PREFERENCE: &str = "finance_rd_money_preference";
const SQL_RD_MONEY_PREFERENCE: &str =
    "SELECT display_currency FROM user_currency_preferences WHERE company_id=? AND user_id=?";
const READ_MONEY_PREFERENCE: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_PREFERENCE,
    sql: SQL_RD_MONEY_PREFERENCE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired company-money carried snapshot read. Caller binds `[companyId, sourceType, sourceId, amountKind]`.
pub const RD_MONEY_CARRY_SOURCE: &str = "finance_rd_money_carry_source";
const SQL_RD_MONEY_CARRY_SOURCE: &str = "SELECT currency,currency_scale,amount_units::text,usd_units::text,fx_rate_id,used_latest_fallback,original_source_type FROM money_transaction_snapshots WHERE company_id=? AND source_type=? AND source_id=? AND amount_kind=?";
const READ_MONEY_CARRY_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_CARRY_SOURCE,
    sql: SQL_RD_MONEY_CARRY_SOURCE,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the retired company-money reversal snapshot read. Caller binds `[companyId, sourceType, sourceId, amountKind]`.
pub const RD_MONEY_REVERSAL_SOURCE: &str = "finance_rd_money_reversal_source";
const SQL_RD_MONEY_REVERSAL_SOURCE: &str = "SELECT currency,currency_scale,amount_units::text,usd_units::text,fx_rate_id,used_latest_fallback FROM money_transaction_snapshots WHERE company_id=? AND source_type=? AND source_id=? AND amount_kind=?";
const READ_MONEY_REVERSAL_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_MONEY_REVERSAL_SOURCE,
    sql: SQL_RD_MONEY_REVERSAL_SOURCE,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the retired accounting-profile list. Caller binds `[companyId]`.
pub const RD_PROFILE_LIST: &str = "finance_rd_profile_list";
const SQL_RD_PROFILE_LIST: &str = "SELECT p.*,c.name chart_name,c.base_currency FROM finance_accounting_profiles p JOIN finance_charts c ON c.id=p.statutory_chart_id WHERE p.company_id=? ORDER BY p.created_at DESC,p.id";
const READ_PROFILE_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_PROFILE_LIST,
    sql: SQL_RD_PROFILE_LIST,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired approved-profile existence read. Caller binds `[companyId]`.
pub const RD_PROFILE_APPROVED_EXISTS: &str = "finance_rd_profile_approved_exists";
const SQL_RD_PROFILE_APPROVED_EXISTS: &str =
    "SELECT 1 FROM finance_accounting_profiles WHERE company_id=? AND status='approved'";
const READ_PROFILE_APPROVED_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_PROFILE_APPROVED_EXISTS,
    sql: SQL_RD_PROFILE_APPROVED_EXISTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired financial-event history read. Caller binds `[companyId, chartId, startDate, startDate, endDate, endDate]`.
pub const RD_PROFILE_EVENTS: &str = "finance_rd_profile_events";
const SQL_RD_PROFILE_EVENTS: &str = "SELECT * FROM finance_financial_events WHERE company_id=? AND chart_id=? AND (?::text IS NULL OR effective_date>=?) AND (?::text IS NULL OR effective_date<=?) ORDER BY effective_date,id LIMIT 1000";
const READ_PROFILE_EVENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_PROFILE_EVENTS,
    sql: SQL_RD_PROFILE_EVENTS,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the retired workspace due-amount aggregate. Caller binds `[companyId, today, today]`.
pub const RD_WORKSPACE_DUE_AMOUNTS: &str = "finance_rd_workspace_due_amounts";
const SQL_RD_WORKSPACE_DUE_AMOUNTS: &str = "SELECT kind,currency,SUM(outstanding_minor) amount_minor FROM finance_invoices\n    WHERE company_id=? AND status IN ('posted','partially_paid') AND outstanding_minor>0\n      AND ((kind='receivable' AND due_date<?) OR (kind='payable' AND due_date<=?))\n    GROUP BY kind,currency ORDER BY kind,currency";
const READ_WORKSPACE_DUE_AMOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKSPACE_DUE_AMOUNTS,
    sql: SQL_RD_WORKSPACE_DUE_AMOUNTS,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the retired workspace generic-payment list. Caller binds `[companyId]`.
pub const RD_WORKSPACE_GENERIC_PAYMENTS: &str = "finance_rd_workspace_generic_payments";
const SQL_RD_WORKSPACE_GENERIC_PAYMENTS: &str = "SELECT p.id,p.payment_number source_id,p.kind,p.payment_date due_date,p.currency,p.outstanding_minor amount_minor,p.status\n      FROM finance_payments p WHERE p.company_id=? AND p.status NOT IN ('settled','voided') AND p.outstanding_minor>0 ORDER BY p.payment_date,p.id";
const READ_WORKSPACE_GENERIC_PAYMENTS: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKSPACE_GENERIC_PAYMENTS,
    sql: SQL_RD_WORKSPACE_GENERIC_PAYMENTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired workspace supplier-batch list. Caller binds `[companyId]`.
pub const RD_WORKSPACE_SUPPLIER_BATCHES: &str = "finance_rd_workspace_supplier_batches";
const SQL_RD_WORKSPACE_SUPPLIER_BATCHES: &str = "SELECT b.id,b.planned_date due_date,b.currency,b.status,\n      COALESCE(SUM(CASE WHEN i.status IN ('reserved','exported','unknown','failed') THEN i.amount_minor ELSE 0 END),0) amount_minor\n      FROM finance_supplier_batches b LEFT JOIN finance_supplier_instructions i ON i.batch_id=b.id\n      WHERE b.company_id=? AND b.status IN ('draft','approved','exported')\n        AND (b.status IN ('draft','approved') OR EXISTS (SELECT 1 FROM finance_supplier_instructions pending WHERE pending.batch_id=b.id AND pending.status IN ('exported','unknown','failed')))\n      GROUP BY b.id ORDER BY b.planned_date,b.id";
const READ_WORKSPACE_SUPPLIER_BATCHES: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKSPACE_SUPPLIER_BATCHES,
    sql: SQL_RD_WORKSPACE_SUPPLIER_BATCHES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired workspace active-party list. Caller binds `[companyId]`.
pub const RD_WORKSPACE_PARTIES: &str = "finance_rd_workspace_parties";
const SQL_RD_WORKSPACE_PARTIES: &str = "SELECT id,kind,code,name,currency,status,version,updated_at FROM finance_parties WHERE company_id=? AND kind IN ('customer','supplier') AND status='active' ORDER BY kind,name";
const READ_WORKSPACE_PARTIES: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKSPACE_PARTIES,
    sql: SQL_RD_WORKSPACE_PARTIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the retired workspace profile count. Caller binds `[companyId, businessDate]`.
pub const RD_WORKSPACE_PROFILE_COUNT: &str = "finance_rd_workspace_profile_count";
const SQL_RD_WORKSPACE_PROFILE_COUNT: &str = "SELECT count(*) count FROM finance_accounting_profiles p JOIN finance_charts c ON c.id=p.statutory_chart_id AND c.company_id=p.company_id AND c.status='active' WHERE p.company_id=? AND p.status='approved' AND p.effective_date<=?";
const READ_WORKSPACE_PROFILE_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKSPACE_PROFILE_COUNT,
    sql: SQL_RD_WORKSPACE_PROFILE_COUNT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the retired workspace configured-control count. Caller binds `[companyId]`.
pub const RD_WORKSPACE_CONTROL_COUNT: &str = "finance_rd_workspace_control_count";
const SQL_RD_WORKSPACE_CONTROL_COUNT: &str = "SELECT count(*) count FROM (SELECT a.chart_id FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id AND c.status='active' WHERE a.company_id=? AND a.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.secondary_chart_id=a.chart_id AND r.status='approved') GROUP BY a.chart_id HAVING bool_or(a.control_kind='bank' AND a.category='asset') AND bool_or(a.control_kind='receivable' AND a.category='asset') AND bool_or(a.control_kind='payable' AND a.category='liability')) configured";
const READ_WORKSPACE_CONTROL_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_WORKSPACE_CONTROL_COUNT,
    sql: SQL_RD_WORKSPACE_CONTROL_COUNT,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce-settings image read. Caller binds `[companyId]` and takes the first row.
pub const RD_COMMERCE_SETTINGS_IMAGE: &str = "finance_rd_commerce_settings_image";
const SQL_RD_COMMERCE_SETTINGS_IMAGE: &str = "SELECT s.*,c.base_currency,d.id approved_sales_defaults_id,COALESCE(d.receivable_account_id,s.receivable_account_id) receivable_account_id,COALESCE(d.revenue_account_id,s.revenue_account_id) revenue_account_id,CASE WHEN d.id IS NOT NULL THEN d.tax_account_id ELSE s.output_tax_account_id END output_tax_account_id FROM (SELECT \"company_id\",\"chart_id\",\"currency\",\"receivable_account_id\",\"payable_account_id\",\"revenue_account_id\",\"inventory_account_id\",\"clearing_account_id\",\"cogs_account_id\",\"input_tax_account_id\",\"output_tax_account_id\",\"cash_account_id\" FROM commerce_settings) s JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id AND c.status='active' LEFT JOIN finance_sales_defaults d ON d.company_id=s.company_id AND d.chart_id=s.chart_id AND d.currency=s.currency AND d.status='approved' AND EXISTS(SELECT 1 FROM finance_accounts ar WHERE ar.id=d.receivable_account_id AND ar.company_id=d.company_id AND ar.chart_id=d.chart_id AND ar.currency=d.currency AND ar.control_kind='receivable' AND ar.status='active') AND EXISTS(SELECT 1 FROM finance_accounts rev WHERE rev.id=d.revenue_account_id AND rev.company_id=d.company_id AND rev.chart_id=d.chart_id AND rev.currency=d.currency AND rev.category='revenue' AND rev.status='active') AND (d.tax_account_id IS NULL OR EXISTS(SELECT 1 FROM finance_accounts vat WHERE vat.id=d.tax_account_id AND vat.company_id=d.company_id AND vat.chart_id=d.chart_id AND vat.currency=d.currency AND vat.category='liability' AND vat.control_kind='none' AND vat.status='active')) WHERE s.company_id=?";
const READ_RD_COMMERCE_SETTINGS_IMAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_SETTINGS_IMAGE,
    sql: SQL_RD_COMMERCE_SETTINGS_IMAGE,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce-settings approved sales-defaults fallback. Caller binds `[companyId]` and takes the first row.
pub const RD_COMMERCE_SALES_DEFAULTS: &str = "finance_rd_commerce_sales_defaults";
const SQL_RD_COMMERCE_SALES_DEFAULTS: &str = "SELECT d.company_id,d.chart_id,d.currency,c.base_currency,d.id approved_sales_defaults_id,d.receivable_account_id,d.revenue_account_id,d.tax_account_id output_tax_account_id,NULL::text inventory_account_id,NULL::text cogs_account_id,NULL::text clearing_account_id,NULL::text payable_account_id,NULL::text input_tax_account_id,NULL::text cash_account_id FROM finance_sales_defaults d JOIN finance_charts c ON c.id=d.chart_id AND c.company_id=d.company_id AND c.status='active' WHERE d.company_id=? AND d.status='approved' AND EXISTS(SELECT 1 FROM finance_accounts ar WHERE ar.id=d.receivable_account_id AND ar.company_id=d.company_id AND ar.chart_id=d.chart_id AND ar.currency=d.currency AND ar.control_kind='receivable' AND ar.status='active') AND EXISTS(SELECT 1 FROM finance_accounts rev WHERE rev.id=d.revenue_account_id AND rev.company_id=d.company_id AND rev.chart_id=d.chart_id AND rev.currency=d.currency AND rev.category='revenue' AND rev.status='active') AND (d.tax_account_id IS NULL OR EXISTS(SELECT 1 FROM finance_accounts vat WHERE vat.id=d.tax_account_id AND vat.company_id=d.company_id AND vat.chart_id=d.chart_id AND vat.currency=d.currency AND vat.category='liability' AND vat.control_kind='none' AND vat.status='active')) ORDER BY d.created_at DESC,d.id LIMIT 1";
const READ_RD_COMMERCE_SALES_DEFAULTS: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_SALES_DEFAULTS,
    sql: SQL_RD_COMMERCE_SALES_DEFAULTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce order row read. Caller binds `[id, companyId, branchId, branchId, departmentId, departmentId]` and takes the first row.
pub const RD_COMMERCE_ORDER_ROW: &str = "finance_rd_commerce_order_row";
const SQL_RD_COMMERCE_ORDER_ROW: &str = "SELECT o.*,p.name party_name,p.code party_code,p.notification_email,p.notification_consent,p.version party_version,w.name warehouse_name FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o JOIN finance_parties p ON p.id=o.party_id LEFT JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"code\",\"name\",\"status\",\"version\" FROM commerce_warehouses) w ON w.id=o.warehouse_id WHERE o.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?)";
const READ_RD_COMMERCE_ORDER_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_ORDER_ROW,
    sql: SQL_RD_COMMERCE_ORDER_ROW,
    bind_count: 6,
    scope: "holding",
};

/// Native successor of the commerce order list read. Caller binds `[companyId, branchId, branchId, departmentId, departmentId]` and reads all rows.
pub const RD_COMMERCE_ORDER_LIST: &str = "finance_rd_commerce_order_list";
const SQL_RD_COMMERCE_ORDER_LIST: &str = "SELECT o.*,p.name party_name FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o JOIN finance_parties p ON p.id=o.party_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) ORDER BY o.created_at DESC LIMIT 250";
const READ_RD_COMMERCE_ORDER_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_ORDER_LIST,
    sql: SQL_RD_COMMERCE_ORDER_LIST,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the commerce order work-list read. Caller binds `[companyId, branchId, branchId, departmentId, departmentId]` and reads all rows.
pub const RD_COMMERCE_ORDER_WORK_LIST: &str = "finance_rd_commerce_order_work_list";
const SQL_RD_COMMERCE_ORDER_WORK_LIST: &str = "SELECT o.* FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o JOIN finance_parties p ON p.id=o.party_id LEFT JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"code\",\"name\",\"status\",\"version\" FROM commerce_warehouses) w ON w.id=o.warehouse_id WHERE o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?) ORDER BY o.updated_at DESC";
const READ_RD_COMMERCE_ORDER_WORK_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_ORDER_WORK_LIST,
    sql: SQL_RD_COMMERCE_ORDER_WORK_LIST,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the commerce fulfillment list read. Caller binds `[orderId]` and reads all rows.
pub const RD_COMMERCE_FULFILLMENT_LIST: &str = "finance_rd_commerce_fulfillment_list";
const SQL_RD_COMMERCE_FULFILLMENT_LIST: &str = "SELECT f.*,i.invoice_number,i.total_minor,i.outstanding_minor,i.status invoice_status,j.status stock_journal_status,c.base_currency stock_currency FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\",\"completion_kind\",\"completion_note\" FROM commerce_fulfillments) f LEFT JOIN finance_invoices i ON i.id=f.invoice_id LEFT JOIN finance_journals j ON j.id=f.journal_id LEFT JOIN finance_charts c ON c.id=j.chart_id WHERE f.order_id=? ORDER BY f.created_at DESC";
const READ_RD_COMMERCE_FULFILLMENT_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_FULFILLMENT_LIST,
    sql: SQL_RD_COMMERCE_FULFILLMENT_LIST,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce return list read. Caller binds `[orderId]` and reads all rows.
pub const RD_COMMERCE_RETURN_LIST: &str = "finance_rd_commerce_return_list";
const SQL_RD_COMMERCE_RETURN_LIST: &str = "SELECT r.*,sj.status stock_journal_status,cj.status credit_journal_status,gf.status goods_fx_journal_status,i.currency invoice_currency,c.base_currency stock_currency FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id LEFT JOIN finance_journals sj ON sj.id=r.stock_journal_id LEFT JOIN finance_journals cj ON cj.id=r.credit_journal_id LEFT JOIN finance_journals gf ON gf.id=r.goods_fx_journal_id LEFT JOIN finance_charts c ON c.id=sj.chart_id WHERE r.order_id=? ORDER BY r.created_at DESC";
const READ_RD_COMMERCE_RETURN_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_RETURN_LIST,
    sql: SQL_RD_COMMERCE_RETURN_LIST,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce fulfillment row read. Caller binds `[fulfillmentId]` and takes the first row.
pub const RD_COMMERCE_FULFILLMENT_ROW: &str = "finance_rd_commerce_fulfillment_row";
const SQL_RD_COMMERCE_FULFILLMENT_ROW: &str = "SELECT f.*,i.status invoice_status,i.outstanding_minor,o.id order_id,o.kind,o.company_id,o.branch_id,o.warehouse_id,o.party_id FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\",\"completion_kind\",\"completion_note\" FROM commerce_fulfillments) f JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=f.order_id JOIN finance_invoices i ON i.id=f.invoice_id WHERE f.id=?";
const READ_RD_COMMERCE_FULFILLMENT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_FULFILLMENT_ROW,
    sql: SQL_RD_COMMERCE_FULFILLMENT_ROW,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce return row read. Caller binds `[returnId, companyId]` and takes the first row.
pub const RD_COMMERCE_RETURN_ROW: &str = "finance_rd_commerce_return_row";
const SQL_RD_COMMERCE_RETURN_ROW: &str = "SELECT r.*,o.kind order_kind,o.warehouse_id,i.debit_account_id,i.credit_account_id,i.tax_account_id,i.currency invoice_currency FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=r.order_id JOIN finance_invoices i ON i.id=r.invoice_id WHERE r.id=? AND r.company_id=?";
const READ_RD_COMMERCE_RETURN_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_RETURN_ROW,
    sql: SQL_RD_COMMERCE_RETURN_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the commerce fulfillment journal read. Caller binds `[fulfillmentId, companyId]` and takes the first row.
pub const RD_COMMERCE_FULFILLMENT_JOURNAL: &str = "finance_rd_commerce_fulfillment_journal";
const SQL_RD_COMMERCE_FULFILLMENT_JOURNAL: &str = "SELECT j.id,j.chart_id,j.currency,j.status,c.base_currency FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\",\"completion_kind\",\"completion_note\" FROM commerce_fulfillments) f JOIN finance_journals j ON j.id=f.journal_id JOIN finance_charts c ON c.id=j.chart_id WHERE f.id=? AND j.company_id=?";
const READ_RD_COMMERCE_FULFILLMENT_JOURNAL: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_FULFILLMENT_JOURNAL,
    sql: SQL_RD_COMMERCE_FULFILLMENT_JOURNAL,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the commerce return invoice read. Caller binds `[returnId, companyId]` and takes the first row.
pub const RD_COMMERCE_RETURN_INVOICE: &str = "finance_rd_commerce_return_invoice";
const SQL_RD_COMMERCE_RETURN_INVOICE: &str = "SELECT r.*,i.outstanding_minor,i.base_outstanding_minor,i.fx_rate_micros,i.version invoice_version,i.currency,i.party_id,i.debit_account_id,i.credit_account_id,j.chart_id,o.department_id FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=i.journal_id JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o ON o.id=r.order_id WHERE r.id=? AND r.company_id=?";
const READ_RD_COMMERCE_RETURN_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_RETURN_INVOICE,
    sql: SQL_RD_COMMERCE_RETURN_INVOICE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the Thai document sequence read. Caller binds `[companyId, kind, year]` and takes `last_number`.
pub const RD_THAI_DOCUMENT_SEQUENCE: &str = "finance_rd_thai_document_sequence";
const SQL_RD_THAI_DOCUMENT_SEQUENCE: &str = "SELECT last_number FROM finance_thai_document_sequences WHERE company_id=? AND document_kind=? AND fiscal_year=?";
const READ_RD_THAI_DOCUMENT_SEQUENCE: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_DOCUMENT_SEQUENCE,
    sql: SQL_RD_THAI_DOCUMENT_SEQUENCE,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the Thai tax-invoice source read. Caller binds `[invoiceId, companyId]` and takes the first row.
pub const RD_THAI_INVOICE_SOURCE: &str = "finance_rd_thai_invoice_source";
const SQL_RD_THAI_INVOICE_SOURCE: &str = "SELECT i.*,j.status journal_status FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=?";
const READ_RD_THAI_INVOICE_SOURCE: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_INVOICE_SOURCE,
    sql: SQL_RD_THAI_INVOICE_SOURCE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the Thai tax-invoice already-issued probe. Caller binds `[invoiceId]` and takes the first row.
pub const RD_THAI_INVOICE_DOCUMENT_EXISTS: &str = "finance_rd_thai_invoice_document_exists";
const SQL_RD_THAI_INVOICE_DOCUMENT_EXISTS: &str = "SELECT 1 FROM finance_issued_thai_documents WHERE invoice_id=? AND document_kind='tax_invoice'";
const READ_RD_THAI_INVOICE_DOCUMENT_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_INVOICE_DOCUMENT_EXISTS,
    sql: SQL_RD_THAI_INVOICE_DOCUMENT_EXISTS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the Thai document tax-identity list. Caller binds `[companyId]` and reads all rows.
pub const RD_THAI_DOCUMENT_IDENTITIES: &str = "finance_rd_thai_document_identities";
const SQL_RD_THAI_DOCUMENT_IDENTITIES: &str = "SELECT id,party_id,legal_name,tax_id,version FROM finance_tax_identities WHERE company_id=? AND status='approved' ORDER BY legal_name";
const READ_RD_THAI_DOCUMENT_IDENTITIES: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_DOCUMENT_IDENTITIES,
    sql: SQL_RD_THAI_DOCUMENT_IDENTITIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the Thai document export image read. Caller binds `[id, companyId]` and takes the first row.
pub const RD_THAI_DOCUMENT_EXPORT: &str = "finance_rd_thai_document_export";
const SQL_RD_THAI_DOCUMENT_EXPORT: &str = "SELECT export_html,export_sha256,document_number FROM finance_issued_thai_documents WHERE id=? AND company_id=?";
const READ_RD_THAI_DOCUMENT_EXPORT: NativeReadStatement = NativeReadStatement {
    kind: RD_THAI_DOCUMENT_EXPORT,
    sql: SQL_RD_THAI_DOCUMENT_EXPORT,
    bind_count: 2,
    scope: "holding",
};

/// Native successors of the static `finance-consolidation` point/list reads.
/// Group-history predicate reads stay in the caller because the purchased-run
/// predicate is rendered from the active package mode; these plans are the
/// exact literals the TypeScript adapter prepared.
pub const RD_CONSOLIDATION_ENTITIES: &str = "finance_rd_consolidation_entities";
const SQL_RD_CONSOLIDATION_ENTITIES: &str = "SELECT company_id,reporting_name,functional_currency FROM finance_group_entities WHERE holding_id=? AND status='active' ORDER BY reporting_name,company_id";
const READ_CONSOLIDATION_ENTITIES: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_ENTITIES,
    sql: SQL_RD_CONSOLIDATION_ENTITIES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONSOLIDATION_PERIOD: &str = "finance_rd_consolidation_period";
const SQL_RD_CONSOLIDATION_PERIOD: &str = "SELECT id,name,end_date,close_version FROM finance_periods WHERE company_id=? AND state='closed' AND end_date<=? ORDER BY end_date DESC,id DESC LIMIT 1";
const READ_CONSOLIDATION_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_PERIOD,
    sql: SQL_RD_CONSOLIDATION_PERIOD,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONSOLIDATION_SNAPSHOT_ACCOUNTS: &str = "finance_rd_consolidation_snapshot_accounts";
const SQL_RD_CONSOLIDATION_SNAPSHOT_ACCOUNTS: &str = concat!(
    "SELECT a.code,a.name,a.category,a.currency,COALESCE(SUM(l.base_debit_minor-l.base_credit_minor),0) AS balance_minor",
    "\n      FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id JOIN finance_accounts a ON a.id=l.account_id",
    "\n      WHERE j.company_id=? AND j.period_id=? AND j.status='posted'",
    "\n      GROUP BY a.code,a.name,a.category,a.currency ORDER BY a.code"
);
const READ_CONSOLIDATION_SNAPSHOT_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_SNAPSHOT_ACCOUNTS,
    sql: SQL_RD_CONSOLIDATION_SNAPSHOT_ACCOUNTS,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONSOLIDATION_ELIMINATION_ROW: &str = "finance_rd_consolidation_elimination_row";
const SQL_RD_CONSOLIDATION_ELIMINATION_ROW: &str = concat!(
    "SELECT e.*,r.status run_status,r.as_of_date,r.presentation_currency,r.source_hash,r.source_snapshot_json",
    "\n    FROM finance_consolidation_eliminations e JOIN finance_consolidation_runs r ON r.id=e.run_id",
    "\n    WHERE e.id=? AND r.holding_id=?"
);
const READ_CONSOLIDATION_ELIMINATION_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_ELIMINATION_ROW,
    sql: SQL_RD_CONSOLIDATION_ELIMINATION_ROW,
    bind_count: 2,
    scope: "holding",
};

pub const RD_CONSOLIDATION_JOURNAL_LINE_COUNT: &str = "finance_rd_consolidation_journal_line_count";
const SQL_RD_CONSOLIDATION_JOURNAL_LINE_COUNT: &str = "SELECT COUNT(*) count FROM finance_consolidation_journal_lines WHERE journal_id=?";
const READ_CONSOLIDATION_JOURNAL_LINE_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_JOURNAL_LINE_COUNT,
    sql: SQL_RD_CONSOLIDATION_JOURNAL_LINE_COUNT,
    bind_count: 1,
    scope: "holding",
};

pub const RD_CONSOLIDATION_RUN_DUPLICATE: &str = "finance_rd_consolidation_run_duplicate";
const SQL_RD_CONSOLIDATION_RUN_DUPLICATE: &str = "SELECT id FROM finance_consolidation_runs WHERE holding_id=? AND as_of_date=? AND presentation_currency=?";
const READ_CONSOLIDATION_RUN_DUPLICATE: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_RUN_DUPLICATE,
    sql: SQL_RD_CONSOLIDATION_RUN_DUPLICATE,
    bind_count: 3,
    scope: "holding",
};

pub const RD_CONSOLIDATION_ELIMINATION_DETAIL: &str = "finance_rd_consolidation_elimination_detail";
const SQL_RD_CONSOLIDATION_ELIMINATION_DETAIL: &str = "SELECT e.* FROM finance_consolidation_eliminations e JOIN finance_consolidation_runs r ON r.id=e.run_id WHERE e.id=? AND r.holding_id=?";
const READ_CONSOLIDATION_ELIMINATION_DETAIL: NativeReadStatement = NativeReadStatement {
    kind: RD_CONSOLIDATION_ELIMINATION_DETAIL,
    sql: SQL_RD_CONSOLIDATION_ELIMINATION_DETAIL,
    bind_count: 2,
    scope: "holding",
};

/// Native successors of the static `finance-intercompany` point/list reads.
/// The two `groupSourceSql`-wrapped by-id reads keep their runtime purchase
/// predicate in the caller; these plans are the exact literals.
pub const RD_INTERCOMPANY_ENTITIES: &str = "finance_rd_intercompany_entities";
const SQL_RD_INTERCOMPANY_ENTITIES: &str = "SELECT company_id FROM finance_group_entities WHERE holding_id=? AND company_id IN (?,?) AND status='active'";
const READ_INTERCOMPANY_ENTITIES: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_ENTITIES,
    sql: SQL_RD_INTERCOMPANY_ENTITIES,
    bind_count: 3,
    scope: "holding",
};

pub const RD_INTERCOMPANY_JOURNAL: &str = "finance_rd_intercompany_journal";
const SQL_RD_INTERCOMPANY_JOURNAL: &str = "SELECT id FROM finance_journals WHERE id=? AND company_id=? AND currency=? AND status='posted'";
const READ_INTERCOMPANY_JOURNAL: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_JOURNAL,
    sql: SQL_RD_INTERCOMPANY_JOURNAL,
    bind_count: 3,
    scope: "holding",
};

pub const RD_INTERCOMPANY_WORKSPACE_ENTITIES: &str = "finance_rd_intercompany_workspace_entities";
const SQL_RD_INTERCOMPANY_WORKSPACE_ENTITIES: &str = "SELECT company_id,reporting_name,functional_currency,status,version,created_by,updated_at FROM finance_group_entities WHERE holding_id=? AND status='active' ORDER BY reporting_name,company_id";
const READ_INTERCOMPANY_WORKSPACE_ENTITIES: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_WORKSPACE_ENTITIES,
    sql: SQL_RD_INTERCOMPANY_WORKSPACE_ENTITIES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INTERCOMPANY_AVAILABLE_COMPANIES: &str = "finance_rd_intercompany_available_companies";
const SQL_RD_INTERCOMPANY_AVAILABLE_COMPANIES: &str = "SELECT n.id AS company_id,n.display_name FROM organization_nodes n WHERE n.kind='company' AND n.status='active' AND NOT EXISTS (SELECT 1 FROM finance_group_entities e WHERE e.holding_id=? AND e.company_id=n.id) ORDER BY n.display_name,n.id";
const READ_INTERCOMPANY_AVAILABLE_COMPANIES: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_AVAILABLE_COMPANIES,
    sql: SQL_RD_INTERCOMPANY_AVAILABLE_COMPANIES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_INTERCOMPANY_EXISTING_ENTITY: &str = "finance_rd_intercompany_existing_entity";
const SQL_RD_INTERCOMPANY_EXISTING_ENTITY: &str = "SELECT id FROM finance_group_entities WHERE holding_id=? AND company_id=?";
const READ_INTERCOMPANY_EXISTING_ENTITY: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_EXISTING_ENTITY,
    sql: SQL_RD_INTERCOMPANY_EXISTING_ENTITY,
    bind_count: 2,
    scope: "holding",
};

pub const RD_INTERCOMPANY_PREVIOUS_ACTOR: &str = "finance_rd_intercompany_previous_actor";
const SQL_RD_INTERCOMPANY_PREVIOUS_ACTOR: &str = "SELECT actor_id FROM finance_intercompany_events WHERE transaction_id=? AND action IN ('created','matched','settled') ORDER BY version DESC LIMIT 1";
const READ_INTERCOMPANY_PREVIOUS_ACTOR: NativeReadStatement = NativeReadStatement {
    kind: RD_INTERCOMPANY_PREVIOUS_ACTOR,
    sql: SQL_RD_INTERCOMPANY_PREVIOUS_ACTOR,
    bind_count: 1,
    scope: "holding",
};

// Native successors of the retired finance-books fixed SELECT literals. The
// workspace period list reuses the byte-identical RD_CONTRACT_WORKSPACE_PERIODS
// plan; the rule row lock and the transaction advisory lock stay inline at the
// calling adapter, and the opening-period assertion routes through the native
// GUARD_FINANCE_GUARD_PERIOD_OPEN_DATES guard.
pub const RD_BOOK_OPENING_BALANCES: &str = "finance_rd_book_opening_balances";
const SQL_RD_BOOK_OPENING_BALANCES: &str = "SELECT l.account_id AS \"accountId\",l.dimension_json AS dimensions,SUM(l.base_debit_minor-l.base_credit_minor) AS minor\n FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id\n WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<?\n GROUP BY l.account_id,l.dimension_json HAVING SUM(l.base_debit_minor-l.base_credit_minor)<>0 ORDER BY l.account_id,l.dimension_json";
const READ_BOOK_OPENING_BALANCES: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_OPENING_BALANCES,
    sql: SQL_RD_BOOK_OPENING_BALANCES,
    bind_count: 3,
    scope: "holding",
};

pub const RD_BOOK_SOURCE_POSTED_SINCE: &str = "finance_rd_book_source_posted_since";
const SQL_RD_BOOK_SOURCE_POSTED_SINCE: &str = "SELECT 1 FROM finance_journals WHERE chart_id=? AND status IN ('posted','reversed') AND entry_date>=?";
const READ_BOOK_SOURCE_POSTED_SINCE: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_SOURCE_POSTED_SINCE,
    sql: SQL_RD_BOOK_SOURCE_POSTED_SINCE,
    bind_count: 2,
    scope: "holding",
};

pub const RD_BOOK_SECONDARY_RULE_ACTIVE: &str = "finance_rd_book_secondary_rule_active";
const SQL_RD_BOOK_SECONDARY_RULE_ACTIVE: &str = "SELECT 1 FROM finance_book_rules WHERE secondary_chart_id=? AND status='approved'";
const READ_BOOK_SECONDARY_RULE_ACTIVE: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_SECONDARY_RULE_ACTIVE,
    sql: SQL_RD_BOOK_SECONDARY_RULE_ACTIVE,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_POSTED_CHART: &str = "finance_rd_book_posted_chart";
const SQL_RD_BOOK_POSTED_CHART: &str = "SELECT 1 FROM finance_journals WHERE chart_id=? AND status IN ('posted','reversed')";
const READ_BOOK_POSTED_CHART: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_POSTED_CHART,
    sql: SQL_RD_BOOK_POSTED_CHART,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_WORKSPACE_RULES: &str = "finance_rd_book_workspace_rules";
const SQL_RD_BOOK_WORKSPACE_RULES: &str = "SELECT r.*,p.name primary_name,s.name secondary_name FROM finance_book_rules r JOIN finance_charts p ON p.id=r.primary_chart_id JOIN finance_charts s ON s.id=r.secondary_chart_id WHERE r.company_id=? ORDER BY r.effective_date DESC,r.created_at DESC";
const READ_BOOK_WORKSPACE_RULES: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_WORKSPACE_RULES,
    sql: SQL_RD_BOOK_WORKSPACE_RULES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_WORKSPACE_MAPPINGS: &str = "finance_rd_book_workspace_mappings";
const SQL_RD_BOOK_WORKSPACE_MAPPINGS: &str = "SELECT m.* FROM finance_book_account_mappings m JOIN finance_book_rules r ON r.id=m.rule_id WHERE r.company_id=? ORDER BY m.rule_id,m.primary_account_id";
const READ_BOOK_WORKSPACE_MAPPINGS: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_WORKSPACE_MAPPINGS,
    sql: SQL_RD_BOOK_WORKSPACE_MAPPINGS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_WORKSPACE_DEFINITIONS: &str = "finance_rd_book_workspace_definitions";
const SQL_RD_BOOK_WORKSPACE_DEFINITIONS: &str = "SELECT * FROM finance_dimension_definitions WHERE company_id=? ORDER BY code";
const READ_BOOK_WORKSPACE_DEFINITIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_WORKSPACE_DEFINITIONS,
    sql: SQL_RD_BOOK_WORKSPACE_DEFINITIONS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_WORKSPACE_VALUES: &str = "finance_rd_book_workspace_values";
const SQL_RD_BOOK_WORKSPACE_VALUES: &str = "SELECT * FROM finance_dimension_values WHERE company_id=? ORDER BY dimension_id,code";
const READ_BOOK_WORKSPACE_VALUES: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_WORKSPACE_VALUES,
    sql: SQL_RD_BOOK_WORKSPACE_VALUES,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_ACTIVE_CHARTS: &str = "finance_rd_book_active_charts";
const SQL_RD_BOOK_ACTIVE_CHARTS: &str = "SELECT id,name,base_currency FROM finance_charts WHERE company_id=? AND status='active' ORDER BY name";
const READ_BOOK_ACTIVE_CHARTS: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_ACTIVE_CHARTS,
    sql: SQL_RD_BOOK_ACTIVE_CHARTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_WORKSPACE_ACCOUNTS: &str = "finance_rd_book_workspace_accounts";
const SQL_RD_BOOK_WORKSPACE_ACCOUNTS: &str = "SELECT id,chart_id,code,name FROM finance_accounts WHERE company_id=? AND status='active' ORDER BY chart_id,code";
const READ_BOOK_WORKSPACE_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_WORKSPACE_ACCOUNTS,
    sql: SQL_RD_BOOK_WORKSPACE_ACCOUNTS,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_CHART_PAIR: &str = "finance_rd_book_chart_pair";
const SQL_RD_BOOK_CHART_PAIR: &str = "SELECT * FROM finance_charts WHERE company_id=? AND id IN (?,?) AND status='active'";
const READ_BOOK_CHART_PAIR: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_CHART_PAIR,
    sql: SQL_RD_BOOK_CHART_PAIR,
    bind_count: 3,
    scope: "holding",
};

pub const RD_BOOK_CHAIN: &str = "finance_rd_book_chain";
const SQL_RD_BOOK_CHAIN: &str = "SELECT 1 FROM finance_book_rules WHERE company_id=? AND status='approved' AND (secondary_chart_id=? OR primary_chart_id=?)";
const READ_BOOK_CHAIN: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_CHAIN,
    sql: SQL_RD_BOOK_CHAIN,
    bind_count: 3,
    scope: "holding",
};

pub const RD_BOOK_PRIMARY_CHART_BY_RULE: &str = "finance_rd_book_primary_chart_by_rule";
const SQL_RD_BOOK_PRIMARY_CHART_BY_RULE: &str = "SELECT primary_chart_id FROM finance_book_rules WHERE secondary_chart_id=? AND status='approved' ORDER BY effective_date DESC LIMIT 1";
const READ_BOOK_PRIMARY_CHART_BY_RULE: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_PRIMARY_CHART_BY_RULE,
    sql: SQL_RD_BOOK_PRIMARY_CHART_BY_RULE,
    bind_count: 1,
    scope: "holding",
};

pub const RD_BOOK_OPEN_PERIOD: &str = "finance_rd_book_open_period";
const SQL_RD_BOOK_OPEN_PERIOD: &str = "SELECT 1 FROM finance_periods WHERE company_id=? AND id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_BOOK_OPEN_PERIOD: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_OPEN_PERIOD,
    sql: SQL_RD_BOOK_OPEN_PERIOD,
    bind_count: 4,
    scope: "holding",
};

pub const RD_BOOK_ACCOUNTS: &str = "finance_rd_book_accounts";
const SQL_RD_BOOK_ACCOUNTS: &str = "SELECT id,chart_id,category,control_kind,currency,status FROM finance_accounts WHERE company_id=? AND chart_id IN (?,?)";
const READ_BOOK_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_ACCOUNTS,
    sql: SQL_RD_BOOK_ACCOUNTS,
    bind_count: 3,
    scope: "holding",
};

pub const RD_BOOK_MAPPING_CHANGED: &str = "finance_rd_book_mapping_changed";
const SQL_RD_BOOK_MAPPING_CHANGED: &str = "SELECT 1 FROM finance_book_account_mappings m JOIN finance_book_rules r ON r.id=m.rule_id WHERE r.secondary_chart_id=? AND r.status='approved' AND m.primary_account_id=? AND m.secondary_account_id<>?";
const READ_BOOK_MAPPING_CHANGED: NativeReadStatement = NativeReadStatement {
    kind: RD_BOOK_MAPPING_CHANGED,
    sql: SQL_RD_BOOK_MAPPING_CHANGED,
    bind_count: 3,
    scope: "holding",
};

// Native caller-unit reads for the remaining fixed tax-register, withholding,
// refund bank-evidence, group-edition, instrument and commerce literals. The
// dynamic cross-owner source fragments and caller-unit locks stay at their
// callers; each plan is byte-identical to the retired owner statement.
/// Native successor of the VAT invoice source row. Caller binds `[invoiceId, companyId]` and takes the first row.
pub const RD_TAX_REGISTER_SOURCE_INVOICE: &str = "finance_rd_tax_register_source_invoice";
const SQL_RD_TAX_REGISTER_SOURCE_INVOICE: &str = "SELECT i.id,i.version,i.kind,i.invoice_number document_number,i.invoice_date document_date,i.currency,i.subtotal_minor,i.tax_minor,i.tax_account_id,i.journal_id,\n      i.party_id,p.name party_name,p.tax_registration,p.version party_version,j.chart_id,j.entry_date accounting_date,j.status journal_status,j.currency journal_currency,c.base_currency,\n      e.id financial_event_id,e.evidence_json financial_evidence\n      FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id JOIN finance_journals j ON j.id=i.journal_id\n      JOIN finance_charts c ON c.id=j.chart_id JOIN finance_financial_events e ON e.journal_id=j.id\n      WHERE i.id=? AND i.company_id=?";
const READ_TAX_REGISTER_SOURCE_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_SOURCE_INVOICE,
    sql: SQL_RD_TAX_REGISTER_SOURCE_INVOICE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the VAT billing-credit source row. Caller binds `[correctionId, companyId]` and takes the first row.
pub const RD_TAX_REGISTER_SOURCE_BILLING_CREDIT: &str = "finance_rd_tax_register_source_billing_credit";
const SQL_RD_TAX_REGISTER_SOURCE_BILLING_CREDIT: &str = "SELECT r.id,r.version,i.kind,r.number document_number,r.entry_date document_date,i.currency,r.subtotal_minor,r.tax_minor,i.tax_account_id,r.credit_journal_id journal_id,\n      i.party_id,p.name party_name,p.tax_registration,p.version party_version,j.chart_id,j.entry_date accounting_date,j.status journal_status,j.currency journal_currency,c.base_currency,\n      e.id financial_event_id,e.evidence_json financial_evidence,r.invoice_id\n      FROM finance_billing_corrections r JOIN finance_invoices i ON i.id=r.invoice_id AND i.company_id=r.company_id JOIN finance_parties p ON p.id=i.party_id\n      JOIN finance_journals j ON j.id=r.credit_journal_id JOIN finance_charts c ON c.id=j.chart_id JOIN finance_financial_events e ON e.journal_id=j.id\n      WHERE r.id=? AND r.company_id=? AND r.status='posted'";
const READ_TAX_REGISTER_SOURCE_BILLING_CREDIT: NativeReadStatement = NativeReadStatement {
    kind: RD_TAX_REGISTER_SOURCE_BILLING_CREDIT,
    sql: SQL_RD_TAX_REGISTER_SOURCE_BILLING_CREDIT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the consumed withholding income-line list. Caller binds `[invoiceId, companyId]` and reads all rows.
pub const RD_WITHHOLDING_PREVIOUS_INCOME: &str = "finance_rd_withholding_previous_income";
const SQL_RD_WITHHOLDING_PREVIOUS_INCOME: &str = "SELECT l.*,a.payment_id FROM finance_withholding_income_lines l JOIN finance_withholding_assessments a ON a.id=l.assessment_id JOIN finance_payments p ON p.id=a.payment_id WHERE l.invoice_id=? AND l.company_id=? AND a.status='consumed' AND p.status='settled' ORDER BY l.assessment_id,l.ordinal";
const READ_WITHHOLDING_PREVIOUS_INCOME: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_PREVIOUS_INCOME,
    sql: SQL_RD_WITHHOLDING_PREVIOUS_INCOME,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the withholding assessment row. Caller binds `[assessmentId, companyId]` and takes the first row.
pub const RD_WITHHOLDING_ASSESSMENT_ROW: &str = "finance_rd_withholding_assessment_row";
const SQL_RD_WITHHOLDING_ASSESSMENT_ROW: &str = "SELECT * FROM finance_withholding_assessments WHERE id=? AND company_id=?";
const READ_WITHHOLDING_ASSESSMENT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_ASSESSMENT_ROW,
    sql: SQL_RD_WITHHOLDING_ASSESSMENT_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the configured withholding supplier probe. Caller binds `[companyId, date, date, partyId, companyId]` and takes the first row.
pub const RD_WITHHOLDING_CONFIGURED_SUPPLIER: &str = "finance_rd_withholding_configured_supplier";
const SQL_RD_WITHHOLDING_CONFIGURED_SUPPLIER: &str = "SELECT 1 FROM finance_tax_identities WHERE company_id=? AND party_id IS NULL AND status='approved' AND effective_from<=? AND effective_to>=? AND EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind='supplier' AND person_id IS NULL)";
const READ_WITHHOLDING_CONFIGURED_SUPPLIER: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_CONFIGURED_SUPPLIER,
    sql: SQL_RD_WITHHOLDING_CONFIGURED_SUPPLIER,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the withholding workspace payable-invoice list. Caller binds `[companyId, partyId]` and reads all rows.
pub const RD_WITHHOLDING_WORKSPACE_INVOICES: &str = "finance_rd_withholding_workspace_invoices";
const SQL_RD_WITHHOLDING_WORKSPACE_INVOICES: &str = "SELECT i.id,i.invoice_number,i.subtotal_minor,i.tax_minor,i.total_minor,i.outstanding_minor,i.line_revision FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.company_id=? AND i.party_id=? AND i.kind='payable' AND i.currency='THB' AND i.status IN ('posted','partially_paid') AND j.status='posted' ORDER BY i.due_date,i.id";
const READ_WITHHOLDING_WORKSPACE_INVOICES: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_WORKSPACE_INVOICES,
    sql: SQL_RD_WITHHOLDING_WORKSPACE_INVOICES,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the refund export command-receipt read. Caller binds `[commandId, companyId]` and takes the first row.
pub const RD_REFUND_BANK_EXPORT_RECEIPT: &str = "finance_rd_refund_bank_export_receipt";
const SQL_RD_REFUND_BANK_EXPORT_RECEIPT: &str = "SELECT command_id,operation,actor_id,request_hash,record_id,result_json,authority_json,created_at FROM command_receipts WHERE command_id=? AND operation='finance.refund.export' AND authority_json::jsonb->>'companyId'=?";
const READ_REFUND_BANK_EXPORT_RECEIPT: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_EXPORT_RECEIPT,
    sql: SQL_RD_REFUND_BANK_EXPORT_RECEIPT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the bank-transaction count probe. Caller binds `[statementId]` and projects `count`.
pub const RD_REFUND_BANK_TRANSACTION_COUNT: &str = "finance_rd_refund_bank_transaction_count";
const SQL_RD_REFUND_BANK_TRANSACTION_COUNT: &str = "SELECT COUNT(*) count FROM finance_bank_transactions WHERE statement_id=?";
const READ_REFUND_BANK_TRANSACTION_COUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_TRANSACTION_COUNT,
    sql: SQL_RD_REFUND_BANK_TRANSACTION_COUNT,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the refund reference mapping image list. Caller binds `[companyId]` and reads all rows.
pub const RD_REFUND_BANK_MAPPINGS: &str = "finance_rd_refund_bank_mappings";
const SQL_RD_REFUND_BANK_MAPPINGS: &str = "SELECT to_jsonb(m)::text image FROM finance_book_account_mappings m JOIN finance_book_rules r ON r.id=m.rule_id WHERE r.company_id=? ORDER BY to_jsonb(m)::text";
const READ_REFUND_BANK_MAPPINGS: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_MAPPINGS,
    sql: SQL_RD_REFUND_BANK_MAPPINGS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the group-edition source registration. Caller binds `[holdingId, companyId, chartId]` and takes the first row.
pub const RD_GROUP_EDITION_SOURCE_REGISTRATION: &str = "finance_rd_group_edition_source_registration";
const SQL_RD_GROUP_EDITION_SOURCE_REGISTRATION: &str = "SELECT e.id,e.company_id,e.reporting_name,e.functional_currency,e.version,c.name chart_name,c.base_currency,c.status chart_status FROM finance_group_entities e JOIN finance_charts c ON c.company_id=e.company_id WHERE e.holding_id=? AND e.company_id=? AND e.status='active' AND c.id=?";
const READ_GROUP_EDITION_SOURCE_REGISTRATION: NativeReadStatement = NativeReadStatement {
    kind: RD_GROUP_EDITION_SOURCE_REGISTRATION,
    sql: SQL_RD_GROUP_EDITION_SOURCE_REGISTRATION,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the group-edition ownership source. Caller binds `[ownershipId, holdingId]` and takes the first row.
pub const RD_GROUP_EDITION_SOURCE_OWNERSHIP: &str = "finance_rd_group_edition_source_ownership";
const SQL_RD_GROUP_EDITION_SOURCE_OWNERSHIP: &str = "SELECT o.*,i.company_id investor_company,v.company_id investee_company FROM finance_ownership_interests o JOIN finance_group_entities i ON i.id=o.investor_entity_id JOIN finance_group_entities v ON v.id=o.investee_entity_id WHERE o.id=? AND o.holding_id=? AND o.status IN ('approved','retired') AND o.approved_by IS NOT NULL";
const READ_GROUP_EDITION_SOURCE_OWNERSHIP: NativeReadStatement = NativeReadStatement {
    kind: RD_GROUP_EDITION_SOURCE_OWNERSHIP,
    sql: SQL_RD_GROUP_EDITION_SOURCE_OWNERSHIP,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the group-edition calculation-run source. Caller binds `[calculationRunId, holdingId, companyId]` and takes the first row.
pub const RD_GROUP_EDITION_SOURCE_CALC: &str = "finance_rd_group_edition_source_calc";
const SQL_RD_GROUP_EDITION_SOURCE_CALC: &str = "SELECT * FROM finance_calculation_runs WHERE id=? AND holding_id=? AND company_id=? AND status='approved' AND kind='consolidation'";
const READ_GROUP_EDITION_SOURCE_CALC: NativeReadStatement = NativeReadStatement {
    kind: RD_GROUP_EDITION_SOURCE_CALC,
    sql: SQL_RD_GROUP_EDITION_SOURCE_CALC,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the group-edition currency calculation-run source. Caller binds `[calculationRunId, holdingId, companyId, currency]` and takes the first row.
pub const RD_GROUP_EDITION_SOURCE_CALC_CURRENCY: &str = "finance_rd_group_edition_source_calc_currency";
const SQL_RD_GROUP_EDITION_SOURCE_CALC_CURRENCY: &str = "SELECT * FROM finance_calculation_runs WHERE id=? AND holding_id=? AND company_id=? AND kind='consolidation' AND status='approved' AND currency=? AND currency_scale=2";
const READ_GROUP_EDITION_SOURCE_CALC_CURRENCY: NativeReadStatement = NativeReadStatement {
    kind: RD_GROUP_EDITION_SOURCE_CALC_CURRENCY,
    sql: SQL_RD_GROUP_EDITION_SOURCE_CALC_CURRENCY,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the instrument bank-transaction source. Caller binds `[bankTransactionId, companyId]` and takes the first row.
pub const RD_INSTRUMENT_BANK: &str = "finance_rd_instrument_bank";
const SQL_RD_INSTRUMENT_BANK: &str = "SELECT t.*,s.bank_account,s.source_hash FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=?";
const READ_INSTRUMENT_BANK: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_BANK,
    sql: SQL_RD_INSTRUMENT_BANK,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the instrument workspace unmatched-bank list. Caller binds `[companyId]` and reads all rows.
pub const RD_INSTRUMENT_WORKSPACE_BANK: &str = "finance_rd_instrument_workspace_bank";
const SQL_RD_INSTRUMENT_WORKSPACE_BANK: &str = "SELECT t.id,t.version,t.amount_minor,t.currency,t.transaction_date,t.external_id,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.company_id=? AND t.match_status='unmatched' ORDER BY t.transaction_date DESC LIMIT 500";
const READ_INSTRUMENT_WORKSPACE_BANK: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_WORKSPACE_BANK,
    sql: SQL_RD_INSTRUMENT_WORKSPACE_BANK,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce journal-line list. Caller binds `[journalId]` and reads all rows.
pub const RD_COMMERCE_JOURNAL_LINES: &str = "finance_rd_commerce_journal_lines";
const SQL_RD_COMMERCE_JOURNAL_LINES: &str = "SELECT account_id,debit_minor,credit_minor FROM finance_journal_lines WHERE journal_id=? ORDER BY ordinal";
const READ_COMMERCE_JOURNAL_LINES: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_JOURNAL_LINES,
    sql: SQL_RD_COMMERCE_JOURNAL_LINES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce journal-line signed net. Caller binds `[incoming, journalId, accountId]` and projects `value`.
pub const RD_COMMERCE_JOURNAL_LINE_NET: &str = "finance_rd_commerce_journal_line_net";
const SQL_RD_COMMERCE_JOURNAL_LINE_NET: &str = "SELECT SUM(CASE WHEN ? THEN base_credit_minor-base_debit_minor ELSE base_debit_minor-base_credit_minor END) value FROM finance_journal_lines WHERE journal_id=? AND account_id=?";
const READ_COMMERCE_JOURNAL_LINE_NET: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_JOURNAL_LINE_NET,
    sql: SQL_RD_COMMERCE_JOURNAL_LINE_NET,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the commerce reserved-supplier-instruction probe. Caller binds `[invoiceId]` and projects `id`.
pub const RD_COMMERCE_SUPPLIER_INSTRUCTION: &str = "finance_rd_commerce_supplier_instruction";
const SQL_RD_COMMERCE_SUPPLIER_INSTRUCTION: &str = "SELECT id FROM finance_supplier_instructions WHERE invoice_id=? AND status IN ('reserved','exported','unknown') LIMIT 1";
const READ_COMMERCE_SUPPLIER_INSTRUCTION: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_SUPPLIER_INSTRUCTION,
    sql: SQL_RD_COMMERCE_SUPPLIER_INSTRUCTION,
    bind_count: 1,
    scope: "holding",
};

// Native caller-unit guards for the commerce, Thai-document, consolidation and intercompany families.
/// Native successor of the commerce fulfillment invoiced guard.
pub const FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED: &str = "finance_guard_commerce_fulfillment_invoiced";
const GUARD_FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED, condition: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\",\"completion_kind\",\"completion_note\" FROM commerce_fulfillments) f JOIN finance_invoices i ON i.id=f.invoice_id WHERE f.id=? AND f.version=? AND i.status IN ('posted','partially_paid','paid'))", bind_count: 2 };
/// Native successor of the commerce return posted guard.
pub const FINANCE_GUARD_COMMERCE_RETURN_POSTED: &str = "finance_guard_commerce_return_posted";
const GUARD_FINANCE_GUARD_COMMERCE_RETURN_POSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_RETURN_POSTED, condition: "EXISTS(SELECT 1 FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r LEFT JOIN finance_journals sj ON sj.id=r.stock_journal_id JOIN finance_journals cj ON cj.id=r.credit_journal_id JOIN finance_invoices i ON i.id=r.invoice_id WHERE r.id=? AND r.company_id=? AND r.status='approved' AND r.version=? AND (r.stock_journal_id IS NULL OR sj.status='posted') AND cj.status='posted' AND i.status IN ('posted','partially_paid','paid') AND i.version=?)", bind_count: 4 };
/// Native successor of the commerce return goods-FX journal guard.
pub const FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL: &str = "finance_guard_commerce_return_fx_journal";
const GUARD_FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL, condition: "NOT EXISTS(SELECT 1 FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r WHERE r.id=? AND r.goods_fx_journal_id IS NOT NULL AND NOT EXISTS(SELECT 1 FROM finance_journals j JOIN finance_periods p ON p.id=j.period_id WHERE j.id=r.goods_fx_journal_id AND j.company_id=r.company_id AND j.status='posted' AND p.state='open'))", bind_count: 1 };
/// Native successor of the Thai document sequence-number guard.
pub const FINANCE_GUARD_THAI_DOCUMENT_NUMBER: &str = "finance_guard_thai_document_number";
const GUARD_FINANCE_GUARD_THAI_DOCUMENT_NUMBER: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_DOCUMENT_NUMBER, condition: "EXISTS(SELECT 1 FROM finance_thai_document_sequences WHERE company_id=? AND document_kind=? AND fiscal_year=? AND last_number=?)", bind_count: 4 };
/// Native successor of the Thai tax-invoice posted-source guard.
pub const FINANCE_GUARD_THAI_INVOICE_SOURCE: &str = "finance_guard_thai_invoice_source";
const GUARD_FINANCE_GUARD_THAI_INVOICE_SOURCE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_INVOICE_SOURCE, condition: "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.status IN ('posted','partially_paid','paid') AND j.status='posted')", bind_count: 3 };
/// Native successor of the Thai tax-invoice single-document guard.
pub const FINANCE_GUARD_THAI_SINGLE_DOCUMENT: &str = "finance_guard_thai_single_document";
const GUARD_FINANCE_GUARD_THAI_SINGLE_DOCUMENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_SINGLE_DOCUMENT, condition: "NOT EXISTS(SELECT 1 FROM finance_issued_thai_documents WHERE invoice_id=? AND document_kind='tax_invoice')", bind_count: 1 };
/// Native successors of the static consolidation/intercompany assertion guards.
pub const FINANCE_GUARD_CONSOLIDATION_ELIMINATION_SOURCE_UNIQUE: &str = "finance_guard_consolidation_elimination_source_unique";
const GUARD_FINANCE_GUARD_CONSOLIDATION_ELIMINATION_SOURCE_UNIQUE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONSOLIDATION_ELIMINATION_SOURCE_UNIQUE, condition: "NOT EXISTS(SELECT 1 FROM finance_consolidation_eliminations WHERE run_id=? AND source_transaction_id=?)", bind_count: 2 };
pub const FINANCE_GUARD_CONSOLIDATION_ELIMINATION_VERSION: &str = "finance_guard_consolidation_elimination_version";
const GUARD_FINANCE_GUARD_CONSOLIDATION_ELIMINATION_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONSOLIDATION_ELIMINATION_VERSION, condition: "EXISTS(SELECT 1 FROM finance_consolidation_eliminations WHERE id=? AND version=? AND status=?)", bind_count: 3 };
pub const FINANCE_GUARD_CONSOLIDATION_JOURNAL_NOT_REVERSED: &str = "finance_guard_consolidation_journal_not_reversed";
const GUARD_FINANCE_GUARD_CONSOLIDATION_JOURNAL_NOT_REVERSED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONSOLIDATION_JOURNAL_NOT_REVERSED, condition: "NOT EXISTS(SELECT 1 FROM finance_consolidation_journals WHERE id=? AND status='reversed')", bind_count: 1 };
pub const FINANCE_GUARD_CONSOLIDATION_JOURNAL_LINE_UNIQUE: &str = "finance_guard_consolidation_journal_line_unique";
const GUARD_FINANCE_GUARD_CONSOLIDATION_JOURNAL_LINE_UNIQUE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONSOLIDATION_JOURNAL_LINE_UNIQUE, condition: "NOT EXISTS(SELECT 1 FROM finance_consolidation_journal_lines WHERE id=?)", bind_count: 1 };
pub const FINANCE_GUARD_CONSOLIDATION_RUN_UNIQUE: &str = "finance_guard_consolidation_run_unique";
const GUARD_FINANCE_GUARD_CONSOLIDATION_RUN_UNIQUE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONSOLIDATION_RUN_UNIQUE, condition: "NOT EXISTS(SELECT 1 FROM finance_consolidation_runs WHERE holding_id=? AND as_of_date=? AND presentation_currency=?)", bind_count: 3 };
pub const FINANCE_GUARD_CONSOLIDATION_RUN_VERSION: &str = "finance_guard_consolidation_run_version";
const GUARD_FINANCE_GUARD_CONSOLIDATION_RUN_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONSOLIDATION_RUN_VERSION, condition: "EXISTS(SELECT 1 FROM finance_consolidation_runs WHERE id=? AND holding_id=? AND status=? AND version=?)", bind_count: 4 };
pub const FINANCE_GUARD_INTERCOMPANY_ENTITY_UNIQUE: &str = "finance_guard_intercompany_entity_unique";
const GUARD_FINANCE_GUARD_INTERCOMPANY_ENTITY_UNIQUE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INTERCOMPANY_ENTITY_UNIQUE, condition: "NOT EXISTS(SELECT 1 FROM finance_group_entities WHERE holding_id=? AND company_id=?)", bind_count: 2 };
pub const FINANCE_GUARD_INTERCOMPANY_EVENT_INDEPENDENT: &str = "finance_guard_intercompany_event_independent";
const GUARD_FINANCE_GUARD_INTERCOMPANY_EVENT_INDEPENDENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INTERCOMPANY_EVENT_INDEPENDENT, condition: "NOT EXISTS(SELECT 1 FROM finance_intercompany_events WHERE transaction_id=? AND version=(SELECT MAX(version) FROM finance_intercompany_events WHERE transaction_id=?) AND actor_id=?)", bind_count: 3 };

/// Native successor of the TypeScript `finance-collections` current-invoice
/// row read. Same literal and `[id, companyId]` binds.
pub const RD_COLLECTION_INVOICE_ROW: &str = "finance_rd_collection_invoice_row";
const SQL_RD_COLLECTION_INVOICE_ROW: &str = "SELECT i.*,p.name party_name,p.version party_version FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.kind='receivable' AND i.status IN ('posted','partially_paid') AND i.outstanding_minor>0";
const READ_COLLECTION_INVOICE_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_INVOICE_ROW,
    sql: SQL_RD_COLLECTION_INVOICE_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-collections` duplicate-stage
/// probe. Same literal and `[companyId, invoiceId, invoiceVersion, stage]`.
pub const RD_COLLECTION_EXISTING_STAGE: &str = "finance_rd_collection_existing_stage";
const SQL_RD_COLLECTION_EXISTING_STAGE: &str = "SELECT 1 FROM finance_collection_cases WHERE company_id=? AND invoice_id=? AND invoice_version=? AND stage=?";
const READ_COLLECTION_EXISTING_STAGE: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_EXISTING_STAGE,
    sql: SQL_RD_COLLECTION_EXISTING_STAGE,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-collections` case row read used
/// by both the parent and decision paths. Same literal and `[id, companyId]`.
pub const RD_COLLECTION_CASE_BY_ID: &str = "finance_rd_collection_case_by_id";
const SQL_RD_COLLECTION_CASE_BY_ID: &str = "SELECT * FROM finance_collection_cases WHERE id=? AND company_id=?";
const READ_COLLECTION_CASE_BY_ID: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_CASE_BY_ID,
    sql: SQL_RD_COLLECTION_CASE_BY_ID,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-collections` child probe.
pub const RD_COLLECTION_CASE_CHILD: &str = "finance_rd_collection_case_child";
const SQL_RD_COLLECTION_CASE_CHILD: &str = "SELECT 1 FROM finance_collection_cases WHERE parent_case_id=?";
const READ_COLLECTION_CASE_CHILD: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_CASE_CHILD,
    sql: SQL_RD_COLLECTION_CASE_CHILD,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-collections` delivery probe.
pub const RD_COLLECTION_CASE_DELIVERY: &str = "finance_rd_collection_case_delivery";
const SQL_RD_COLLECTION_CASE_DELIVERY: &str = "SELECT 1 FROM finance_collection_deliveries d JOIN finance_collection_cases c ON c.id=d.case_id WHERE c.root_id=?";
const READ_COLLECTION_CASE_DELIVERY: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_CASE_DELIVERY,
    sql: SQL_RD_COLLECTION_CASE_DELIVERY,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `payroll-owner-facts` payment-batch
/// invoice row read. The retired template literal's newlines are preserved.
pub const RD_PAYROLL_PAYMENT_BATCH_INVOICE: &str = "finance_rd_payroll_payment_batch_invoice";
const SQL_RD_PAYROLL_PAYMENT_BATCH_INVOICE: &str = "SELECT i.id,i.status,i.currency,i.total_minor,p.name AS legal_name\n      FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id\n      WHERE i.id=? AND i.company_id=? AND i.kind='payable' AND p.kind='supplier' AND p.person_id IS NULL AND i.source_type!='expense_claim'";
const READ_PAYROLL_PAYMENT_BATCH_INVOICE: NativeReadStatement = NativeReadStatement {
    kind: RD_PAYROLL_PAYMENT_BATCH_INVOICE,
    sql: SQL_RD_PAYROLL_PAYMENT_BATCH_INVOICE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `payroll-owner-facts` net-payable
/// account list.
pub const RD_PAYROLL_PAYABLES: &str = "finance_rd_payroll_payables";
const SQL_RD_PAYROLL_PAYABLES: &str = "SELECT DISTINCT account_id FROM finance_journal_lines WHERE journal_id=? AND description IN ('Net payroll payable','Net pay payable to employees')";
const READ_PAYROLL_PAYABLES: NativeReadStatement = NativeReadStatement {
    kind: RD_PAYROLL_PAYABLES,
    sql: SQL_RD_PAYROLL_PAYABLES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `commerce-facts` invoice row read.
pub const RD_COMMERCE_INVOICE_ROW: &str = "finance_rd_commerce_invoice_row";
const SQL_RD_COMMERCE_INVOICE_ROW: &str = "SELECT * FROM finance_invoices WHERE id=? AND company_id=? AND source_type IN ('commerce_fulfillment','standalone','expense_claim')";
const READ_COMMERCE_INVOICE_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_INVOICE_ROW,
    sql: SQL_RD_COMMERCE_INVOICE_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `commerce-facts` posted-journal probe.
pub const RD_COMMERCE_JOURNAL_POSTED: &str = "finance_rd_commerce_journal_posted";
const SQL_RD_COMMERCE_JOURNAL_POSTED: &str = "SELECT 1 FROM finance_journals WHERE id=? AND company_id=? AND status='posted'";
const READ_COMMERCE_JOURNAL_POSTED: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_JOURNAL_POSTED,
    sql: SQL_RD_COMMERCE_JOURNAL_POSTED,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `commerce-facts` active bank account
/// read.
pub const RD_COMMERCE_BANK_ACCOUNT: &str = "finance_rd_commerce_bank_account";
const SQL_RD_COMMERCE_BANK_ACCOUNT: &str = "SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category='asset' AND control_kind='bank' AND status='active'";
const READ_COMMERCE_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_BANK_ACCOUNT,
    sql: SQL_RD_COMMERCE_BANK_ACCOUNT,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the TypeScript `refunds` instruction point read.
pub const RD_REFUND_INSTRUCTION_POINT: &str = "finance_rd_refund_instruction_point";
const SQL_RD_REFUND_INSTRUCTION_POINT: &str = "SELECT * FROM finance_refund_instructions WHERE id=? AND company_id=?";
const READ_REFUND_INSTRUCTION_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_INSTRUCTION_POINT,
    sql: SQL_RD_REFUND_INSTRUCTION_POINT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `refunds` workspace-instruction list.
pub const RD_REFUND_WORKSPACE_INSTRUCTIONS: &str = "finance_rd_refund_workspace_instructions";
const SQL_RD_REFUND_WORKSPACE_INSTRUCTIONS: &str = "SELECT * FROM finance_refund_instructions WHERE obligation_id=? ORDER BY created_at,id";
const READ_REFUND_WORKSPACE_INSTRUCTIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_WORKSPACE_INSTRUCTIONS,
    sql: SQL_RD_REFUND_WORKSPACE_INSTRUCTIONS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the TypeScript `document-purchases` command-receipt
/// probe. Same literal and `[commandId, operation, actorId, companyId]`.
pub const RD_DOCUMENT_COMMAND_RECEIPT_EXISTS: &str = "finance_rd_document_command_receipt_exists";
const SQL_RD_DOCUMENT_COMMAND_RECEIPT_EXISTS: &str = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_DOCUMENT_COMMAND_RECEIPT_EXISTS: NativeReadStatement = NativeReadStatement {
    kind: RD_DOCUMENT_COMMAND_RECEIPT_EXISTS,
    sql: SQL_RD_DOCUMENT_COMMAND_RECEIPT_EXISTS,
    bind_count: 4,
    scope: "holding",
};

/// Native successor of the TypeScript `document-purchases` invoice source-type
/// read. Same literal and `[id, companyId]`.
pub const RD_DOCUMENT_SOURCE_TYPE: &str = "finance_rd_document_source_type";
const SQL_RD_DOCUMENT_SOURCE_TYPE: &str = "SELECT source_type FROM finance_invoices WHERE id=? AND company_id=?";
const READ_DOCUMENT_SOURCE_TYPE: NativeReadStatement = NativeReadStatement {
    kind: RD_DOCUMENT_SOURCE_TYPE,
    sql: SQL_RD_DOCUMENT_SOURCE_TYPE,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `finance-collections` selected-book bank
/// opening scalar. Same literal and `[companyId, chartId, asOf]` binds.
pub const RD_COLLECTION_BANK_OPENING: &str = "finance_rd_collection_bank_opening";
const SQL_RD_COLLECTION_BANK_OPENING: &str = "SELECT COALESCE(SUM(l.base_debit_minor-l.base_credit_minor),0) value FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts a ON a.id=l.account_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? AND a.control_kind='bank'";
const READ_COLLECTION_BANK_OPENING: NativeReadStatement = NativeReadStatement {
    kind: RD_COLLECTION_BANK_OPENING,
    sql: SQL_RD_COLLECTION_BANK_OPENING,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the TypeScript `payroll-owner-facts` payment-batch bank
/// transaction row. Same literal and `[bankTransactionId, companyId]` binds.
pub const RD_PAYROLL_PAYMENT_BATCH_TRANSACTION: &str = "finance_rd_payroll_payment_batch_transaction";
const SQL_RD_PAYROLL_PAYMENT_BATCH_TRANSACTION: &str = "SELECT t.id,t.version,t.amount_minor,t.currency,t.match_status,t.transaction_date,t.external_id,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=?";
const READ_PAYROLL_PAYMENT_BATCH_TRANSACTION: NativeReadStatement = NativeReadStatement {
    kind: RD_PAYROLL_PAYMENT_BATCH_TRANSACTION,
    sql: SQL_RD_PAYROLL_PAYMENT_BATCH_TRANSACTION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the TypeScript `document-purchases` legacy Field journal
/// fence. Same literal and `[id, companyId]` binds.
pub const RD_DOCUMENT_LEGACY_FIELD_JOURNAL: &str = "finance_rd_document_legacy_field_journal";
const SQL_RD_DOCUMENT_LEGACY_FIELD_JOURNAL: &str = "SELECT erpx_finance_field_journal_owned(?,?) AS native";
const READ_DOCUMENT_LEGACY_FIELD_JOURNAL: NativeReadStatement = NativeReadStatement {
    kind: RD_DOCUMENT_LEGACY_FIELD_JOURNAL,
    sql: SQL_RD_DOCUMENT_LEGACY_FIELD_JOURNAL,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `refund-bank-evidence` retained receipt witness.
/// Same literal and `[companyId, bankTransactionId, instructionId]` binds.
pub const RD_REFUND_BANK_RETAINED_RECEIPT: &str = "finance_rd_refund_bank_retained_receipt";
const SQL_RD_REFUND_BANK_RETAINED_RECEIPT: &str = "SELECT c.command_id,c.actor_id,c.record_id,c.result_json,c.authority_json,to_jsonb(s)::text statement,to_jsonb(t)::text movement FROM command_receipts c JOIN finance_bank_statements s ON s.id=c.record_id AND s.company_id=? AND s.imported_by=c.actor_id JOIN finance_bank_transactions t ON t.statement_id=s.id AND t.company_id=s.company_id WHERE c.operation='finance.bank.import' AND c.authority_json::jsonb->>'companyId'=s.company_id AND t.id=? AND c.result_json::jsonb->'__refundInstructionBankEvidence'->>'instructionId'=?";
const READ_REFUND_BANK_RETAINED_RECEIPT: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_RETAINED_RECEIPT,
    sql: SQL_RD_REFUND_BANK_RETAINED_RECEIPT,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the `refund-bank-evidence` marked instruction probe.
/// Same literal and `[bankTransactionId, companyId]` binds.
pub const RD_REFUND_BANK_MARKED_INSTRUCTION: &str = "finance_rd_refund_bank_marked_instruction";
const SQL_RD_REFUND_BANK_MARKED_INSTRUCTION: &str = "SELECT c.result_json::jsonb->'__refundInstructionBankEvidence'->>'instructionId' instruction_id FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id AND s.company_id=t.company_id JOIN command_receipts c ON c.record_id=s.id AND c.operation='finance.bank.import' AND c.authority_json::jsonb->>'companyId'=s.company_id WHERE t.id=? AND t.company_id=? AND (c.result_json::jsonb->'__refundInstructionBankEvidence' IS NOT NULL OR c.result_json::jsonb->'refundInstructionId' IS NOT NULL)";
const READ_REFUND_BANK_MARKED_INSTRUCTION: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_MARKED_INSTRUCTION,
    sql: SQL_RD_REFUND_BANK_MARKED_INSTRUCTION,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-accruals` existing-run probe. Same literal
/// and `[scheduleId, periodStart]` binds.
pub const RD_ACCRUAL_EXISTING_RUN: &str = "finance_rd_accrual_existing_run";
const SQL_RD_ACCRUAL_EXISTING_RUN: &str = "SELECT id FROM finance_accrual_schedule_runs WHERE schedule_id=? AND period_start=?";
const READ_ACCRUAL_EXISTING_RUN: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCRUAL_EXISTING_RUN,
    sql: SQL_RD_ACCRUAL_EXISTING_RUN,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-accruals` run detail row. Same literal and
/// `[runId, companyId]` binds.
pub const RD_ACCRUAL_RUN_ROW: &str = "finance_rd_accrual_run_row";
const SQL_RD_ACCRUAL_RUN_ROW: &str = "SELECT r.*,s.description,s.frequency,s.start_date,s.end_date,s.next_run_date,s.version schedule_current_version,s.status schedule_status,j.chart_id,j.period_id,j.entry_date,j.status journal_status,j.journal_number FROM finance_accrual_schedule_runs r JOIN finance_accrual_schedules s ON s.id=r.schedule_id JOIN finance_journals j ON j.id=r.journal_id WHERE r.id=? AND r.company_id=?";
const READ_ACCRUAL_RUN_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCRUAL_RUN_ROW,
    sql: SQL_RD_ACCRUAL_RUN_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-instruments` posted-run history. Same
/// literal and `[instrumentId]` binds.
pub const RD_INSTRUMENT_HISTORY: &str = "finance_rd_instrument_history";
const SQL_RD_INSTRUMENT_HISTORY: &str = "SELECT r.id,r.ordinal,r.result_json,r.source_hash,j.status journal_status,j.entry_date FROM finance_instrument_runs r JOIN finance_journals j ON j.id=r.journal_id WHERE r.instrument_id=? AND r.status='posted' ORDER BY r.ordinal";
const READ_INSTRUMENT_HISTORY: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_HISTORY,
    sql: SQL_RD_INSTRUMENT_HISTORY,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the `finance-instruments` draft child-edition probe.
/// Same literal and `[parentId]` binds.
pub const RD_INSTRUMENT_DRAFT_CHILD_EDITION: &str = "finance_rd_instrument_draft_child_edition";
const SQL_RD_INSTRUMENT_DRAFT_CHILD_EDITION: &str = "SELECT 1 FROM finance_instrument_editions WHERE parent_id=? AND status='draft'";
const READ_INSTRUMENT_DRAFT_CHILD_EDITION: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_DRAFT_CHILD_EDITION,
    sql: SQL_RD_INSTRUMENT_DRAFT_CHILD_EDITION,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the `refund-bank-evidence` cash-account row. Same
/// literal and `[accountId, companyId]` binds.
pub const RD_REFUND_BANK_ACCOUNT_ROW: &str = "finance_rd_refund_bank_account_row";
const SQL_RD_REFUND_BANK_ACCOUNT_ROW: &str = "SELECT * FROM finance_accounts WHERE id=? AND company_id=?";
const READ_REFUND_BANK_ACCOUNT_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_ACCOUNT_ROW,
    sql: SQL_RD_REFUND_BANK_ACCOUNT_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `refund-bank-evidence` chart row. Same literal and
/// `[chartId, companyId]` binds.
pub const RD_REFUND_BANK_CHART_ROW: &str = "finance_rd_refund_bank_chart_row";
const SQL_RD_REFUND_BANK_CHART_ROW: &str = "SELECT * FROM finance_charts WHERE id=? AND company_id=?";
const READ_REFUND_BANK_CHART_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_CHART_ROW,
    sql: SQL_RD_REFUND_BANK_CHART_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-accruals` schedule point. Same literal and
/// `[scheduleId, companyId]` binds.
pub const RD_ACCRUAL_SCHEDULE_POINT: &str = "finance_rd_accrual_schedule_point";
const SQL_RD_ACCRUAL_SCHEDULE_POINT: &str = "SELECT * FROM finance_accrual_schedules WHERE id=? AND company_id=?";
const READ_ACCRUAL_SCHEDULE_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCRUAL_SCHEDULE_POINT,
    sql: SQL_RD_ACCRUAL_SCHEDULE_POINT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-assets` asset row. Same literal and
/// `[assetId, companyId]` binds.
pub const RD_ASSET_ROW: &str = "finance_rd_asset_row";
const SQL_RD_ASSET_ROW: &str = "SELECT * FROM finance_assets WHERE id=? AND company_id=?";
const READ_ASSET_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_ROW,
    sql: SQL_RD_ASSET_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-assets` disposal row. Same literal and
/// `[disposalId, companyId]` binds.
pub const RD_ASSET_DISPOSAL_ROW: &str = "finance_rd_asset_disposal_row";
const SQL_RD_ASSET_DISPOSAL_ROW: &str = "SELECT * FROM finance_asset_disposals WHERE id=? AND company_id=?";
const READ_ASSET_DISPOSAL_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_DISPOSAL_ROW,
    sql: SQL_RD_ASSET_DISPOSAL_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-instruments` edition row. Same literal and
/// `[editionId, companyId]` binds.
pub const RD_INSTRUMENT_EDITION_ROW: &str = "finance_rd_instrument_edition_row";
const SQL_RD_INSTRUMENT_EDITION_ROW: &str = "SELECT * FROM finance_instrument_editions WHERE id=? AND company_id=?";
const READ_INSTRUMENT_EDITION_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_EDITION_ROW,
    sql: SQL_RD_INSTRUMENT_EDITION_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-instruments` active chart point. Same
/// literal and `[chartId, companyId]` binds.
pub const RD_INSTRUMENT_CHART_POINT: &str = "finance_rd_instrument_chart_point";
const SQL_RD_INSTRUMENT_CHART_POINT: &str = "SELECT id,base_currency,status FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_INSTRUMENT_CHART_POINT: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_CHART_POINT,
    sql: SQL_RD_INSTRUMENT_CHART_POINT,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the `finance-instruments` run row. Same literal and
/// `[runId, companyId]` binds.
pub const RD_INSTRUMENT_RUN_ROW: &str = "finance_rd_instrument_run_row";
const SQL_RD_INSTRUMENT_RUN_ROW: &str = "SELECT * FROM finance_instrument_runs WHERE id=? AND company_id=?";
const READ_INSTRUMENT_RUN_ROW: NativeReadStatement = NativeReadStatement {
    kind: RD_INSTRUMENT_RUN_ROW,
    sql: SQL_RD_INSTRUMENT_RUN_ROW,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the asset depreciation rows. Same literal and
/// `[assetId]` binds.
pub const RD_ASSET_DEPRECIATIONS: &str = "finance_rd_asset_depreciations";
const SQL_RD_ASSET_DEPRECIATIONS: &str = "SELECT * FROM finance_asset_depreciations WHERE asset_id=? ORDER BY ordinal";
const READ_ASSET_DEPRECIATIONS: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_DEPRECIATIONS,
    sql: SQL_RD_ASSET_DEPRECIATIONS,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the approved secondary-chart rule probe. Same literal
/// and `[companyId, secondaryChartId]` binds.
pub const RD_SECONDARY_CHART_RULE_APPROVED: &str = "finance_rd_secondary_chart_rule_approved";
const SQL_RD_SECONDARY_CHART_RULE_APPROVED: &str = "SELECT 1 FROM finance_book_rules WHERE company_id=? AND secondary_chart_id=? AND status='approved'";
const READ_SECONDARY_CHART_RULE_APPROVED: NativeReadStatement = NativeReadStatement {
    kind: RD_SECONDARY_CHART_RULE_APPROVED,
    sql: SQL_RD_SECONDARY_CHART_RULE_APPROVED,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the active account option list. Same literal and
/// `[companyId]` binds.
pub const RD_ACTIVE_ACCOUNT_LIST: &str = "finance_rd_active_account_list";
const SQL_RD_ACTIVE_ACCOUNT_LIST: &str = "SELECT id,code,name,currency FROM finance_accounts WHERE company_id=? AND status='active' ORDER BY code";
const READ_ACTIVE_ACCOUNT_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_ACTIVE_ACCOUNT_LIST,
    sql: SQL_RD_ACTIVE_ACCOUNT_LIST,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the active account chart-id read. Same literal and
/// `[accountId, companyId]` binds.
pub const RD_ACTIVE_ACCOUNT_CHART_ID: &str = "finance_rd_active_account_chart_id";
const SQL_RD_ACTIVE_ACCOUNT_CHART_ID: &str = "SELECT chart_id FROM finance_accounts WHERE id=? AND company_id=? AND status='active'";
const READ_ACTIVE_ACCOUNT_CHART_ID: NativeReadStatement = NativeReadStatement {
    kind: RD_ACTIVE_ACCOUNT_CHART_ID,
    sql: SQL_RD_ACTIVE_ACCOUNT_CHART_ID,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the commerce goods journal-line read. Same literal and
/// `[debitAccountId, debitAccountId, fulfillmentId, companyId, chartId, branchId,
/// branchId, departmentId, departmentId]` binds.
pub const RD_COMMERCE_GOODS_JOURNAL_LINES: &str = "finance_rd_commerce_goods_journal_lines";
const SQL_RD_COMMERCE_GOODS_JOURNAL_LINES: &str = r#"SELECT f.id,f.version,j.id journal_id,j.version journal_version,j.currency,j.fx_rate_micros,
      c.base_currency,o.currency document_currency,fl.id line_id,fl.quantity_milli,fl.value_minor,fl.subtotal_minor,fl.tax_minor,fl.stock_currency,
      (SELECT SUM(l.base_credit_minor-l.base_debit_minor) FROM finance_journal_lines l WHERE l.journal_id=j.id AND l.account_id=?) clearing_base,
      (SELECT SUM(l.credit_minor-l.debit_minor) FROM finance_journal_lines l WHERE l.journal_id=j.id AND l.account_id=?) clearing_transaction
    FROM (SELECT "id","order_id","number","fulfillment_date","created_by","created_at","journal_id","invoice_id","version","evidence_note","completion_kind","completion_note" FROM commerce_fulfillments) f JOIN (SELECT "id","company_id","branch_id","department_id","kind","number","party_id","warehouse_id","currency","order_date","due_date","note","state","subtotal_minor","tax_minor","source_id","version","created_by","approved_by","created_at","updated_at","price_list_id","price_list_version","discount_reason","discount_approval_required","discount_approved_by","discount_approved_at" FROM commerce_orders) o ON o.id=f.order_id
    JOIN finance_journals j ON j.id=f.journal_id AND j.company_id=o.company_id AND j.status='posted'
    JOIN finance_charts c ON c.id=j.chart_id JOIN (SELECT "id","fulfillment_id","order_line_id","quantity_milli","value_minor","subtotal_minor","tax_minor","stock_currency" FROM commerce_fulfillment_lines) fl ON fl.fulfillment_id=f.id
    WHERE f.invoice_id=? AND o.company_id=? AND j.chart_id=?
      AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?)
    ORDER BY f.id,fl.id"#;
const READ_COMMERCE_GOODS_JOURNAL_LINES: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_GOODS_JOURNAL_LINES,
    sql: SQL_RD_COMMERCE_GOODS_JOURNAL_LINES,
    bind_count: 9,
    scope: "holding",
};

/// Native successor of the inventory consumption posting config read.
pub const RD_INVENTORY_CONSUMPTION_POSTING_CONFIG: &str = "finance_rd_inventory_consumption_posting_config";
const SQL_RD_INVENTORY_CONSUMPTION_POSTING_CONFIG: &str = r#"SELECT s.chart_id,c.base_currency currency,s.inventory_account_id,s.cogs_account_id,c.base_currency
  FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id AND c.company_id=s.company_id WHERE s.company_id=?"#;
const READ_INVENTORY_CONSUMPTION_POSTING_CONFIG: NativeReadStatement = NativeReadStatement {
    kind: RD_INVENTORY_CONSUMPTION_POSTING_CONFIG,
    sql: SQL_RD_INVENTORY_CONSUMPTION_POSTING_CONFIG,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the finance due-draft read `finance_rd_due_workspace_open`.
pub const RD_DUE_WORKSPACE_OPEN: &str = "finance_rd_due_workspace_open";
const SQL_READ_DUE_WORKSPACE_OPEN: &str = r#"WITH finance_due_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT d.* FROM finance_due_drafts d CROSS JOIN finance_due_purchase_clock WHERE d.company_id=? AND TRUE ORDER BY run_on DESC,created_at DESC LIMIT 500"#;
const READ_DUE_WORKSPACE_OPEN: NativeReadStatement = NativeReadStatement { kind: RD_DUE_WORKSPACE_OPEN, sql: SQL_READ_DUE_WORKSPACE_OPEN, bind_count: 1, scope: "holding" };

/// Native successor of the finance due-draft read `finance_rd_due_workspace_scoped`.
pub const RD_DUE_WORKSPACE_SCOPED: &str = "finance_rd_due_workspace_scoped";
const SQL_READ_DUE_WORKSPACE_SCOPED: &str = r#"WITH finance_due_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT d.* FROM finance_due_drafts d CROSS JOIN finance_due_purchase_clock WHERE d.company_id=? AND ((d.kind='instrument_payment' AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=d.company_id AND starts_at<=finance_due_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=d.company_id AND retained_at<=finance_due_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance-advanced' AND purchase.package_version=1) AND EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=d.company_id AND starts_at<=finance_due_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=d.company_id AND retained_at<=finance_due_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') parent WHERE parent.package_id='finance' AND parent.package_version IN (1))))) OR (d.kind<>'instrument_payment' AND ((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=d.company_id AND starts_at<=finance_due_purchase_clock.now_ms AND state<>'inactive'
      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=d.company_id AND retained_at<=finance_due_purchase_clock.now_ms
        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='finance' AND purchase.package_version=1))))) ORDER BY run_on DESC,created_at DESC LIMIT 500"#;
const READ_DUE_WORKSPACE_SCOPED: NativeReadStatement = NativeReadStatement { kind: RD_DUE_WORKSPACE_SCOPED, sql: SQL_READ_DUE_WORKSPACE_SCOPED, bind_count: 1, scope: "holding" };

/// Native successor of the finance due-draft read `finance_rd_due_candidates_open`.
pub const RD_DUE_CANDIDATES_OPEN: &str = "finance_rd_due_candidates_open";
const SQL_READ_DUE_CANDIDATES_OPEN: &str = r#"WITH finance_due_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT d.id FROM finance_due_drafts d CROSS JOIN finance_due_purchase_clock WHERE d.holding_id=? AND status IN ('scheduled','blocked') AND run_on<=? AND next_attempt_at<=? AND TRUE ORDER BY run_on,id LIMIT 25"#;
const READ_DUE_CANDIDATES_OPEN: NativeReadStatement = NativeReadStatement { kind: RD_DUE_CANDIDATES_OPEN, sql: SQL_READ_DUE_CANDIDATES_OPEN, bind_count: 3, scope: "holding" };

/// Native successor of the finance due-draft read `finance_rd_due_candidates_scoped`.
pub const RD_DUE_CANDIDATES_SCOPED: &str = "finance_rd_due_candidates_scoped";
const SQL_READ_DUE_CANDIDATES_SCOPED: &str = r#"WITH finance_due_purchase_clock AS MATERIALIZED (SELECT floor(extract(epoch FROM clock_timestamp())*1000)::bigint AS now_ms) SELECT d.id FROM finance_due_drafts d CROSS JOIN finance_due_purchase_clock WHERE d.holding_id=? AND status IN ('scheduled','blocked') AND run_on<=? AND next_attempt_at<=? AND ((d.kind='instrument_payment' AND ((EXISTS(SELECT 1 FROM company_package_grants purchase WHERE purchase.company_id=d.company_id AND purchase.package_id='finance-advanced' AND purchase.package_version=1 AND purchase.starts_at<=finance_due_purchase_clock.now_ms AND purchase.state<>'inactive') AND EXISTS(SELECT 1 FROM company_package_grants parent WHERE parent.company_id=d.company_id AND parent.package_id='finance' AND parent.package_version IN (1) AND parent.starts_at<=finance_due_purchase_clock.now_ms AND parent.state<>'inactive')))) OR (d.kind<>'instrument_payment' AND ((EXISTS(SELECT 1 FROM company_package_grants purchase WHERE purchase.company_id=d.company_id AND purchase.package_id='finance' AND purchase.package_version=1 AND purchase.starts_at<=finance_due_purchase_clock.now_ms AND purchase.state<>'inactive'))))) ORDER BY run_on,id LIMIT 25"#;
const READ_DUE_CANDIDATES_SCOPED: NativeReadStatement = NativeReadStatement { kind: RD_DUE_CANDIDATES_SCOPED, sql: SQL_READ_DUE_CANDIDATES_SCOPED, bind_count: 3, scope: "holding" };

/// Native successor of the commerce open-period list. Same literal and
/// `[companyId, startDate, endDate, id, id]` binds.
pub const RD_COMMERCE_OPEN_PERIODS: &str = "finance_rd_commerce_open_periods";
const SQL_RD_COMMERCE_OPEN_PERIODS: &str = "SELECT id FROM finance_periods WHERE company_id=? AND start_date<=? AND end_date>=? AND state='open' AND (?::text IS NULL OR id=?)";
const READ_COMMERCE_OPEN_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_OPEN_PERIODS,
    sql: SQL_RD_COMMERCE_OPEN_PERIODS,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the commerce active party list. Same literal and
/// `[companyId]` binds.
pub const RD_COMMERCE_ACTIVE_PARTIES: &str = "finance_rd_commerce_active_parties";
const SQL_RD_COMMERCE_ACTIVE_PARTIES: &str = "SELECT * FROM finance_parties WHERE company_id=? AND kind IN ('customer','supplier') AND person_id IS NULL ORDER BY name";
const READ_COMMERCE_ACTIVE_PARTIES: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_ACTIVE_PARTIES,
    sql: SQL_RD_COMMERCE_ACTIVE_PARTIES,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the refund FX account pair read. Same literal and
/// `[companyId, chartId, currency, gainId, lossId]` binds.
pub const RD_REFUND_FX_ACCOUNTS: &str = "finance_rd_refund_fx_accounts";
const SQL_RD_REFUND_FX_ACCOUNTS: &str = "SELECT id FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND currency=? AND ((id=? AND category='other_income') OR (id=? AND category='other_expense'))";
const READ_REFUND_FX_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_FX_ACCOUNTS,
    sql: SQL_RD_REFUND_FX_ACCOUNTS,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the withholding remitted-assessment probe. Same literal
/// and `[assessmentId]` binds.
pub const RD_WITHHOLDING_REMITTED: &str = "finance_rd_withholding_remitted";
const SQL_RD_WITHHOLDING_REMITTED: &str = "SELECT 1 FROM finance_withholding_remittance_items i JOIN finance_withholding_remittances r ON r.id=i.remittance_id WHERE i.assessment_id=? AND r.status='confirmed'";
const READ_WITHHOLDING_REMITTED: NativeReadStatement = NativeReadStatement {
    kind: RD_WITHHOLDING_REMITTED,
    sql: SQL_RD_WITHHOLDING_REMITTED,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the refund bank-import replay probe. Same literal and
/// `[commandId, actorId, companyId]` binds.
pub const RD_REFUND_BANK_IMPORT_REPLAY: &str = "finance_rd_refund_bank_import_replay";
const SQL_RD_REFUND_BANK_IMPORT_REPLAY: &str = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation='finance.bank.import' AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_REFUND_BANK_IMPORT_REPLAY: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_IMPORT_REPLAY,
    sql: SQL_RD_REFUND_BANK_IMPORT_REPLAY,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the refund bank-import instruction marker probe. Same
/// literal and `[companyId, instructionId]` binds.
pub const RD_REFUND_BANK_INSTRUCTION_MARKER: &str = "finance_rd_refund_bank_instruction_marker";
const SQL_RD_REFUND_BANK_INSTRUCTION_MARKER: &str = "SELECT 1 FROM command_receipts WHERE operation='finance.bank.import' AND authority_json::jsonb->>'companyId'=? AND result_json::jsonb->>'refundInstructionId'=?";
const READ_REFUND_BANK_INSTRUCTION_MARKER: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_BANK_INSTRUCTION_MARKER,
    sql: SQL_RD_REFUND_BANK_INSTRUCTION_MARKER,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the refund-confirm replay probe. Same literal and
/// `[commandId, actorId, companyId]` binds.
pub const RD_REFUND_CONFIRM_REPLAY: &str = "finance_rd_refund_confirm_replay";
const SQL_RD_REFUND_CONFIRM_REPLAY: &str = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation='finance.refund.confirm' AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_REFUND_CONFIRM_REPLAY: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_CONFIRM_REPLAY,
    sql: SQL_RD_REFUND_CONFIRM_REPLAY,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the accrual open-period list. Same literal and
/// `[companyId, startDate, endDate]` binds.
pub const RD_ACCRUAL_OPEN_PERIODS: &str = "finance_rd_accrual_open_periods";
const SQL_RD_ACCRUAL_OPEN_PERIODS: &str = "SELECT id FROM finance_periods WHERE company_id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_ACCRUAL_OPEN_PERIODS: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCRUAL_OPEN_PERIODS,
    sql: SQL_RD_ACCRUAL_OPEN_PERIODS,
    bind_count: 3,
    scope: "holding",
};

/// Native successor of the accrual schedule detail row. Same literal and
/// `[scheduleId, companyId]` binds.
pub const RD_ACCRUAL_SCHEDULE_DETAIL: &str = "finance_rd_accrual_schedule_detail";
const SQL_RD_ACCRUAL_SCHEDULE_DETAIL: &str = "SELECT s.*,da.code debit_code,da.name debit_name,ca.code credit_code,ca.name credit_name FROM finance_accrual_schedules s JOIN finance_accounts da ON da.id=s.debit_account_id JOIN finance_accounts ca ON ca.id=s.credit_account_id WHERE s.id=? AND s.company_id=?";
const READ_ACCRUAL_SCHEDULE_DETAIL: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCRUAL_SCHEDULE_DETAIL,
    sql: SQL_RD_ACCRUAL_SCHEDULE_DETAIL,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the accrual run detail row. Same literal and
/// `[runId, companyId]` binds.
pub const RD_ACCRUAL_RUN_DETAIL: &str = "finance_rd_accrual_run_detail";
const SQL_RD_ACCRUAL_RUN_DETAIL: &str = "SELECT r.*,s.description FROM finance_accrual_schedule_runs r JOIN finance_accrual_schedules s ON s.id=r.schedule_id WHERE r.id=? AND r.company_id=?";
const READ_ACCRUAL_RUN_DETAIL: NativeReadStatement = NativeReadStatement {
    kind: RD_ACCRUAL_RUN_DETAIL,
    sql: SQL_RD_ACCRUAL_RUN_DETAIL,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the asset reference list. Same literal and
/// `[companyId]` binds.
pub const RD_ASSET_REFERENCE_LIST: &str = "finance_rd_asset_reference_list";
const SQL_RD_ASSET_REFERENCE_LIST: &str = "SELECT * FROM finance_assets WHERE company_id=? ORDER BY asset_number,id";
const READ_ASSET_REFERENCE_LIST: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_REFERENCE_LIST,
    sql: SQL_RD_ASSET_REFERENCE_LIST,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the draft asset-disposal probe. Same literal and
/// `[assetId]` binds.
pub const RD_ASSET_DRAFT_DISPOSAL: &str = "finance_rd_asset_draft_disposal";
const SQL_RD_ASSET_DRAFT_DISPOSAL: &str = "SELECT 1 FROM finance_asset_disposals WHERE asset_id=? AND status='draft'";
const READ_ASSET_DRAFT_DISPOSAL: NativeReadStatement = NativeReadStatement {
    kind: RD_ASSET_DRAFT_DISPOSAL,
    sql: SQL_RD_ASSET_DRAFT_DISPOSAL,
    bind_count: 1,
    scope: "holding",
};

/// Native successor of the commerce active account probe. Same literal and
/// `[accountId, companyId, chartId, currency, category]` binds.
pub const RD_COMMERCE_ACCOUNT_PROBE: &str = "finance_rd_commerce_account_probe";
const SQL_RD_COMMERCE_ACCOUNT_PROBE: &str = "SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category=? AND status='active'";
const READ_COMMERCE_ACCOUNT_PROBE: NativeReadStatement = NativeReadStatement {
    kind: RD_COMMERCE_ACCOUNT_PROBE,
    sql: SQL_RD_COMMERCE_ACCOUNT_PROBE,
    bind_count: 5,
    scope: "holding",
};

/// Native successor of the refund active-chart base currency. Same literal and
/// `[chartId, companyId]` binds.
pub const RD_REFUND_ACTIVE_CHART_CURRENCY: &str = "finance_rd_refund_active_chart_currency";
const SQL_RD_REFUND_ACTIVE_CHART_CURRENCY: &str = "SELECT base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_REFUND_ACTIVE_CHART_CURRENCY: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_ACTIVE_CHART_CURRENCY,
    sql: SQL_RD_REFUND_ACTIVE_CHART_CURRENCY,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the refund workspace functional FX account list. Same
/// literal and `[companyId, chartId]` binds.
pub const RD_REFUND_WORKSPACE_FX_ACCOUNTS: &str = "finance_rd_refund_workspace_fx_accounts";
const SQL_RD_REFUND_WORKSPACE_FX_ACCOUNTS: &str = "SELECT a.id,a.code,a.name,a.category FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.chart_id=? AND a.status='active' AND a.currency=c.base_currency AND a.category IN ('other_income','other_expense') ORDER BY a.code";
const READ_REFUND_WORKSPACE_FX_ACCOUNTS: NativeReadStatement = NativeReadStatement {
    kind: RD_REFUND_WORKSPACE_FX_ACCOUNTS,
    sql: SQL_RD_REFUND_WORKSPACE_FX_ACCOUNTS,
    bind_count: 2,
    scope: "holding",
};

/// Native successor of the r10 fixed read `FINANCE_RD_AI_DAILY_EXISTS`.
pub const FINANCE_RD_AI_DAILY_EXISTS: &str = "finance_rd_ai_daily_exists";
const SQL_FINANCE_RD_AI_DAILY_EXISTS: &str = r#"SELECT id FROM finance_ai_proposals WHERE company_id=? AND kind='today_brief' AND source_id=? AND policy_version=? LIMIT 1"#;
const READ_AI_DAILY_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_DAILY_EXISTS, sql: SQL_FINANCE_RD_AI_DAILY_EXISTS, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_AI_SCAN_INVOICES`.
pub const FINANCE_RD_AI_SCAN_INVOICES: &str = "finance_rd_ai_scan_invoices";
const SQL_FINANCE_RD_AI_SCAN_INVOICES: &str = r#"SELECT id,version,kind,status,due_date FROM finance_invoices WHERE company_id=? AND ((status='draft' AND ?::boolean) OR (status IN ('posted','partially_paid') AND outstanding_minor>0 AND ((kind='receivable' AND ?::boolean) OR (kind='payable' AND due_date<=? AND ?::boolean)))) AND NOT EXISTS(SELECT 1 FROM finance_ai_proposals p WHERE p.company_id=finance_invoices.company_id AND p.source_id=finance_invoices.id AND p.kind=CASE WHEN finance_invoices.status='draft' THEN 'invoice_review' WHEN finance_invoices.kind='receivable' THEN 'collection_draft' ELSE 'payment_preparation' END AND p.policy_version=? AND p.source_version=finance_invoices.version) ORDER BY due_date,id LIMIT 30"#;
const READ_AI_SCAN_INVOICES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_SCAN_INVOICES, sql: SQL_FINANCE_RD_AI_SCAN_INVOICES, bind_count: 6, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_AI_PROPOSAL_LIST`.
pub const FINANCE_RD_AI_PROPOSAL_LIST: &str = "finance_rd_ai_proposal_list";
const SQL_FINANCE_RD_AI_PROPOSAL_LIST: &str = r#"SELECT * FROM finance_ai_proposals WHERE company_id=? ORDER BY updated_at DESC,id LIMIT 30"#;
const READ_AI_PROPOSAL_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_PROPOSAL_LIST, sql: SQL_FINANCE_RD_AI_PROPOSAL_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BOOK_ADJ_CHART_LIST`.
pub const FINANCE_RD_BOOK_ADJ_CHART_LIST: &str = "finance_rd_book_adj_chart_list";
const SQL_FINANCE_RD_BOOK_ADJ_CHART_LIST: &str = r#"SELECT DISTINCT c.id,c.name,c.base_currency FROM finance_charts c JOIN finance_book_rules r ON r.secondary_chart_id=c.id WHERE c.company_id=? AND c.status='active' AND r.status='approved' ORDER BY c.name"#;
const READ_BOOK_ADJ_CHART_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJ_CHART_LIST, sql: SQL_FINANCE_RD_BOOK_ADJ_CHART_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS`.
pub const FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS: &str = "finance_rd_book_adj_account_options";
const SQL_FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS: &str = r#"SELECT id,chart_id,code,name FROM finance_accounts WHERE company_id=? AND status='active' AND is_control=0 AND control_kind='none' ORDER BY code"#;
const READ_BOOK_ADJ_ACCOUNT_OPTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS, sql: SQL_FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS`.
pub const FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS: &str = "finance_rd_book_adj_posted_journals";
const SQL_FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS: &str = r#"SELECT p.id,p.journal_number,p.entry_date,p.memo,s.chart_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id JOIN finance_journals s ON s.id=b.secondary_journal_id WHERE b.company_id=? AND p.status='posted' AND s.status='posted' ORDER BY p.entry_date DESC,p.id LIMIT 500"#;
const READ_BOOK_ADJ_POSTED_JOURNALS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS, sql: SQL_FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BOOK_ADJ_OPEN_PERIODS`.
pub const FINANCE_RD_BOOK_ADJ_OPEN_PERIODS: &str = "finance_rd_book_adj_open_periods";
const SQL_FINANCE_RD_BOOK_ADJ_OPEN_PERIODS: &str = r#"SELECT id,name FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date DESC"#;
const READ_BOOK_ADJ_OPEN_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJ_OPEN_PERIODS, sql: SQL_FINANCE_RD_BOOK_ADJ_OPEN_PERIODS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BOOK_ADJ_JOURNAL_ROW`.
pub const FINANCE_RD_BOOK_ADJ_JOURNAL_ROW: &str = "finance_rd_book_adj_journal_row";
const SQL_FINANCE_RD_BOOK_ADJ_JOURNAL_ROW: &str = r#"SELECT p.id,p.version,p.status,p.entry_date,p.chart_id,s.base_currency FROM finance_journals p JOIN finance_book_postings b ON b.primary_journal_id=p.id JOIN finance_journals j ON j.id=b.secondary_journal_id JOIN finance_charts s ON s.id=j.chart_id AND s.status='active' WHERE p.id=? AND p.company_id=? AND j.chart_id=? AND p.status='posted' AND j.status='posted'"#;
const READ_BOOK_ADJ_JOURNAL_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJ_JOURNAL_ROW, sql: SQL_FINANCE_RD_BOOK_ADJ_JOURNAL_ROW, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST`.
pub const FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST: &str = "finance_rd_book_adj_workspace_list";
const SQL_FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST: &str = r#"SELECT * FROM finance_book_adjustments WHERE company_id=? ORDER BY created_at DESC LIMIT 200"#;
const READ_BOOK_ADJ_WORKSPACE_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST, sql: SQL_FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the book-adjustment account id-array read.
pub const FINANCE_RD_BOOK_ADJUSTMENT_ACCOUNTS: &str = "finance_rd_book_adjustment_accounts";
const SQL_FINANCE_RD_BOOK_ADJUSTMENT_ACCOUNTS: &str = "SELECT id,version,category,currency FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND is_control=0 AND control_kind='none' AND id = ANY(string_to_array(?::text,',')) ORDER BY id";
const READ_BOOK_ADJUSTMENT_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BOOK_ADJUSTMENT_ACCOUNTS, sql: SQL_FINANCE_RD_BOOK_ADJUSTMENT_ACCOUNTS, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW`.
pub const FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW: &str = "finance_rd_billing_correction_invoice_row";
const SQL_FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW: &str = r#"SELECT i.*,j.chart_id,j.entry_date posted_date,j.status journal_status,j.version journal_version FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id WHERE i.id=? AND i.company_id=?"#;
const READ_BILLING_CORRECTION_INVOICE_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW, sql: SQL_FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS`.
pub const FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS: &str = "finance_rd_billing_correction_recognition_runs";
const SQL_FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS: &str = r#"SELECT * FROM finance_recognition_runs WHERE billing_run_id=? ORDER BY id"#;
const READ_BILLING_CORRECTION_RECOGNITION_RUNS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS, sql: SQL_FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES`.
pub const FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES: &str = "finance_rd_billing_correction_journal_lines";
const SQL_FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES: &str = r#"SELECT j.*,l.id line_id,l.account_id,l.description,l.debit_minor,l.credit_minor,l.base_debit_minor,l.base_credit_minor,l.dimension_json,l.ordinal FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.company_id=? AND (j.id=? OR j.id IN (SELECT journal_id FROM finance_recognition_runs WHERE billing_run_id=? AND status='posted')) ORDER BY j.id,l.ordinal"#;
const READ_BILLING_CORRECTION_JOURNAL_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES, sql: SQL_FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS`.
pub const FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS: &str = "finance_rd_billing_correction_allocations";
const SQL_FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS: &str = r#"SELECT x.*,p.status payment_status,p.version payment_version FROM finance_allocations x JOIN finance_payments p ON p.id=x.payment_id WHERE x.invoice_id=? ORDER BY x.id"#;
const READ_BILLING_CORRECTION_ALLOCATIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS, sql: SQL_FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS, bind_count: 1, scope: "holding" };
/// Native successor of the billing-correction point read.
pub const FINANCE_RD_BILLING_CORRECTION_POINT: &str = "finance_rd_billing_correction_point";
const SQL_FINANCE_RD_BILLING_CORRECTION_POINT: &str = "SELECT * FROM finance_billing_corrections WHERE id=? AND company_id=?";
const READ_BILLING_CORRECTION_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BILLING_CORRECTION_POINT, sql: SQL_FINANCE_RD_BILLING_CORRECTION_POINT, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BILLING_CORRECTION_EXISTS`.
pub const FINANCE_RD_BILLING_CORRECTION_EXISTS: &str = "finance_rd_billing_correction_exists";
const SQL_FINANCE_RD_BILLING_CORRECTION_EXISTS: &str = r#"SELECT 1 FROM finance_billing_corrections WHERE billing_run_id=? AND status IN ('draft','posted')"#;
const READ_BILLING_CORRECTION_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BILLING_CORRECTION_EXISTS, sql: SQL_FINANCE_RD_BILLING_CORRECTION_EXISTS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_ENGINE_RUN_COUNTS`.
pub const FINANCE_RD_ENGINE_RUN_COUNTS: &str = "finance_rd_engine_run_counts";
const SQL_FINANCE_RD_ENGINE_RUN_COUNTS: &str = r#"SELECT kind,status,count(*) count FROM finance_calculation_runs WHERE company_id=? GROUP BY kind,status ORDER BY kind,status"#;
const READ_ENGINE_RUN_COUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ENGINE_RUN_COUNTS, sql: SQL_FINANCE_RD_ENGINE_RUN_COUNTS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_ENGINE_POLICY_APPROVED`.
pub const FINANCE_RD_ENGINE_POLICY_APPROVED: &str = "finance_rd_engine_policy_approved";
const SQL_FINANCE_RD_ENGINE_POLICY_APPROVED: &str = r#"SELECT 1 FROM finance_calculation_policies WHERE id=? AND company_id=? AND version=? AND status='approved'"#;
const READ_ENGINE_POLICY_APPROVED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ENGINE_POLICY_APPROVED, sql: SQL_FINANCE_RD_ENGINE_POLICY_APPROVED, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_ENGINE_RUN_EVENTS`.
pub const FINANCE_RD_ENGINE_RUN_EVENTS: &str = "finance_rd_engine_run_events";
const SQL_FINANCE_RD_ENGINE_RUN_EVENTS: &str = r#"SELECT * FROM finance_calculation_events WHERE run_id=? ORDER BY version"#;
const READ_ENGINE_RUN_EVENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ENGINE_RUN_EVENTS, sql: SQL_FINANCE_RD_ENGINE_RUN_EVENTS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_ENGINE_RUN_LIST`.
pub const FINANCE_RD_ENGINE_RUN_LIST: &str = "finance_rd_engine_run_list";
const SQL_FINANCE_RD_ENGINE_RUN_LIST: &str = r#"SELECT * FROM finance_calculation_runs WHERE company_id=? ORDER BY created_at DESC LIMIT 50"#;
const READ_ENGINE_RUN_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ENGINE_RUN_LIST, sql: SQL_FINANCE_RD_ENGINE_RUN_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_REPORTING_SOURCE_LINES`.
pub const FINANCE_RD_REPORTING_SOURCE_LINES: &str = "finance_rd_reporting_source_lines";
const SQL_FINANCE_RD_REPORTING_SOURCE_LINES: &str = r#"SELECT j.id,j.version,j.entry_date,j.source_type,j.source_id,j.currency,j.fx_rate_micros,l.id line_id,l.account_id,l.base_debit_minor,l.base_credit_minor,l.ordinal FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? ORDER BY j.id,l.ordinal,l.id"#;
const READ_REPORTING_SOURCE_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REPORTING_SOURCE_LINES, sql: SQL_FINANCE_RD_REPORTING_SOURCE_LINES, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_GROUP_EDITION_OWNERSHIP`.
pub const FINANCE_RD_GROUP_EDITION_OWNERSHIP: &str = "finance_rd_group_edition_ownership";
const SQL_FINANCE_RD_GROUP_EDITION_OWNERSHIP: &str = r#"SELECT o.*,v.company_id investee_company,i.company_id investor_company FROM finance_ownership_interests o JOIN finance_group_entities v ON v.id=o.investee_entity_id JOIN finance_group_entities i ON i.id=o.investor_entity_id WHERE o.id=? AND o.holding_id=? AND o.approved_by IS NOT NULL AND o.status IN ('approved','retired') AND o.effective_from<=? AND (o.effective_to IS NULL OR o.effective_to>=?)"#;
const READ_GROUP_EDITION_OWNERSHIP: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_OWNERSHIP, sql: SQL_FINANCE_RD_GROUP_EDITION_OWNERSHIP, bind_count: 4, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_GROUP_EDITION_APPROVED_RUNS`.
pub const FINANCE_RD_GROUP_EDITION_APPROVED_RUNS: &str = "finance_rd_group_edition_approved_runs";
const SQL_FINANCE_RD_GROUP_EDITION_APPROVED_RUNS: &str = r#"SELECT * FROM finance_calculation_runs WHERE holding_id=? AND company_id=? AND kind='consolidation' AND status='approved' ORDER BY created_at DESC,id LIMIT 200"#;
const READ_GROUP_EDITION_APPROVED_RUNS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_APPROVED_RUNS, sql: SQL_FINANCE_RD_GROUP_EDITION_APPROVED_RUNS, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INTERCOMPANY_PAIR_LINES`.
pub const FINANCE_RD_INTERCOMPANY_PAIR_LINES: &str = "finance_rd_intercompany_pair_lines";
const SQL_FINANCE_RD_INTERCOMPANY_PAIR_LINES: &str = r#"SELECT l.*,a.code,a.category,a.version account_version FROM finance_journal_lines l JOIN finance_accounts a ON a.id=l.account_id WHERE l.journal_id=? AND l.account_id=? AND a.company_id=? ORDER BY l.ordinal"#;
const READ_INTERCOMPANY_PAIR_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INTERCOMPANY_PAIR_LINES, sql: SQL_FINANCE_RD_INTERCOMPANY_PAIR_LINES, bind_count: 3, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_OPENING_JOURNAL_EXISTS`.
pub const FINANCE_RD_OPENING_JOURNAL_EXISTS: &str = "finance_rd_opening_journal_exists";
const SQL_FINANCE_RD_OPENING_JOURNAL_EXISTS: &str = r#"SELECT id FROM finance_journals WHERE company_id=? AND chart_id=? AND is_opening=1 AND status IN ('draft','in_review','posted') LIMIT 1"#;
const READ_OPENING_JOURNAL_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_OPENING_JOURNAL_EXISTS, sql: SQL_FINANCE_RD_OPENING_JOURNAL_EXISTS, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_TAX_SOURCE_VERSION_INVOICE`.
pub const FINANCE_RD_TAX_SOURCE_VERSION_INVOICE: &str = "finance_rd_tax_source_version_invoice";
const SQL_FINANCE_RD_TAX_SOURCE_VERSION_INVOICE: &str = r#"SELECT version FROM finance_invoices WHERE id=? AND company_id=?"#;
const READ_TAX_SOURCE_VERSION_INVOICE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SOURCE_VERSION_INVOICE, sql: SQL_FINANCE_RD_TAX_SOURCE_VERSION_INVOICE, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_TAX_SOURCE_VERSION_BILLING`.
pub const FINANCE_RD_TAX_SOURCE_VERSION_BILLING: &str = "finance_rd_tax_source_version_billing";
const SQL_FINANCE_RD_TAX_SOURCE_VERSION_BILLING: &str = r#"SELECT version FROM finance_billing_corrections WHERE id=? AND company_id=?"#;
const READ_TAX_SOURCE_VERSION_BILLING: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SOURCE_VERSION_BILLING, sql: SQL_FINANCE_RD_TAX_SOURCE_VERSION_BILLING, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS`.
pub const FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS: &str = "finance_rd_withholding_workspace_accounts";
const SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS: &str = r#"SELECT a.id,a.code,a.name,a.chart_id FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND a.category='liability' AND a.control_kind='none' AND a.currency='THB' AND c.base_currency='THB' ORDER BY a.code"#;
const READ_WITHHOLDING_WORKSPACE_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS, sql: SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INSTRUMENT_PENDING_RUNS`.
pub const FINANCE_RD_INSTRUMENT_PENDING_RUNS: &str = "finance_rd_instrument_pending_runs";
const SQL_FINANCE_RD_INSTRUMENT_PENDING_RUNS: &str = r#"SELECT 1 FROM finance_instrument_runs WHERE instrument_id=? AND status='draft'"#;
const READ_INSTRUMENT_PENDING_RUNS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INSTRUMENT_PENDING_RUNS, sql: SQL_FINANCE_RD_INSTRUMENT_PENDING_RUNS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INSTRUMENT_LATER_RUNS`.
pub const FINANCE_RD_INSTRUMENT_LATER_RUNS: &str = "finance_rd_instrument_later_runs";
const SQL_FINANCE_RD_INSTRUMENT_LATER_RUNS: &str = r#"SELECT 1 FROM finance_instrument_runs WHERE instrument_id=? AND ((status='posted' AND ordinal>?) OR status='draft')"#;
const READ_INSTRUMENT_LATER_RUNS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INSTRUMENT_LATER_RUNS, sql: SQL_FINANCE_RD_INSTRUMENT_LATER_RUNS, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INSTRUMENT_EDITION_LIST`.
pub const FINANCE_RD_INSTRUMENT_EDITION_LIST: &str = "finance_rd_instrument_edition_list";
const SQL_FINANCE_RD_INSTRUMENT_EDITION_LIST: &str = r#"SELECT * FROM finance_instrument_editions WHERE company_id=? ORDER BY created_at DESC,id LIMIT 500"#;
const READ_INSTRUMENT_EDITION_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INSTRUMENT_EDITION_LIST, sql: SQL_FINANCE_RD_INSTRUMENT_EDITION_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INSTRUMENT_RUN_LIST`.
pub const FINANCE_RD_INSTRUMENT_RUN_LIST: &str = "finance_rd_instrument_run_list";
const SQL_FINANCE_RD_INSTRUMENT_RUN_LIST: &str = r#"SELECT * FROM finance_instrument_runs WHERE company_id=? ORDER BY created_at DESC,id LIMIT 500"#;
const READ_INSTRUMENT_RUN_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INSTRUMENT_RUN_LIST, sql: SQL_FINANCE_RD_INSTRUMENT_RUN_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS`.
pub const FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS: &str = "finance_rd_instrument_account_options";
const SQL_FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS: &str = r#"SELECT a.id,a.chart_id,a.code,a.name,a.currency,a.category,a.control_kind,c.name chart_name FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved') ORDER BY a.chart_id,a.code"#;
const READ_INSTRUMENT_ACCOUNT_OPTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS, sql: SQL_FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_ASSET_PERIOD_OPTIONS`.
pub const FINANCE_RD_ASSET_PERIOD_OPTIONS: &str = "finance_rd_asset_period_options";
const SQL_FINANCE_RD_ASSET_PERIOD_OPTIONS: &str = r#"SELECT id,name,start_date,end_date,state FROM finance_periods WHERE company_id=? ORDER BY end_date DESC,id"#;
const READ_ASSET_PERIOD_OPTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_PERIOD_OPTIONS, sql: SQL_FINANCE_RD_ASSET_PERIOD_OPTIONS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_ASSET_DIMENSION_OPTIONS`.
pub const FINANCE_RD_ASSET_DIMENSION_OPTIONS: &str = "finance_rd_asset_dimension_options";
const SQL_FINANCE_RD_ASSET_DIMENSION_OPTIONS: &str = r#"SELECT id,code,name,required FROM finance_dimension_definitions WHERE company_id=? AND status='active' ORDER BY code"#;
const READ_ASSET_DIMENSION_OPTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_DIMENSION_OPTIONS, sql: SQL_FINANCE_RD_ASSET_DIMENSION_OPTIONS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS`.
pub const FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS: &str = "finance_rd_invoice_workspace_accounts";
const SQL_FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS: &str = r#"SELECT * FROM finance_accounts WHERE company_id=? AND status='active' ORDER BY code"#;
const READ_INVOICE_WORKSPACE_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS, sql: SQL_FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_BANK_CSV_MAPPING_LIST`.
pub const FINANCE_RD_BANK_CSV_MAPPING_LIST: &str = "finance_rd_bank_csv_mapping_list";
const SQL_FINANCE_RD_BANK_CSV_MAPPING_LIST: &str = r#"SELECT * FROM finance_bank_csv_mappings WHERE company_id=? ORDER BY name"#;
const READ_BANK_CSV_MAPPING_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BANK_CSV_MAPPING_LIST, sql: SQL_FINANCE_RD_BANK_CSV_MAPPING_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_WORKSPACE_CHART_LIST`.
pub const FINANCE_RD_WORKSPACE_CHART_LIST: &str = "finance_rd_workspace_chart_list";
const SQL_FINANCE_RD_WORKSPACE_CHART_LIST: &str = r#"SELECT * FROM finance_charts WHERE company_id=? ORDER BY created_at"#;
const READ_WORKSPACE_CHART_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKSPACE_CHART_LIST, sql: SQL_FINANCE_RD_WORKSPACE_CHART_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_RECORD_ACCOUNT_LIST`.
pub const FINANCE_RD_RECORD_ACCOUNT_LIST: &str = "finance_rd_record_account_list";
const SQL_FINANCE_RD_RECORD_ACCOUNT_LIST: &str = r#"SELECT * FROM finance_accounts WHERE chart_id=? AND company_id=? ORDER BY code,id"#;
const READ_RECORD_ACCOUNT_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_RECORD_ACCOUNT_LIST, sql: SQL_FINANCE_RD_RECORD_ACCOUNT_LIST, bind_count: 2, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_RECORD_PERIOD_LIST`.
pub const FINANCE_RD_RECORD_PERIOD_LIST: &str = "finance_rd_record_period_list";
const SQL_FINANCE_RD_RECORD_PERIOD_LIST: &str = r#"SELECT * FROM finance_periods WHERE company_id=? ORDER BY start_date DESC,id"#;
const READ_RECORD_PERIOD_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_RECORD_PERIOD_LIST, sql: SQL_FINANCE_RD_RECORD_PERIOD_LIST, bind_count: 1, scope: "holding" };
/// Native successor of the r10 fixed read `FINANCE_RD_COMPANY_TOOL_LIST`.
pub const FINANCE_RD_COMPANY_TOOL_LIST: &str = "finance_rd_company_tool_list";
const SQL_FINANCE_RD_COMPANY_TOOL_LIST: &str = r#"SELECT * FROM finance_company_tools WHERE company_id=? ORDER BY tool"#;
const READ_COMPANY_TOOL_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMPANY_TOOL_LIST, sql: SQL_FINANCE_RD_COMPANY_TOOL_LIST, bind_count: 1, scope: "holding" };

/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE: &str = "finance_rd_supplier_correction_original_probe";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE: &str = r#"SELECT 1 FROM finance_payments payment JOIN finance_supplier_instructions instruction ON instruction.payment_id=payment.id AND instruction.status='confirmed' WHERE payment.id=? AND payment.company_id=?"#;
const READ_SUPPLIER_CORRECTION_ORIGINAL_PROBE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT: &str = "finance_rd_supplier_correction_created_receipt";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT: &str = r#"SELECT receipt.result_json::jsonb->>'correctionPaymentId' correction_id,receipt.result_json::jsonb->>'settlementInvoiceId' invoice_id FROM command_receipts receipt JOIN finance_payments payment ON payment.id=receipt.record_id AND payment.company_id=? AND receipt.actor_id=payment.created_by WHERE receipt.record_id=? AND receipt.operation='finance.payment.create' AND receipt.authority_json::jsonb->>'companyId'=?"#;
const READ_SUPPLIER_CORRECTION_CREATED_RECEIPT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT, bind_count: 3, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW: &str = "finance_rd_supplier_correction_payment_row";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW: &str = r#"SELECT * FROM finance_payments WHERE id=? AND company_id=? AND party_id=? AND currency=? AND kind='payment' AND bank_account=? AND amount_minor=? AND NOT EXISTS(SELECT 1 FROM finance_allocations allocation WHERE allocation.payment_id=? AND (allocation.invoice_id<>? OR allocation.company_id<>?))"#;
const READ_SUPPLIER_CORRECTION_PAYMENT_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW, bind_count: 9, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY: &str = "finance_rd_supplier_correction_receipt_replay";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY: &str = r#"SELECT result_json FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?"#;
const READ_SUPPLIER_CORRECTION_RECEIPT_REPLAY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY, bind_count: 4, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE: &str = "finance_rd_supplier_correction_bank_probe";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE: &str = r#"SELECT 1 FROM finance_bank_transactions WHERE id=? AND company_id=? AND currency=? AND amount_minor=? AND match_status IN ('unmatched','proposed')"#;
const READ_SUPPLIER_CORRECTION_BANK_PROBE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE, bind_count: 4, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE: &str = "finance_rd_supplier_correction_pending_probe";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE: &str = r#"SELECT 1 FROM command_receipts receipt JOIN finance_payments payment ON payment.id=receipt.record_id AND payment.company_id=? AND payment.status<>'voided' WHERE receipt.operation='finance.payment.create' AND receipt.authority_json::jsonb->>'companyId'=? AND receipt.result_json::jsonb->>'correctionPaymentId'=?"#;
const READ_SUPPLIER_CORRECTION_PENDING_PROBE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE, bind_count: 3, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT`.
pub const FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT: &str = "finance_rd_supplier_correction_captured_payment";
const SQL_FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT: &str = r#"SELECT payment.* FROM command_receipts receipt JOIN finance_payments payment ON payment.id=receipt.record_id WHERE receipt.command_id=? AND receipt.operation='finance.payment.create' AND receipt.actor_id=? AND receipt.authority_json::jsonb->>'companyId'=? AND receipt.result_json::jsonb->>'correctionPaymentId'=? AND receipt.result_json::jsonb->>'settlementInvoiceId'=? AND payment.company_id=? AND payment.party_id=? AND payment.currency=? AND payment.bank_account=? AND payment.kind='payment' AND payment.amount_minor=?"#;
const READ_SUPPLIER_CORRECTION_CAPTURED_PAYMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT, sql: SQL_FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT, bind_count: 10, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_AI_SOURCE_INVOICE_CHART`.
pub const FINANCE_RD_AI_SOURCE_INVOICE_CHART: &str = "finance_rd_ai_source_invoice_chart";
const SQL_FINANCE_RD_AI_SOURCE_INVOICE_CHART: &str = r#"SELECT c.id,c.name,c.base_currency FROM finance_charts c JOIN finance_accounts a ON a.chart_id=c.id AND a.company_id=c.company_id WHERE a.id=? AND c.company_id=?"#;
const READ_AI_SOURCE_INVOICE_CHART: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_SOURCE_INVOICE_CHART, sql: SQL_FINANCE_RD_AI_SOURCE_INVOICE_CHART, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS`.
pub const FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS: &str = "finance_rd_ai_source_invoice_accounts";
const SQL_FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS: &str = r#"SELECT id,code,name,category,currency,control_kind FROM finance_accounts WHERE company_id=? AND chart_id=? AND currency=? AND status='active' ORDER BY code LIMIT 200"#;
const READ_AI_SOURCE_INVOICE_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS, sql: SQL_FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS, bind_count: 3, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS`.
pub const FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS: &str = "finance_rd_ai_source_compatible_payments";
const SQL_FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS: &str = r#"SELECT p.id,p.version,p.payment_number,p.payment_date,p.currency,p.amount_minor,p.kind,p.bank_account FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id AND j.company_id=p.company_id WHERE p.company_id=? AND p.currency=? AND p.bank_account=? AND p.status IN ('released','settled') AND j.status='posted' AND CASE WHEN p.kind='receipt' THEN p.amount_minor ELSE -p.amount_minor END=? AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t WHERE t.company_id=p.company_id AND t.matched_type='payment' AND t.matched_id=p.id AND t.match_status='matched') ORDER BY p.payment_date,p.id LIMIT 100"#;
const READ_AI_SOURCE_COMPATIBLE_PAYMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS, sql: SQL_FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS, bind_count: 4, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_AI_SOURCE_PERIOD_VERSION`.
pub const FINANCE_RD_AI_SOURCE_PERIOD_VERSION: &str = "finance_rd_ai_source_period_version";
const SQL_FINANCE_RD_AI_SOURCE_PERIOD_VERSION: &str = r#"SELECT close_version FROM finance_periods WHERE company_id=? AND id=?"#;
const READ_AI_SOURCE_PERIOD_VERSION: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_SOURCE_PERIOD_VERSION, sql: SQL_FINANCE_RD_AI_SOURCE_PERIOD_VERSION, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_AI_SOURCE_REPORT_CHART`.
pub const FINANCE_RD_AI_SOURCE_REPORT_CHART: &str = "finance_rd_ai_source_report_chart";
const SQL_FINANCE_RD_AI_SOURCE_REPORT_CHART: &str = r#"SELECT id,name,base_currency,accounting_basis FROM finance_charts WHERE id=? AND company_id=?"#;
const READ_AI_SOURCE_REPORT_CHART: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_AI_SOURCE_REPORT_CHART, sql: SQL_FINANCE_RD_AI_SOURCE_REPORT_CHART, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ASSET_CARRYING_RUNS`.
pub const FINANCE_RD_ASSET_CARRYING_RUNS: &str = "finance_rd_asset_carrying_runs";
const SQL_FINANCE_RD_ASSET_CARRYING_RUNS: &str = r#"SELECT id,ordinal,status,result_json,journal_ids_json,reversal_ids_json,entry_date,reversal_entry_date FROM finance_asset_policy_runs WHERE asset_id=? AND status IN ('posted','reversed') ORDER BY ordinal,id"#;
const READ_ASSET_CARRYING_RUNS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_CARRYING_RUNS, sql: SQL_FINANCE_RD_ASSET_CARRYING_RUNS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ASSET_CARRYING_OPENING_RULE`.
pub const FINANCE_RD_ASSET_CARRYING_OPENING_RULE: &str = "finance_rd_asset_carrying_opening_rule";
const SQL_FINANCE_RD_ASSET_CARRYING_OPENING_RULE: &str = r#"SELECT * FROM finance_book_rules WHERE company_id=? AND primary_chart_id=? AND secondary_chart_id=? AND status='approved' ORDER BY effective_date,id LIMIT 1"#;
const READ_ASSET_CARRYING_OPENING_RULE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_CARRYING_OPENING_RULE, sql: SQL_FINANCE_RD_ASSET_CARRYING_OPENING_RULE, bind_count: 3, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING`.
pub const FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING: &str = "finance_rd_asset_carrying_mapped_opening";
const SQL_FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING: &str = r#"SELECT l.account_id,l.dimension_json,l.base_debit_minor-l.base_credit_minor minor,m.primary_account_id FROM finance_journal_lines l JOIN finance_book_account_mappings m ON m.rule_id=? AND m.secondary_account_id=l.account_id JOIN finance_journals j ON j.id=l.journal_id WHERE j.id=? AND j.company_id=? AND j.status='posted' AND j.source_type='book_opening' ORDER BY m.primary_account_id,l.dimension_json"#;
const READ_ASSET_CARRYING_MAPPED_OPENING: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING, sql: SQL_FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES: &str = "finance_rd_asset_carrying_journal_lines";
const SQL_FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES: &str = "SELECT j.id journal_id,j.chart_id,j.company_id,j.entry_date,j.status,j.source_type,j.source_id,j.currency,j.fx_rate_micros,l.account_id,l.ordinal,l.dimension_json,l.base_debit_minor,l.base_credit_minor FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.id = ANY(string_to_array(?::text,',')) ORDER BY j.id,l.ordinal";
const READ_ASSET_CARRYING_JOURNAL_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES, sql: SQL_FINANCE_RD_ASSET_CARRYING_JOURNAL_LINES, bind_count: 1, scope: "holding" };

pub const FINANCE_RD_ASSET_CARRYING_POSTINGS: &str = "finance_rd_asset_carrying_postings";
const SQL_FINANCE_RD_ASSET_CARRYING_POSTINGS: &str = "SELECT p.primary_journal_id,p.secondary_journal_id FROM finance_book_postings p JOIN finance_journals j ON j.id=p.secondary_journal_id WHERE p.primary_journal_id = ANY(string_to_array(?::text,',')) AND j.chart_id=? ORDER BY p.primary_journal_id";
const READ_ASSET_CARRYING_POSTINGS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_CARRYING_POSTINGS, sql: SQL_FINANCE_RD_ASSET_CARRYING_POSTINGS, bind_count: 2, scope: "holding" };

pub const FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS: &str = "finance_rd_asset_carrying_adjustments";
const SQL_FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS: &str = "SELECT id,status,journal_id,reversal_journal_id FROM finance_book_adjustments WHERE company_id=? AND chart_id=? AND primary_journal_id = ANY(string_to_array(?::text,',')) AND status IN ('posted','reversed') ORDER BY id";
const READ_ASSET_CARRYING_ADJUSTMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS, sql: SQL_FINANCE_RD_ASSET_CARRYING_ADJUSTMENTS, bind_count: 3, scope: "holding" };

/// Native successor of the r11 fixed read `FINANCE_RD_INVOICE_WORK_ROWS`.
pub const FINANCE_RD_INVOICE_WORK_ROWS: &str = "finance_rd_invoice_work_rows";
const SQL_FINANCE_RD_INVOICE_WORK_ROWS: &str = r#"SELECT i.* FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.company_id=? AND NOT erpx_finance_field_invoice_owned(i.id,i.company_id) ORDER BY i.updated_at DESC"#;
const READ_INVOICE_WORK_ROWS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_WORK_ROWS, sql: SQL_FINANCE_RD_INVOICE_WORK_ROWS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_INVOICE_PAYMENT_POINT`.
pub const FINANCE_RD_INVOICE_PAYMENT_POINT: &str = "finance_rd_invoice_payment_point";
const SQL_FINANCE_RD_INVOICE_PAYMENT_POINT: &str = r#"SELECT p.*,f.code AS party_code,f.name AS party_name,
      (SELECT r.result_json::jsonb->>'settlementInvoiceId' FROM command_receipts r
        WHERE r.record_id=p.id AND r.operation='finance.payment.create' AND r.authority_json::jsonb->>'companyId'=p.company_id LIMIT 1) settlement_invoice_id
    FROM finance_payments p LEFT JOIN finance_parties f ON f.id=p.party_id
    WHERE p.id=? AND p.company_id=?"#;
const READ_INVOICE_PAYMENT_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_PAYMENT_POINT, sql: SQL_FINANCE_RD_INVOICE_PAYMENT_POINT, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_INVOICE_RELEASED_PAYMENTS`.
pub const FINANCE_RD_INVOICE_RELEASED_PAYMENTS: &str = "finance_rd_invoice_released_payments";
const SQL_FINANCE_RD_INVOICE_RELEASED_PAYMENTS: &str = r#"SELECT p.* FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id WHERE p.company_id=? AND p.status IN ('released','settled') AND j.status='posted' AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t WHERE t.company_id=p.company_id AND t.matched_type='payment' AND t.matched_id=p.id AND t.match_status='matched') ORDER BY p.payment_date DESC"#;
const READ_INVOICE_RELEASED_PAYMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_RELEASED_PAYMENTS, sql: SQL_FINANCE_RD_INVOICE_RELEASED_PAYMENTS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_HOSPITALITY_TAX_DOCUMENT`.
pub const FINANCE_RD_HOSPITALITY_TAX_DOCUMENT: &str = "finance_rd_hospitality_tax_document";
const SQL_FINANCE_RD_HOSPITALITY_TAX_DOCUMENT: &str = r#"SELECT * FROM hospitality_tax_documents WHERE id=? AND invoice_id=?"#;
const READ_HOSPITALITY_TAX_DOCUMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_HOSPITALITY_TAX_DOCUMENT, sql: SQL_FINANCE_RD_HOSPITALITY_TAX_DOCUMENT, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS`.
pub const FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS: &str = "finance_rd_hospitality_tax_documents";
const SQL_FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS: &str = r#"SELECT * FROM hospitality_tax_documents WHERE company_id=? AND invoice_id=? ORDER BY created_at DESC,id DESC"#;
const READ_HOSPITALITY_TAX_DOCUMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS, sql: SQL_FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_INVOICE_LINE_PARTY`.
pub const FINANCE_RD_INVOICE_LINE_PARTY: &str = "finance_rd_invoice_line_party";
const SQL_FINANCE_RD_INVOICE_LINE_PARTY: &str = r#"SELECT id,code,name,kind,currency,tax_registration,version,status FROM finance_parties WHERE id=? AND company_id=? AND status='active'"#;
const READ_INVOICE_LINE_PARTY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_LINE_PARTY, sql: SQL_FINANCE_RD_INVOICE_LINE_PARTY, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_INVOICE_LINE_BILLING_CONTENT`.
pub const FINANCE_RD_INVOICE_LINE_BILLING_CONTENT: &str = "finance_rd_invoice_line_billing_content";
const SQL_FINANCE_RD_INVOICE_LINE_BILLING_CONTENT: &str = r#"SELECT COALESCE(b.contract_content_json,c.content_json) content_json FROM finance_business_billing_runs b JOIN finance_business_contracts c ON c.id=b.contract_id WHERE b.invoice_id=? AND b.company_id=?"#;
const READ_INVOICE_LINE_BILLING_CONTENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_LINE_BILLING_CONTENT, sql: SQL_FINANCE_RD_INVOICE_LINE_BILLING_CONTENT, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_COMPANY_TOOL_ENABLED`.
pub const FINANCE_RD_COMPANY_TOOL_ENABLED: &str = "finance_rd_company_tool_enabled";
const SQL_FINANCE_RD_COMPANY_TOOL_ENABLED: &str = r#"SELECT 1 FROM finance_company_tools WHERE company_id=? AND tool=? AND enabled=1"#;
const READ_COMPANY_TOOL_ENABLED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMPANY_TOOL_ENABLED, sql: SQL_FINANCE_RD_COMPANY_TOOL_ENABLED, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ASSET_JOURNAL_IDS`.
pub const FINANCE_RD_ASSET_JOURNAL_IDS: &str = "finance_rd_asset_journal_ids";
const SQL_FINANCE_RD_ASSET_JOURNAL_IDS: &str = r#"SELECT activation_journal_id id FROM finance_assets WHERE id=? AND company_id=? AND activation_journal_id IS NOT NULL UNION SELECT journal_id id FROM finance_asset_disposals WHERE asset_id=? AND company_id=? AND journal_id IS NOT NULL UNION SELECT journal_id id FROM finance_asset_depreciations WHERE asset_id=? AND company_id=? UNION SELECT run_journal.value->>'id' id FROM finance_asset_policy_runs p CROSS JOIN LATERAL jsonb_array_elements(p.journal_ids_json::jsonb) AS run_journal(value) WHERE p.asset_id=? AND p.company_id=? UNION SELECT jsonb_array_elements_text(p.reversal_ids_json::jsonb) id FROM finance_asset_policy_runs p WHERE p.asset_id=? AND p.company_id=? ORDER BY id"#;
const READ_ASSET_JOURNAL_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_JOURNAL_IDS, sql: SQL_FINANCE_RD_ASSET_JOURNAL_IDS, bind_count: 10, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ASSET_FINANCIAL_INVALID`.
pub const FINANCE_RD_ASSET_FINANCIAL_INVALID: &str = "finance_rd_asset_financial_invalid";
const SQL_FINANCE_RD_ASSET_FINANCIAL_INVALID: &str = r#"SELECT EXISTS(SELECT 1 FROM finance_assets a LEFT JOIN finance_accounts c ON c.id=a.account_id AND c.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND c.id IS NULL) OR EXISTS(SELECT 1 FROM finance_asset_disposals d JOIN finance_assets a ON a.id=d.asset_id WHERE a.id=? AND a.company_id=? AND d.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_events e JOIN finance_assets a ON a.id=e.asset_id WHERE a.id=? AND a.company_id=? AND e.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_depreciations d JOIN finance_assets a ON a.id=d.asset_id WHERE a.id=? AND a.company_id=? AND d.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_policy_editions p JOIN finance_assets a ON a.id=p.asset_id WHERE a.id=? AND a.company_id=? AND p.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_policy_runs r JOIN finance_assets a ON a.id=r.asset_id JOIN finance_asset_policy_editions p ON p.id=r.policy_id WHERE a.id=? AND a.company_id=? AND (r.company_id<>a.company_id OR p.company_id<>a.company_id OR p.asset_id<>a.id)) invalid"#;
const READ_ASSET_FINANCIAL_INVALID: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_FINANCIAL_INVALID, sql: SQL_FINANCE_RD_ASSET_FINANCIAL_INVALID, bind_count: 12, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_COMMERCE_EDITED_PARTY_KIND`.
pub const FINANCE_RD_COMMERCE_EDITED_PARTY_KIND: &str = "finance_rd_commerce_edited_party_kind";
const SQL_FINANCE_RD_COMMERCE_EDITED_PARTY_KIND: &str = r#"SELECT kind FROM finance_parties WHERE id=? AND company_id=? AND person_id IS NULL"#;
const READ_COMMERCE_EDITED_PARTY_KIND: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_EDITED_PARTY_KIND, sql: SQL_FINANCE_RD_COMMERCE_EDITED_PARTY_KIND, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_COMMERCE_POSTING_CHARTS`.
pub const FINANCE_RD_COMMERCE_POSTING_CHARTS: &str = "finance_rd_commerce_posting_charts";
const SQL_FINANCE_RD_COMMERCE_POSTING_CHARTS: &str = r#"SELECT c.id,c.name,c.base_currency,c.status,c.version,to_jsonb(c)::text source FROM finance_charts c WHERE c.company_id=? ORDER BY c.id"#;
const READ_COMMERCE_POSTING_CHARTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_POSTING_CHARTS, sql: SQL_FINANCE_RD_COMMERCE_POSTING_CHARTS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_COMMERCE_POSTING_ACCOUNTS`.
pub const FINANCE_RD_COMMERCE_POSTING_ACCOUNTS: &str = "finance_rd_commerce_posting_accounts";
const SQL_FINANCE_RD_COMMERCE_POSTING_ACCOUNTS: &str = r#"SELECT a.id,a.chart_id,a.code,a.name,a.category,a.currency,a.control_kind,a.status,a.version,to_jsonb(a)::text source FROM finance_accounts a WHERE a.company_id=? ORDER BY a.id"#;
const READ_COMMERCE_POSTING_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_POSTING_ACCOUNTS, sql: SQL_FINANCE_RD_COMMERCE_POSTING_ACCOUNTS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_STARTER_CHART_EXISTS`.
pub const FINANCE_RD_STARTER_CHART_EXISTS: &str = "finance_rd_starter_chart_exists";
const SQL_FINANCE_RD_STARTER_CHART_EXISTS: &str = r#"SELECT 1 FROM finance_charts WHERE company_id=?"#;
const READ_STARTER_CHART_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_STARTER_CHART_EXISTS, sql: SQL_FINANCE_RD_STARTER_CHART_EXISTS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT`.
pub const FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT: &str = "finance_rd_pms_import_receivable_count";
const SQL_FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT: &str = r#"SELECT count(*) count FROM finance_invoices WHERE company_id=? AND journal_id=? AND kind='receivable' AND outstanding_minor>0"#;
const READ_PMS_IMPORT_RECEIVABLE_COUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT, sql: SQL_FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE`.
pub const FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE: &str = "finance_rd_pms_import_account_balance";
const SQL_FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE: &str = r#"SELECT COALESCE(sum(debit_minor-credit_minor),0) value FROM finance_journal_lines WHERE journal_id=? AND account_id=?"#;
const READ_PMS_IMPORT_ACCOUNT_BALANCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE, sql: SQL_FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_BETA_AI_USAGE_COUNT`.
pub const FINANCE_RD_BETA_AI_USAGE_COUNT: &str = "finance_rd_beta_ai_usage_count";
const SQL_FINANCE_RD_BETA_AI_USAGE_COUNT: &str = r#"SELECT count(*)::int count FROM finance_ai_usage WHERE company_id=? AND month=?"#;
const READ_BETA_AI_USAGE_COUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BETA_AI_USAGE_COUNT, sql: SQL_FINANCE_RD_BETA_AI_USAGE_COUNT, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS`.
pub const FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS: &str = "finance_rd_customer_receipt_allocations";
const SQL_FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS: &str = r#"SELECT i.id invoice_id,i.invoice_number,a.amount_minor FROM finance_allocations a JOIN finance_invoices i ON i.id=a.invoice_id WHERE a.payment_id=? AND a.company_id=? ORDER BY a.created_at,a.id"#;
const READ_CUSTOMER_RECEIPT_ALLOCATIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS, sql: SQL_FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_APPROVED_SALES_DEFAULTS`.
pub const FINANCE_RD_APPROVED_SALES_DEFAULTS: &str = "finance_rd_approved_sales_defaults";
const SQL_FINANCE_RD_APPROVED_SALES_DEFAULTS: &str = r#"SELECT d.id,d.version,d.status,d.chart_id,d.currency,d.receivable_account_id,d.revenue_account_id,d.tax_account_id,to_jsonb(d)::text source FROM finance_sales_defaults d WHERE d.company_id=? ORDER BY d.id"#;
const READ_APPROVED_SALES_DEFAULTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_APPROVED_SALES_DEFAULTS, sql: SQL_FINANCE_RD_APPROVED_SALES_DEFAULTS, bind_count: 1, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE`.
pub const FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE: &str = "finance_rd_crm_attachment_customer_image";
const SQL_FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE: &str = r#"SELECT to_jsonb(customer)::text image FROM finance_parties customer WHERE customer.id=? AND customer.company_id=? AND customer.kind='customer'"#;
const READ_CRM_ATTACHMENT_CUSTOMER_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE, sql: SQL_FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE, bind_count: 2, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT`.
pub const FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT: &str = "finance_rd_asset_unit_command_receipt";
const SQL_FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT: &str = r#"SELECT to_jsonb(r)::text image FROM command_receipts r WHERE r.command_id=? AND r.operation=? AND r.actor_id=? AND r.authority_json::jsonb->>'companyId'=?"#;
const READ_ASSET_UNIT_COMMAND_RECEIPT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT, sql: SQL_FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT, bind_count: 4, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT`.
pub const FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT: &str = "finance_rd_expense_native_snapshot";
const SQL_FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT: &str = r#"SELECT 1 FROM money_transaction_snapshots WHERE company_id=? AND source_type=? AND source_id=? AND amount_kind=?"#;
const READ_EXPENSE_NATIVE_SNAPSHOT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT, sql: SQL_FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT, bind_count: 4, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_ACCRUAL_ACCOUNT_PAIR`.
pub const FINANCE_RD_ACCRUAL_ACCOUNT_PAIR: &str = "finance_rd_accrual_account_pair";
const SQL_FINANCE_RD_ACCRUAL_ACCOUNT_PAIR: &str = r#"SELECT a.id,a.chart_id,a.currency,a.status,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id IN (?,?) AND a.company_id=? AND a.status='active'"#;
const READ_ACCRUAL_ACCOUNT_PAIR: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCRUAL_ACCOUNT_PAIR, sql: SQL_FINANCE_RD_ACCRUAL_ACCOUNT_PAIR, bind_count: 3, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP`.
pub const FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP: &str = "finance_rd_group_ownership_source_overlap";
const SQL_FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP: &str = r#"SELECT 1 FROM finance_ownership_interests WHERE holding_id=? AND investor_entity_id=? AND investee_entity_id=? AND status='approved' AND id<>? AND effective_from<=? AND (effective_to IS NULL OR effective_to>=?)"#;
const READ_GROUP_OWNERSHIP_SOURCE_OVERLAP: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP, sql: SQL_FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP, bind_count: 6, scope: "holding" };
/// Native successor of the r11 fixed read `FINANCE_RD_DUE_DRAFT_ROW`.
pub const FINANCE_RD_DUE_DRAFT_ROW: &str = "finance_rd_due_draft_row";
const SQL_FINANCE_RD_DUE_DRAFT_ROW: &str = r#"SELECT * FROM finance_due_drafts WHERE id=? AND company_id=?"#;
const READ_DUE_DRAFT_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DUE_DRAFT_ROW, sql: SQL_FINANCE_RD_DUE_DRAFT_ROW, bind_count: 2, scope: "holding" };


/// Native successor of the r12 fixed read `FINANCE_RD_ASSET_OPTIONS_ACCOUNTS`.
pub const FINANCE_RD_ASSET_OPTIONS_ACCOUNTS: &str = "finance_rd_asset_options_accounts";
const SQL_FINANCE_RD_ASSET_OPTIONS_ACCOUNTS: &str = r#"SELECT a.id,a.chart_id,a.code,a.name,a.category,a.status,a.currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved') ORDER BY a.code,a.id"#;
const READ_ASSET_OPTIONS_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_OPTIONS_ACCOUNTS, sql: SQL_FINANCE_RD_ASSET_OPTIONS_ACCOUNTS, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS`.
pub const FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS: &str = "finance_rd_asset_disposal_accounts";
const SQL_FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS: &str = r#"SELECT id,category FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND id IN (?,?,?)"#;
const READ_ASSET_DISPOSAL_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS, sql: SQL_FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS, bind_count: 5, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS`.
pub const FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS: &str = "finance_rd_withholding_workspace_assessments";
const SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS: &str = r#"SELECT a.*,p.payment_number,p.status payment_status FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id WHERE a.company_id=? ORDER BY a.created_at DESC LIMIT 100"#;
const READ_WITHHOLDING_WORKSPACE_ASSESSMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS, sql: SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT`.
pub const FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT: &str = "finance_rd_withholding_workspace_assessments_payment";
const SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT: &str = r#"SELECT a.*,p.payment_number,p.status payment_status FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id WHERE a.company_id=? AND a.payment_id=? ORDER BY a.created_at DESC LIMIT 100"#;
const READ_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT, sql: SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS`.
pub const FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS: &str = "finance_rd_withholding_workspace_documents";
const SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS: &str = r#"SELECT id,document_number,document_kind,payment_id,invoice_id,issue_date,edition,previous_document_id,export_sha256 FROM finance_issued_thai_documents WHERE company_id=? ORDER BY created_at DESC LIMIT 100"#;
const READ_WITHHOLDING_WORKSPACE_DOCUMENTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS, sql: SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT`.
pub const FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT: &str = "finance_rd_withholding_workspace_documents_payment";
const SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT: &str = r#"SELECT id,document_number,document_kind,payment_id,invoice_id,issue_date,edition,previous_document_id,export_sha256 FROM finance_issued_thai_documents WHERE company_id=? AND payment_id=? ORDER BY created_at DESC LIMIT 100"#;
const READ_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT, sql: SQL_FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN`.
pub const FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN: &str = "finance_rd_tax_register_source_commerce_return";
const SQL_FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN: &str = r#"SELECT r.id,r.version,i.kind,r.number document_number,r.return_date document_date,i.currency,r.subtotal_minor,r.tax_minor,i.tax_account_id,r.credit_journal_id journal_id,
      i.party_id,p.name party_name,p.tax_registration,p.version party_version,j.chart_id,j.entry_date accounting_date,j.status journal_status,j.currency journal_currency,c.base_currency,
      e.id financial_event_id,e.evidence_json financial_evidence,r.invoice_id
      FROM (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_parties p ON p.id=i.party_id
      JOIN finance_journals j ON j.id=r.credit_journal_id JOIN finance_charts c ON c.id=j.chart_id JOIN finance_financial_events e ON e.journal_id=j.id
      WHERE r.id=? AND r.company_id=? AND r.status='posted'"#;
const READ_TAX_REGISTER_SOURCE_COMMERCE_RETURN: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN, sql: SQL_FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION`.
pub const FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION: &str = "finance_rd_refund_obligation_point_obligation";
const SQL_FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION: &str = r#"SELECT o.*,COALESCE(r.requested_by,c.prepared_by) return_requested_by,COALESCE(r.return_date,c.entry_date) return_date,r.order_id,COALESCE(r.number,c.number) return_number,p.name party_name FROM finance_refund_obligations o LEFT JOIN (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r ON r.id=o.return_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id JOIN finance_parties p ON p.id=o.party_id WHERE o.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?)"#;
const READ_REFUND_OBLIGATION_POINT_OBLIGATION: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION, sql: SQL_FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION, bind_count: 6, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER`.
pub const FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER: &str = "finance_rd_refund_bank_duplicate_marker";
const SQL_FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER: &str = r#"SELECT 1 FROM command_receipts WHERE operation='finance.bank.import' AND authority_json::jsonb->>'companyId'=? AND result_json::jsonb->'__refundInstructionBankEvidence'->>'instructionId'=?"#;
const READ_REFUND_BANK_DUPLICATE_MARKER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER, sql: SQL_FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PLAN_ACTUAL`.
pub const FINANCE_RD_PLAN_ACTUAL: &str = "finance_rd_plan_actual";
const SQL_FINANCE_RD_PLAN_ACTUAL: &str = r#"SELECT COALESCE(SUM(jl.base_debit_minor-jl.base_credit_minor),0) value FROM finance_journal_lines jl JOIN finance_journals j ON j.id=jl.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND NOT (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) AND jl.account_id=? AND left(j.entry_date,7)=? AND jl.dimension_json::jsonb @> ?::jsonb"#;
const READ_PLAN_ACTUAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PLAN_ACTUAL, sql: SQL_FINANCE_RD_PLAN_ACTUAL, bind_count: 5, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PLAN_LEDGER`.
pub const FINANCE_RD_PLAN_LEDGER: &str = "finance_rd_plan_ledger";
const SQL_FINANCE_RD_PLAN_LEDGER: &str = r#"SELECT l.id,j.id AS "journalId",l.account_id AS "accountId",j.entry_date AS "entryDate",l.base_debit_minor AS debit,l.base_credit_minor AS credit,l.dimension_json AS dimensions,j.source_type AS "sourceType",CASE WHEN (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) THEN 1 ELSE 0 END AS "isFiscalClose",j.source_id AS "sourceId" FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? ORDER BY j.entry_date,j.id,l.ordinal"#;
const READ_PLAN_LEDGER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PLAN_LEDGER, sql: SQL_FINANCE_RD_PLAN_LEDGER, bind_count: 3, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PLAN_BUDGET_SOURCE`.
pub const FINANCE_RD_PLAN_BUDGET_SOURCE: &str = "finance_rd_plan_budget_source";
const SQL_FINANCE_RD_PLAN_BUDGET_SOURCE: &str = r#"SELECT jl.*,j.id journal_id,j.journal_number,j.entry_date,j.currency,j.status FROM finance_journal_lines jl JOIN finance_journals j ON j.id=jl.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND NOT (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) AND jl.account_id=? AND left(j.entry_date,7)=? AND jl.dimension_json::jsonb @> ?::jsonb ORDER BY j.entry_date,j.id,jl.ordinal LIMIT 31 OFFSET ?"#;
const READ_PLAN_BUDGET_SOURCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PLAN_BUDGET_SOURCE, sql: SQL_FINANCE_RD_PLAN_BUDGET_SOURCE, bind_count: 6, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PAYROLL_REMITTANCE_CREDITS`.
pub const FINANCE_RD_PAYROLL_REMITTANCE_CREDITS: &str = "finance_rd_payroll_remittance_credits";
const SQL_FINANCE_RD_PAYROLL_REMITTANCE_CREDITS: &str = r#"SELECT account_id,SUM(credit_minor-debit_minor) AS amount_minor
    FROM finance_journal_lines WHERE journal_id=? AND description=?
    GROUP BY account_id"#;
const READ_PAYROLL_REMITTANCE_CREDITS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_REMITTANCE_CREDITS, sql: SQL_FINANCE_RD_PAYROLL_REMITTANCE_CREDITS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION`.
pub const FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION: &str = "finance_rd_payroll_remittance_bank_transaction";
const SQL_FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION: &str = r#"SELECT t.id,t.version,t.transaction_date,t.external_id,t.amount_minor,t.currency,t.match_status,
      s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id
    WHERE t.id=? AND t.company_id=?"#;
const READ_PAYROLL_REMITTANCE_BANK_TRANSACTION: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION, sql: SQL_FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT`.
pub const FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT: &str = "finance_rd_payroll_remittance_bank_account";
const SQL_FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT: &str = r#"SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=?
    AND category='asset' AND currency=? AND status='active'"#;
const READ_PAYROLL_REMITTANCE_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT, sql: SQL_FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT, bind_count: 4, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE`.
pub const FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE: &str = "finance_rd_payroll_other_journal_image";
const SQL_FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE: &str = r#"SELECT to_jsonb(j)::text image FROM finance_journals j WHERE j.id=? AND j.company_id=? AND j.status='posted' AND j.source_type='payroll' AND j.source_id=? AND j.currency=?"#;
const READ_PAYROLL_OTHER_JOURNAL_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE, sql: SQL_FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE, bind_count: 4, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE`.
pub const FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE: &str = "finance_rd_payroll_other_bank_evidence";
const SQL_FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE: &str = r#"SELECT c.command_id,c.actor_id,c.request_hash,c.result_json,c.authority_json,to_jsonb(s)::text statement,to_jsonb(t)::text movement,(SELECT jsonb_agg(to_jsonb(ignored) ORDER BY ignored.command_id)::text FROM command_receipts ignored WHERE ignored.operation='payroll.liability.bank-evidence.ignore' AND ignored.record_id=t.id AND ignored.authority_json::jsonb->>'companyId'=s.company_id) ignored_receipts FROM command_receipts c JOIN finance_bank_statements s ON s.id=c.record_id AND s.company_id=? JOIN finance_bank_transactions t ON t.statement_id=s.id AND t.company_id=s.company_id WHERE c.operation='finance.bank.import' AND c.authority_json::jsonb->>'companyId'=s.company_id AND c.result_json::jsonb->'__payrollOtherLiabilityBankEvidence'->>'runId'=? ORDER BY c.command_id,t.id"#;
const READ_PAYROLL_OTHER_BANK_EVIDENCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE, sql: SQL_FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL`.
pub const FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL: &str = "finance_rd_commerce_return_invoice_control";
const SQL_FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL: &str = r#"SELECT i.id,i.company_id,i.kind,i.currency,i.total_minor,i.fx_rate_micros,i.debit_account_id,i.credit_account_id,
  j.id journal_id,j.chart_id,j.status,c.base_currency,
  (SELECT SUM(CASE WHEN i.kind='receivable' THEN l.base_debit_minor-l.base_credit_minor ELSE l.base_credit_minor-l.base_debit_minor END)
   FROM finance_journal_lines l WHERE l.journal_id=j.id AND l.account_id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END) control_base
  FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id JOIN finance_charts c ON c.id=j.chart_id
  WHERE i.id=? AND i.company_id=?"#;
const READ_COMMERCE_RETURN_INVOICE_CONTROL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL, sql: SQL_FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL`.
pub const FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL: &str = "finance_rd_commerce_return_transaction_total";
const SQL_FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL: &str = r#"SELECT COALESCE(SUM(r.total_minor),0) transaction_total,
  COALESCE(SUM((SELECT SUM(CASE WHEN ? THEN l.base_credit_minor-l.base_debit_minor ELSE l.base_debit_minor-l.base_credit_minor END)
   FROM finance_journal_lines l WHERE l.journal_id=r.credit_journal_id AND l.account_id=?)),0) base_total
  FROM (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r WHERE r.invoice_id=? AND r.id<>? AND r.status IN ('approved','posted')"#;
const READ_COMMERCE_RETURN_TRANSACTION_TOTAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL, sql: SQL_FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL, bind_count: 4, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES`.
pub const FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES: &str = "finance_rd_commerce_return_journal_lines";
const SQL_FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES: &str = r#"SELECT account_id,SUM(debit_minor-credit_minor) transaction_amount,
   SUM(base_debit_minor-base_credit_minor) base_amount FROM finance_journal_lines WHERE journal_id=? GROUP BY account_id"#;
const READ_COMMERCE_RETURN_JOURNAL_LINES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES, sql: SQL_FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS`.
pub const FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS: &str = "finance_rd_landed_cost_credit_accounts";
const SQL_FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS: &str = r#"SELECT id,code,name,category FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND category IN ('expense','liability') ORDER BY category,code"#;
const READ_LANDED_COST_CREDIT_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS, sql: SQL_FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT`.
pub const FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT: &str = "finance_rd_landed_cost_credit_account";
const SQL_FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT: &str = r#"SELECT * FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND status='active' AND category IN ('expense','liability')"#;
const READ_LANDED_COST_CREDIT_ACCOUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT, sql: SQL_FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT, bind_count: 3, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL`.
pub const FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL: &str = "finance_rd_owned_reversal_source_journal";
const SQL_FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL: &str = r#"SELECT version,entry_date FROM finance_journals WHERE id=? AND company_id=? AND source_type=? AND source_id=? AND status='posted'"#;
const READ_OWNED_REVERSAL_SOURCE_JOURNAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL, sql: SQL_FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL, bind_count: 4, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL`.
pub const FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL: &str = "finance_rd_landed_cost_receipt_journal";
const SQL_FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL: &str = r#"SELECT id,chart_id,currency,status FROM finance_journals WHERE id=? AND company_id=? AND source_type='goods_receipt' AND source_id=?"#;
const READ_LANDED_COST_RECEIPT_JOURNAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL, sql: SQL_FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL, bind_count: 3, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_TRANSIT_OPEN_PERIODS`.
pub const FINANCE_RD_TRANSIT_OPEN_PERIODS: &str = "finance_rd_transit_open_periods";
const SQL_FINANCE_RD_TRANSIT_OPEN_PERIODS: &str = r#"SELECT id,name FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date"#;
const READ_TRANSIT_OPEN_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TRANSIT_OPEN_PERIODS, sql: SQL_FINANCE_RD_TRANSIT_OPEN_PERIODS, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_TRANSIT_LOSS_ACCOUNTS`.
pub const FINANCE_RD_TRANSIT_LOSS_ACCOUNTS: &str = "finance_rd_transit_loss_accounts";
const SQL_FINANCE_RD_TRANSIT_LOSS_ACCOUNTS: &str = r#"SELECT id,code,name FROM finance_accounts WHERE company_id=? AND chart_id=? AND category='expense' AND status='active' ORDER BY code"#;
const READ_TRANSIT_LOSS_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TRANSIT_LOSS_ACCOUNTS, sql: SQL_FINANCE_RD_TRANSIT_LOSS_ACCOUNTS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_SALES_EDITOR_CUSTOMERS`.
pub const FINANCE_RD_SALES_EDITOR_CUSTOMERS: &str = "finance_rd_sales_editor_customers";
const SQL_FINANCE_RD_SALES_EDITOR_CUSTOMERS: &str = r#"SELECT id,name,kind,status,currency FROM finance_parties WHERE company_id=? AND kind='customer' AND person_id IS NULL AND status='active' AND currency=? ORDER BY name"#;
const READ_SALES_EDITOR_CUSTOMERS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_EDITOR_CUSTOMERS, sql: SQL_FINANCE_RD_SALES_EDITOR_CUSTOMERS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_SALES_POSTING_DEFAULTS`.
pub const FINANCE_RD_SALES_POSTING_DEFAULTS: &str = "finance_rd_sales_posting_defaults";
const SQL_FINANCE_RD_SALES_POSTING_DEFAULTS: &str = r#"SELECT d.*,to_jsonb(d)::text source FROM finance_sales_defaults d WHERE d.company_id=? ORDER BY d.id"#;
const READ_SALES_POSTING_DEFAULTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_POSTING_DEFAULTS, sql: SQL_FINANCE_RD_SALES_POSTING_DEFAULTS, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_SALES_POSTING_PARTIES`.
pub const FINANCE_RD_SALES_POSTING_PARTIES: &str = "finance_rd_sales_posting_parties";
const SQL_FINANCE_RD_SALES_POSTING_PARTIES: &str = r#"SELECT id,name,kind,status FROM finance_parties WHERE company_id=? AND kind='customer' AND person_id IS NULL ORDER BY name,id"#;
const READ_SALES_POSTING_PARTIES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_POSTING_PARTIES, sql: SQL_FINANCE_RD_SALES_POSTING_PARTIES, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS`.
pub const FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS: &str = "finance_rd_sales_line_invoice_accounts";
const SQL_FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS: &str = r#"SELECT currency,credit_account_id,tax_account_id FROM finance_invoices WHERE id=? AND company_id=? AND kind='receivable' AND source_type='commerce_fulfillment'"#;
const READ_SALES_LINE_INVOICE_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS, sql: SQL_FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_PMS_ROLLOUT_FINANCE_READY`.
pub const FINANCE_RD_PMS_ROLLOUT_FINANCE_READY: &str = "finance_rd_pms_rollout_finance_ready";
const SQL_FINANCE_RD_PMS_ROLLOUT_FINANCE_READY: &str = r#"SELECT 1 FROM finance_charts c WHERE c.company_id=? AND c.base_currency='THB'
      AND EXISTS(SELECT 1 FROM finance_periods p WHERE p.company_id=c.company_id AND p.state='open') LIMIT 1"#;
const READ_PMS_ROLLOUT_FINANCE_READY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PMS_ROLLOUT_FINANCE_READY, sql: SQL_FINANCE_RD_PMS_ROLLOUT_FINANCE_READY, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER`.
pub const FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER: &str = "finance_rd_invoice_payment_native_marker";
const SQL_FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER: &str = r#"SELECT EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND source_type='field_service') native"#;
const READ_INVOICE_PAYMENT_NATIVE_MARKER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER, sql: SQL_FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA`.
pub const FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA: &str = "finance_rd_service_no_charge_schema";
const SQL_FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA: &str = r#"SELECT to_regclass('public.finance_service_no_charge_completed') IS NOT NULL present"#;
const READ_SERVICE_NO_CHARGE_SCHEMA: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA, sql: SQL_FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA, bind_count: 0, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS`.
pub const FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS: &str = "finance_rd_supplier_payment_batch_invoice_ids";
const SQL_FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS: &str = r#"SELECT DISTINCT invoice_id FROM finance_supplier_instructions WHERE batch_id=? ORDER BY invoice_id"#;
const READ_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS, sql: SQL_FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS, bind_count: 1, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS`.
pub const FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS: &str = "finance_rd_expansion_work_close_periods";
const SQL_FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS: &str = r#"SELECT id,name,start_date,end_date FROM finance_periods WHERE company_id=? AND state IN ('open','closing') AND end_date<=? ORDER BY start_date,id LIMIT 6"#;
const READ_EXPANSION_WORK_CLOSE_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS, sql: SQL_FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_GROUP_EDITION_CONTENT`.
pub const FINANCE_RD_GROUP_EDITION_CONTENT: &str = "finance_rd_group_edition_content";
const SQL_FINANCE_RD_GROUP_EDITION_CONTENT: &str = r#"SELECT content_json FROM finance_group_report_editions WHERE id=? AND holding_id=? AND company_id=?"#;
const READ_GROUP_EDITION_CONTENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_GROUP_EDITION_CONTENT, sql: SQL_FINANCE_RD_GROUP_EDITION_CONTENT, bind_count: 3, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_POS_STARTUP_CHART`.
pub const FINANCE_RD_POS_STARTUP_CHART: &str = "finance_rd_pos_startup_chart";
const SQL_FINANCE_RD_POS_STARTUP_CHART: &str = r#"SELECT id,base_currency,status,to_jsonb(c)::text source FROM finance_charts c WHERE id=? AND company_id=?"#;
const READ_POS_STARTUP_CHART: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_POS_STARTUP_CHART, sql: SQL_FINANCE_RD_POS_STARTUP_CHART, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_POS_STARTUP_ACCOUNTS`.
pub const FINANCE_RD_POS_STARTUP_ACCOUNTS: &str = "finance_rd_pos_startup_accounts";
const SQL_FINANCE_RD_POS_STARTUP_ACCOUNTS: &str = r#"SELECT id,code,name,category,currency,control_kind,status,to_jsonb(a)::text source FROM finance_accounts a WHERE company_id=? AND chart_id=? ORDER BY id"#;
const READ_POS_STARTUP_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_POS_STARTUP_ACCOUNTS, sql: SQL_FINANCE_RD_POS_STARTUP_ACCOUNTS, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT`.
pub const FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT: &str = "finance_rd_record_presentation_journal_point";
const SQL_FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT: &str = r#"SELECT id,journal_number number,entry_date::text date,status,version FROM finance_journals WHERE id=? AND company_id=?"#;
const READ_RECORD_PRESENTATION_JOURNAL_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT, sql: SQL_FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT, bind_count: 2, scope: "holding" };
/// Native successor of the r12 fixed read `FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL`.
pub const FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL: &str = "finance_rd_document_service_parts_journal";
const SQL_FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL: &str = r#"SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=d.company_id WHERE b.secondary_journal_id=d.id) root JOIN (SELECT service.company_id,journal.id
 FROM operational_inventory_consumptions consumption
 JOIN field_service_orders service ON service.id=consumption.source_id AND service.company_id=consumption.company_id AND service.branch_id=consumption.branch_id AND service.department_id IS NOT DISTINCT FROM consumption.department_id AND service.version>=consumption.source_version
 JOIN field_service_order_events event ON event.order_id=service.id AND event.version=consumption.source_version AND event.action='issue-part' AND event.details_json->>'consumptionId'=consumption.id AND event.details_json->>'journalId'=consumption.journal_id
 JOIN field_service_part_reservations reservation ON reservation.id=event.details_json->>'reservationId' AND reservation.order_id=service.id AND reservation.warehouse_id=consumption.warehouse_id AND reservation.product_id=consumption.product_id
 JOIN command_receipts receipt ON consumption.id='operational-part-'||receipt.command_id AND event.id='service-order-event-'||receipt.command_id AND receipt.operation='field.order.issue-part' AND receipt.record_id=service.id AND receipt.actor_id=event.actor_id AND receipt.actor_id=consumption.created_by AND receipt.authority_json::jsonb->>'companyId'=service.company_id
 JOIN finance_journals journal ON journal.id=consumption.journal_id AND journal.company_id=service.company_id AND journal.source_type='field_service_parts' AND journal.source_id=consumption.id AND journal.currency=consumption.currency
 JOIN money_transaction_snapshots money ON money.company_id=service.company_id AND money.source_type='operational_inventory_consumption' AND money.source_id=consumption.id AND money.amount_kind='stock_cost' AND money.currency=consumption.currency AND money.amount_units=consumption.value_minor
 WHERE consumption.source_kind='field_service' AND consumption.quantity_milli>0 AND consumption.value_minor>0
 AND event.details_json->>'quantityMilli'=consumption.quantity_milli::text AND event.details_json->>'costMinor'=consumption.value_minor::text
 AND (SELECT sum(debit_minor) FROM finance_journal_lines WHERE journal_id=journal.id)=consumption.value_minor
 AND (SELECT sum(credit_minor) FROM finance_journal_lines WHERE journal_id=journal.id)=consumption.value_minor) owner_source ON owner_source.id=root.id AND owner_source.company_id=root.company_id)"#;
const READ_DOCUMENT_SERVICE_PARTS_JOURNAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL, sql: SQL_FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL, bind_count: 2, scope: "holding" };

/// Native Customer 360 prerequisite read `FINANCE_RD_CUSTOMER_PARTY_DIRECTORY`.
pub const FINANCE_RD_CUSTOMER_PARTY_DIRECTORY: &str = "finance_rd_customer_party_directory";
const SQL_FINANCE_RD_CUSTOMER_PARTY_DIRECTORY: &str = r#"SELECT p.id,p.name,p.code FROM finance_parties p WHERE p.company_id=? AND p.kind='customer'"#;
const READ_CUSTOMER_PARTY_DIRECTORY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CUSTOMER_PARTY_DIRECTORY, sql: SQL_FINANCE_RD_CUSTOMER_PARTY_DIRECTORY, bind_count: 1, scope: "holding" };
/// Native Customer 360 prerequisite read `FINANCE_RD_CUSTOMER_PARTY`.
pub const FINANCE_RD_CUSTOMER_PARTY: &str = "finance_rd_customer_party";
const SQL_FINANCE_RD_CUSTOMER_PARTY: &str = r#"SELECT p.id,p.name,p.code FROM finance_parties p WHERE p.id=? AND p.company_id=? AND p.kind='customer'"#;
const READ_CUSTOMER_PARTY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CUSTOMER_PARTY, sql: SQL_FINANCE_RD_CUSTOMER_PARTY, bind_count: 2, scope: "holding" };

/// Native successor of the Finance record-details read `finance_rd_bank_match_group_row`.
pub const RD_BANK_MATCH_GROUP_ROW: &str = "finance_rd_bank_match_group_row";
const SQL_RD_BANK_MATCH_GROUP_ROW: &str = r#"SELECT * FROM finance_bank_match_groups WHERE company_id=? AND id=?"#;
const READ_RD_BANK_MATCH_GROUP_ROW: NativeReadStatement = NativeReadStatement { kind: RD_BANK_MATCH_GROUP_ROW, sql: SQL_RD_BANK_MATCH_GROUP_ROW, bind_count: 2, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_bank_csv_mapping_row`.
pub const RD_BANK_CSV_MAPPING_ROW: &str = "finance_rd_bank_csv_mapping_row";
const SQL_RD_BANK_CSV_MAPPING_ROW: &str = r#"SELECT * FROM finance_bank_csv_mappings WHERE company_id=? AND id=?"#;
const READ_RD_BANK_CSV_MAPPING_ROW: NativeReadStatement = NativeReadStatement { kind: RD_BANK_CSV_MAPPING_ROW, sql: SQL_RD_BANK_CSV_MAPPING_ROW, bind_count: 2, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_record_historical_invoices`.
pub const RD_RECORD_HISTORICAL_INVOICES: &str = "finance_rd_record_historical_invoices";
const SQL_RD_RECORD_HISTORICAL_INVOICES: &str = r#"WITH history_cutoff AS (
  SELECT ?::text company_id, ?::text as_of
), historical_invoice_balances AS (
  SELECT i.*, a.chart_id,
    COALESCE(j.entry_date,i.invoice_date) recognition_date,
    i.total_minor
      - COALESCE(settlements.transaction_minor,0)
      - COALESCE(credits.transaction_minor,0)
      - COALESCE(billing_credits.transaction_minor,0)
      - COALESCE(opening_reversal.transaction_minor,0)
      + COALESCE(refunds.transaction_minor,0) historical_outstanding_minor,
    (CASE WHEN i.base_total_minor=0 AND i.fx_rate_micros=1000000 THEN i.total_minor ELSE i.base_total_minor END)
      - COALESCE(settlements.base_minor,0)
      - COALESCE(credits.base_minor,0)
      - COALESCE(billing_credits.base_minor,0)
      - COALESCE(opening_reversal.base_minor,0)
      + COALESCE(refunds.base_minor,0)
      + COALESCE(revaluation.base_minor,0) historical_base_outstanding_minor,
    (j.id IS NULL OR COALESCE(settlements.legacy_payment_evidence,false)) legacy_date_evidence
  FROM finance_invoices i
  JOIN history_cutoff h ON h.company_id=i.company_id
  JOIN finance_accounts a ON a.id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END AND a.company_id=i.company_id
  LEFT JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id
  LEFT JOIN LATERAL (
    SELECT SUM(x.amount_minor) transaction_minor,BOOL_OR(pj.id IS NULL) legacy_payment_evidence,
      SUM(CASE WHEN x.base_invoice_minor=0 AND i.fx_rate_micros=1000000 THEN x.amount_minor ELSE x.base_invoice_minor END) base_minor
    FROM finance_allocations x
    JOIN finance_payments p ON p.id=x.payment_id AND p.company_id=i.company_id
    LEFT JOIN finance_journals pj ON pj.id=p.journal_id AND pj.company_id=i.company_id
    LEFT JOIN finance_payment_reversals pr ON pr.payment_id=p.id
    LEFT JOIN finance_journals rj ON rj.id=pr.reversal_journal_id AND rj.company_id=i.company_id
    WHERE x.invoice_id=i.id AND COALESCE(pj.entry_date,p.payment_date)<=h.as_of
      AND (pj.status IN ('posted','reversed') OR (pj.id IS NULL AND p.status='settled'))
      AND (rj.id IS NULL OR rj.entry_date>h.as_of)
  ) settlements ON true
  LEFT JOIN LATERAL (
    SELECT SUM(r.total_minor) transaction_minor,
      SUM((SELECT COALESCE(SUM(CASE WHEN i.kind='receivable' THEN l.base_credit_minor-l.base_debit_minor ELSE l.base_debit_minor-l.base_credit_minor END),0)
        FROM finance_journal_lines l WHERE (l.journal_id=cj.id OR l.journal_id IN (
          SELECT fj.id FROM finance_journals fj WHERE fj.id=r.fx_journal_id AND fj.company_id=i.company_id
            AND fj.status IN ('posted','reversed') AND fj.entry_date<=h.as_of)) AND l.account_id=a.id)) base_minor
    ${commerceSnapshotSources().finance_history_commerce_returns_r_from}
    JOIN finance_journals cj ON cj.id=r.credit_journal_id AND cj.company_id=i.company_id
    WHERE r.invoice_id=i.id AND cj.status IN ('posted','reversed') AND cj.entry_date<=h.as_of
  ) credits ON true
  LEFT JOIN LATERAL (
    SELECT SUM(c.total_minor) transaction_minor,
      SUM((SELECT COALESCE(SUM(l.base_credit_minor-l.base_debit_minor),0) FROM finance_journal_lines l WHERE l.journal_id=cj.id AND l.account_id=a.id)) base_minor
    FROM finance_billing_corrections c JOIN finance_journals cj ON cj.id=c.credit_journal_id AND cj.company_id=i.company_id
    WHERE c.invoice_id=i.id AND c.company_id=i.company_id AND c.status='posted' AND cj.status='posted' AND cj.entry_date<=h.as_of
  ) billing_credits ON true
  LEFT JOIN LATERAL (
    SELECT SUM(CASE WHEN rj.id IS NOT NULL THEN i.total_minor ELSE 0 END) transaction_minor,
      SUM(CASE WHEN rj.id IS NULL THEN 0 WHEN i.base_total_minor=0 AND i.fx_rate_micros=1000000 THEN i.total_minor ELSE i.base_total_minor END) base_minor
    FROM finance_journals rj WHERE rj.company_id=i.company_id AND rj.source_type='reversal'
      AND rj.source_id=j.id AND rj.status IN ('posted','reversed') AND rj.entry_date<=h.as_of
      AND i.source_type='opening_import'
  ) opening_reversal ON true
  LEFT JOIN LATERAL (
    SELECT SUM(p.amount_minor) transaction_minor,
      SUM((SELECT COALESCE(SUM(CASE WHEN i.kind='receivable' THEN l.base_debit_minor-l.base_credit_minor ELSE l.base_credit_minor-l.base_debit_minor END),0)
        FROM finance_journal_lines l WHERE (l.journal_id=pj.id OR l.journal_id=rfj.id) AND l.account_id=a.id)) base_minor
    FROM finance_refund_obligations o JOIN finance_refund_instructions ri ON ri.obligation_id=o.id
    JOIN finance_payments p ON p.id=ri.payment_id AND p.company_id=i.company_id
    JOIN finance_journals pj ON pj.id=p.journal_id AND pj.company_id=i.company_id
    LEFT JOIN finance_journals rfj ON rfj.id=ri.fx_journal_id AND rfj.company_id=i.company_id AND rfj.status IN ('posted','reversed') AND rfj.entry_date<=h.as_of
    WHERE o.invoice_id=i.id AND pj.status IN ('posted','reversed') AND pj.entry_date<=h.as_of
  ) refunds ON true
  LEFT JOIN LATERAL (
    SELECT SUM(l.adjustment_minor) base_minor FROM finance_fx_revaluation_lines l
    JOIN finance_fx_revaluation_runs r ON r.id=l.run_id AND r.company_id=i.company_id
    JOIN finance_periods rp ON rp.id=r.period_id
    WHERE l.invoice_id=i.id AND r.status='posted' AND rp.end_date<=h.as_of
  ) revaluation ON true
  WHERE COALESCE(j.entry_date,i.invoice_date)<=h.as_of
    AND (j.status IN ('posted','reversed') OR (j.id IS NULL AND i.status IN ('posted','partially_paid','paid')))
) SELECT id,invoice_number,invoice_date,due_date,currency,status,historical_outstanding_minor outstanding_minor FROM historical_invoice_balances WHERE id IN (SELECT jsonb_array_elements_text(?::jsonb)) ORDER BY due_date,id"#;
const READ_RD_RECORD_HISTORICAL_INVOICES: NativeReadStatement = NativeReadStatement { kind: RD_RECORD_HISTORICAL_INVOICES, sql: SQL_RD_RECORD_HISTORICAL_INVOICES, bind_count: 3, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_record_bank_accounts`.
pub const RD_RECORD_BANK_ACCOUNTS: &str = "finance_rd_record_bank_accounts";
const SQL_RD_RECORD_BANK_ACCOUNTS: &str = r#"SELECT a.id,a.name,a.code FROM finance_accounts a WHERE a.company_id=? AND a.chart_id=? AND a.control_kind='bank' AND EXISTS(SELECT 1 FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE l.account_id=a.id AND j.status IN ('posted','reversed') AND j.entry_date<=?) ORDER BY a.code"#;
const READ_RD_RECORD_BANK_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: RD_RECORD_BANK_ACCOUNTS, sql: SQL_RD_RECORD_BANK_ACCOUNTS, bind_count: 3, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_expansion_instrument_row`.
pub const RD_EXPANSION_INSTRUMENT_ROW: &str = "finance_rd_expansion_instrument_row";
const SQL_RD_EXPANSION_INSTRUMENT_ROW: &str = r#"SELECT r.*,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.prepared_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') prepared_by_name,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.reviewed_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') reviewed_by_name FROM finance_instrument_editions r WHERE r.company_id=? AND r.id=?"#;
const READ_RD_EXPANSION_INSTRUMENT_ROW: NativeReadStatement = NativeReadStatement { kind: RD_EXPANSION_INSTRUMENT_ROW, sql: SQL_RD_EXPANSION_INSTRUMENT_ROW, bind_count: 2, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_expansion_instrument_run_row`.
pub const RD_EXPANSION_INSTRUMENT_RUN_ROW: &str = "finance_rd_expansion_instrument_run_row";
const SQL_RD_EXPANSION_INSTRUMENT_RUN_ROW: &str = r#"SELECT r.*,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.prepared_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') prepared_by_name,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.reviewed_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') reviewed_by_name FROM finance_instrument_runs r WHERE r.company_id=? AND r.id=?"#;
const READ_RD_EXPANSION_INSTRUMENT_RUN_ROW: NativeReadStatement = NativeReadStatement { kind: RD_EXPANSION_INSTRUMENT_RUN_ROW, sql: SQL_RD_EXPANSION_INSTRUMENT_RUN_ROW, bind_count: 2, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_expansion_asset_policy_row`.
pub const RD_EXPANSION_ASSET_POLICY_ROW: &str = "finance_rd_expansion_asset_policy_row";
const SQL_RD_EXPANSION_ASSET_POLICY_ROW: &str = r#"SELECT r.*,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.prepared_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') prepared_by_name,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.reviewed_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') reviewed_by_name FROM finance_asset_policy_editions r WHERE r.company_id=? AND r.id=?"#;
const READ_RD_EXPANSION_ASSET_POLICY_ROW: NativeReadStatement = NativeReadStatement { kind: RD_EXPANSION_ASSET_POLICY_ROW, sql: SQL_RD_EXPANSION_ASSET_POLICY_ROW, bind_count: 2, scope: "holding" };
/// Native successor of the Finance record-details read `finance_rd_expansion_asset_policy_run_row`.
pub const RD_EXPANSION_ASSET_POLICY_RUN_ROW: &str = "finance_rd_expansion_asset_policy_run_row";
const SQL_RD_EXPANSION_ASSET_POLICY_RUN_ROW: &str = r#"SELECT r.*,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.prepared_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') prepared_by_name,COALESCE((SELECT p.legal_name FROM hr_people p WHERE p.user_id=r.reviewed_by AND p.company_id=r.company_id AND p.merged_into_id IS NULL LIMIT 1),'Unlinked Finance account') reviewed_by_name FROM finance_asset_policy_runs r WHERE r.company_id=? AND r.id=?"#;
const READ_RD_EXPANSION_ASSET_POLICY_RUN_ROW: NativeReadStatement = NativeReadStatement { kind: RD_EXPANSION_ASSET_POLICY_RUN_ROW, sql: SQL_RD_EXPANSION_ASSET_POLICY_RUN_ROW, bind_count: 2, scope: "holding" };

/// Native successor of the Finance customer-authority identity candidate read.
pub const FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY: &str = "finance_rd_customer_authority_identity";
const SQL_FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY: &str = "SELECT id,name,code,tax_registration,phone,address_json,version FROM finance_parties WHERE company_id=? AND kind='customer' AND status='active' ORDER BY name,id LIMIT 500";
const READ_FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY, sql: SQL_FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY, bind_count: 1, scope: "holding" };
/// Native successor of the Finance customer-authority duplicate candidate read.
pub const FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES: &str = "finance_rd_customer_authority_duplicates";
const SQL_FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES: &str = "SELECT id,name,code,tax_registration,version FROM finance_parties WHERE company_id=? AND kind='customer' AND status='active' AND merged_into_id IS NULL ORDER BY name,id LIMIT 500";
const READ_FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES, sql: SQL_FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES, bind_count: 1, scope: "holding" };

/// Native successor of the Finance attachment-policy supplier-bill descriptor read.
pub const FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR: &str = "finance_rd_policy_supplier_bill_descriptor";
const SQL_FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR: &str = "SELECT company_id,NULL AS branch_id,NULL AS department_id,version AS version FROM finance_invoices WHERE id=? AND company_id=? AND kind='payable'";
const READ_FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR, sql: SQL_FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR, bind_count: 2, scope: "holding" };
/// Native successor of the Finance payroll payslip posting read; the People Payroll
/// snapshot projections are expanded verbatim.
pub const FINANCE_RD_PAYROLL_PAYSLIP_POSTING: &str = "finance_rd_payroll_payslip_posting";
const SQL_FINANCE_RD_PAYROLL_PAYSLIP_POSTING: &str = r#"SELECT p.journal_id,r.version FROM (SELECT "id","run_id","journal_id","created_at","account_mapping_id","account_mapping_version" FROM hr_payroll_postings) p JOIN (SELECT "id","company_id","pay_group_id","country_pack_id","period_start","period_end","pay_date","currency","mode","status","revision","totals_json","input_digest","error_message","version","created_by","approved_by","posted_by","created_at","updated_at","scope_engagement_id","submitted_by","submitted_digest","submitted_at","adjustment_of_run_id" FROM hr_payroll_runs) r ON r.id=p.run_id JOIN finance_journals j ON j.id=p.journal_id WHERE r.id=? AND r.company_id=? AND r.status='posted' AND r.version=? AND j.status='posted'"#;
const READ_FINANCE_RD_PAYROLL_PAYSLIP_POSTING: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_PAYSLIP_POSTING, sql: SQL_FINANCE_RD_PAYROLL_PAYSLIP_POSTING, bind_count: 3, scope: "holding" };
/// Native successor of the Finance production-command account read; the Commerce
/// chart-settings projection is expanded verbatim.
pub const FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS: &str = "finance_rd_production_command_accounts";
const SQL_FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS: &str = "SELECT a.id,a.code,a.name,a.chart_id,a.category FROM finance_accounts a JOIN commerce_settings s ON s.chart_id=a.chart_id WHERE a.company_id=? AND s.company_id=? AND a.status='active' AND a.control_kind='none' ORDER BY a.code";
const READ_FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS, sql: SQL_FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS, bind_count: 2, scope: "holding" };

/// Native successor of the legacy attachment scope read for `invoice_payment`.
/// Same literal and `[id]` binds as the retired TypeScript descriptor SQL.
pub const FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT: &str = "finance_rd_legacy_attachment_invoice_payment";
const SQL_FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT: &str = "SELECT company_id,NULL branch_id,NULL department_id,version FROM finance_invoices WHERE id=?";
const READ_FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT, sql: SQL_FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT, bind_count: 1, scope: "holding" };

/// Native successors of the Finance clearance document reads.
pub const FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT: &str = "finance_rd_clearance_invoice_document";
const SQL_FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT: &str = "SELECT status status,invoice_number label FROM finance_invoices WHERE id=? AND company_id=?";
const READ_FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT, sql: SQL_FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT: &str = "finance_rd_clearance_journal_document";
const SQL_FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT: &str = "SELECT status status,journal_number label FROM finance_journals WHERE id=? AND company_id=?";
const READ_FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT, sql: SQL_FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT, bind_count: 2, scope: "holding" };

/// Native successors of the Finance period probes.
pub const FINANCE_RD_STARTER_OVERLAPPING_PERIOD: &str = "finance_rd_starter_overlapping_period";
const SQL_FINANCE_RD_STARTER_OVERLAPPING_PERIOD: &str = "SELECT 1 FROM finance_periods WHERE company_id=? AND start_date<=? AND end_date>=?";
const READ_FINANCE_RD_STARTER_OVERLAPPING_PERIOD: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_STARTER_OVERLAPPING_PERIOD, sql: SQL_FINANCE_RD_STARTER_OVERLAPPING_PERIOD, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER: &str = "finance_rd_journal_closed_period_cover";
const SQL_FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER: &str = "SELECT 1 FROM finance_periods WHERE company_id=? AND state IN ('closed','closing') AND ? BETWEEN start_date AND end_date LIMIT 1";
const READ_FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER, sql: SQL_FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER, bind_count: 2, scope: "holding" };

/// Native successor of the Finance asset-policy account list read.
pub const FINANCE_RD_ASSET_POLICY_ACCOUNTS: &str = "finance_rd_asset_policy_accounts";
const SQL_FINANCE_RD_ASSET_POLICY_ACCOUNTS: &str = "SELECT a.id,a.version,a.category,a.control_kind,a.currency,c.status chart_status,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND a.id IN (SELECT jsonb_array_elements_text(?::jsonb)) ORDER BY a.id";
const READ_FINANCE_RD_ASSET_POLICY_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_POLICY_ACCOUNTS, sql: SQL_FINANCE_RD_ASSET_POLICY_ACCOUNTS, bind_count: 2, scope: "holding" };

/// Native successor of the Finance instrument account list read.
pub const FINANCE_RD_INSTRUMENT_ACCOUNTS: &str = "finance_rd_instrument_accounts";
const SQL_FINANCE_RD_INSTRUMENT_ACCOUNTS: &str = "SELECT id,version,currency,category,control_kind FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND id IN (SELECT jsonb_array_elements_text(?::jsonb)) ORDER BY id";
const READ_FINANCE_RD_INSTRUMENT_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INSTRUMENT_ACCOUNTS, sql: SQL_FINANCE_RD_INSTRUMENT_ACCOUNTS, bind_count: 3, scope: "holding" };

/// Native successors of the accounting-profile reads.
pub const FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART: &str = "finance_rd_accounting_profile_active_chart";
const SQL_FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART: &str = "SELECT base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART, sql: SQL_FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_ACCOUNTING_PROFILE_ROW: &str = "finance_rd_accounting_profile_row";
const SQL_FINANCE_RD_ACCOUNTING_PROFILE_ROW: &str = "SELECT * FROM finance_accounting_profiles WHERE id=? AND company_id=?";
const READ_FINANCE_RD_ACCOUNTING_PROFILE_ROW: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCOUNTING_PROFILE_ROW, sql: SQL_FINANCE_RD_ACCOUNTING_PROFILE_ROW, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS: &str = "finance_rd_accounting_profile_chart_exists";
const SQL_FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS: &str = "SELECT 1 FROM finance_charts WHERE id=? AND company_id=?";
const READ_FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS, sql: SQL_FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS, bind_count: 2, scope: "holding" };

/// Native successor of the Finance bank transaction statement read.
pub const FINANCE_RD_BANK_TRANSACTION_STATEMENT: &str = "finance_rd_bank_transaction_statement";
const SQL_FINANCE_RD_BANK_TRANSACTION_STATEMENT: &str = "SELECT t.*,s.bank_account,s.statement_number FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id AND s.company_id=t.company_id WHERE t.id=? AND t.company_id=?";
const READ_FINANCE_RD_BANK_TRANSACTION_STATEMENT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_BANK_TRANSACTION_STATEMENT, sql: SQL_FINANCE_RD_BANK_TRANSACTION_STATEMENT, bind_count: 2, scope: "holding" };

/// Native successor of the Finance final-pay cancellation money image read.
pub const FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY: &str = "finance_rd_payroll_final_pay_cancellation_money";
const SQL_FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY: &str = "SELECT count(*)>0 present,COALESCE(jsonb_agg(to_jsonb(j) ORDER BY j.id),'[]'::jsonb)::text image FROM finance_journals j WHERE j.company_id=? AND j.source_type='payroll' AND j.source_id=?";
const READ_FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY, sql: SQL_FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY, bind_count: 2, scope: "holding" };

/// Native successor of the payroll other-remittance money image read.
pub const FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE: &str = "finance_rd_payroll_other_money_image";
const SQL_FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE: &str = "SELECT (to_jsonb(m)||jsonb_build_object('amount_units',m.amount_units::text,'usd_units',m.usd_units::text))::text image FROM money_transaction_snapshots m WHERE m.company_id=? AND m.source_type='payroll_other_remittance' AND m.source_id=? AND m.amount_kind='paid'";
const READ_FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE, sql: SQL_FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE, bind_count: 2, scope: "holding" };

/// Native successor of the Finance marketing expense source read.
pub const FINANCE_RD_MARKETING_EXPENSE_SOURCES: &str = "finance_rd_marketing_expense_sources";
const SQL_FINANCE_RD_MARKETING_EXPENSE_SOURCES: &str = r#"SELECT l.id source_line_id,j.journal_number,j.entry_date,j.currency,
   acc.code account_code,acc.name account_name,l.description,l.debit_minor::text debit_minor
   FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id
   JOIN finance_accounts acc ON acc.id=l.account_id AND acc.company_id=j.company_id
   WHERE j.company_id=? AND j.status='posted' AND acc.category='expense' AND l.debit_minor>l.credit_minor
     AND NOT EXISTS(SELECT 1 FROM (SELECT "id","company_id","campaign_id","journal_line_id","evidence","reviewed_by","created_at" FROM marketing_campaign_costs) c WHERE c.journal_line_id=l.id)
   ORDER BY j.entry_date DESC,j.journal_number DESC,l.ordinal LIMIT 200"#;
const READ_FINANCE_RD_MARKETING_EXPENSE_SOURCES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_MARKETING_EXPENSE_SOURCES, sql: SQL_FINANCE_RD_MARKETING_EXPENSE_SOURCES, bind_count: 1, scope: "holding" };

/// Native successors of the Commerce entrypoint Finance reads.
pub const FINANCE_RD_COMMERCE_PARTY_KIND: &str = "finance_rd_commerce_party_kind";
const SQL_FINANCE_RD_COMMERCE_PARTY_KIND: &str = "SELECT kind FROM finance_parties WHERE id=? AND company_id=?";
const READ_FINANCE_RD_COMMERCE_PARTY_KIND: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_PARTY_KIND, sql: SQL_FINANCE_RD_COMMERCE_PARTY_KIND, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_COMMERCE_FX_ACCOUNTS: &str = "finance_rd_commerce_fx_accounts";
const SQL_FINANCE_RD_COMMERCE_FX_ACCOUNTS: &str = r#"SELECT a.id,a.code,a.name,a.category FROM finance_accounts a
      JOIN finance_charts c ON c.id=a.chart_id AND c.company_id=a.company_id JOIN (SELECT company_id,chart_id FROM commerce_settings) s ON s.chart_id=c.id AND s.company_id=c.company_id
      WHERE a.company_id=? AND a.currency=c.base_currency AND a.category IN ('other_income','other_expense') AND a.status='active' ORDER BY a.code"#;
const READ_FINANCE_RD_COMMERCE_FX_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_FX_ACCOUNTS, sql: SQL_FINANCE_RD_COMMERCE_FX_ACCOUNTS, bind_count: 1, scope: "holding" };

/// Native successors of the document posting preview reads.
pub const FINANCE_RD_DOC_PREVIEW_INVOICE: &str = "finance_rd_doc_preview_invoice";
const SQL_FINANCE_RD_DOC_PREVIEW_INVOICE: &str = "SELECT * FROM finance_invoices WHERE id=? AND company_id=?";
const READ_FINANCE_RD_DOC_PREVIEW_INVOICE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOC_PREVIEW_INVOICE, sql: SQL_FINANCE_RD_DOC_PREVIEW_INVOICE, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_DOC_PREVIEW_CUSTOMER: &str = "finance_rd_doc_preview_customer";
const SQL_FINANCE_RD_DOC_PREVIEW_CUSTOMER: &str = "SELECT * FROM finance_parties WHERE id=? AND company_id=? AND kind='customer' AND person_id IS NULL";
const READ_FINANCE_RD_DOC_PREVIEW_CUSTOMER: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_DOC_PREVIEW_CUSTOMER, sql: SQL_FINANCE_RD_DOC_PREVIEW_CUSTOMER, bind_count: 2, scope: "holding" };

/// Native successors of the company money currency scale reads.
pub const FINANCE_RD_MONEY_SCALES: &str = "finance_rd_money_scales";
const SQL_FINANCE_RD_MONEY_SCALES: &str = "SELECT currency,scale FROM company_currency_scales WHERE company_id=?";
const READ_FINANCE_RD_MONEY_SCALES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_MONEY_SCALES, sql: SQL_FINANCE_RD_MONEY_SCALES, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_MONEY_SCALES_IN: &str = "finance_rd_money_scales_in";
const SQL_FINANCE_RD_MONEY_SCALES_IN: &str = "SELECT currency,scale FROM company_currency_scales WHERE company_id=? AND currency IN (SELECT jsonb_array_elements_text(?::jsonb))";
const READ_FINANCE_RD_MONEY_SCALES_IN: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_MONEY_SCALES_IN, sql: SQL_FINANCE_RD_MONEY_SCALES_IN, bind_count: 2, scope: "holding" };

/// Native successor of the Finance expense posting setup state read.
pub const FINANCE_RD_EXPENSE_POSTING_SETUP_STATE: &str = "finance_rd_expense_posting_setup_state";
const SQL_FINANCE_RD_EXPENSE_POSTING_SETUP_STATE: &str = r#"WITH scope AS(SELECT ?::text company_id),claims AS MATERIALIZED(SELECT e.* FROM (SELECT id,company_id,invoice_id,journal_id,reversal_journal_id FROM finance_expenses) e,scope WHERE e.company_id=scope.company_id),invoices AS MATERIALIZED(SELECT i.* FROM finance_invoices i,scope WHERE i.company_id=scope.company_id AND (i.source_type='expense_claim' OR EXISTS(SELECT 1 FROM claims e WHERE e.invoice_id=i.id))),primary_journals AS MATERIALIZED(SELECT j.* FROM finance_journals j,scope WHERE j.company_id=scope.company_id AND (j.source_type IN('expense_claim','expense_claim_reversal') OR EXISTS(SELECT 1 FROM claims e WHERE e.journal_id=j.id OR e.reversal_journal_id=j.id) OR EXISTS(SELECT 1 FROM invoices i WHERE i.journal_id=j.id))),books AS MATERIALIZED(SELECT b.* FROM finance_book_postings b JOIN primary_journals j ON j.id=b.primary_journal_id,scope WHERE b.company_id=scope.company_id),journals AS MATERIALIZED(SELECT j.* FROM finance_journals j,scope WHERE j.company_id=scope.company_id AND (EXISTS(SELECT 1 FROM primary_journals p WHERE p.id=j.id) OR EXISTS(SELECT 1 FROM books b WHERE b.secondary_journal_id=j.id)))
  SELECT EXISTS(SELECT 1 FROM invoices WHERE journal_id IS NOT NULL OR status NOT IN('draft','void')) OR EXISTS(SELECT 1 FROM primary_journals WHERE status IN('posted','reversed')) economics,jsonb_build_array((SELECT jsonb_agg(to_jsonb(i) ORDER BY i.id) FROM invoices i),(SELECT jsonb_agg(to_jsonb(j) ORDER BY j.id) FROM journals j),(SELECT jsonb_agg(to_jsonb(b) ORDER BY b.primary_journal_id,b.secondary_journal_id) FROM books b),(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.journal_id,l.id) FROM finance_journal_lines l JOIN journals j ON j.id=l.journal_id))::text image"#;
const READ_FINANCE_RD_EXPENSE_POSTING_SETUP_STATE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXPENSE_POSTING_SETUP_STATE, sql: SQL_FINANCE_RD_EXPENSE_POSTING_SETUP_STATE, bind_count: 1, scope: "holding" };

/// Native successors of the accrual register reads.
pub const FINANCE_RD_ACCRUAL_SCHEDULE_ROWS: &str = "finance_rd_accrual_schedule_rows";
const SQL_FINANCE_RD_ACCRUAL_SCHEDULE_ROWS: &str = "SELECT s.*,da.code debit_code,da.name debit_name,ca.code credit_code,ca.name credit_name FROM finance_accrual_schedules s JOIN finance_accounts da ON da.id=s.debit_account_id JOIN finance_accounts ca ON ca.id=s.credit_account_id WHERE s.company_id=? ORDER BY s.created_at DESC LIMIT 100";
const READ_FINANCE_RD_ACCRUAL_SCHEDULE_ROWS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCRUAL_SCHEDULE_ROWS, sql: SQL_FINANCE_RD_ACCRUAL_SCHEDULE_ROWS, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_ACCRUAL_RUN_ROWS: &str = "finance_rd_accrual_run_rows";
const SQL_FINANCE_RD_ACCRUAL_RUN_ROWS: &str = "SELECT r.*,s.description FROM finance_accrual_schedule_runs r JOIN finance_accrual_schedules s ON s.id=r.schedule_id WHERE r.company_id=? ORDER BY r.period_start DESC,r.id DESC LIMIT 200";
const READ_FINANCE_RD_ACCRUAL_RUN_ROWS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCRUAL_RUN_ROWS, sql: SQL_FINANCE_RD_ACCRUAL_RUN_ROWS, bind_count: 1, scope: "holding" };

/// Native successors of the refund instruction reads.
pub const FINANCE_RD_REFUND_INSTRUCTIONS: &str = "finance_rd_refund_instructions";
const SQL_FINANCE_RD_REFUND_INSTRUCTIONS: &str = "SELECT id,obligation_id FROM finance_refund_instructions WHERE company_id=? AND id IN (SELECT jsonb_array_elements_text(?::jsonb)) ORDER BY id";
const READ_FINANCE_RD_REFUND_INSTRUCTIONS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_INSTRUCTIONS, sql: SQL_FINANCE_RD_REFUND_INSTRUCTIONS, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS: &str = "finance_rd_refund_instruction_siblings";
const SQL_FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS: &str = "SELECT sibling.id FROM finance_refund_instructions current JOIN finance_refund_instructions sibling ON sibling.export_command_id=current.export_command_id AND sibling.company_id=current.company_id WHERE current.id=? AND current.company_id=? ORDER BY sibling.id";
const READ_FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS, sql: SQL_FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS, bind_count: 2, scope: "holding" };

/// Native successor of the legal invoice attachment image read.
pub const FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE: &str = "finance_rd_legal_invoice_attachment_image";
const SQL_FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE: &str = r#"SELECT jsonb_build_object('invoice',to_jsonb(i),'journal',to_jsonb(j),'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY to_jsonb(l)::text) FROM finance_invoice_line_versions l WHERE l.invoice_id=i.id),'allocations',(SELECT jsonb_agg(to_jsonb(a) ORDER BY to_jsonb(a)::text) FROM finance_allocations a WHERE a.invoice_id=i.id AND a.company_id=i.company_id))::text image FROM finance_invoices i LEFT JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.kind='payable'"#;
const READ_FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE, sql: SQL_FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE, bind_count: 2, scope: "holding" };

/// Native successors of the refund bank evidence reads.
pub const FINANCE_RD_REFUND_OBLIGATION_EVIDENCE: &str = "finance_rd_refund_obligation_evidence";
const SQL_FINANCE_RD_REFUND_OBLIGATION_EVIDENCE: &str = r#"SELECT o.*,COALESCE(r.number,c.number) return_number FROM finance_refund_obligations o LEFT JOIN (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r ON r.id=o.return_id AND r.company_id=o.company_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id WHERE o.id=? AND o.company_id=?"#;
const READ_FINANCE_RD_REFUND_OBLIGATION_EVIDENCE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_OBLIGATION_EVIDENCE, sql: SQL_FINANCE_RD_REFUND_OBLIGATION_EVIDENCE, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS: &str = "finance_rd_refund_reference_money_settings";
const SQL_FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS: &str = "SELECT to_jsonb(r)::text image FROM company_money_settings r WHERE r.company_id=? ORDER BY to_jsonb(r)::text";
const READ_FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS, sql: SQL_FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES: &str = "finance_rd_refund_reference_currency_scales";
const SQL_FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES: &str = "SELECT to_jsonb(r)::text image FROM company_currency_scales r WHERE r.company_id=? ORDER BY to_jsonb(r)::text";
const READ_FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES, sql: SQL_FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_REFUND_REFERENCE_FX_RATES: &str = "finance_rd_refund_reference_fx_rates";
const SQL_FINANCE_RD_REFUND_REFERENCE_FX_RATES: &str = "SELECT to_jsonb(r)::text image FROM company_fx_rates r WHERE r.company_id=? ORDER BY to_jsonb(r)::text";
const READ_FINANCE_RD_REFUND_REFERENCE_FX_RATES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_REFERENCE_FX_RATES, sql: SQL_FINANCE_RD_REFUND_REFERENCE_FX_RATES, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_REFUND_REFERENCE_BOOK_RULES: &str = "finance_rd_refund_reference_book_rules";
const SQL_FINANCE_RD_REFUND_REFERENCE_BOOK_RULES: &str = "SELECT to_jsonb(r)::text image FROM finance_book_rules r WHERE r.company_id=? ORDER BY to_jsonb(r)::text";
const READ_FINANCE_RD_REFUND_REFERENCE_BOOK_RULES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_REFUND_REFERENCE_BOOK_RULES, sql: SQL_FINANCE_RD_REFUND_REFERENCE_BOOK_RULES, bind_count: 1, scope: "holding" };

/// Native successor of the inventory attachment journal image read.
pub const FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE: &str = "finance_rd_inventory_attachment_image";
const SQL_FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE: &str = r#"WITH roots AS MATERIALIZED(SELECT j.* FROM finance_journals j WHERE j.company_id=? AND j.id IN(SELECT jsonb_array_elements_text(?::jsonb))),journals AS MATERIALIZED(SELECT j.* FROM roots j UNION SELECT secondary.* FROM roots j JOIN finance_book_postings p ON p.primary_journal_id=j.id AND p.company_id=j.company_id JOIN finance_journals secondary ON secondary.id=p.secondary_journal_id AND secondary.company_id=j.company_id)
 SELECT jsonb_build_object('journals',(SELECT jsonb_agg(to_jsonb(j) ORDER BY j.id) FROM journals j),'lines',(SELECT jsonb_agg(jsonb_build_object('line',to_jsonb(l),'account',to_jsonb(a)) ORDER BY l.id) FROM journals j JOIN finance_journal_lines l ON l.journal_id=j.id LEFT JOIN finance_accounts a ON a.id=l.account_id AND a.company_id=j.company_id),'books',(SELECT jsonb_agg(jsonb_build_object('posting',to_jsonb(p),'rule',to_jsonb(r)) ORDER BY p.primary_journal_id,p.rule_id) FROM roots j JOIN finance_book_postings p ON p.primary_journal_id=j.id AND p.company_id=j.company_id LEFT JOIN finance_book_rules r ON r.id=p.rule_id AND r.company_id=j.company_id))::text image"#;
const READ_FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE, sql: SQL_FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE, bind_count: 2, scope: "holding" };

/// Native successor of the commerce attachment source image read.
pub const FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE: &str = "finance_rd_commerce_attachment_image";
const SQL_FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE: &str = r#"WITH invoices AS MATERIALIZED(SELECT i.* FROM finance_invoices i WHERE i.company_id=? AND i.id IN(SELECT jsonb_array_elements_text(?::jsonb)))
 SELECT jsonb_build_object('parties',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.id) FROM finance_parties p WHERE p.company_id=? AND p.id IN(SELECT jsonb_array_elements_text(?::jsonb))),'invoices',(SELECT jsonb_agg(to_jsonb(i) ORDER BY i.id) FROM invoices i),'lines',(SELECT jsonb_agg(to_jsonb(l) ORDER BY l.id) FROM invoices i JOIN finance_invoice_line_versions l ON l.invoice_id=i.id AND l.company_id=i.company_id),'payments',(SELECT jsonb_agg(jsonb_build_object('allocation',to_jsonb(a),'payment',to_jsonb(p)) ORDER BY a.payment_id,a.invoice_id) FROM invoices i JOIN finance_allocations a ON a.invoice_id=i.id LEFT JOIN finance_payments p ON p.id=a.payment_id AND p.company_id=i.company_id),'refunds',(SELECT jsonb_agg(jsonb_build_object('refund',to_jsonb(r),'instructions',(SELECT jsonb_agg(to_jsonb(instruction) ORDER BY instruction.id) FROM finance_refund_instructions instruction WHERE instruction.obligation_id=r.id AND instruction.company_id=r.company_id)) ORDER BY r.id) FROM finance_refund_obligations r WHERE r.company_id=? AND r.invoice_id IN(SELECT id FROM invoices)))::text image,ARRAY(SELECT journal_id FROM invoices WHERE journal_id IS NOT NULL) journal_ids"#;
const READ_FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE, sql: SQL_FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE, bind_count: 5, scope: "holding" };

/// Native successors of the payroll owner account and posting reads.
pub const FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS: &str = "finance_rd_payroll_accounts_by_charts";
const SQL_FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS: &str = "SELECT id,chart_id,code,name,category,currency FROM finance_accounts WHERE company_id=? AND status='active' AND chart_id IN (SELECT jsonb_array_elements_text(?::jsonb)) ORDER BY code";
const READ_FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS, sql: SQL_FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS: &str = "finance_rd_payroll_mapping_accounts";
const SQL_FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS: &str = "SELECT id,currency,category FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND id IN (SELECT jsonb_array_elements_text(?::jsonb))";
const READ_FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS, sql: SQL_FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS: &str = "finance_rd_payroll_accrual_accounts";
const SQL_FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS: &str = "SELECT id,category,currency FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND id IN (SELECT jsonb_array_elements_text(?::jsonb))";
const READ_FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS, sql: SQL_FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT: &str = "finance_rd_payroll_batch_bank_account";
const SQL_FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT: &str = "SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND category='asset' AND currency=? AND status='active'";
const READ_FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT, sql: SQL_FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_PAYROLL_BATCH_POSTING: &str = "finance_rd_payroll_batch_posting";
const SQL_FINANCE_RD_PAYROLL_BATCH_POSTING: &str = "SELECT p.journal_id,j.chart_id,r.pay_date FROM hr_payroll_postings p JOIN hr_payroll_runs r ON r.id=p.run_id JOIN finance_journals j ON j.id=p.journal_id WHERE p.run_id=? AND r.company_id=? AND j.status='posted'";
const READ_FINANCE_RD_PAYROLL_BATCH_POSTING: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_BATCH_POSTING, sql: SQL_FINANCE_RD_PAYROLL_BATCH_POSTING, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT: &str = "finance_rd_payroll_confirm_bank_account";
const SQL_FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT: &str = "SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category='asset' AND status='active'";
const READ_FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT, sql: SQL_FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT, bind_count: 4, scope: "holding" };

/// Native successors of the payroll owner period and chart reads.
pub const FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST: &str = "finance_rd_payroll_open_period_list";
const SQL_FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST: &str = "SELECT id,name,start_date,end_date FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date DESC";
const READ_FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST, sql: SQL_FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_PAYROLL_POST_PERIODS: &str = "finance_rd_payroll_post_periods";
const SQL_FINANCE_RD_PAYROLL_POST_PERIODS: &str = "SELECT id,start_date FROM finance_periods WHERE company_id=? AND state='open' AND start_date<=? AND end_date>=? ORDER BY start_date";
const READ_FINANCE_RD_PAYROLL_POST_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_POST_PERIODS, sql: SQL_FINANCE_RD_PAYROLL_POST_PERIODS, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_PAYROLL_POST_NEXT: &str = "finance_rd_payroll_post_next";
const SQL_FINANCE_RD_PAYROLL_POST_NEXT: &str = "SELECT id,start_date FROM finance_periods WHERE company_id=? AND state='open' AND start_date>? ORDER BY start_date LIMIT 1";
const READ_FINANCE_RD_PAYROLL_POST_NEXT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_POST_NEXT, sql: SQL_FINANCE_RD_PAYROLL_POST_NEXT, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_PAYROLL_POST_EFFECT: &str = "finance_rd_payroll_post_effect";
const SQL_FINANCE_RD_PAYROLL_POST_EFFECT: &str = "SELECT id,start_date FROM finance_periods WHERE company_id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_FINANCE_RD_PAYROLL_POST_EFFECT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_POST_EFFECT, sql: SQL_FINANCE_RD_PAYROLL_POST_EFFECT, bind_count: 3, scope: "holding" };
pub const FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY: &str = "finance_rd_payroll_chart_base_currency";
const SQL_FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY: &str = "SELECT id,base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY, sql: SQL_FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_PAYROLL_CONFIRM_PERIODS: &str = "finance_rd_payroll_confirm_periods";
const SQL_FINANCE_RD_PAYROLL_CONFIRM_PERIODS: &str = "SELECT id FROM finance_periods WHERE company_id=? AND state='open' AND start_date<=? AND end_date>=?";
const READ_FINANCE_RD_PAYROLL_CONFIRM_PERIODS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_CONFIRM_PERIODS, sql: SQL_FINANCE_RD_PAYROLL_CONFIRM_PERIODS, bind_count: 3, scope: "holding" };

/// Native successors of the asset disposal source and account chart reads.
pub const FINANCE_RD_ASSET_DISPOSAL_ASSET_ID: &str = "finance_rd_asset_disposal_asset_id";
const SQL_FINANCE_RD_ASSET_DISPOSAL_ASSET_ID: &str = "SELECT asset_id FROM finance_asset_disposals WHERE id=? AND company_id=?";
const READ_FINANCE_RD_ASSET_DISPOSAL_ASSET_ID: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ASSET_DISPOSAL_ASSET_ID, sql: SQL_FINANCE_RD_ASSET_DISPOSAL_ASSET_ID, bind_count: 2, scope: "holding" };
pub const FINANCE_RD_ACCOUNT_CHART_ID: &str = "finance_rd_account_chart_id";
const SQL_FINANCE_RD_ACCOUNT_CHART_ID: &str = "SELECT chart_id FROM finance_accounts WHERE id=? AND company_id=?";
const READ_FINANCE_RD_ACCOUNT_CHART_ID: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ACCOUNT_CHART_ID, sql: SQL_FINANCE_RD_ACCOUNT_CHART_ID, bind_count: 2, scope: "holding" };

/// Native successors of the ecommerce customer and payroll recovery chart reads.
pub const FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES: &str = "finance_rd_ecommerce_customer_candidates";
const SQL_FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES: &str = "SELECT id,name FROM finance_parties WHERE company_id=? AND kind='customer' AND status='active' ORDER BY name";
const READ_FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES, sql: SQL_FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES, bind_count: 1, scope: "holding" };
pub const FINANCE_RD_PAYROLL_RECOVERY_CHART: &str = "finance_rd_payroll_recovery_chart";
const SQL_FINANCE_RD_PAYROLL_RECOVERY_CHART: &str = "SELECT base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'";
const READ_FINANCE_RD_PAYROLL_RECOVERY_CHART: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_PAYROLL_RECOVERY_CHART, sql: SQL_FINANCE_RD_PAYROLL_RECOVERY_CHART, bind_count: 2, scope: "holding" };

/// Native successor of the workflow flow-routing journal posted-by read.
pub const FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY: &str = "finance_rd_workflow_journal_posted_by";
const SQL_FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY: &str = "SELECT posted_by FROM finance_journals WHERE id=? AND company_id=?";
const READ_FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY, sql: SQL_FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY, bind_count: 2, scope: "holding" };

/// Native successor of the Finance source-access assignment scope read.
pub const FINANCE_RD_SOURCE_ACCESS_SCOPE: &str = "finance_rd_source_access_scope";
const SQL_FINANCE_RD_SOURCE_ACCESS_SCOPE: &str = r#"SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=finance_scope.company_id
    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)
    AND iam_role_allows(g.role,g.company_id,'finance.read')
    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=finance_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=finance_scope.department_id)) allowed FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) finance_scope"#;
const READ_FINANCE_RD_SOURCE_ACCESS_SCOPE: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SOURCE_ACCESS_SCOPE, sql: SQL_FINANCE_RD_SOURCE_ACCESS_SCOPE, bind_count: 6, scope: "holding" };

/// Native successor of the command receipt exists read.
pub const FINANCE_RD_COMMAND_RECEIPT_EXISTS: &str = "finance_rd_command_receipt_exists";
const SQL_FINANCE_RD_COMMAND_RECEIPT_EXISTS: &str = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
const READ_FINANCE_RD_COMMAND_RECEIPT_EXISTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_COMMAND_RECEIPT_EXISTS, sql: SQL_FINANCE_RD_COMMAND_RECEIPT_EXISTS, bind_count: 4, scope: "holding" };

pub const FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH: &str = "finance_rd_executive_invoice_evidence_search";
const SQL_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH: &str = "SELECT id,invoice_number,kind,invoice_date,due_date,currency,total_minor::text total_minor,\n      outstanding_minor::text outstanding_minor,status,version\n    FROM finance_invoices WHERE company_id=? AND kind=? AND currency=? AND invoice_date BETWEEN ? AND ? AND status = ANY(string_to_array(?::text,',')) AND (?::text IS NULL OR position(lower(?) in lower(invoice_number))>0) AND (?::text IS NULL OR (invoice_date,id)<(?::text,?::text))\n    ORDER BY invoice_date DESC,id DESC LIMIT ?";
const READ_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH, sql: SQL_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH, bind_count: 12, scope: "holding" };

pub const FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT: &str = "finance_rd_executive_invoice_evidence_point";
const SQL_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT: &str = "SELECT i.id,i.invoice_number,i.kind,i.invoice_date,i.due_date,i.currency,i.subtotal_minor::text subtotal_minor,\n      i.tax_minor::text tax_minor,i.total_minor::text total_minor,i.outstanding_minor::text outstanding_minor,i.status,i.version,i.posted_at,p.name party_name\n    FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id\n    WHERE i.id=? AND i.company_id=? AND i.kind=? AND i.currency=? AND i.invoice_date BETWEEN ? AND ?\n      AND i.status = ANY(string_to_array(?::text,','))";
const READ_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT, sql: SQL_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT, bind_count: 7, scope: "holding" };

pub const FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH: &str = "finance_rd_executive_close_blocker_search";
const SQL_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH: &str = "WITH current_checks AS (\n      SELECT DISTINCT ON (c.period_id,c.check_key) c.id,c.period_id,c.check_key,c.source_version,c.status,c.count_value,c.checked_at,c.resolved_at,\n        p.name period_name,p.end_date,p.state period_state\n      FROM finance_close_checks c JOIN finance_periods p ON p.id=c.period_id AND p.company_id=c.company_id\n      WHERE c.company_id=? AND p.company_id=? AND p.end_date BETWEEN ? AND ? AND p.state IN ('open','closing')\n      ORDER BY c.period_id,c.check_key,c.checked_at DESC,c.id DESC\n    ) SELECT latest.id,latest.period_id,latest.period_name,latest.end_date,latest.period_state,latest.check_key,latest.source_version,\n      latest.status,latest.count_value,latest.checked_at,latest.resolved_at FROM current_checks latest WHERE latest.status='block' AND latest.resolved_at IS NULL AND (?::text IS NULL OR position(lower(?) in lower(concat_ws(' ',latest.id,latest.period_name,latest.end_date,latest.check_key,latest.status)))>0) AND (?::text IS NULL OR (latest.end_date<? OR (latest.end_date=? AND (latest.check_key>? OR (latest.check_key=? AND latest.id>?))))) ORDER BY latest.end_date DESC,latest.check_key ASC,latest.id ASC LIMIT ?";
const READ_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH, sql: SQL_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH, bind_count: 13, scope: "holding" };

pub const FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT: &str = "finance_rd_executive_close_blocker_point";
const SQL_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT: &str = "WITH current_checks AS (\n      SELECT DISTINCT ON (c.period_id,c.check_key) c.id,c.period_id,c.check_key,c.source_version,c.status,c.count_value,c.checked_at,c.resolved_at,\n        p.name period_name,p.end_date,p.state period_state\n      FROM finance_close_checks c JOIN finance_periods p ON p.id=c.period_id AND p.company_id=c.company_id\n      WHERE c.company_id=? AND p.company_id=? AND p.end_date BETWEEN ? AND ? AND p.state IN ('open','closing')\n      ORDER BY c.period_id,c.check_key,c.checked_at DESC,c.id DESC\n    ) SELECT latest.id,latest.period_id,latest.period_name,latest.end_date,latest.period_state,latest.check_key,latest.source_version,\n      latest.status,latest.count_value,latest.checked_at,latest.resolved_at FROM current_checks latest\n    WHERE latest.id=? AND latest.status='block' AND latest.resolved_at IS NULL LIMIT 1";
const READ_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT, sql: SQL_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT, bind_count: 5, scope: "holding" };

pub const FINANCE_RD_SALES_WORKSPACE_SUMMARY: &str = "finance_rd_sales_workspace_summary";
const SQL_FINANCE_RD_SALES_WORKSPACE_SUMMARY: &str = "SELECT i.currency,COALESCE(SUM(CASE WHEN i.status IN ('posted','partially_paid') THEN i.outstanding_minor ELSE 0 END),0) awaiting_minor,COALESCE(SUM(CASE WHEN i.status IN ('posted','partially_paid') AND i.due_date<(now() AT TIME ZONE 'Asia/Bangkok')::date::text THEN i.outstanding_minor ELSE 0 END),0) overdue_minor FROM finance_invoices i JOIN finance_parties party ON party.id=i.party_id WHERE i.company_id=? AND i.kind='receivable' AND ((?::text IS NULL AND ?::text IS NULL) OR EXISTS(SELECT 1 FROM (SELECT f.invoice_id,o.company_id,o.branch_id,o.department_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE o.kind='sales') sales_scope WHERE sales_scope.invoice_id=i.id AND sales_scope.company_id=i.company_id AND (?::text IS NULL OR sales_scope.branch_id=?) AND (?::text IS NULL OR sales_scope.department_id=?))) AND (?='' OR strpos(lower(i.invoice_number||' '||party.name),lower(?))>0) AND (?='' OR i.invoice_date>=?) AND (?='' OR i.invoice_date<=?) GROUP BY i.currency ORDER BY i.currency";
const READ_FINANCE_RD_SALES_WORKSPACE_SUMMARY: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_WORKSPACE_SUMMARY, sql: SQL_FINANCE_RD_SALES_WORKSPACE_SUMMARY, bind_count: 13, scope: "holding" };

pub const FINANCE_RD_SALES_WORKSPACE_RECEIVED: &str = "finance_rd_sales_workspace_received";
const SQL_FINANCE_RD_SALES_WORKSPACE_RECEIVED: &str = "SELECT p.currency,COALESCE(SUM(p.amount_minor),0) received_minor FROM finance_payments p LEFT JOIN finance_customer_receipts r ON r.payment_id=p.id JOIN finance_parties party ON party.id=p.party_id JOIN finance_journals j ON j.id=p.journal_id WHERE p.company_id=? AND p.kind='receipt' AND p.status='settled' AND j.status='posted' AND ((?::text IS NULL AND ?::text IS NULL) OR (EXISTS(SELECT 1 FROM finance_allocations WHERE payment_id=p.id) AND NOT EXISTS(SELECT 1 FROM finance_allocations a JOIN finance_invoices i ON i.id=a.invoice_id WHERE a.payment_id=p.id AND NOT ((?::text IS NULL AND ?::text IS NULL) OR EXISTS(SELECT 1 FROM (SELECT f.invoice_id,o.company_id,o.branch_id,o.department_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE o.kind='sales') sales_scope WHERE sales_scope.invoice_id=i.id AND sales_scope.company_id=i.company_id AND (?::text IS NULL OR sales_scope.branch_id=?) AND (?::text IS NULL OR sales_scope.department_id=?)))))) AND (?='' OR strpos(lower(COALESCE(r.document_number,'')||' '||party.name||' '||p.payment_number),lower(?))>0 OR EXISTS(SELECT 1 FROM finance_allocations a JOIN finance_invoices related ON related.id=a.invoice_id WHERE a.payment_id=p.id AND strpos(lower(related.invoice_number),lower(?))>0)) AND (?='' OR p.payment_date>=?) AND (?='' OR p.payment_date<=?) GROUP BY p.currency ORDER BY p.currency";
const READ_FINANCE_RD_SALES_WORKSPACE_RECEIVED: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_WORKSPACE_RECEIVED, sql: SQL_FINANCE_RD_SALES_WORKSPACE_RECEIVED, bind_count: 16, scope: "holding" };

pub const FINANCE_RD_SALES_COMPLETION_RECEIPT: &str = "finance_rd_sales_completion_receipt";
const SQL_FINANCE_RD_SALES_COMPLETION_RECEIPT: &str = "SELECT sales_completion.result_json FROM finance_invoices i\n    CROSS JOIN LATERAL (SELECT sales_invoice.result_json\n    FROM command_receipts sales_invoice\n    JOIN audit_events sales_invoice_audit ON sales_invoice_audit.command_id=sales_invoice.command_id\n      AND sales_invoice_audit.action='finance.sales-invoice.prepare' AND sales_invoice_audit.actor_id=sales_invoice.actor_id\n      AND sales_invoice_audit.record_id=i.id AND sales_invoice_audit.record_version=1\n      AND sales_invoice_audit.assignment_id=sales_invoice.authority_json::jsonb->>'assignmentId'\n    JOIN outbox_events sales_invoice_event ON sales_invoice_event.command_id=sales_invoice.command_id\n      AND sales_invoice_event.event_type='finance.sales-invoice.prepare' AND sales_invoice_event.aggregate_id=i.id\n      AND sales_invoice_event.aggregate_version=1\n    WHERE sales_invoice.record_id=i.id AND sales_invoice.operation='finance.sales-invoice.prepare'\n      AND sales_invoice.authority_json::jsonb->>'companyId'=i.company_id\n      AND sales_invoice.request_hash ~ '^[a-f0-9]{64}$'\n      AND sales_invoice.result_json::jsonb->>'id'=i.id\n      AND sales_invoice.result_json::jsonb->>'status'='draft' AND sales_invoice.result_json::jsonb->>'version'='1'\n      AND sales_invoice.result_json::jsonb->'completionEvidence'->>'confirmedBy'=sales_invoice.actor_id\n      AND sales_invoice.result_json::jsonb->'completionEvidence'->>'invoiceRevision'='1'\n      AND NULLIF(btrim(sales_invoice.result_json::jsonb->'completionEvidence'->>'note'),'') IS NOT NULL\n    ORDER BY sales_invoice.created_at DESC LIMIT 1) sales_completion\n    WHERE i.id=? AND i.company_id=? AND ((?::text IS NULL AND ?::text IS NULL) OR EXISTS(SELECT 1 FROM (SELECT f.invoice_id,o.company_id,o.branch_id,o.department_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE o.kind='sales') sales_scope WHERE sales_scope.invoice_id=i.id AND sales_scope.company_id=i.company_id AND (?::text IS NULL OR sales_scope.branch_id=?) AND (?::text IS NULL OR sales_scope.department_id=?)))\n      AND i.kind='receivable' AND i.source_type='standalone' AND i.source_id IS NULL";
const READ_FINANCE_RD_SALES_COMPLETION_RECEIPT: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_COMPLETION_RECEIPT, sql: SQL_FINANCE_RD_SALES_COMPLETION_RECEIPT, bind_count: 8, scope: "holding" };

pub const FINANCE_RD_SALES_CUSTOMER_RECEIPTS: &str = "finance_rd_sales_customer_receipts";
const SQL_FINANCE_RD_SALES_CUSTOMER_RECEIPTS: &str = "SELECT r.id,r.document_number,r.currency,a.amount_minor,p.status payment_status FROM finance_customer_receipts r JOIN finance_payments p ON p.id=r.payment_id JOIN finance_allocations a ON a.payment_id=p.id JOIN finance_invoices i ON i.id=a.invoice_id WHERE i.id=? AND i.company_id=? AND r.company_id=i.company_id AND ((?::text IS NULL AND ?::text IS NULL) OR EXISTS(SELECT 1 FROM (SELECT f.invoice_id,o.company_id,o.branch_id,o.department_id FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id WHERE o.kind='sales') sales_scope WHERE sales_scope.invoice_id=i.id AND sales_scope.company_id=i.company_id AND (?::text IS NULL OR sales_scope.branch_id=?) AND (?::text IS NULL OR sales_scope.department_id=?))) ORDER BY r.issued_at,r.id";
const READ_FINANCE_RD_SALES_CUSTOMER_RECEIPTS: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_SALES_CUSTOMER_RECEIPTS, sql: SQL_FINANCE_RD_SALES_CUSTOMER_RECEIPTS, bind_count: 8, scope: "holding" };

const READS: &[NativeReadStatement] = &[
    READ_ASSET_POLICY_ROW,
    READ_ASSET_POLICY_RUNS,
    READ_INSTRUMENT_EDITION,
    READ_INSTRUMENT_RUNS,
    READ_COLLECTION_CASE_ROW,
    READ_BUSINESS_BILL_ROW,
    READ_PERIOD_END_DATES,
    READ_ALL_PERIODS,
    READ_SUPPLIER_BATCH_ROW,
    READ_SUPPLIER_INSTRUCTION_ROW,
    READ_SUPPLIER_BATCH_LIST,
    READ_SUPPLIER_BATCH_WORK_LIST,
    READ_SUPPLIER_BATCH_ITEMS,
    READ_SUPPLIER_BATCH_INVOICES,
    READ_SUPPLIER_BATCH_INVOICE,
    READ_SUPPLIER_BATCH_ACCOUNTS,
    READ_SUPPLIER_BATCH_PERIODS,
    READ_SUPPLIER_BATCH_BANK,
    READ_TAX_PROFILE,
    READ_TAX_PACKAGE,
    READ_TAX_CORRECTION,
    READ_TAX_ENTRY,
    READ_TAX_PREVIOUS_ENTRY,
    READ_TAX_ORIGINAL_ENTRY,
    READ_TAX_PENDING_FAMILY,
    READ_TAX_PROFILES,
    READ_TAX_CHART,
    READ_TAX_CURRENT_ENTRY,
    READ_TAX_PENDING_CORRECTION_COUNT,
    READ_TAX_CLOSE_PROFILE,
    READ_BANK_IMPORTED_FILE,
    READ_TAX_IDENTITY_ACTIVE_PARTY,
    READ_TAX_IDENTITY_PREDECESSOR,
    READ_TAX_IDENTITY_ROW,
    READ_TAX_IDENTITY_REVIEWED,
    READ_TAX_IDENTITY_LIST,
    READ_TAX_IDENTITY_PARTY_LIST,
    READ_ASSET_ACCOUNT_ROWS,
    READ_ASSET_EVENT_LIST,
    READ_ASSET_DISPOSAL_LIST,
    READ_ASSET_REVIEWED_POLICY,
    READ_ASSET_DEPRECIATION_HISTORY,
    READ_ASSET_LATEST_DEPRECIATION,
    READ_ASSET_RETAINED_POLICY_HASH,
    READ_ASSET_DIMENSION_VALUES,
    READ_REPORT_REVISION,
    READ_REPORT_PROFILE,
    READ_REPORT_PACKAGE_LIST,
    READ_REPORT_CLOSING_LIST,
    READ_REPORT_ACCOUNT_LIST,
    READ_REPORT_STATEMENT_HISTORY,
    READ_REPORT_PREVIOUS_PACKAGE,
    READ_REPORT_NEXT_EDITION,
    READ_REPORT_CHART,
    READ_REPORT_CHART_EXISTS,
    READ_REPORT_EXISTING_CLOSING,
    READ_REPORT_PERIOD,
    READ_REPORT_PACKAGE,
    READ_REPORT_YEAR_CLOSING,
    READ_REPORT_EQUITY_ACCOUNT,
    READ_WITHHOLDING_BANK_ACCOUNT,
    READ_WITHHOLDING_LIABILITY_ACCOUNT,
    READ_WITHHOLDING_INVOICE,
    READ_WITHHOLDING_CONFIGURED_OWNER,
    READ_WITHHOLDING_APPROVED_ASSESSMENT,
    READ_WITHHOLDING_CONSUMED_ASSESSMENT,
    READ_WITHHOLDING_PAYMENT_DOCUMENTS,
    READ_WITHHOLDING_WORKSPACE_IDENTITIES,
    READ_WITHHOLDING_REMIT_PACKAGE,
    READ_WITHHOLDING_REMIT_DOCUMENT,
    READ_WITHHOLDING_REMIT_JOURNAL_VALUE,
    READ_WITHHOLDING_REMIT_BANK_TXN,
    READ_WITHHOLDING_REMIT_PACKAGE_EDITION,
    READ_WITHHOLDING_REMIT_ROW,
    READ_WITHHOLDING_REMIT_PACKAGE_LIST,
    READ_WITHHOLDING_REMIT_BANK_CANDIDATES,
    READ_PLAN_ACCOUNTS,
    READ_PLAN_DIMENSION,
    READ_PLAN_BANK_ACCOUNT,
    READ_PLAN_EDITIONS,
    READ_PLAN_SNAPSHOTS,
    READ_PLAN_CATEGORY,
    READ_PLAN_EXPORT_ROW,
    READ_PLAN_SOURCE_SNAPSHOT,
    READ_CONTRACT_CUSTOMER,
    READ_CONTRACT_DIMENSIONS,
    READ_CONTRACT_DIMENSION_VALUE,
    READ_CONTRACT_TAX_CODE,
    READ_CONTRACT_BILLING_RUN,
    READ_CONTRACT_BILLING_EXISTS,
    READ_CONTRACT_BILL_SOURCE,
    READ_CONTRACT_POSTED_CORRECTION,
    READ_CONTRACT_POINT,
    READ_CONTRACT_CHART_POINT,
    READ_CONTRACT_SECONDARY_RULE,
    READ_CONTRACT_BILLED_WINDOW,
    READ_CONTRACT_POSTED_CREDIT,
    READ_CONTRACT_CHILD_BILL,
    READ_CONTRACT_RECOGNITION_EXISTS,
    READ_CONTRACT_BILL_CONTRACT_ID,
    READ_CONTRACT_RECOGNITION_INVOICE,
    READ_CONTRACT_OPEN_PERIOD,
    READ_CONTRACT_RECOGNITION_ITEM_EXISTS,
    READ_CONTRACT_RECOGNITION_ROW,
    READ_CONTRACT_POSTED_RECOGNITION_ROW,
    READ_CONTRACT_ZERO_BILL_ROW,
    READ_CONTRACT_PARENT_BILL_ROW,
    READ_CONTRACT_WORKSPACE_CONTRACTS,
    READ_CONTRACT_WORKSPACE_BILLS,
    READ_CONTRACT_WORKSPACE_RECOGNITIONS,
    READ_CONTRACT_WORKSPACE_ACCOUNTS,
    READ_CONTRACT_WORKSPACE_CUSTOMERS,
    READ_CONTRACT_WORKSPACE_CHARTS,
    READ_CONTRACT_WORKSPACE_PERIODS,
    READ_CONTRACT_WORKSPACE_CORRECTIONS,
    READ_INVOICE_REPORT_CHARTS,
    READ_INVOICE_ACCOUNTS,
    READ_INVOICE_LINE_HISTORY,
    READ_INVOICE_THAI_DOCUMENTS,
    READ_INVOICE_PAYMENT_REVERSAL,
    READ_INVOICE_OPEN_PERIODS,
    READ_INVOICE_STATEMENT_ROWS,
    READ_INVOICE_OPEN_INVOICES,
    READ_INVOICE2_INVOICE_SNAPSHOT,
    READ_INVOICE2_INVOICE_ALLOCATIONS,
    READ_INVOICE2_PAYMENTS,
    READ_INVOICE2_PAYMENT_ALLOCATIONS,
    READ_INVOICE2_BANK_CANDIDATES,
    READ_INVOICE2_BANK_ACCOUNTS,
    READ_INVOICE2_BANK_STATEMENT,
    READ_AI_POLICY,
    READ_AI_PROPOSAL_EXACT,
    READ_AI_CLAIMABLE,
    READ_AI_EVENTS,
    READ_AI_DUE_POLICIES,
    READ_AI_BANK_CANDIDATES,
    READ_AI_REPORT_CHARTS,
    READ_AI_PROPOSAL_BY_SOURCE,
    READ_ASSET_POLICY_RULE,
    READ_ASSET_POLICY_MAPPINGS,
    READ_ASSET_POLICY_POSTED_RUNS,
    READ_ASSET_POLICY_LEGACY,
    READ_ASSET_POLICY_WORKSPACE_ASSETS,
    READ_ASSET_POLICY_WORKSPACE_BOOKS,
    READ_ASSET_POLICY_DISPOSAL,
    READ_ASSET_POLICY_GAIN_LOSS,
    READ_ASSET_POLICY_ASSET,
    READ_ASSET_POLICY_DISPOSAL_PENDING,
    READ_ASSET_POLICY_EDITION_ROW,
    READ_ASSET_POLICY_LEGACY_COUNT,
    READ_ASSET_POLICY_RUN_PENDING,
    READ_ASSET_POLICY_OPEN_PERIOD,
    READ_ASSET_POLICY_RUN_ROW,
    READ_ASSET_POLICY_EDITION_PENDING,
    READ_ASSET_POLICY_WORKSPACE_POLICIES,
    READ_ASSET_POLICY_WORKSPACE_RUNS,
    READ_ASSET_POLICY_WORKSPACE_PERIODS,
    READ_ASSET_POLICY_DISPOSAL_ASSET,
    READ_FIN_COMMAND_EXISTS,
    READ_FIN_CHART_ROW,
    READ_FIN_ACCOUNT_ROW,
    READ_FIN_ACCOUNT_BY_CODE,
    READ_FIN_JOURNAL_DEBIT,
    READ_FIN_JOURNAL_ROW,
    READ_FIN_JOURNAL_LINES,
    READ_FIN_OPEN_PERIOD,
    READ_FIN2_ACCOUNT_INVOICE,
    READ_FIN2_BUSINESS_BILLED,
    READ_FIN2_EDITABLE_INVOICE,
    READ_FIN2_POSTABLE_INVOICE,
    READ_FIN2_INVOICE_CHART,
    READ_FIN2_SETTLED_MONEY,
    READ_FIN2_APPROVED_PAYMENT,
    READ_FIN2_FX_RUNS,
    READ_FIN3_BANK_ACCOUNT,
    READ_FIN3_PAID_PAYMENT,
    READ_FIN3_PAYMENT_ALLOCATIONS,
    READ_FIN3_CORRECTION_EXISTS,
    READ_FIN3_FX_RUN_PERIOD,
    READ_FIN3_PERIOD_BY_ID,
    READ_FIN3_BOOK_MAPPING,
    READ_FIN3_OTHER_ACCOUNTS,
    READ_FIN4_CUSTOMER_PARTY,
    READ_FIN4_REVENUE_CONTRACT_ROW,
    READ_FIN4_PAYMENT_ROW,
    READ_FIN4_ACTIVE_CHART_ROW,
    READ_FIN4_PERIOD_ROW,
    READ_FIN4_BANK_TXN_ROW,
    READ_FIN4_CONTROL_ACCOUNTS,
    READ_FIN4_BANK_CLOSING,
    READ_FIN4_LEDGER_SIGNED,
    READ_FIN5_PAYMENT_BANK_RECEIPTS,
    READ_FIN5_DRAFT_ACCOUNT_USAGE,
    READ_FIN5_CHART_CURRENCY,
    READ_FIN5_ACCOUNT_UNUSED,
    READ_FIN5_CONFIRMATION_PAYMENT,
    READ_FIN5_REALIZED_FX_ACCOUNTS,
    READ_FIN5_BANK_ACCOUNT,
    READ_FIN5_FX_EXPOSURE_ROWS,
    READ_FIN5_FX_CURRENCIES,
    READ_FIN5_CLOSE_SUBLEDGER,
    READ_TAX_REGISTER_RECONCILIATION_ROWS,
    READ_TAX_REGISTER_MISSING_SOURCES,
    READ_TAX_REGISTER_REPLACEMENT_ENTRIES,
    READ_TAX_REGISTER_WORKSPACE_ENTRIES,
    READ_TAX_REGISTER_WORKSPACE_CANDIDATES,
    READ_TAX_REGISTER_WORKSPACE_PACKAGES,
    READ_TAX_REGISTER_WORKSPACE_CORRECTIONS,
    READ_TAX_REGISTER_CORRECTION_DETAIL_ROWS,
    READ_TAX_REGISTER_ENTRY_HISTORY,
    READ_TAX_REGISTER_PACKAGE_EVENTS,
    READ_MONEY_SCALE,
    READ_MONEY_SETTINGS,
    READ_MONEY_PREFERENCE,
    READ_MONEY_CARRY_SOURCE,
    READ_MONEY_REVERSAL_SOURCE,
    READ_PROFILE_LIST,
    READ_PROFILE_APPROVED_EXISTS,
    READ_PROFILE_EVENTS,
    READ_WORKSPACE_DUE_AMOUNTS,
    READ_WORKSPACE_GENERIC_PAYMENTS,
    READ_WORKSPACE_SUPPLIER_BATCHES,
    READ_WORKSPACE_PARTIES,
    READ_WORKSPACE_PROFILE_COUNT,
    READ_WORKSPACE_CONTROL_COUNT,
    READ_RD_COMMERCE_SETTINGS_IMAGE,
    READ_RD_COMMERCE_SALES_DEFAULTS,
    READ_RD_COMMERCE_ORDER_ROW,
    READ_RD_COMMERCE_ORDER_LIST,
    READ_RD_COMMERCE_ORDER_WORK_LIST,
    READ_RD_COMMERCE_FULFILLMENT_LIST,
    READ_RD_COMMERCE_RETURN_LIST,
    READ_RD_COMMERCE_FULFILLMENT_ROW,
    READ_RD_COMMERCE_RETURN_ROW,
    READ_RD_COMMERCE_FULFILLMENT_JOURNAL,
    READ_RD_COMMERCE_RETURN_INVOICE,
    READ_RD_THAI_DOCUMENT_SEQUENCE,
    READ_RD_THAI_INVOICE_SOURCE,
    READ_RD_THAI_INVOICE_DOCUMENT_EXISTS,
    READ_RD_THAI_DOCUMENT_IDENTITIES,
    READ_RD_THAI_DOCUMENT_EXPORT,
    READ_CONSOLIDATION_ENTITIES,
    READ_CONSOLIDATION_PERIOD,
    READ_CONSOLIDATION_SNAPSHOT_ACCOUNTS,
    READ_CONSOLIDATION_ELIMINATION_ROW,
    READ_CONSOLIDATION_JOURNAL_LINE_COUNT,
    READ_CONSOLIDATION_RUN_DUPLICATE,
    READ_CONSOLIDATION_ELIMINATION_DETAIL,
    READ_INTERCOMPANY_ENTITIES,
    READ_INTERCOMPANY_JOURNAL,
    READ_INTERCOMPANY_WORKSPACE_ENTITIES,
    READ_INTERCOMPANY_AVAILABLE_COMPANIES,
    READ_INTERCOMPANY_EXISTING_ENTITY,
    READ_INTERCOMPANY_PREVIOUS_ACTOR,
    READ_BOOK_OPENING_BALANCES,
    READ_BOOK_SOURCE_POSTED_SINCE,
    READ_BOOK_SECONDARY_RULE_ACTIVE,
    READ_BOOK_POSTED_CHART,
    READ_BOOK_WORKSPACE_RULES,
    READ_BOOK_WORKSPACE_MAPPINGS,
    READ_BOOK_WORKSPACE_DEFINITIONS,
    READ_BOOK_WORKSPACE_VALUES,
    READ_BOOK_ACTIVE_CHARTS,
    READ_BOOK_WORKSPACE_ACCOUNTS,
    READ_BOOK_CHART_PAIR,
    READ_BOOK_CHAIN,
    READ_BOOK_PRIMARY_CHART_BY_RULE,
    READ_BOOK_OPEN_PERIOD,
    READ_BOOK_ACCOUNTS,
    READ_BOOK_MAPPING_CHANGED,
    READ_TAX_REGISTER_SOURCE_INVOICE,
    READ_TAX_REGISTER_SOURCE_BILLING_CREDIT,
    READ_WITHHOLDING_PREVIOUS_INCOME,
    READ_WITHHOLDING_ASSESSMENT_ROW,
    READ_WITHHOLDING_CONFIGURED_SUPPLIER,
    READ_WITHHOLDING_WORKSPACE_INVOICES,
    READ_REFUND_BANK_EXPORT_RECEIPT,
    READ_REFUND_BANK_TRANSACTION_COUNT,
    READ_REFUND_BANK_MAPPINGS,
    READ_GROUP_EDITION_SOURCE_REGISTRATION,
    READ_GROUP_EDITION_SOURCE_OWNERSHIP,
    READ_GROUP_EDITION_SOURCE_CALC,
    READ_GROUP_EDITION_SOURCE_CALC_CURRENCY,
    READ_INSTRUMENT_BANK,
    READ_INSTRUMENT_WORKSPACE_BANK,
    READ_COMMERCE_JOURNAL_LINES,
    READ_COMMERCE_JOURNAL_LINE_NET,
    READ_COMMERCE_SUPPLIER_INSTRUCTION,
    READ_COLLECTION_INVOICE_ROW,
    READ_COLLECTION_EXISTING_STAGE,
    READ_COLLECTION_CASE_BY_ID,
    READ_COLLECTION_CASE_CHILD,
    READ_COLLECTION_CASE_DELIVERY,
    READ_PAYROLL_PAYMENT_BATCH_INVOICE,
    READ_PAYROLL_PAYABLES,
    READ_COMMERCE_INVOICE_ROW,
    READ_COMMERCE_JOURNAL_POSTED,
    READ_COMMERCE_BANK_ACCOUNT,
    READ_REFUND_INSTRUCTION_POINT,
    READ_REFUND_WORKSPACE_INSTRUCTIONS,
    READ_DOCUMENT_COMMAND_RECEIPT_EXISTS,
    READ_DOCUMENT_SOURCE_TYPE,
    READ_COLLECTION_BANK_OPENING,
    READ_PAYROLL_PAYMENT_BATCH_TRANSACTION,
    READ_DOCUMENT_LEGACY_FIELD_JOURNAL,
    READ_REFUND_BANK_RETAINED_RECEIPT,
    READ_REFUND_BANK_MARKED_INSTRUCTION,
    READ_ACCRUAL_EXISTING_RUN,
    READ_ACCRUAL_RUN_ROW,
    READ_INSTRUMENT_HISTORY,
    READ_INSTRUMENT_DRAFT_CHILD_EDITION,
    READ_REFUND_BANK_ACCOUNT_ROW,
    READ_REFUND_BANK_CHART_ROW,
    READ_ACCRUAL_SCHEDULE_POINT,
    READ_ASSET_ROW,
    READ_ASSET_DISPOSAL_ROW,
    READ_INSTRUMENT_EDITION_ROW,
    READ_INSTRUMENT_RUN_ROW,
    READ_INSTRUMENT_CHART_POINT,
    READ_ASSET_DEPRECIATIONS,
    READ_SECONDARY_CHART_RULE_APPROVED,
    READ_ACTIVE_ACCOUNT_LIST,
    READ_ACTIVE_ACCOUNT_CHART_ID,
    READ_COMMERCE_GOODS_JOURNAL_LINES,
    READ_INVENTORY_CONSUMPTION_POSTING_CONFIG,
    READ_DUE_WORKSPACE_OPEN,
    READ_DUE_WORKSPACE_SCOPED,
    READ_DUE_CANDIDATES_OPEN,
    READ_DUE_CANDIDATES_SCOPED,
    READ_COMMERCE_OPEN_PERIODS,
    READ_COMMERCE_ACTIVE_PARTIES,
    READ_REFUND_FX_ACCOUNTS,
    READ_REFUND_WORKSPACE_FX_ACCOUNTS,
    READ_WITHHOLDING_REMITTED,
    READ_REFUND_BANK_IMPORT_REPLAY,
    READ_REFUND_BANK_INSTRUCTION_MARKER,
    READ_REFUND_CONFIRM_REPLAY,
    READ_ACCRUAL_OPEN_PERIODS,
    READ_ACCRUAL_SCHEDULE_DETAIL,
    READ_ACCRUAL_RUN_DETAIL,
    READ_ASSET_REFERENCE_LIST,
    READ_ASSET_DRAFT_DISPOSAL,
    READ_COMMERCE_ACCOUNT_PROBE,
    READ_REFUND_ACTIVE_CHART_CURRENCY,
    READ_AI_DAILY_EXISTS,
    READ_AI_SCAN_INVOICES,
    READ_AI_PROPOSAL_LIST,
    READ_BOOK_ADJ_CHART_LIST,
    READ_BOOK_ADJ_ACCOUNT_OPTIONS,
    READ_BOOK_ADJ_POSTED_JOURNALS,
    READ_BOOK_ADJ_OPEN_PERIODS,
    READ_BOOK_ADJ_JOURNAL_ROW,
    READ_BOOK_ADJ_WORKSPACE_LIST,
    READ_BOOK_ADJUSTMENT_ACCOUNTS,
    READ_BILLING_CORRECTION_INVOICE_ROW,
    READ_BILLING_CORRECTION_RECOGNITION_RUNS,
    READ_BILLING_CORRECTION_JOURNAL_LINES,
    READ_BILLING_CORRECTION_ALLOCATIONS,
    READ_BILLING_CORRECTION_POINT,
    READ_BILLING_CORRECTION_EXISTS,
    READ_ENGINE_RUN_COUNTS,
    READ_ENGINE_POLICY_APPROVED,
    READ_ENGINE_RUN_EVENTS,
    READ_ENGINE_RUN_LIST,
    READ_REPORTING_SOURCE_LINES,
    READ_GROUP_EDITION_OWNERSHIP,
    READ_GROUP_EDITION_APPROVED_RUNS,
    READ_INTERCOMPANY_PAIR_LINES,
    READ_OPENING_JOURNAL_EXISTS,
    READ_TAX_SOURCE_VERSION_INVOICE,
    READ_TAX_SOURCE_VERSION_BILLING,
    READ_WITHHOLDING_WORKSPACE_ACCOUNTS,
    READ_INSTRUMENT_PENDING_RUNS,
    READ_INSTRUMENT_LATER_RUNS,
    READ_INSTRUMENT_EDITION_LIST,
    READ_INSTRUMENT_RUN_LIST,
    READ_INSTRUMENT_ACCOUNT_OPTIONS,
    READ_ASSET_PERIOD_OPTIONS,
    READ_ASSET_DIMENSION_OPTIONS,
    READ_INVOICE_WORKSPACE_ACCOUNTS,
    READ_BANK_CSV_MAPPING_LIST,
    READ_WORKSPACE_CHART_LIST,
    READ_RECORD_ACCOUNT_LIST,
    READ_RECORD_PERIOD_LIST,
    READ_COMPANY_TOOL_LIST,
    READ_SUPPLIER_CORRECTION_ORIGINAL_PROBE,
    READ_SUPPLIER_CORRECTION_CREATED_RECEIPT,
    READ_SUPPLIER_CORRECTION_PAYMENT_ROW,
    READ_SUPPLIER_CORRECTION_RECEIPT_REPLAY,
    READ_SUPPLIER_CORRECTION_BANK_PROBE,
    READ_SUPPLIER_CORRECTION_PENDING_PROBE,
    READ_SUPPLIER_CORRECTION_CAPTURED_PAYMENT,
    READ_AI_SOURCE_INVOICE_CHART,
    READ_AI_SOURCE_INVOICE_ACCOUNTS,
    READ_AI_SOURCE_COMPATIBLE_PAYMENTS,
    READ_AI_SOURCE_PERIOD_VERSION,
    READ_AI_SOURCE_REPORT_CHART,
    READ_ASSET_CARRYING_RUNS,
    READ_ASSET_CARRYING_OPENING_RULE,
    READ_ASSET_CARRYING_MAPPED_OPENING,
    READ_ASSET_CARRYING_JOURNAL_LINES,
    READ_ASSET_CARRYING_POSTINGS,
    READ_ASSET_CARRYING_ADJUSTMENTS,
    READ_INVOICE_WORK_ROWS,
    READ_INVOICE_PAYMENT_POINT,
    READ_INVOICE_RELEASED_PAYMENTS,
    READ_HOSPITALITY_TAX_DOCUMENT,
    READ_HOSPITALITY_TAX_DOCUMENTS,
    READ_INVOICE_LINE_PARTY,
    READ_INVOICE_LINE_BILLING_CONTENT,
    READ_COMPANY_TOOL_ENABLED,
    READ_ASSET_JOURNAL_IDS,
    READ_ASSET_FINANCIAL_INVALID,
    READ_COMMERCE_EDITED_PARTY_KIND,
    READ_COMMERCE_POSTING_CHARTS,
    READ_COMMERCE_POSTING_ACCOUNTS,
    READ_STARTER_CHART_EXISTS,
    READ_PMS_IMPORT_RECEIVABLE_COUNT,
    READ_PMS_IMPORT_ACCOUNT_BALANCE,
    READ_BETA_AI_USAGE_COUNT,
    READ_CUSTOMER_RECEIPT_ALLOCATIONS,
    READ_APPROVED_SALES_DEFAULTS,
    READ_CRM_ATTACHMENT_CUSTOMER_IMAGE,
    READ_ASSET_UNIT_COMMAND_RECEIPT,
    READ_EXPENSE_NATIVE_SNAPSHOT,
    READ_ACCRUAL_ACCOUNT_PAIR,
    READ_GROUP_OWNERSHIP_SOURCE_OVERLAP,
    READ_DUE_DRAFT_ROW,
    READ_ASSET_OPTIONS_ACCOUNTS,
    READ_ASSET_DISPOSAL_ACCOUNTS,
    READ_WITHHOLDING_WORKSPACE_ASSESSMENTS,
    READ_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT,
    READ_WITHHOLDING_WORKSPACE_DOCUMENTS,
    READ_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT,
    READ_TAX_REGISTER_SOURCE_COMMERCE_RETURN,
    READ_REFUND_OBLIGATION_POINT_OBLIGATION,
    READ_REFUND_BANK_DUPLICATE_MARKER,
    READ_PLAN_ACTUAL,
    READ_PLAN_LEDGER,
    READ_PLAN_BUDGET_SOURCE,
    READ_PAYROLL_REMITTANCE_CREDITS,
    READ_PAYROLL_REMITTANCE_BANK_TRANSACTION,
    READ_PAYROLL_REMITTANCE_BANK_ACCOUNT,
    READ_PAYROLL_OTHER_JOURNAL_IMAGE,
    READ_PAYROLL_OTHER_BANK_EVIDENCE,
    READ_COMMERCE_RETURN_INVOICE_CONTROL,
    READ_COMMERCE_RETURN_TRANSACTION_TOTAL,
    READ_COMMERCE_RETURN_JOURNAL_LINES,
    READ_LANDED_COST_CREDIT_ACCOUNTS,
    READ_LANDED_COST_CREDIT_ACCOUNT,
    READ_OWNED_REVERSAL_SOURCE_JOURNAL,
    READ_LANDED_COST_RECEIPT_JOURNAL,
    READ_TRANSIT_OPEN_PERIODS,
    READ_TRANSIT_LOSS_ACCOUNTS,
    READ_SALES_EDITOR_CUSTOMERS,
    READ_SALES_POSTING_DEFAULTS,
    READ_SALES_POSTING_PARTIES,
    READ_SALES_LINE_INVOICE_ACCOUNTS,
    READ_PMS_ROLLOUT_FINANCE_READY,
    READ_INVOICE_PAYMENT_NATIVE_MARKER,
    READ_SERVICE_NO_CHARGE_SCHEMA,
    READ_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS,
    READ_EXPANSION_WORK_CLOSE_PERIODS,
    READ_GROUP_EDITION_CONTENT,
    READ_POS_STARTUP_CHART,
    READ_POS_STARTUP_ACCOUNTS,
    READ_RECORD_PRESENTATION_JOURNAL_POINT,
    READ_DOCUMENT_SERVICE_PARTS_JOURNAL,
    READ_TAX_SIGNATURE_APPROVAL,
    READ_CUSTOMER_PARTY_DIRECTORY,
    READ_CUSTOMER_PARTY,
    READ_RD_BANK_MATCH_GROUP_ROW,
    READ_RD_BANK_CSV_MAPPING_ROW,
    READ_RD_RECORD_HISTORICAL_INVOICES,
    READ_RD_RECORD_BANK_ACCOUNTS,
    READ_RD_EXPANSION_INSTRUMENT_ROW,
    READ_RD_EXPANSION_INSTRUMENT_RUN_ROW,
    READ_RD_EXPANSION_ASSET_POLICY_ROW,
    READ_RD_EXPANSION_ASSET_POLICY_RUN_ROW,
    READ_FINANCE_RD_CUSTOMER_AUTHORITY_IDENTITY,
    READ_FINANCE_RD_CUSTOMER_AUTHORITY_DUPLICATES,
    READ_FINANCE_RD_POLICY_SUPPLIER_BILL_DESCRIPTOR,
    READ_FINANCE_RD_PAYROLL_PAYSLIP_POSTING,
    READ_FINANCE_RD_PRODUCTION_COMMAND_ACCOUNTS,
    READ_FINANCE_RD_LEGACY_ATTACHMENT_INVOICE_PAYMENT,
    READ_FINANCE_RD_CLEARANCE_INVOICE_DOCUMENT,
    READ_FINANCE_RD_CLEARANCE_JOURNAL_DOCUMENT,
    READ_FINANCE_RD_STARTER_OVERLAPPING_PERIOD,
    READ_FINANCE_RD_JOURNAL_CLOSED_PERIOD_COVER,
    READ_FINANCE_RD_ASSET_POLICY_ACCOUNTS,
    READ_FINANCE_RD_INSTRUMENT_ACCOUNTS,
    READ_FINANCE_RD_ACCOUNTING_PROFILE_ACTIVE_CHART,
    READ_FINANCE_RD_ACCOUNTING_PROFILE_ROW,
    READ_FINANCE_RD_ACCOUNTING_PROFILE_CHART_EXISTS,
    READ_FINANCE_RD_BANK_TRANSACTION_STATEMENT,
    READ_FINANCE_RD_PAYROLL_FINAL_PAY_CANCELLATION_MONEY,
    READ_FINANCE_RD_PAYROLL_OTHER_MONEY_IMAGE,
    READ_FINANCE_RD_MARKETING_EXPENSE_SOURCES,
    READ_FINANCE_RD_COMMERCE_PARTY_KIND,
    READ_FINANCE_RD_COMMERCE_FX_ACCOUNTS,
    READ_FINANCE_RD_DOC_PREVIEW_INVOICE,
    READ_FINANCE_RD_DOC_PREVIEW_CUSTOMER,
    READ_FINANCE_RD_MONEY_SCALES,
    READ_FINANCE_RD_MONEY_SCALES_IN,
    READ_FINANCE_RD_EXPENSE_POSTING_SETUP_STATE,
    READ_FINANCE_RD_ACCRUAL_SCHEDULE_ROWS,
    READ_FINANCE_RD_ACCRUAL_RUN_ROWS,
    READ_FINANCE_RD_REFUND_INSTRUCTIONS,
    READ_FINANCE_RD_REFUND_INSTRUCTION_SIBLINGS,
    READ_FINANCE_RD_LEGAL_INVOICE_ATTACHMENT_IMAGE,
    READ_FINANCE_RD_REFUND_OBLIGATION_EVIDENCE,
    READ_FINANCE_RD_REFUND_REFERENCE_MONEY_SETTINGS,
    READ_FINANCE_RD_REFUND_REFERENCE_CURRENCY_SCALES,
    READ_FINANCE_RD_REFUND_REFERENCE_FX_RATES,
    READ_FINANCE_RD_REFUND_REFERENCE_BOOK_RULES,
    READ_FINANCE_RD_INVENTORY_ATTACHMENT_IMAGE,
    READ_FINANCE_RD_COMMERCE_ATTACHMENT_IMAGE,
    READ_FINANCE_RD_PAYROLL_ACCOUNTS_BY_CHARTS,
    READ_FINANCE_RD_PAYROLL_MAPPING_ACCOUNTS,
    READ_FINANCE_RD_PAYROLL_ACCRUAL_ACCOUNTS,
    READ_FINANCE_RD_PAYROLL_BATCH_BANK_ACCOUNT,
    READ_FINANCE_RD_PAYROLL_BATCH_POSTING,
    READ_FINANCE_RD_PAYROLL_CONFIRM_BANK_ACCOUNT,
    READ_FINANCE_RD_PAYROLL_OPEN_PERIOD_LIST,
    READ_FINANCE_RD_PAYROLL_POST_PERIODS,
    READ_FINANCE_RD_PAYROLL_POST_NEXT,
    READ_FINANCE_RD_PAYROLL_POST_EFFECT,
    READ_FINANCE_RD_PAYROLL_CHART_BASE_CURRENCY,
    READ_FINANCE_RD_PAYROLL_CONFIRM_PERIODS,
    READ_FINANCE_RD_ASSET_DISPOSAL_ASSET_ID,
    READ_FINANCE_RD_ACCOUNT_CHART_ID,
    READ_FINANCE_RD_ECOMMERCE_CUSTOMER_CANDIDATES,
    READ_FINANCE_RD_PAYROLL_RECOVERY_CHART,
    READ_FINANCE_RD_WORKFLOW_JOURNAL_POSTED_BY,
    READ_FINANCE_RD_SOURCE_ACCESS_SCOPE,
    READ_FINANCE_RD_COMMAND_RECEIPT_EXISTS,
    READ_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_SEARCH,
    READ_FINANCE_RD_EXECUTIVE_INVOICE_EVIDENCE_POINT,
    READ_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_SEARCH,
    READ_FINANCE_RD_EXECUTIVE_CLOSE_BLOCKER_POINT,
    READ_FINANCE_RD_SALES_WORKSPACE_SUMMARY,
    READ_FINANCE_RD_SALES_WORKSPACE_RECEIVED,
    READ_FINANCE_RD_SALES_COMPLETION_RECEIPT,
    READ_FINANCE_RD_SALES_CUSTOMER_RECEIPTS,
    READ_INVOICE_CHART_EXISTS,
    READ_INVOICE_PERIOD_EXISTS,
    READ_INVOICE_PERIOD_DATES,
    READ_INVOICE_OPEN_PERIOD_LIST,
    READ_INVOICE_WORKSPACE_PARTIES,
    READ_LEDGER_DIMENSIONS,
    READ_LEDGER_DIMENSION_VALUES,
    READ_ACTIVE_ACCOUNT_CATEGORY_PROBE,
    READ_SETTLEMENT_INVOICE_SHARE,
    READ_POSTING_PREREQ_PERIODS,
    READ_POSTING_PREREQ_FX_RATES,
    READ_POSTING_PREREQ_MONEY_IMAGE,
    READ_POSTING_RECEIPT_RECORD,
    READ_POSTING_RECEIPT_IMAGE,
    READ_FINANCE_RECEIPT_IMAGE,
    READ_COMMAND_RECEIPT_RECORD_IMAGE,
    READ_OPEN_PERIOD_IDS,
    READ_ENGINE_PERIOD_EXISTS,
    READ_ENGINE_CALCULATION_RUN,
    READ_ENGINE_PERIOD,
    READ_PLAN_EDITION_POINT,
    READ_PLAN_EDITION_APPROVED_POINT,
    READ_THAI_DOCUMENT_POINT,
    READ_CHART_IMAGE,
    READ_ACTIVE_CHART_BASE_CURRENCY,
    READ_ASSIGNMENT_VERSION,
    READ_LEDGER_JOURNAL,
    READ_LEDGER_JOURNAL_LINES,
    READ_LEDGER_DRAFT_HISTORY,
    READ_MONEY_SETTINGS_IMAGE,
    READ_MONEY_TXN_SNAPSHOT_SOURCE,
    READ_BOOK_ADJUSTMENT_ROW,
    READ_SUPPLIER_BATCH_IMAGE,
    READ_THAI_DOCUMENT_CHANGE_ROW,
    READ_GROUP_CALC_RUN_PREPARED,
    READ_INTERCOMPANY_JOURNAL_POSTED,
    READ_ASSETS_FINANCIAL_REFERENCE_IMAGE,
    READ_SALES_SERVICE_REFERENCE_IMAGE,
    READ_PAYROLL_JOURNAL_LINE_IMAGE,
    READ_MANUFACTURING_EXISTING_POSTING_IMAGE,
    READ_TAX_FAMILY_EVIDENCE,
    READ_TAX_REGISTER_JSON,
    READ_SUPPLIER_INSTRUCTION_PAYMENT,
    READ_SUPPLIER_INSTRUCTION_BATCH,
    READ_PAYMENT_ALLOCATIONS,
    READ_PAYMENT_REVERSALS,
    READ_SUPPLIER_PURCHASE_OWNED,
    READ_SUPPLIER_PAYMENT_NATIVE,
    READ_BANK_CSV_COLUMNS,
    READ_ACCOUNT_CURRENCY,
    READ_BANK_CASH_JOURNAL_LINE,
    READ_THAI_PARTY_FROM_PAYMENT,
    READ_THAI_PARTY_FROM_INVOICE,
    READ_THAI_PARTY_STATUS_PAYMENT,
    READ_THAI_PARTY_STATUS_INVOICE,
    READ_GROUP_ENTITIES_PAIR,
    READ_GROUP_ENTITIES_ACTIVE,
    READ_GROUP_ENTITY_HOLDING_COMPANY,
    READ_INTERCOMPANY_PAIR_POINT,
    READ_INTERCOMPANY_PAIR_POINT_ENFORCED,
    READ_INTERCOMPANY_PAIR_WORKSPACE,
    READ_INTERCOMPANY_PAIR_WORKSPACE_ENFORCED,
    READ_INTERCOMPANY_POINT,
    READ_INTERCOMPANY_POINT_ENFORCED,
    READ_INTERCOMPANY_WORKSPACE,
    READ_INTERCOMPANY_WORKSPACE_ENFORCED,
    READ_GROUP_OWNERSHIP_ROW,
    READ_GROUP_OWNERSHIP_ROW_ENFORCED,
    READ_GROUP_ACQUISITION_ROW,
    READ_GROUP_ACQUISITION_ROW_ENFORCED,
    READ_GROUP_OWNERSHIP_LIST,
    READ_GROUP_OWNERSHIP_LIST_ENFORCED,
    READ_GROUP_ACQUISITION_LIST,
    READ_GROUP_ACQUISITION_LIST_ENFORCED,
    READ_GROUP_EDITION_SOURCE_PERIODS,
    READ_GROUP_EDITION_SOURCE_LINES,
    READ_GROUP_EDITION_SOURCE_PAIR,
    READ_GROUP_EDITION_SOURCE_ACQUISITION,
    READ_GROUP_EDITION_SOURCE_EFFECT,
    READ_GROUP_EDITION_POINT,
    READ_GROUP_EDITION_POINT_ENFORCED,
    READ_GROUP_EDITION_LIST,
    READ_GROUP_EDITION_LIST_ENFORCED,
    READ_GROUP_EDITION_CHARTS,
    READ_GROUP_EDITION_CHARTS_ENFORCED,
    READ_GROUP_EDITION_PERIODS,
    READ_GROUP_EDITION_PERIODS_ENFORCED,
    READ_GROUP_EDITION_ACCOUNTS,
    READ_GROUP_EDITION_ACCOUNTS_ENFORCED,
    READ_GROUP_EDITION_JOURNALS,
    READ_GROUP_EDITION_JOURNALS_ENFORCED,
    READ_CONSOLIDATION_RUN_LIST,
    READ_CONSOLIDATION_RUN_LIST_ENFORCED,
    READ_CONSOLIDATION_ELIM_HOLDING,
    READ_CONSOLIDATION_ELIM_HOLDING_ENFORCED,
    READ_CONSOLIDATION_ACCOUNTS_CHART,
    READ_CONSOLIDATION_ACCOUNTS_CHART_ENFORCED,
    READ_CONSOLIDATION_ACCOUNTS_IDS,
    READ_CONSOLIDATION_ACCOUNTS_IDS_ENFORCED,
    READ_CONSOLIDATION_INTERCOMPANY_LIST,
    READ_CONSOLIDATION_INTERCOMPANY_LIST_ENFORCED,
    READ_CONSOLIDATION_RUN_BY_ID,
    READ_CONSOLIDATION_RUN_BY_ID_ENFORCED,
    READ_CONSOLIDATION_INTERCOMPANY_ROW,
    READ_CONSOLIDATION_INTERCOMPANY_ROW_ENFORCED,
    READ_CONSOLIDATION_ELIM_RUN,
    READ_CONSOLIDATION_ELIM_RUN_ENFORCED,
    READ_HOSPITALITY_TAX_INVOICE_VIEW,
    READ_COUNT_FUNCTIONAL_CURRENCY,
    READ_COUNT_VARIANCE_CONFIG,
    READ_LANDED_COST_POSTED_RECEIPT,
    READ_LANDED_COST_SOURCE_RECEIPT,
    READ_JOURNAL_ACTIVE_ACCOUNT_IDS,
    READ_GROUP_ENTITY_IDS,
    READ_GROUP_ENTITY_ACTIVE,
    READ_GROUP_PURCHASE_OWNERSHIP_ROW,
    READ_GROUP_PURCHASE_ACQUISITION_ROW,
    READ_GROUP_PURCHASE_PAIR_COMPANIES,
    READ_GROUP_PURCHASE_INTERCOMPANY_COMPANIES,
    READ_PMS_RECEIPT_CREDITS,
    READ_PMS_JOURNAL_LINES,
    READ_PMS_BANK_TRANSACTIONS,
    READ_PMS_REVENUE_ACCOUNT,
    READ_PMS_OVERVIEW_LEDGER,
    READ_PMS_OVERVIEW_EXCEPTIONS,
    READ_PMS_OVERVIEW_DOCUMENTS,
    READ_SALES_REVERSAL_SOURCE,
    READ_SALES_REVERSAL_RECEIPT,
    READ_SALES_REVERSAL_EXISTS,
    READ_SUPPLIER_CORRECTION_SOURCE,
    READ_SUPPLIER_CORRECTION_CANDIDATES,
    READ_SUPPLIER_CORRECTION_PREPARED,
    READ_LEDGER_ACCOUNT_REFERENCES,
    READ_LEDGER_PERIOD_REFERENCES,
    READ_LEDGER_JOURNALS_PAGED,
    READ_LEDGER_JOURNALS,
    READ_WORKFLOW_DOCUMENT_INVOICE,
    READ_WORKFLOW_DOCUMENT_JOURNAL,
    READ_WORKFLOW_PAGE_INVOICE,
    READ_WORKFLOW_PAGE_JOURNAL,
    READ_WORKFLOW_REFERENCE_INVOICE,
    READ_WORKFLOW_REFERENCE_JOURNAL,
    READ_TAX_SIGNATURE_IDENTITY_IMAGE,
    READ_TAX_SIGNATURE_APPROVAL_IMAGE,
    READ_TAX_SIGNATURE_IDENTITY_VERSION,
    READ_TAX_SIGNATURE_ACTOR_SCOPE,
    READ_TAX_SIGNATURE_ACTOR_SCOPE_CONTEXT,
    READ_REFUND_BANK_PLAIN,
    READ_REFUND_BANK_RELEVANT,
    READ_REFUND_OBLIGATION_WORK,
    READ_REFUND_OBLIGATION_ALL,
    READ_REFUND_OBLIGATION_PAGE,
    READ_INVOICE_BANK_STATEMENTS_PAGED,
    READ_INVOICE_BANK_STATEMENTS,
    READ_INVOICE_BANK_TRANSACTIONS_PAGED,
    READ_INVOICE_BANK_TRANSACTIONS,
    READ_INVOICE_TRIAL_BALANCE,
    READ_ACQUISITION_SOURCE_EFFECT,
    READ_CONSOLIDATION_PROPOSED_PENDING,
    READ_CONSOLIDATION_UNPOSTED_PENDING,
    READ_MONEY_INVOICE_SNAPSHOT_EXISTS,
    READ_MONEY_PAYMENT_SNAPSHOT_EXISTS,
    READ_ADJUSTMENT_ACCOUNTS,
    READ_THAI_DOCUMENT_EVENTS,
    READ_THAI_DOCUMENT_CHANGES,
    READ_SALES_DOCUMENT_NUMBER_INV,
    READ_AI_PROPOSAL_POINT,
    READ_AI_PROPOSAL_DRAFT,
    READ_AI_PROPOSAL_INVOICE,
    READ_ASSET_OPENING_BALANCE,
    READ_PLAN_EDITION_PARENT,
    READ_DUE_DRAFT_KIND,
    READ_INVOICE_ASSET_ACCOUNTS,
    READ_WORKSPACE_PENDING_VAT,
    READ_WORKSPACE_REFUNDS,
    READ_AI_QUOTA,
    READ_DUE_SOURCE_BILLING,
    READ_DUE_SOURCE_RECOGNITION,
    READ_DUE_SOURCE_ASSET,
    READ_DUE_SOURCE_INSTRUMENT,
    READ_INITIAL_STOCK_COUNT_IMAGE,
    READ_WITHHOLDING_MONTHLY_ROWS,
    READ_CUSTOMER_RECEIPT_BY_PAYMENT_COMPANY,
    READ_CUSTOMER_RECEIPT_BY_PAYMENT,
    READ_SALES_DOCUMENT_NUMBER_RC,
    READ_WORKSPACE_WORKBENCH_COUNTERS,
    READ_SALES_GOODS_SETTINGS_IMAGE,
    READ_SALES_GOODS_POSTING_HISTORY,
    READ_FINANCE_RD_DOCUMENT_INITIAL_STOCK_MARKED,
    READ_FINANCE_RD_PMS_DAY_MISSING_DIRECT_INVOICES,
    READ_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_TWO,
    READ_FINANCE_RD_INVOICE_ACCOUNTS_IDS,
    READ_FINANCE_RD_INVOICES_IDS,
    READ_FINANCE_RD_CONFIRMATION_ACCOUNTS_IDS,
    READ_FINANCE_RD_EXPORTED_PAYMENTS_IDS,
    READ_FINANCE_RD_SALES_DEFAULT_ACCOUNTS_THREE,
    READ_FINANCE_RD_PMS_DAY_UNMATCHED_TRANSFERS,
    READ_FINANCE_RD_PMS_DAY_UNMATCHED_HOTEL_TRANSFERS,
    READ_FINANCE_RD_PMS_DAY_STOCK_LEDGER,
    READ_FINANCE_RD_DOCUMENT_SERVICE_STOCK_GUARD,
    READ_FINANCE_RD_DOCUMENT_POS_STOCK_GUARD,
    READ_FINANCE_RD_DOCUMENT_MANUFACTURING_STOCK_GUARD,
    READ_FINANCE_RD_DOCUMENT_SALES_STOCK_GUARD,
];

/// Whether a discriminator is an owner read kind (never a write kind).
pub fn is_read(kind: &str) -> bool {
    read_statement(kind).is_some()
}

/// Resolve an owner read kind to its planned statement.
pub fn read_statement(kind: &str) -> Option<&'static NativeReadStatement> {
    READS.iter().find(|s| s.kind == kind)
}

pub struct NativeFinanceGuard { pub kind: &'static str, pub condition: &'static str, pub bind_count: usize }

pub const FINANCE_GUARD_ACCOUNT_VERSION_5: &str = "finance_guard_account_version_5";
const GUARD_FINANCE_GUARD_ACCOUNT_VERSION_5: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNT_VERSION_5, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND chart_id=? AND company_id=? AND status=? AND version=?)", bind_count: 5 };
pub const FINANCE_GUARD_ACCOUNT_VERSION_3: &str = "finance_guard_account_version_3";
const GUARD_FINANCE_GUARD_ACCOUNT_VERSION_3: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNT_VERSION_3, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_ACCOUNT_NEW: &str = "finance_guard_account_new";
const GUARD_FINANCE_GUARD_ACCOUNT_NEW: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNT_NEW, condition: "NOT EXISTS(SELECT 1 FROM finance_accounts WHERE chart_id=? AND code=?)", bind_count: 2 };
pub const FINANCE_GUARD_JOURNAL_EDITABLE: &str = "finance_guard_journal_editable";
const GUARD_FINANCE_GUARD_JOURNAL_EDITABLE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_EDITABLE, condition: "EXISTS(SELECT 1 FROM finance_journals WHERE id=? AND company_id=? AND version=? AND status IN ('draft','in_review'))", bind_count: 3 };
pub const FINANCE_GUARD_JOURNAL_BALANCED: &str = "finance_guard_journal_balanced";
const GUARD_FINANCE_GUARD_JOURNAL_BALANCED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_BALANCED, condition: "(SELECT COUNT(*)>=2 AND SUM(base_debit_minor)=SUM(base_credit_minor) AND SUM(debit_minor)=SUM(credit_minor) FROM finance_journal_lines WHERE journal_id=?)", bind_count: 1 };
pub const FINANCE_GUARD_PAYMENT_SETTLED: &str = "finance_guard_payment_settled";
const GUARD_FINANCE_GUARD_PAYMENT_SETTLED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_SETTLED, condition: "EXISTS(SELECT 1 FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id WHERE p.id=? AND p.company_id=? AND p.version=? AND p.status='settled' AND j.status='posted')", bind_count: 3 };
pub const FINANCE_GUARD_PAYMENT_BANK_MATCH: &str = "finance_guard_payment_bank_match";
const GUARD_FINANCE_GUARD_PAYMENT_BANK_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_BANK_MATCH, condition: "(SELECT COUNT(*) FROM finance_bank_transactions WHERE company_id=? AND matched_type='payment' AND matched_id=? AND match_status='matched')<=1", bind_count: 2 };
pub const FINANCE_GUARD_PAYMENT_NOT_REVERSED: &str = "finance_guard_payment_not_reversed";
const GUARD_FINANCE_GUARD_PAYMENT_NOT_REVERSED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_NOT_REVERSED, condition: "NOT EXISTS(SELECT 1 FROM finance_payment_reversals WHERE payment_id=?)", bind_count: 1 };
pub const FINANCE_GUARD_PAYMENT_CREDITED_SOURCE: &str = "finance_guard_payment_credited_source";
const GUARD_FINANCE_GUARD_PAYMENT_CREDITED_SOURCE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_CREDITED_SOURCE, condition: "NOT EXISTS(SELECT 1 FROM finance_billing_corrections c JOIN finance_allocations a ON a.invoice_id=c.invoice_id WHERE a.payment_id=? AND c.company_id=? AND c.status='posted')", bind_count: 2 };

pub const FINANCE_GUARD_JOURNAL_ACTIVE_ACCOUNTS: &str = "finance_guard_journal_active_accounts";
const GUARD_FINANCE_GUARD_JOURNAL_ACTIVE_ACCOUNTS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_ACTIVE_ACCOUNTS, condition: "NOT EXISTS(SELECT 1 FROM finance_journal_lines l LEFT JOIN finance_accounts a ON a.id=l.account_id AND a.company_id=? AND a.chart_id=? LEFT JOIN finance_charts c ON c.id=a.chart_id WHERE l.journal_id=? AND (a.id IS NULL OR a.status!='active' OR a.currency NOT IN (?,c.base_currency)))", bind_count: 4 };
pub const FINANCE_GUARD_JOURNAL_OPENING_SUBLEDGERS: &str = "finance_guard_journal_opening_subledgers";
const GUARD_FINANCE_GUARD_JOURNAL_OPENING_SUBLEDGERS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_OPENING_SUBLEDGERS, condition: "NOT EXISTS(SELECT 1 FROM finance_invoices WHERE company_id=? AND source_type='opening_import' AND source_id=? AND (status!='draft' OR journal_id!=?))", bind_count: 3 };
pub const FINANCE_GUARD_INVOICE_DRAFT_STANDALONE: &str = "finance_guard_invoice_draft_standalone";
const GUARD_FINANCE_GUARD_INVOICE_DRAFT_STANDALONE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_DRAFT_STANDALONE, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND status='draft' AND version=? AND source_type='standalone')", bind_count: 3 };
pub const FINANCE_GUARD_INVOICE_DRAFT_STATUS: &str = "finance_guard_invoice_draft_status";
const GUARD_FINANCE_GUARD_INVOICE_DRAFT_STATUS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_DRAFT_STATUS, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_PAYMENT_RELEASED_VERSION: &str = "finance_guard_payment_released_version";
const GUARD_FINANCE_GUARD_PAYMENT_RELEASED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_RELEASED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND version=? AND status='released' AND released_by=? AND created_by!=? AND approved_by!=?)", bind_count: 6 };
pub const FINANCE_GUARD_FX_JOURNAL_POSTED: &str = "finance_guard_fx_journal_posted";
const GUARD_FINANCE_GUARD_FX_JOURNAL_POSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_FX_JOURNAL_POSTED, condition: "EXISTS(SELECT 1 FROM finance_journals WHERE id=? AND company_id=? AND status='posted')", bind_count: 2 };
pub const FINANCE_GUARD_BANK_DUPLICATE_STATEMENT: &str = "finance_guard_bank_duplicate_statement";
const GUARD_FINANCE_GUARD_BANK_DUPLICATE_STATEMENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_DUPLICATE_STATEMENT, condition: "NOT EXISTS(SELECT 1 FROM finance_bank_statements WHERE company_id=? AND bank_account=? AND (statement_number=? OR source_hash=?))", bind_count: 4 };
pub const FINANCE_GUARD_BANK_ALREADY_MATCHED: &str = "finance_guard_bank_already_matched";
const GUARD_FINANCE_GUARD_BANK_ALREADY_MATCHED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_ALREADY_MATCHED, condition: "NOT EXISTS(SELECT 1 FROM finance_bank_transactions WHERE company_id=? AND matched_type='payment' AND matched_id=? AND match_status='matched')", bind_count: 2 };
pub const FINANCE_GUARD_PERIOD_OPEN_END_DATE: &str = "finance_guard_period_open_end_date";
const GUARD_FINANCE_GUARD_PERIOD_OPEN_END_DATE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PERIOD_OPEN_END_DATE, condition: "EXISTS(SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open' AND end_date=?)", bind_count: 3 };
pub const FINANCE_GUARD_FX_RUN_POSTED: &str = "finance_guard_fx_run_posted";
const GUARD_FINANCE_GUARD_FX_RUN_POSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_FX_RUN_POSTED, condition: "NOT EXISTS(SELECT 1 FROM finance_fx_revaluation_runs WHERE period_id=? AND chart_id=? AND status='posted')", bind_count: 2 };
pub const FINANCE_GUARD_FX_RUN_PREPARED: &str = "finance_guard_fx_run_prepared";
const GUARD_FINANCE_GUARD_FX_RUN_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_FX_RUN_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_fx_revaluation_runs r JOIN finance_periods p ON p.id=r.period_id WHERE r.id=? AND r.company_id=? AND r.status='prepared' AND r.version=1 AND r.created_by!=? AND p.state='open')", bind_count: 3 };

pub const FINANCE_GUARD_ACCOUNT_UNUSED: &str = "finance_guard_account_unused";
const GUARD_FINANCE_GUARD_ACCOUNT_UNUSED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNT_UNUSED, condition: "NOT EXISTS(SELECT 1 FROM finance_journal_lines WHERE account_id=?) AND NOT EXISTS(SELECT 1 FROM finance_invoices WHERE debit_account_id=? OR credit_account_id=? OR tax_account_id=?) AND NOT EXISTS(SELECT 1 FROM finance_invoice_line_versions WHERE account_id=? OR tax_account_id=?)", bind_count: 6 };
pub const FINANCE_GUARD_PERIOD_OPEN_DATES: &str = "finance_guard_period_open_dates";
const GUARD_FINANCE_GUARD_PERIOD_OPEN_DATES: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PERIOD_OPEN_DATES, condition: "EXISTS(SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open' AND start_date<=? AND end_date>=?)", bind_count: 4 };
pub const FINANCE_GUARD_JOURNAL_BATCH_FINGERPRINT: &str = "finance_guard_journal_batch_fingerprint";
const GUARD_FINANCE_GUARD_JOURNAL_BATCH_FINGERPRINT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_BATCH_FINGERPRINT, condition: "(SELECT jsonb_agg(jsonb_build_array(id,account_id,debit_minor,credit_minor,base_debit_minor,base_credit_minor,dimension_json,ordinal) ORDER BY ordinal) FROM finance_journal_lines WHERE journal_id=?)=?::jsonb", bind_count: 2 };
pub const FINANCE_GUARD_PARTY_ACTIVE: &str = "finance_guard_party_active";
const GUARD_FINANCE_GUARD_PARTY_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PARTY_ACTIVE, condition: "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind=? AND currency=? AND status='active' AND person_id IS NULL)", bind_count: 4 };
pub const FINANCE_GUARD_INVOICE_SETTLEMENT_SOURCE: &str = "finance_guard_invoice_settlement_source";
const GUARD_FINANCE_GUARD_INVOICE_SETTLEMENT_SOURCE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_SETTLEMENT_SOURCE, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND party_id=? AND currency=? AND kind=? AND status IN ('posted','partially_paid') AND outstanding_minor>=? AND source_type<>'expense_claim')", bind_count: 6 };
pub const FINANCE_GUARD_BANK_ACCOUNT_CURRENCY: &str = "finance_guard_bank_account_currency";
const GUARD_FINANCE_GUARD_BANK_ACCOUNT_CURRENCY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_ACCOUNT_CURRENCY, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND category='asset' AND control_kind='bank' AND currency=? AND status='active')", bind_count: 3 };
pub const FINANCE_GUARD_PAYMENT_DRAFT_VERSION: &str = "finance_guard_payment_draft_version";
const GUARD_FINANCE_GUARD_PAYMENT_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND version=? AND status IN ('draft','in_review') AND created_by!=?)", bind_count: 4 };
pub const FINANCE_GUARD_PAYMENT_APPROVED_VERSION: &str = "finance_guard_payment_approved_version";
const GUARD_FINANCE_GUARD_PAYMENT_APPROVED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_APPROVED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND version=? AND status='approved' AND created_by!=? AND approved_by!=?)", bind_count: 5 };
pub const FINANCE_GUARD_BANK_TRANSACTION_MATCH: &str = "finance_guard_bank_transaction_match";
const GUARD_FINANCE_GUARD_BANK_TRANSACTION_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_TRANSACTION_MATCH, condition: "EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=? AND t.version=? AND t.match_status IN ('unmatched','proposed') AND s.bank_account=? AND t.currency=? AND t.amount_minor=? AND t.transaction_date>=?)", bind_count: 7 };
pub const FINANCE_GUARD_INVOICE_ALLOCATABLE: &str = "finance_guard_invoice_allocatable";
const GUARD_FINANCE_GUARD_INVOICE_ALLOCATABLE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_ALLOCATABLE, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=? AND status IN ('posted','partially_paid') AND outstanding_minor>=?)", bind_count: 4 };
pub const FINANCE_GUARD_INVOICE_OUTSTANDING_FLOOR: &str = "finance_guard_invoice_outstanding_floor";
const GUARD_FINANCE_GUARD_INVOICE_OUTSTANDING_FLOOR: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_OUTSTANDING_FLOOR, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND outstanding_minor=? AND total_minor>=outstanding_minor+?)", bind_count: 3 };
pub const FINANCE_GUARD_SUPPLIER_RESERVATION: &str = "finance_guard_supplier_reservation";
const GUARD_FINANCE_GUARD_SUPPLIER_RESERVATION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_SUPPLIER_RESERVATION, condition: "NOT EXISTS(SELECT 1 FROM finance_supplier_instructions WHERE invoice_id=? AND status IN ('reserved','exported','unknown'))", bind_count: 1 };
pub const FINANCE_GUARD_PAYMENT_ALLOCATION_TARGETS: &str = "finance_guard_payment_allocation_targets";
const GUARD_FINANCE_GUARD_PAYMENT_ALLOCATION_TARGETS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_ALLOCATION_TARGETS, condition: "EXISTS(SELECT 1 FROM finance_payments p JOIN finance_invoices i ON i.id=? JOIN finance_journals j ON j.id=p.journal_id WHERE p.id=? AND p.company_id=? AND i.company_id=p.company_id AND i.source_type!='expense_claim' AND p.party_id=i.party_id AND p.currency=i.currency AND p.version=? AND p.status IN ('released','settled') AND j.status='posted' AND i.status IN ('posted','partially_paid') AND ((p.kind='receipt' AND i.kind='receivable') OR (p.kind='payment' AND i.kind='payable')) AND p.outstanding_minor>=? AND i.outstanding_minor>=?)", bind_count: 6 };
pub const FINANCE_GUARD_PAYMENT_ALLOCATION_HISTORY: &str = "finance_guard_payment_allocation_history";
const GUARD_FINANCE_GUARD_PAYMENT_ALLOCATION_HISTORY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYMENT_ALLOCATION_HISTORY, condition: "EXISTS(SELECT 1 FROM finance_payments p JOIN finance_journals pj ON pj.id=p.journal_id JOIN finance_periods period ON period.id=pj.period_id JOIN finance_charts c ON c.id=pj.chart_id JOIN finance_invoices i ON i.id=? JOIN finance_journals ij ON ij.id=i.journal_id WHERE p.id=? AND p.company_id=? AND period.company_id=p.company_id AND period.state='open' AND pj.entry_date>=ij.entry_date AND pj.chart_id=ij.chart_id AND p.currency=c.base_currency AND i.fx_rate_micros=1000000 AND COALESCE(p.fx_rate_micros,1000000)=1000000 AND EXISTS(SELECT 1 FROM finance_journal_lines l WHERE l.journal_id=pj.id AND l.account_id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END))", bind_count: 3 };
pub const FINANCE_GUARD_BANK_EXTERNAL_ID_NEW: &str = "finance_guard_bank_external_id_new";
const GUARD_FINANCE_GUARD_BANK_EXTERNAL_ID_NEW: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_EXTERNAL_ID_NEW, condition: "NOT EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.company_id=? AND s.bank_account=? AND t.external_id=?)", bind_count: 3 };
pub const FINANCE_GUARD_BANK_ACCOUNT_SECONDARY_CHART: &str = "finance_guard_bank_account_secondary_chart";
const GUARD_FINANCE_GUARD_BANK_ACCOUNT_SECONDARY_CHART: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_ACCOUNT_SECONDARY_CHART, condition: "EXISTS(SELECT 1 FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id=? AND a.company_id=? AND a.category='asset' AND a.status='active' AND a.control_kind IN ('none','bank') AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved'))", bind_count: 2 };
pub const FINANCE_GUARD_BANK_PAYMENT_MATCH: &str = "finance_guard_bank_payment_match";
const GUARD_FINANCE_GUARD_BANK_PAYMENT_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_PAYMENT_MATCH, condition: "EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id JOIN finance_payments p ON p.id=? JOIN finance_journals j ON j.id=p.journal_id WHERE t.id=? AND t.company_id=? AND p.company_id=t.company_id AND t.version=? AND t.match_status IN ('unmatched','proposed') AND p.currency=t.currency AND p.bank_account=s.bank_account AND p.status IN ('released','settled') AND j.status='posted' AND t.amount_minor=CASE WHEN p.kind='receipt' THEN p.amount_minor ELSE -(p.amount_minor-p.withheld_minor) END)", bind_count: 4 };
pub const FINANCE_GUARD_BANK_GROUP_UNMATCHED: &str = "finance_guard_bank_group_unmatched";
const GUARD_FINANCE_GUARD_BANK_GROUP_UNMATCHED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_GROUP_UNMATCHED, condition: "NOT EXISTS(SELECT 1 FROM finance_bank_match_targets t JOIN finance_journal_lines l ON l.id=t.journal_line_id JOIN finance_payments p ON p.journal_id=l.journal_id WHERE p.id=? AND p.company_id=?)", bind_count: 2 };
pub const FINANCE_GUARD_FX_RUN_PREPARED_SIMPLE: &str = "finance_guard_fx_run_prepared_simple";
const GUARD_FINANCE_GUARD_FX_RUN_PREPARED_SIMPLE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_FX_RUN_PREPARED_SIMPLE, condition: "EXISTS(SELECT 1 FROM finance_fx_revaluation_runs WHERE id=? AND company_id=? AND status='prepared' AND version=1 AND created_by!=?)", bind_count: 3 };
pub const FINANCE_GUARD_INVOICE_OUTSTANDING_EQUAL: &str = "finance_guard_invoice_outstanding_equal";
const GUARD_FINANCE_GUARD_INVOICE_OUTSTANDING_EQUAL: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_OUTSTANDING_EQUAL, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=? AND outstanding_minor=?)", bind_count: 4 };
/// Native successor of the withholding bank-account guard.
pub const FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT: &str = "finance_guard_withholding_bank_account";
const GUARD_FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT, condition: "EXISTS(SELECT 1 FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id=? AND a.company_id=? AND a.version=? AND a.status='active' AND a.control_kind='bank' AND a.currency='THB' AND c.base_currency='THB')", bind_count: 3 };
/// Native successor of the group-edition draft-version guard.
pub const FINANCE_GUARD_GROUP_EDITION_VERSION: &str = "finance_guard_group_edition_version";
const GUARD_FINANCE_GUARD_GROUP_EDITION_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_GROUP_EDITION_VERSION, condition: "EXISTS(SELECT 1 FROM finance_group_report_editions WHERE id=? AND holding_id=? AND status='draft' AND version=?)", bind_count: 3 };
/// Native successor of the asset-policy draft-edition version guard.
pub const FINANCE_GUARD_ASSET_POLICY_EDITION_VERSION: &str = "finance_guard_asset_policy_edition_version";
const GUARD_FINANCE_GUARD_ASSET_POLICY_EDITION_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ASSET_POLICY_EDITION_VERSION, condition: "EXISTS(SELECT 1 FROM finance_asset_policy_editions WHERE id=? AND company_id=? AND version=? AND status='draft')", bind_count: 3 };
/// Native successor of the asset-policy draft-run version guard.
pub const FINANCE_GUARD_ASSET_POLICY_RUN_VERSION: &str = "finance_guard_asset_policy_run_version";
const GUARD_FINANCE_GUARD_ASSET_POLICY_RUN_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ASSET_POLICY_RUN_VERSION, condition: "EXISTS(SELECT 1 FROM finance_asset_policy_runs WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };

/// Native successor of the withholding-month source-count guard.
pub const FINANCE_GUARD_WITHHOLDING_SOURCE_COUNT: &str = "finance_guard_withholding_source_count";
const GUARD_FINANCE_GUARD_WITHHOLDING_SOURCE_COUNT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_SOURCE_COUNT, condition: "(SELECT COUNT(*) FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id JOIN finance_journals j ON j.id=p.journal_id WHERE a.company_id=? AND substring(j.entry_date,1,7)=? AND a.form_kind=? AND a.status='consumed' AND p.status='settled' AND a.tax_minor>0 AND j.status='posted')=?", bind_count: 4 };
/// Native successor of the withholding-month issued-document guard.
pub const FINANCE_GUARD_WITHHOLDING_SOURCE_DOCUMENT: &str = "finance_guard_withholding_source_document";
const GUARD_FINANCE_GUARD_WITHHOLDING_SOURCE_DOCUMENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_SOURCE_DOCUMENT, condition: "EXISTS(SELECT 1 FROM finance_issued_thai_documents d WHERE d.id=? AND d.export_sha256=? AND NOT EXISTS(SELECT 1 FROM finance_thai_document_events e WHERE e.document_id=d.id AND e.action IN ('cancelled','superseded')))", bind_count: 2 };

/// Native successor of the collections tool-enable guard.
pub const FINANCE_GUARD_COLLECTIONS_TOOL: &str = "finance_guard_collections_tool";
const GUARD_FINANCE_GUARD_COLLECTIONS_TOOL: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COLLECTIONS_TOOL, condition: "EXISTS(SELECT 1 FROM finance_company_tools WHERE company_id=? AND tool='collections' AND enabled=1)", bind_count: 1 };
/// Native successor of the collections prepare invoice/party version guard.
pub const FINANCE_GUARD_COLLECTION_INVOICE_PREPARE: &str = "finance_guard_collection_invoice_prepare";
const GUARD_FINANCE_GUARD_COLLECTION_INVOICE_PREPARE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COLLECTION_INVOICE_PREPARE, condition: "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status IN ('posted','partially_paid') AND p.version=?)", bind_count: 5 };
/// Native successor of the collections revise invoice/party version guard.
pub const FINANCE_GUARD_COLLECTION_INVOICE_REVISE: &str = "finance_guard_collection_invoice_revise";
const GUARD_FINANCE_GUARD_COLLECTION_INVOICE_REVISE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COLLECTION_INVOICE_REVISE, condition: "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status=? AND p.version=?)", bind_count: 6 };
/// Native successor of the collections decision invoice/party version guard.
pub const FINANCE_GUARD_COLLECTION_INVOICE_DECIDE: &str = "finance_guard_collection_invoice_decide";
const GUARD_FINANCE_GUARD_COLLECTION_INVOICE_DECIDE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COLLECTION_INVOICE_DECIDE, condition: "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status=? AND p.version=?)", bind_count: 6 };
/// Native successor of the commerce open-period pair guard.
pub const FINANCE_GUARD_COMMERCE_JOURNAL_PERIODS_OPEN: &str = "finance_guard_commerce_journal_periods_open";
const GUARD_FINANCE_GUARD_COMMERCE_JOURNAL_PERIODS_OPEN: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_JOURNAL_PERIODS_OPEN, condition: "NOT EXISTS(SELECT 1 FROM finance_journals j JOIN finance_periods p ON p.id=j.period_id WHERE j.id IN (?,?) AND (p.company_id!=? OR p.state!='open'))", bind_count: 3 };
/// Native successor of the commerce chart/fx-rate invoice guard.
pub const FINANCE_GUARD_COMMERCE_CHART_INVOICE_FX: &str = "finance_guard_commerce_chart_invoice_fx";
const GUARD_FINANCE_GUARD_COMMERCE_CHART_INVOICE_FX: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_CHART_INVOICE_FX, condition: "EXISTS(SELECT 1 FROM finance_charts WHERE id=? AND company_id=? AND base_currency=?) AND EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND fx_rate_micros=1000000)", bind_count: 4 };
/// Native successor of the commerce outstanding-floor invoice guard.
pub const FINANCE_GUARD_COMMERCE_INVOICE_OUTSTANDING: &str = "finance_guard_commerce_invoice_outstanding";
const GUARD_FINANCE_GUARD_COMMERCE_INVOICE_OUTSTANDING: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_INVOICE_OUTSTANDING, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND outstanding_minor>=?)", bind_count: 2 };
/// Native successor of the refund pending-obligation guard.
pub const FINANCE_GUARD_REFUND_OBLIGATION_PENDING: &str = "finance_guard_refund_obligation_pending";
const GUARD_FINANCE_GUARD_REFUND_OBLIGATION_PENDING: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_OBLIGATION_PENDING, condition: "EXISTS(SELECT 1 FROM finance_refund_obligations WHERE id=? AND company_id=? AND status='pending' AND version=?)", bind_count: 3 };
/// Native successor of the refund available-outstanding guard.
pub const FINANCE_GUARD_REFUND_OBLIGATION_AVAILABLE: &str = "finance_guard_refund_obligation_available";
const GUARD_FINANCE_GUARD_REFUND_OBLIGATION_AVAILABLE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_OBLIGATION_AVAILABLE, condition: "EXISTS(SELECT 1 FROM finance_refund_obligations o WHERE o.id=? AND o.company_id=? AND o.status='approved' AND o.version=? AND o.outstanding_minor-COALESCE((SELECT SUM(i.amount_minor) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status IN ('prepared','exported','unknown')),0)>=?)", bind_count: 4 };
/// Native successor of the refund prepared-instruction guard.
pub const FINANCE_GUARD_REFUND_INSTRUCTION_PREPARED: &str = "finance_guard_refund_instruction_prepared";
const GUARD_FINANCE_GUARD_REFUND_INSTRUCTION_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_INSTRUCTION_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_refund_instructions WHERE id=? AND company_id=? AND status='prepared' AND version=?)", bind_count: 3 };
/// Native successor of the refund exported-instruction guard.
pub const FINANCE_GUARD_REFUND_INSTRUCTION_EXPORTED: &str = "finance_guard_refund_instruction_exported";
const GUARD_FINANCE_GUARD_REFUND_INSTRUCTION_EXPORTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_INSTRUCTION_EXPORTED, condition: "EXISTS(SELECT 1 FROM finance_refund_instructions WHERE id=? AND company_id=? AND version=? AND status IN ('exported','unknown'))", bind_count: 3 };
/// Native successor of the payroll payment-batch confirmed supplier reservation.
pub const FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION: &str = "finance_guard_payroll_supplier_instruction";
const GUARD_FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION, condition: "NOT EXISTS(SELECT 1 FROM finance_supplier_instructions WHERE invoice_id=? AND status IN ('reserved','exported','unknown','confirmed'))", bind_count: 1 };
/// Native successor of the withholding monthly source-assessment guard.
pub const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_SOURCE: &str = "finance_guard_withholding_assessment_source";
const GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_SOURCE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_ASSESSMENT_SOURCE, condition: "EXISTS(SELECT 1 FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id JOIN finance_journals j ON j.id=p.journal_id WHERE a.id=? AND a.company_id=? AND a.status='consumed' AND a.version=? AND a.source_fingerprint=? AND a.tax_minor=? AND p.id=? AND p.version=? AND p.status='settled' AND j.id=? AND j.status='posted')", bind_count: 8 };
/// Native successor of the withholding monthly pending-package guard.
pub const FINANCE_GUARD_WITHHOLDING_PACKAGE_PENDING: &str = "finance_guard_withholding_package_pending";
const GUARD_FINANCE_GUARD_WITHHOLDING_PACKAGE_PENDING: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_PACKAGE_PENDING, condition: "NOT EXISTS(SELECT 1 FROM finance_withholding_packages WHERE company_id=? AND month=? AND form_kind=? AND status IN ('draft','approved'))", bind_count: 3 };

/// Native successor of the tax-register source party-version guard.
pub const FINANCE_GUARD_TAX_PARTY_VERSION: &str = "finance_guard_tax_party_version";
const GUARD_FINANCE_GUARD_TAX_PARTY_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_PARTY_VERSION, condition: "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND version=?)", bind_count: 3 };
/// Native successor of the tax-register statutory profile guard.
pub const FINANCE_GUARD_TAX_PROFILE_STATUTORY: &str = "finance_guard_tax_profile_statutory";
const GUARD_FINANCE_GUARD_TAX_PROFILE_STATUTORY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_PROFILE_STATUTORY, condition: "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE company_id=? AND statutory_chart_id=? AND status='approved' AND effective_date<=?)", bind_count: 3 };
/// Native successor of the VAT close absent-profile guard.
pub const FINANCE_GUARD_TAX_CLOSE_PROFILE_ABSENT: &str = "finance_guard_tax_close_profile_absent";
const GUARD_FINANCE_GUARD_TAX_CLOSE_PROFILE_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_CLOSE_PROFILE_ABSENT, condition: "NOT EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE company_id=? AND status='approved' AND effective_date<=?)", bind_count: 2 };
/// Native successor of the VAT close profile guard.
pub const FINANCE_GUARD_TAX_CLOSE_PROFILE: &str = "finance_guard_tax_close_profile";
const GUARD_FINANCE_GUARD_TAX_CLOSE_PROFILE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_CLOSE_PROFILE, condition: "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND statutory_chart_id=? AND status='approved' AND effective_date=?)", bind_count: 4 };
/// Native successor of the tax-family prepared-correction guard.
pub const FINANCE_GUARD_TAX_FAMILY_CORRECTION_ABSENT: &str = "finance_guard_tax_family_correction_absent";
const GUARD_FINANCE_GUARD_TAX_FAMILY_CORRECTION_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_FAMILY_CORRECTION_ABSENT, condition: "NOT EXISTS(SELECT 1 FROM finance_vat_corrections WHERE company_id=? AND family_source_id=? AND status='prepared')", bind_count: 2 };
/// Native successor of the tax package approved-profile guard.
pub const FINANCE_GUARD_TAX_PROFILE_APPROVED: &str = "finance_guard_tax_profile_approved";
const GUARD_FINANCE_GUARD_TAX_PROFILE_APPROVED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_PROFILE_APPROVED, condition: "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND status='approved')", bind_count: 2 };
/// Native successor of the tax package prepared-calculation guard.
pub const FINANCE_GUARD_TAX_CALCULATION_PREPARED: &str = "finance_guard_tax_calculation_prepared";
const GUARD_FINANCE_GUARD_TAX_CALCULATION_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_CALCULATION_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_calculation_runs WHERE id=? AND company_id=? AND status='prepared' AND version=1)", bind_count: 2 };
/// Native successor of the withholding approved-assessment guard.
pub const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_APPROVED: &str = "finance_guard_withholding_assessment_approved";
const GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_APPROVED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_ASSESSMENT_APPROVED, condition: "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='approved' AND version=? AND source_fingerprint=?)", bind_count: 4 };
/// Native successor of the withholding posted-invoice guard.
pub const FINANCE_GUARD_WITHHOLDING_INVOICE_POSTED: &str = "finance_guard_withholding_invoice_posted";
const GUARD_FINANCE_GUARD_WITHHOLDING_INVOICE_POSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_INVOICE_POSTED, condition: "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status IN ('posted','partially_paid') AND j.status='posted')", bind_count: 4 };
/// Native successor of the withholding one-assessment guard.
pub const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_ABSENT: &str = "finance_guard_withholding_assessment_absent";
const GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_ASSESSMENT_ABSENT, condition: "NOT EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE payment_id=? AND status IN ('draft','approved','consumed'))", bind_count: 1 };
/// Native successor of the accrual prepared-run guard.
pub const FINANCE_GUARD_ACCRUAL_RUN_PREPARED: &str = "finance_guard_accrual_run_prepared";
const GUARD_FINANCE_GUARD_ACCRUAL_RUN_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCRUAL_RUN_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_accrual_schedule_runs WHERE id=? AND company_id=? AND status='prepared' AND version=? AND schedule_version=?)", bind_count: 4 };
/// Native successor of the accrual open-period guard.
pub const FINANCE_GUARD_ACCRUAL_PERIOD_OPEN: &str = "finance_guard_accrual_period_open";
const GUARD_FINANCE_GUARD_ACCRUAL_PERIOD_OPEN: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCRUAL_PERIOD_OPEN, condition: "EXISTS(SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open')", bind_count: 2 };
/// Native successor of the asset-policy absent guard.
pub const FINANCE_GUARD_ASSET_POLICY_ABSENT: &str = "finance_guard_asset_policy_absent";
const GUARD_FINANCE_GUARD_ASSET_POLICY_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ASSET_POLICY_ABSENT, condition: "NOT EXISTS(SELECT 1 FROM finance_asset_policy_editions WHERE asset_id=? AND status IN ('active','superseded'))", bind_count: 1 };
/// Native successor of the asset draft-disposal absent guard.
pub const FINANCE_GUARD_ASSET_DRAFT_DISPOSAL_ABSENT: &str = "finance_guard_asset_draft_disposal_absent";
const GUARD_FINANCE_GUARD_ASSET_DRAFT_DISPOSAL_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ASSET_DRAFT_DISPOSAL_ABSENT, condition: "NOT EXISTS(SELECT 1 FROM finance_asset_disposals WHERE asset_id=? AND status='draft')", bind_count: 1 };
/// Native successor of the collection revise-parent guard.
pub const FINANCE_GUARD_COLLECTION_REVISE_PARENT: &str = "finance_guard_collection_revise_parent";
const GUARD_FINANCE_GUARD_COLLECTION_REVISE_PARENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COLLECTION_REVISE_PARENT, condition: "EXISTS(SELECT 1 FROM finance_collection_cases WHERE id=? AND company_id=? AND version=? AND status=?) AND NOT EXISTS(SELECT 1 FROM finance_collection_cases WHERE parent_case_id=?) AND NOT EXISTS(SELECT 1 FROM finance_collection_deliveries d JOIN finance_collection_cases c ON c.id=d.case_id WHERE c.root_id=?)", bind_count: 6 };
/// Native successor of the collection case-version guard.
pub const FINANCE_GUARD_COLLECTION_CASE_VERSION: &str = "finance_guard_collection_case_version";
const GUARD_FINANCE_GUARD_COLLECTION_CASE_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COLLECTION_CASE_VERSION, condition: "EXISTS(SELECT 1 FROM finance_collection_cases WHERE id=? AND company_id=? AND version=? AND status=?)", bind_count: 4 };
/// Native successor of the commerce active party/currency guard.
pub const FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY: &str = "finance_guard_commerce_party_active_currency";
const GUARD_FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY, condition: "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind=? AND status='active' AND currency=? AND person_id IS NULL)", bind_count: 4 };
/// Native successor of the commerce party-version guard.
pub const FINANCE_GUARD_COMMERCE_PARTY_VERSION: &str = "finance_guard_commerce_party_version";
const GUARD_FINANCE_GUARD_COMMERCE_PARTY_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_PARTY_VERSION, condition: "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind=? AND version=? AND person_id IS NULL)", bind_count: 4 };

/// Native successor of the VAT correction volume guard.
pub const FINANCE_GUARD_TAX_VAT_CORRECTION_VOLUME: &str = "finance_guard_tax_vat_correction_volume";
const GUARD_FINANCE_GUARD_TAX_VAT_CORRECTION_VOLUME: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_VAT_CORRECTION_VOLUME, condition: "(SELECT COUNT(*) FROM finance_vat_corrections WHERE company_id=? AND status='prepared')<100", bind_count: 1 };
/// Native successor of the supersedable statutory package guard.
pub const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_OPEN: &str = "finance_guard_tax_statutory_package_open";
const GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_OPEN: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_STATUTORY_PACKAGE_OPEN, condition: "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND version=? AND status IN ('prepared','approved_for_export','exported'))", bind_count: 3 };
/// Native successor of the withholding unremitted-assessment guard.
pub const FINANCE_GUARD_WITHHOLDING_UNREMITTED: &str = "finance_guard_withholding_unremitted";
const GUARD_FINANCE_GUARD_WITHHOLDING_UNREMITTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_UNREMITTED, condition: "NOT EXISTS(SELECT 1 FROM finance_withholding_remittance_items i JOIN finance_withholding_remittances r ON r.id=i.remittance_id WHERE i.assessment_id=? AND r.status='confirmed')", bind_count: 1 };
/// Native successor of the withholding liability-account guard.
pub const FINANCE_GUARD_WITHHOLDING_LIABILITY_ACCOUNT_ACTIVE: &str = "finance_guard_withholding_liability_account_active";
const GUARD_FINANCE_GUARD_WITHHOLDING_LIABILITY_ACCOUNT_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_LIABILITY_ACCOUNT_ACTIVE, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND version=? AND status='active' AND category='liability' AND control_kind='none' AND currency='THB')", bind_count: 3 };
/// Native successor of the withholding draft-payment creator guard.
pub const FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT_CREATOR: &str = "finance_guard_withholding_payment_draft_creator";
const GUARD_FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT_CREATOR: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT_CREATOR, condition: "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND version=? AND status='draft' AND created_by=?)", bind_count: 4 };
/// Native successor of the accrual schedule version guard.
pub const FINANCE_GUARD_ACCRUAL_SCHEDULE_VERSION: &str = "finance_guard_accrual_schedule_version";
const GUARD_FINANCE_GUARD_ACCRUAL_SCHEDULE_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCRUAL_SCHEDULE_VERSION, condition: "EXISTS(SELECT 1 FROM finance_accrual_schedules WHERE id=? AND company_id=? AND version=? AND status=?)", bind_count: 4 };
/// Native successor of the asset version guard.
pub const FINANCE_GUARD_ASSET_VERSION: &str = "finance_guard_asset_version";
const GUARD_FINANCE_GUARD_ASSET_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ASSET_VERSION, condition: "EXISTS(SELECT 1 FROM finance_assets WHERE id=? AND company_id=? AND version=? AND status=?)", bind_count: 4 };
/// Native successor of the commerce active account-chart guard.
pub const FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE: &str = "finance_guard_commerce_account_chart_active";
const GUARD_FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND status='active')", bind_count: 3 };
/// Native successor of the commerce bank account-chart guard.
pub const FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE: &str = "finance_guard_commerce_bank_chart_active";
const GUARD_FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category='asset' AND control_kind='bank' AND status='active')", bind_count: 4 };
/// Native successor of the refund instruction status/version guard.
pub const FINANCE_GUARD_REFUND_INSTRUCTION_STATUS_VERSION: &str = "finance_guard_refund_instruction_status_version";
const GUARD_FINANCE_GUARD_REFUND_INSTRUCTION_STATUS_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_INSTRUCTION_STATUS_VERSION, condition: "EXISTS(SELECT 1 FROM finance_refund_instructions WHERE id=? AND company_id=? AND version=? AND status=?)", bind_count: 4 };
/// Native successor of the refund approved-obligation floor guard.
pub const FINANCE_GUARD_REFUND_OBLIGATION_APPROVED_FLOOR: &str = "finance_guard_refund_obligation_approved_floor";
const GUARD_FINANCE_GUARD_REFUND_OBLIGATION_APPROVED_FLOOR: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_OBLIGATION_APPROVED_FLOOR, condition: "EXISTS(SELECT 1 FROM finance_refund_obligations WHERE id=? AND company_id=? AND version=? AND status='approved' AND outstanding_minor>=?)", bind_count: 4 };

/// Native successor of the prepared VAT-correction guard.
pub const FINANCE_GUARD_TAX_VAT_CORRECTION_PREPARED: &str = "finance_guard_tax_vat_correction_prepared";
const GUARD_FINANCE_GUARD_TAX_VAT_CORRECTION_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_VAT_CORRECTION_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_vat_corrections WHERE id=? AND company_id=? AND status='prepared' AND version=?)", bind_count: 3 };
/// Native successor of the prepared statutory-package guard.
pub const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_PREPARED: &str = "finance_guard_tax_statutory_package_prepared";
const GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_STATUTORY_PACKAGE_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND status='prepared' AND version=?)", bind_count: 3 };
/// Native successor of the approved-for-export statutory-package guard.
pub const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_APPROVED_FOR_EXPORT: &str = "finance_guard_tax_statutory_package_approved_for_export";
const GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_APPROVED_FOR_EXPORT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_STATUTORY_PACKAGE_APPROVED_FOR_EXPORT, condition: "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND status='approved_for_export' AND version=?)", bind_count: 3 };
/// Native successor of the prepared tax-entry guard.
pub const FINANCE_GUARD_TAX_ENTRY_PREPARED: &str = "finance_guard_tax_entry_prepared";
const GUARD_FINANCE_GUARD_TAX_ENTRY_PREPARED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_ENTRY_PREPARED, condition: "EXISTS(SELECT 1 FROM finance_tax_entries WHERE id=? AND company_id=? AND status='prepared' AND version=?)", bind_count: 3 };
/// Native successor of the approved current tax-entry guard.
pub const FINANCE_GUARD_TAX_CURRENT_ENTRY_APPROVED: &str = "finance_guard_tax_current_entry_approved";
const GUARD_FINANCE_GUARD_TAX_CURRENT_ENTRY_APPROVED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_CURRENT_ENTRY_APPROVED, condition: "EXISTS(SELECT 1 FROM finance_current_tax_entries WHERE id=? AND company_id=? AND status='approved' AND version=?)", bind_count: 3 };
/// Native successor of the consumed withholding-assessment guard.
pub const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_CONSUMED: &str = "finance_guard_withholding_assessment_consumed";
const GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_CONSUMED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_ASSESSMENT_CONSUMED, condition: "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='consumed' AND version=?)", bind_count: 3 };
/// Native successor of the draft withholding-assessment guard.
pub const FINANCE_GUARD_WITHHOLDING_ASSESSMENT_DRAFT: &str = "finance_guard_withholding_assessment_draft";
const GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_ASSESSMENT_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
/// Native successor of the active accrual-schedule guard.
pub const FINANCE_GUARD_ACCRUAL_SCHEDULE_ACTIVE: &str = "finance_guard_accrual_schedule_active";
const GUARD_FINANCE_GUARD_ACCRUAL_SCHEDULE_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCRUAL_SCHEDULE_ACTIVE, condition: "EXISTS(SELECT 1 FROM finance_accrual_schedules WHERE id=? AND company_id=? AND status='active' AND version=?)", bind_count: 3 };
/// Native successor of the draft asset-disposal guard.
pub const FINANCE_GUARD_ASSET_DISPOSAL_DRAFT: &str = "finance_guard_asset_disposal_draft";
const GUARD_FINANCE_GUARD_ASSET_DISPOSAL_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ASSET_DISPOSAL_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_asset_disposals WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
/// Native successor of the draft instrument-edition guard.
pub const FINANCE_GUARD_INSTRUMENT_EDITION_DRAFT: &str = "finance_guard_instrument_edition_draft";
const GUARD_FINANCE_GUARD_INSTRUMENT_EDITION_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INSTRUMENT_EDITION_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_instrument_editions WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };

/// Native successor of the exported statutory-package guard.
pub const FINANCE_GUARD_TAX_STATUTORY_PACKAGE_EXPORTED: &str = "finance_guard_tax_statutory_package_exported";
const GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_EXPORTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_STATUTORY_PACKAGE_EXPORTED, condition: "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND status='exported' AND version=?)", bind_count: 3 };
/// Native successor of the draft withholding-payment guard.
pub const FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT: &str = "finance_guard_withholding_payment_draft";
const GUARD_FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
/// Native successor of the draft instrument-run guard.
pub const FINANCE_GUARD_INSTRUMENT_RUN_DRAFT: &str = "finance_guard_instrument_run_draft";
const GUARD_FINANCE_GUARD_INSTRUMENT_RUN_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INSTRUMENT_RUN_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_instrument_runs WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };



/// Native successor of the r10 fixed guard `FINANCE_GUARD_AI_POLICY_ENABLED`.
pub const FINANCE_GUARD_AI_POLICY_ENABLED: &str = "finance_guard_ai_policy_enabled";
const GUARD_FINANCE_GUARD_AI_POLICY_ENABLED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_AI_POLICY_ENABLED, condition: r#"EXISTS(SELECT 1 FROM finance_ai_policies WHERE company_id=? AND enabled AND version=?)"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_AI_POLICY_VERSION`.
pub const FINANCE_GUARD_AI_POLICY_VERSION: &str = "finance_guard_ai_policy_version";
const GUARD_FINANCE_GUARD_AI_POLICY_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_AI_POLICY_VERSION, condition: r#"COALESCE((SELECT version FROM finance_ai_policies WHERE company_id=?),0)=?"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_AI_LEASE`.
pub const FINANCE_GUARD_AI_LEASE: &str = "finance_guard_ai_lease";
const GUARD_FINANCE_GUARD_AI_LEASE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_AI_LEASE, condition: r#"EXISTS(SELECT 1 FROM finance_ai_proposals WHERE id=? AND state='running' AND lease_token=? AND claim_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_AI_PROPOSAL_EDITABLE`.
pub const FINANCE_GUARD_AI_PROPOSAL_EDITABLE: &str = "finance_guard_ai_proposal_editable";
const GUARD_FINANCE_GUARD_AI_PROPOSAL_EDITABLE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_AI_PROPOSAL_EDITABLE, condition: r#"EXISTS(SELECT 1 FROM finance_ai_proposals WHERE id=? AND company_id=? AND version=? AND state<>'applied')"#, bind_count: 3 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_AI_PROPOSAL_READY`.
pub const FINANCE_GUARD_AI_PROPOSAL_READY: &str = "finance_guard_ai_proposal_ready";
const GUARD_FINANCE_GUARD_AI_PROPOSAL_READY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_AI_PROPOSAL_READY, condition: r#"EXISTS(SELECT 1 FROM finance_ai_proposals WHERE id=? AND company_id=? AND state='ready' AND version=?)"#, bind_count: 3 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION`.
pub const FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION: &str = "finance_guard_business_contract_status_version";
const GUARD_FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_business_contracts WHERE id=? AND company_id=? AND status=? AND version=?)"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION`.
pub const FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION: &str = "finance_guard_business_billing_run_version";
const GUARD_FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE id=? AND company_id=? AND version=?) AND NOT EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE parent_run_id=?)"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT`.
pub const FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT: &str = "finance_guard_business_billing_run_draft";
const GUARD_FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT, condition: r#"EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE id=? AND company_id=? AND version=? AND invoice_id IS NULL AND no_charge_status='draft') AND NOT EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE parent_run_id=?)"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_ENGINE_RUN_VERSION`.
pub const FINANCE_GUARD_ENGINE_RUN_VERSION: &str = "finance_guard_engine_run_version";
const GUARD_FINANCE_GUARD_ENGINE_RUN_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ENGINE_RUN_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_calculation_runs WHERE id=? AND company_id=? AND status=? AND version=?)"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_REPORTING_REVISION`.
pub const FINANCE_GUARD_REPORTING_REVISION: &str = "finance_guard_reporting_revision";
const GUARD_FINANCE_GUARD_REPORTING_REVISION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REPORTING_REVISION, condition: r#"EXISTS(SELECT 1 FROM finance_reporting_revisions WHERE chart_id=? AND revision=?)"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_REPORTING_PROFILE`.
pub const FINANCE_GUARD_REPORTING_PROFILE: &str = "finance_guard_reporting_profile";
const GUARD_FINANCE_GUARD_REPORTING_PROFILE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REPORTING_PROFILE, condition: r#"EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND statutory_chart_id=? AND status='approved' AND version=?)"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_STATEMENT_EDITION_NEW`.
pub const FINANCE_GUARD_STATEMENT_EDITION_NEW: &str = "finance_guard_statement_edition_new";
const GUARD_FINANCE_GUARD_STATEMENT_EDITION_NEW: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_STATEMENT_EDITION_NEW, condition: r#"NOT EXISTS(SELECT 1 FROM finance_statement_packages WHERE chart_id=? AND start_date=? AND end_date=? AND edition=?)"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_YEAR_DRAFT_JOURNALS`.
pub const FINANCE_GUARD_YEAR_DRAFT_JOURNALS: &str = "finance_guard_year_draft_journals";
const GUARD_FINANCE_GUARD_YEAR_DRAFT_JOURNALS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_YEAR_DRAFT_JOURNALS, condition: r#"NOT EXISTS(SELECT 1 FROM finance_journals WHERE company_id=? AND chart_id=? AND entry_date BETWEEN ? AND ? AND status IN ('draft','in_review'))"#, bind_count: 4 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION`.
pub const FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION: &str = "finance_guard_intercompany_pair_version";
const GUARD_FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_intercompany_document_pairs WHERE id=? AND holding_id=? AND company_id=? AND status=? AND version=?)"#, bind_count: 5 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_POSTING_CHART_ACTIVE`.
pub const FINANCE_GUARD_POSTING_CHART_ACTIVE: &str = "finance_guard_posting_chart_active";
const GUARD_FINANCE_GUARD_POSTING_CHART_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_POSTING_CHART_ACTIVE, condition: r#"EXISTS(SELECT 1 FROM finance_charts WHERE id=? AND company_id=? AND status='active')"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_OPENING_JOURNAL_ABSENT`.
pub const FINANCE_GUARD_OPENING_JOURNAL_ABSENT: &str = "finance_guard_opening_journal_absent";
const GUARD_FINANCE_GUARD_OPENING_JOURNAL_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_OPENING_JOURNAL_ABSENT, condition: r#"NOT EXISTS(SELECT 1 FROM finance_journals WHERE company_id=? AND chart_id=? AND is_opening=1 AND status IN ('draft','in_review','posted'))"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_TAX_CORRECTION_FAMILY`.
pub const FINANCE_GUARD_TAX_CORRECTION_FAMILY: &str = "finance_guard_tax_correction_family";
const GUARD_FINANCE_GUARD_TAX_CORRECTION_FAMILY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_CORRECTION_FAMILY, condition: r#"COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_tax_entries t WHERE correction_id=?),'[]'::jsonb)=?::jsonb"#, bind_count: 2 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE`.
pub const FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE: &str = "finance_guard_tax_source_version_invoice";
const GUARD_FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE, condition: r#"EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=?)"#, bind_count: 3 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING`.
pub const FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING: &str = "finance_guard_tax_source_version_billing";
const GUARD_FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING, condition: r#"EXISTS(SELECT 1 FROM finance_billing_corrections WHERE id=? AND company_id=? AND version=?)"#, bind_count: 3 };
/// Native successor of the r10 fixed guard `FINANCE_GUARD_INSTRUMENT_BANK_MATCH`.
pub const FINANCE_GUARD_INSTRUMENT_BANK_MATCH: &str = "finance_guard_instrument_bank_match";
const GUARD_FINANCE_GUARD_INSTRUMENT_BANK_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INSTRUMENT_BANK_MATCH, condition: r#"EXISTS(SELECT 1 FROM finance_bank_transactions WHERE id=? AND company_id=? AND match_status='matched' AND matched_type='journal' AND matched_id=?)"#, bind_count: 3 };

/// Native successor of the r11 fixed guard `FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION`.
pub const FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION: &str = "finance_guard_tax_identity_approved_version";
const GUARD_FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='approved' AND version=? AND rule_pack_version=?)"#, bind_count: 4 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION`.
pub const FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION: &str = "finance_guard_tax_identity_draft_version";
const GUARD_FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='draft' AND version=? AND created_by=?)"#, bind_count: 4 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY`.
pub const FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY: &str = "finance_guard_tax_identity_active_party";
const GUARD_FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY, condition: r#"EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND status='active' AND person_id IS NULL)"#, bind_count: 2 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_TAX_IDENTITY_PREVIOUS`.
pub const FINANCE_GUARD_TAX_IDENTITY_PREVIOUS: &str = "finance_guard_tax_identity_previous";
const GUARD_FINANCE_GUARD_TAX_IDENTITY_PREVIOUS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_IDENTITY_PREVIOUS, condition: r#"EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='approved' AND party_id IS NOT DISTINCT FROM ?::text)"#, bind_count: 3 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT`.
pub const FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT: &str = "finance_guard_tax_identity_one_current";
const GUARD_FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT, condition: r#"NOT EXISTS(SELECT 1 FROM finance_tax_identities WHERE company_id=? AND party_id IS NOT DISTINCT FROM ?::text AND status='approved')"#, bind_count: 2 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT`.
pub const FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT: &str = "finance_guard_hospitality_tax_document_current";
const GUARD_FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT, condition: r#"EXISTS(SELECT 1 FROM hospitality_tax_documents WHERE id=? AND company_id=? AND invoice_id=? AND version=? AND state=? AND currency=? AND total_minor=? AND tax_minor=?)"#, bind_count: 8 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_COMPANY_TOOL_VERSION`.
pub const FINANCE_GUARD_COMPANY_TOOL_VERSION: &str = "finance_guard_company_tool_version";
const GUARD_FINANCE_GUARD_COMPANY_TOOL_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMPANY_TOOL_VERSION, condition: r#"COALESCE((SELECT version FROM finance_company_tools WHERE company_id=? AND tool=?),0)=?"#, bind_count: 3 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_STARTER_CHART_ABSENT`.
pub const FINANCE_GUARD_STARTER_CHART_ABSENT: &str = "finance_guard_starter_chart_absent";
const GUARD_FINANCE_GUARD_STARTER_CHART_ABSENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_STARTER_CHART_ABSENT, condition: r#"NOT EXISTS(SELECT 1 FROM finance_charts WHERE company_id=?)"#, bind_count: 1 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_INTERCOMPANY_VERSION`.
pub const FINANCE_GUARD_INTERCOMPANY_VERSION: &str = "finance_guard_intercompany_version";
const GUARD_FINANCE_GUARD_INTERCOMPANY_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INTERCOMPANY_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_intercompany_transactions WHERE id=? AND holding_id=? AND status=? AND version=?)"#, bind_count: 4 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_MARKETING_POSTED_EXPENSE`.
pub const FINANCE_GUARD_MARKETING_POSTED_EXPENSE: &str = "finance_guard_marketing_posted_expense";
const GUARD_FINANCE_GUARD_MARKETING_POSTED_EXPENSE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_MARKETING_POSTED_EXPENSE, condition: r#"EXISTS(SELECT 1 FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts acc ON acc.id=l.account_id WHERE l.id=? AND j.company_id=? AND j.status='posted' AND acc.company_id=j.company_id AND acc.category='expense' AND l.debit_minor>l.credit_minor)"#, bind_count: 2 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION`.
pub const FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION: &str = "finance_guard_group_ownership_draft_version";
const GUARD_FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_ownership_interests WHERE id=? AND holding_id=? AND company_id=? AND status='draft' AND version=?)"#, bind_count: 4 };
/// Native successor of the r11 fixed guard `FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION`.
pub const FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION: &str = "finance_guard_due_draft_schedule_version";
const GUARD_FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION, condition: r#"EXISTS(SELECT 1 FROM finance_due_drafts WHERE id=? AND company_id=? AND version=? AND status IN ('scheduled','blocked'))"#, bind_count: 3 };


/// Native successor of the r12 fixed guard `FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH`.
pub const FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH: &str = "finance_guard_payroll_remittance_bank_match";
const GUARD_FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH, condition: r#"EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id
      WHERE t.id=? AND t.company_id=? AND t.version=? AND t.match_status IN ('unmatched','proposed') AND
        t.amount_minor=? AND t.currency=? AND t.external_id=? AND t.transaction_date>=? AND s.bank_account=?)"#, bind_count: 8 };
/// Native successor of the r12 fixed guard `FINANCE_GUARD_COMMERCE_RETURN_BALANCED`.
pub const FINANCE_GUARD_COMMERCE_RETURN_BALANCED: &str = "finance_guard_commerce_return_balanced";
const GUARD_FINANCE_GUARD_COMMERCE_RETURN_BALANCED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_RETURN_BALANCED, condition: r#"(SELECT SUM(base_debit_minor)=SUM(base_credit_minor) FROM finance_journal_lines WHERE journal_id=?)"#, bind_count: 1 };
/// Native successor of the r12 fixed guard `FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM`.
pub const FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM: &str = "finance_guard_commerce_payment_slip_checksum";
const GUARD_FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM, condition: r#"NOT EXISTS(SELECT 1 FROM finance_payments p JOIN (SELECT "id","upload_id","owner_type","owner_id","purpose","object_key","revision","original_name","media_type","bytes","checksum_sha256","created_by","legal_hold","created_at","revoked_at","company_id","detected_media_type","source_state","scanned_at","scanner_definition_at","preview_object_key","preview_media_type","preview_checksum_sha256","preview_bytes","destroyed_at","legacy_sanitized_only" FROM attachments) used ON used.id=p.payment_slip_id JOIN (SELECT "id","upload_id","owner_type","owner_id","purpose","object_key","revision","original_name","media_type","bytes","checksum_sha256","created_by","legal_hold","created_at","revoked_at","company_id","detected_media_type","source_state","scanned_at","scanner_definition_at","preview_object_key","preview_media_type","preview_checksum_sha256","preview_bytes","destroyed_at","legacy_sanitized_only" FROM attachments) proposed ON proposed.id=? WHERE p.company_id=? AND used.checksum_sha256=proposed.checksum_sha256)"#, bind_count: 2 };
/// Native successor of the r12 fixed read `FINANCE_RD_TAX_SIGNATURE_APPROVAL`.
pub const FINANCE_RD_TAX_SIGNATURE_APPROVAL: &str = "finance_rd_tax_signature_approval";
const SQL_FINANCE_RD_TAX_SIGNATURE_APPROVAL: &str = r#"SELECT 1 FROM finance_tax_identities identity JOIN attachment_links link ON link.id=identity.signature_link_id JOIN attachments source ON source.id=link.attachment_id AND source.company_id=identity.company_id
    JOIN command_receipts receipt ON receipt.command_id=? AND receipt.operation='finance.tax-identity.approve' AND receipt.record_id=identity.id AND receipt.actor_id=identity.reviewed_by AND receipt.authority_json::jsonb->>'companyId'=identity.company_id
    WHERE identity.id=? AND identity.company_id=? AND identity.status='approved' AND identity.reviewed_by=? AND identity.signature_link_id=? AND identity.signature_sha256=source.checksum_sha256 AND receipt.result_json::jsonb->>'signatureSha256'=source.checksum_sha256 AND identity.version=?"#;
const READ_TAX_SIGNATURE_APPROVAL: NativeReadStatement = NativeReadStatement { kind: FINANCE_RD_TAX_SIGNATURE_APPROVAL, sql: SQL_FINANCE_RD_TAX_SIGNATURE_APPROVAL, bind_count: 6, scope: "holding" };

/// Native successor of the supplier-bill draft-void unposted guard.
pub const FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED: &str = "finance_guard_supplier_bill_draft_unposted";
const GUARD_FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED, condition: r#"EXISTS(SELECT 1 FROM finance_invoices i WHERE i.id=? AND i.company_id=? AND i.status='draft' AND i.version=? AND i.journal_id IS NULL AND i.source_type='commerce_fulfillment' AND NOT EXISTS(SELECT 1 FROM finance_allocations WHERE invoice_id=i.id) AND NOT EXISTS(SELECT 1 FROM (SELECT "id","match_id","fulfillment_id","captured_version","active" FROM procurement_bill_match_receipts) br JOIN (SELECT "id","order_id","number","fulfillment_date","created_by","created_at","journal_id","invoice_id","version","evidence_note","completion_kind","completion_note" FROM commerce_fulfillments) f ON f.id=br.fulfillment_id WHERE br.match_id=? AND f.invoice_id IS DISTINCT FROM i.id))"#, bind_count: 4 };

/// Native successor of the invoice-payment version guard.
pub const FINANCE_GUARD_INVOICE_PAYMENT_VERSION: &str = "finance_guard_invoice_payment_version";
const GUARD_FINANCE_GUARD_INVOICE_PAYMENT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_PAYMENT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=? AND status IN ('posted','partially_paid'))", bind_count: 3 };

/// Native successors of the accounting-profile guards.
pub const FINANCE_GUARD_ACCOUNTING_PROFILE_ACTIVE_THB_CHART: &str = "finance_guard_accounting_profile_active_thb_chart";
const GUARD_FINANCE_GUARD_ACCOUNTING_PROFILE_ACTIVE_THB_CHART: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNTING_PROFILE_ACTIVE_THB_CHART, condition: "EXISTS(SELECT 1 FROM finance_charts WHERE id=? AND company_id=? AND status='active' AND base_currency='THB')", bind_count: 2 };
pub const FINANCE_GUARD_ACCOUNTING_PROFILE_NO_APPROVED: &str = "finance_guard_accounting_profile_no_approved";
const GUARD_FINANCE_GUARD_ACCOUNTING_PROFILE_NO_APPROVED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNTING_PROFILE_NO_APPROVED, condition: "NOT EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE company_id=? AND status='approved')", bind_count: 1 };
pub const FINANCE_GUARD_ACCOUNTING_PROFILE_DRAFT_VERSION: &str = "finance_guard_accounting_profile_draft_version";
const GUARD_FINANCE_GUARD_ACCOUNTING_PROFILE_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACCOUNTING_PROFILE_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND version=? AND status='draft')", bind_count: 3 };

/// Native successor of the payroll other-remittance bank statement version guard.
pub const FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION: &str = "finance_guard_payroll_other_bank_statement_version";
const GUARD_FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=? AND t.version=? AND t.match_status IN ('unmatched','proposed') AND s.bank_account=? AND t.currency=? AND t.amount_minor=? AND t.external_id=?)", bind_count: 7 };

/// Native successors of the Commerce Finance fact guards.
pub const FINANCE_GUARD_COMMERCE_INVOICE_VERSION: &str = "finance_guard_commerce_invoice_version";
const GUARD_FINANCE_GUARD_COMMERCE_INVOICE_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_INVOICE_VERSION, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND version=? AND status IN (SELECT jsonb_array_elements_text(?::jsonb)))", bind_count: 3 };
pub const FINANCE_GUARD_COMMERCE_PARTY_CREDIT_LIMIT: &str = "finance_guard_commerce_party_credit_limit";
const GUARD_FINANCE_GUARD_COMMERCE_PARTY_CREDIT_LIMIT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COMMERCE_PARTY_CREDIT_LIMIT, condition: r#"EXISTS(
          SELECT 1 FROM finance_parties p WHERE p.id=? AND p.company_id=? AND p.kind='customer' AND (
            p.credit_limit_minor=0 OR p.credit_limit_minor >= ? +
              COALESCE((SELECT SUM(CASE WHEN i.status IN ('draft','in_review') THEN i.total_minor ELSE i.outstanding_minor END)
                FROM finance_invoices i WHERE i.company_id=p.company_id AND i.party_id=p.id AND i.kind='receivable' AND i.status!='voided'),0) +
              COALESCE((SELECT SUM(o.subtotal_minor+o.tax_minor-COALESCE((SELECT SUM(fl.subtotal_minor+fl.tax_minor)
                FROM (SELECT \"id\",\"order_id\",\"number\",\"fulfillment_date\",\"created_by\",\"created_at\",\"journal_id\",\"invoice_id\",\"version\",\"evidence_note\",\"completion_kind\",\"completion_note\" FROM commerce_fulfillments) f JOIN (SELECT \"id\",\"fulfillment_id\",\"order_line_id\",\"quantity_milli\",\"value_minor\",\"subtotal_minor\",\"tax_minor\",\"stock_currency\" FROM commerce_fulfillment_lines) fl ON fl.fulfillment_id=f.id
                WHERE f.order_id=o.id AND f.invoice_id IS NOT NULL),0))
                FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"department_id\",\"kind\",\"number\",\"party_id\",\"warehouse_id\",\"currency\",\"order_date\",\"due_date\",\"note\",\"state\",\"subtotal_minor\",\"tax_minor\",\"source_id\",\"version\",\"created_by\",\"approved_by\",\"created_at\",\"updated_at\",\"price_list_id\",\"price_list_version\",\"discount_reason\",\"discount_approval_required\",\"discount_approved_by\",\"discount_approved_at\" FROM commerce_orders) o WHERE o.company_id=p.company_id AND o.party_id=p.id AND o.kind='sales'
                  AND o.state IN ('confirmed','partially_fulfilled','fulfilled')),0)
          )
        )"#, bind_count: 3 };

/// Native successor of the owned journal reversal source guard.
pub const FINANCE_GUARD_OWNED_REVERSAL_SOURCE_JOURNAL: &str = "finance_guard_owned_reversal_source_journal";
const GUARD_FINANCE_GUARD_OWNED_REVERSAL_SOURCE_JOURNAL: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_OWNED_REVERSAL_SOURCE_JOURNAL, condition: "EXISTS(SELECT 1 FROM finance_journals WHERE id=? AND company_id=? AND status='posted' AND version=?)", bind_count: 3 };

/// Native successor of the AI budget guard.
pub const FINANCE_GUARD_AI_BUDGET: &str = "finance_guard_ai_budget";
const GUARD_FINANCE_GUARD_AI_BUDGET: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_AI_BUDGET, condition: "(SELECT count(*) FROM (SELECT company_id,month FROM social_ai_usage UNION ALL SELECT company_id,month FROM expense_ai_usage UNION ALL SELECT company_id,month FROM (SELECT \"id\",\"company_id\",\"actor_id\",\"month\",\"state\",\"lease_until\",\"input_tokens\",\"output_tokens\",\"created_at\" FROM request_ai_usage) request_ai_usage UNION ALL SELECT company_id,month FROM finance_ai_usage UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM ai_workspace_turns UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM (SELECT \"id\",\"report_id\",\"company_id\",\"user_id\",\"assignment_id\",\"scope_key\",\"question\",\"input_json\",\"actor_json\",\"provider_json\",\"state\",\"proposal_json\",\"error\",\"lease_token\",\"lease_until\",\"attempts\",\"created_at\",\"updated_at\" FROM executive_generation_jobs) executive_generation_jobs) calls WHERE company_id=? AND month=?)<COALESCE((SELECT ai_monthly_limit FROM beta_policy WHERE company_id=?),100) AND (SELECT count(*) FROM (SELECT company_id,business_date FROM finance_ai_usage UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE (SELECT timezone FROM finance_ai_policies WHERE company_id=expense_ai_proposals.company_id),'YYYY-MM-DD') FROM expense_ai_proposals WHERE finance_policy_version IS NOT NULL) reservations WHERE company_id=? AND business_date=?)<? AND (SELECT count(*) FROM (SELECT company_id,month FROM finance_ai_usage UNION ALL SELECT company_id,to_char(to_timestamp(created_at/1000.0) AT TIME ZONE 'UTC','YYYY-MM') FROM expense_ai_proposals WHERE finance_policy_version IS NOT NULL) reservations WHERE company_id=? AND month=?)<? AND (SELECT count(*) FROM finance_ai_usage WHERE company_id=? AND state='reserved' AND lease_until>?)<2", bind_count: 11 };

/// Native successors of the plan edition version guards.
pub const FINANCE_GUARD_PLAN_EDITION_APPROVED_VERSION: &str = "finance_guard_plan_edition_approved_version";
const GUARD_FINANCE_GUARD_PLAN_EDITION_APPROVED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PLAN_EDITION_APPROVED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_plan_editions WHERE id=? AND company_id=? AND version=? AND status='approved')", bind_count: 3 };
pub const FINANCE_GUARD_PLAN_EDITION_DRAFT_VERSION: &str = "finance_guard_plan_edition_draft_version";
const GUARD_FINANCE_GUARD_PLAN_EDITION_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_PLAN_EDITION_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_plan_editions WHERE id=? AND company_id=? AND version=? AND status='draft')", bind_count: 3 };

/// Native successors of the business contract command guards.
pub const FINANCE_GUARD_BUSINESS_CONTRACT_ACTIVE_VERSION: &str = "finance_guard_business_contract_active_version";
const GUARD_FINANCE_GUARD_BUSINESS_CONTRACT_ACTIVE_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BUSINESS_CONTRACT_ACTIVE_VERSION, condition: "EXISTS(SELECT 1 FROM finance_business_contracts WHERE id=? AND company_id=? AND status='active' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_BUSINESS_CONTRACT_RETAINED_VERSION: &str = "finance_guard_business_contract_retained_version";
const GUARD_FINANCE_GUARD_BUSINESS_CONTRACT_RETAINED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BUSINESS_CONTRACT_RETAINED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_business_contracts WHERE id=? AND company_id=? AND status IN ('active','cancelled','superseded') AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_CONTRACT_INVOICE_DRAFT_VOIDED: &str = "finance_guard_contract_invoice_draft_voided";
const GUARD_FINANCE_GUARD_CONTRACT_INVOICE_DRAFT_VOIDED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_CONTRACT_INVOICE_DRAFT_VOIDED, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=? AND status IN ('draft','voided') AND journal_id IS NULL AND posted_at IS NULL)", bind_count: 3 };
pub const FINANCE_GUARD_RECOGNITION_DRAFT_VERSION: &str = "finance_guard_recognition_draft_version";
const GUARD_FINANCE_GUARD_RECOGNITION_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_RECOGNITION_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_recognition_runs WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_RECOGNITION_POSTED_VERSION: &str = "finance_guard_recognition_posted_version";
const GUARD_FINANCE_GUARD_RECOGNITION_POSTED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_RECOGNITION_POSTED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_recognition_runs WHERE id=? AND company_id=? AND status='posted' AND version=?)", bind_count: 3 };

/// Native successors of the reporting statement and year-closing guards.
pub const FINANCE_GUARD_STATEMENT_PACKAGE_DRAFT_VERSION: &str = "finance_guard_statement_package_draft_version";
const GUARD_FINANCE_GUARD_STATEMENT_PACKAGE_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_STATEMENT_PACKAGE_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_statement_packages WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_YEAR_CLOSING_DRAFT_VERSION: &str = "finance_guard_year_closing_draft_version";
const GUARD_FINANCE_GUARD_YEAR_CLOSING_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_YEAR_CLOSING_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_year_closings WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_EARLIER_PERIODS_CLOSED: &str = "finance_guard_earlier_periods_closed";
const GUARD_FINANCE_GUARD_EARLIER_PERIODS_CLOSED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_EARLIER_PERIODS_CLOSED, condition: "NOT EXISTS(SELECT 1 FROM finance_periods WHERE company_id=? AND id<>? AND start_date<=? AND end_date>=? AND state<>'closed')", bind_count: 4 };

/// Native successors of the withholding bank guards.
pub const FINANCE_GUARD_WITHHOLDING_BANK_MATCH: &str = "finance_guard_withholding_bank_match";
const GUARD_FINANCE_GUARD_WITHHOLDING_BANK_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_BANK_MATCH, condition: "EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=? AND t.version=? AND t.match_status IN ('unmatched','proposed') AND t.amount_minor=? AND t.external_id=? AND s.bank_account=?)", bind_count: 6 };
pub const FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT_ACTIVE: &str = "finance_guard_withholding_bank_account_active";
const GUARD_FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT_ACTIVE, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND version=? AND status='active' AND control_kind='bank')", bind_count: 3 };

/// Native successors of the invoice-line command guards.
pub const FINANCE_GUARD_ACTIVE_PARTY_VERSION: &str = "finance_guard_active_party_version";
const GUARD_FINANCE_GUARD_ACTIVE_PARTY_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACTIVE_PARTY_VERSION, condition: "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND version=? AND status='active')", bind_count: 3 };
pub const FINANCE_GUARD_INVOICE_LINE_REVISION: &str = "finance_guard_invoice_line_revision";
const GUARD_FINANCE_GUARD_INVOICE_LINE_REVISION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVOICE_LINE_REVISION, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND line_revision=?)", bind_count: 3 };

/// Native successors of the VAT close reconciliation guards.
pub const FINANCE_GUARD_TAX_RECONCILIATION_EVIDENCE: &str = "finance_guard_tax_reconciliation_evidence";
const GUARD_FINANCE_GUARD_TAX_RECONCILIATION_EVIDENCE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_RECONCILIATION_EVIDENCE, condition: "COALESCE((SELECT jsonb_agg(to_jsonb(r) ORDER BY r.id,r.direction) FROM (WITH tax_accounts AS (\n      SELECT DISTINCT i.tax_account_id id,CASE WHEN i.kind='receivable' THEN 'output' ELSE 'input' END direction\n      FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.company_id=? AND j.chart_id=? AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    ) SELECT a.id,a.direction,ac.code,ac.name,\n      COALESCE((SELECT SUM(CASE WHEN a.direction='output' THEN l.base_credit_minor-l.base_debit_minor ELSE l.base_debit_minor-l.base_credit_minor END)\n        FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE l.account_id=a.id AND j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date BETWEEN ? AND ?),0) ledger_minor,\n      COALESCE((SELECT SUM(t.tax_minor) FROM finance_current_tax_entries t WHERE t.tax_account_id=a.id AND t.company_id=? AND t.chart_id=? AND t.direction=a.direction AND t.status='approved' AND t.accounting_date BETWEEN ? AND ?),0) register_minor,\n      COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_current_tax_entries t WHERE t.tax_account_id=a.id AND t.company_id=? AND t.chart_id=? AND t.direction=a.direction AND t.status='approved' AND t.accounting_date BETWEEN ? AND ?),'[]'::jsonb)::text register_evidence_json\n      FROM tax_accounts a JOIN finance_accounts ac ON ac.id=a.id ORDER BY a.id,a.direction) r),'[]'::jsonb)=?::jsonb", bind_count: 17 };
pub const FINANCE_GUARD_TAX_MISSING_SOURCES: &str = "finance_guard_tax_missing_sources";
const GUARD_FINANCE_GUARD_TAX_MISSING_SOURCES: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_MISSING_SOURCES, condition: "(SELECT COUNT(*) FROM (SELECT i.id FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id\n    WHERE i.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=i.company_id AND t.source_type='invoice' AND t.source_id=i.id AND t.status='approved')\n    UNION ALL SELECT r.id FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=r.credit_journal_id\n    WHERE r.company_id=? AND j.chart_id=? AND r.status='posted' AND j.status='posted' AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='commerce_return' AND t.source_id=r.id AND t.status='approved')\n    UNION ALL SELECT r.id FROM finance_billing_corrections r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_journals j ON j.id=r.credit_journal_id\n    WHERE r.company_id=? AND j.chart_id=? AND r.status='posted' AND j.status='posted' AND j.entry_date BETWEEN ? AND ? AND i.tax_account_id IS NOT NULL\n    AND NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='billing_credit' AND t.source_id=r.id AND t.status='approved')) pending)=0", bind_count: 12 };
pub const FINANCE_GUARD_TAX_PENDING_CORRECTIONS: &str = "finance_guard_tax_pending_corrections";
const GUARD_FINANCE_GUARD_TAX_PENDING_CORRECTIONS: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_PENDING_CORRECTIONS, condition: "(SELECT COUNT(*) FROM finance_vat_corrections c JOIN finance_tax_entries t ON t.id=c.root_entry_id WHERE c.company_id=? AND c.chart_id=? AND c.status='prepared' AND t.accounting_date<=?)=0", bind_count: 3 };

/// Native successor of the active account version guard.
pub const FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION: &str = "finance_guard_active_account_version";
const GUARD_FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND version=? AND status='active')", bind_count: 3 };

/// Native successors of the withholding remittance guards.
pub const FINANCE_GUARD_WITHHOLDING_REMITTED_BIT: &str = "finance_guard_withholding_remitted_bit";
const GUARD_FINANCE_GUARD_WITHHOLDING_REMITTED_BIT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_REMITTED_BIT, condition: "EXISTS(SELECT 1 FROM finance_withholding_remittance_items i JOIN finance_withholding_remittances r ON r.id=i.remittance_id WHERE i.assessment_id=? AND r.status='confirmed')::integer=?", bind_count: 2 };
pub const FINANCE_GUARD_WITHHOLDING_PACKAGE_DRAFT_VERSION: &str = "finance_guard_withholding_package_draft_version";
const GUARD_FINANCE_GUARD_WITHHOLDING_PACKAGE_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_PACKAGE_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_withholding_packages WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_WITHHOLDING_PACKAGE_APPROVED_VERSION: &str = "finance_guard_withholding_package_approved_version";
const GUARD_FINANCE_GUARD_WITHHOLDING_PACKAGE_APPROVED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_PACKAGE_APPROVED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_withholding_packages WHERE id=? AND company_id=? AND status='approved' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_WITHHOLDING_REMITTANCE_CONFIRMED_VERSION: &str = "finance_guard_withholding_remittance_confirmed_version";
const GUARD_FINANCE_GUARD_WITHHOLDING_REMITTANCE_CONFIRMED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_WITHHOLDING_REMITTANCE_CONFIRMED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_withholding_remittances WHERE id=? AND company_id=? AND status='confirmed' AND version=?)", bind_count: 3 };

/// Native successors of the acquisition decision guards.
pub const FINANCE_GUARD_ACQUISITION_APPROVED_VERSION: &str = "finance_guard_acquisition_approved_version";
const GUARD_FINANCE_GUARD_ACQUISITION_APPROVED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACQUISITION_APPROVED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_acquisitions WHERE id=? AND company_id=? AND holding_id=? AND status='approved' AND version=?)", bind_count: 4 };
pub const FINANCE_GUARD_ACQUISITION_DRAFT_VERSION: &str = "finance_guard_acquisition_draft_version";
const GUARD_FINANCE_GUARD_ACQUISITION_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_ACQUISITION_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_acquisitions WHERE id=? AND company_id=? AND holding_id=? AND status='draft' AND version=?)", bind_count: 4 };

/// Native successors of the Thai document amendment guards.
pub const FINANCE_GUARD_THAI_DOCUMENT_ACTIVE: &str = "finance_guard_thai_document_active";
const GUARD_FINANCE_GUARD_THAI_DOCUMENT_ACTIVE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_DOCUMENT_ACTIVE, condition: "NOT EXISTS(SELECT 1 FROM finance_thai_document_events WHERE document_id=? AND action IN ('cancelled','superseded'))", bind_count: 1 };
pub const FINANCE_GUARD_THAI_CHANGE_DRAFT_VERSION: &str = "finance_guard_thai_change_draft_version";
const GUARD_FINANCE_GUARD_THAI_CHANGE_DRAFT_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_CHANGE_DRAFT_VERSION, condition: "EXISTS(SELECT 1 FROM finance_thai_document_changes WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
pub const FINANCE_GUARD_THAI_PAYMENT_SETTLED: &str = "finance_guard_thai_payment_settled";
const GUARD_FINANCE_GUARD_THAI_PAYMENT_SETTLED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_PAYMENT_SETTLED, condition: "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND status='settled')", bind_count: 2 };
pub const FINANCE_GUARD_THAI_INVOICE_POSTED: &str = "finance_guard_thai_invoice_posted";
const GUARD_FINANCE_GUARD_THAI_INVOICE_POSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_THAI_INVOICE_POSTED, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND status IN ('posted','partially_paid','paid'))", bind_count: 2 };

/// Native successors of the bank command transaction and journal guards.
pub const FINANCE_GUARD_BANK_TXN_OPEN_VERSION: &str = "finance_guard_bank_txn_open_version";
const GUARD_FINANCE_GUARD_BANK_TXN_OPEN_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_TXN_OPEN_VERSION, condition: "EXISTS(SELECT 1 FROM finance_bank_transactions WHERE id=? AND company_id=? AND version=? AND match_status IN ('unmatched','proposed'))", bind_count: 3 };
pub const FINANCE_GUARD_BANK_TXN_MATCHED_GROUP: &str = "finance_guard_bank_txn_matched_group";
const GUARD_FINANCE_GUARD_BANK_TXN_MATCHED_GROUP: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BANK_TXN_MATCHED_GROUP, condition: "EXISTS(SELECT 1 FROM finance_bank_transactions WHERE id=? AND company_id=? AND match_status='matched' AND matched_type='group' AND matched_id=?)", bind_count: 3 };
pub const FINANCE_GUARD_JOURNAL_POSTED_VERSION: &str = "finance_guard_journal_posted_version";
const GUARD_FINANCE_GUARD_JOURNAL_POSTED_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_POSTED_VERSION, condition: "EXISTS(SELECT 1 FROM finance_journals WHERE id=? AND company_id=? AND version=? AND status='posted')", bind_count: 3 };

/// Native successors of the VAT family evidence and register JSON comparisons.
pub const FINANCE_GUARD_TAX_FAMILY_EVIDENCE: &str = "finance_guard_tax_family_evidence";
const GUARD_FINANCE_GUARD_TAX_FAMILY_EVIDENCE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_FAMILY_EVIDENCE, condition: "(jsonb_build_object(\n  'returns',COALESCE((SELECT jsonb_agg(jsonb_build_object('id',r.id,'version',r.version,'status',r.status,'journal',r.credit_journal_id) ORDER BY r.id) FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) r WHERE r.company_id=? AND r.invoice_id=?),'[]'::jsonb),\n  'billingCredits',COALESCE((SELECT jsonb_agg(jsonb_build_object('id',r.id,'version',r.version,'status',r.status,'journal',r.credit_journal_id) ORDER BY r.id) FROM finance_billing_corrections r WHERE r.company_id=? AND r.invoice_id=?),'[]'::jsonb),\n  'entries',COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_current_tax_entries t WHERE t.company_id=? AND\n    ((t.source_type='invoice' AND t.source_id=?) OR (t.source_type='commerce_return' AND t.source_id IN (SELECT id FROM (SELECT \"id\",\"company_id\",\"branch_id\",\"order_id\",\"fulfillment_id\",\"invoice_id\",\"kind\",\"number\",\"return_date\",\"reason\",\"status\",\"subtotal_minor\",\"tax_minor\",\"total_minor\",\"stock_journal_id\",\"credit_journal_id\",\"version\",\"requested_by\",\"approved_by\",\"created_at\",\"updated_at\",\"credited_minor\",\"refund_minor\",\"base_credit_minor\",\"base_credited_minor\",\"base_refund_minor\",\"fx_journal_id\",\"goods_fx_journal_id\" FROM commerce_returns) commerce_returns WHERE company_id=? AND invoice_id=?)) OR (t.source_type='billing_credit' AND t.source_id IN (SELECT id FROM finance_billing_corrections WHERE company_id=? AND invoice_id=?))))),'[]'::jsonb))::text)::jsonb=?::jsonb", bind_count: 11 };
pub const FINANCE_GUARD_TAX_REGISTER_JSON: &str = "finance_guard_tax_register_json";
const GUARD_FINANCE_GUARD_TAX_REGISTER_JSON: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_REGISTER_JSON, condition: "(COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_current_tax_entries t WHERE t.company_id=? AND t.chart_id=? AND t.claim_month=?),'[]'::jsonb)::text)::jsonb=?::jsonb", bind_count: 4 };

/// Native successor of the supplier-batch owner witness guard.
pub const FINANCE_GUARD_SUPPLIER_BATCH_OWNER: &str = "finance_guard_supplier_batch_owner";
const GUARD_FINANCE_GUARD_SUPPLIER_BATCH_OWNER: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_SUPPLIER_BATCH_OWNER, condition: "(SELECT jsonb_build_object('batch',to_jsonb(b)-'version'-'updated_at','instructions',(SELECT jsonb_agg(to_jsonb(i)-'version'-'updated_at' ORDER BY i.id) FROM finance_supplier_instructions i WHERE i.batch_id=b.id))::text image FROM finance_supplier_batches b WHERE b.id=? AND b.company_id=?)=?", bind_count: 3 };

/// Native successor of the tax identity decision status/version guard.
pub const FINANCE_GUARD_TAX_IDENTITY_STATUS_VERSION: &str = "finance_guard_tax_identity_status_version";
const GUARD_FINANCE_GUARD_TAX_IDENTITY_STATUS_VERSION: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_TAX_IDENTITY_STATUS_VERSION, condition: "EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };

/// Native successor of the refund bank-match confirm guard.
pub const FINANCE_GUARD_REFUND_BANK_MATCH: &str = "finance_guard_refund_bank_match";
pub const FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY: &str = "finance_guard_goods_account_category";
pub const FINANCE_GUARD_INVENTORY_CONSUMPTION_MAPPING: &str = "finance_guard_inventory_consumption_mapping";
const GUARD_FINANCE_GUARD_INVENTORY_CONSUMPTION_MAPPING: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_INVENTORY_CONSUMPTION_MAPPING, condition: r#"EXISTS(SELECT 1 FROM commerce_settings s JOIN finance_charts c ON c.id=s.chart_id
    JOIN finance_accounts inventory ON inventory.id=s.inventory_account_id AND inventory.company_id=s.company_id AND inventory.chart_id=s.chart_id AND inventory.category='asset' AND inventory.status='active'
    JOIN finance_accounts expense ON expense.id=s.cogs_account_id AND expense.company_id=s.company_id AND expense.chart_id=s.chart_id AND expense.category IN ('expense','other_expense') AND expense.status='active'
    WHERE s.company_id=? AND s.inventory_account_id=? AND s.cogs_account_id=? AND inventory.currency=c.base_currency AND expense.currency=c.base_currency AND inventory.id<>expense.id)"#, bind_count: 3 };
const GUARD_FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY, condition: "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category=? AND status='active')", bind_count: 5 };
const GUARD_FINANCE_GUARD_REFUND_BANK_MATCH: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_REFUND_BANK_MATCH, condition: r#"EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=? AND t.version=? AND t.match_status IN ('unmatched','proposed') AND t.amount_minor=? AND t.currency=? AND s.bank_account=?)"#, bind_count: 6 };
/// Native successor of the journal open-period guard.
pub const FINANCE_GUARD_JOURNAL_OPEN_PERIOD: &str = "finance_guard_journal_open_period";
const GUARD_FINANCE_GUARD_JOURNAL_OPEN_PERIOD: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_OPEN_PERIOD, condition: r#"EXISTS(SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open' AND start_date<=? AND end_date>=?)"#, bind_count: 4 };
/// Native successor of the journal posting-account guard.
pub const FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT: &str = "finance_guard_journal_posting_account";
const GUARD_FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT, condition: r#"EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND status='active')"#, bind_count: 3 };
/// Native successor of the landed-cost posted receipt guard.
pub const FINANCE_GUARD_LANDED_COST_POSTED_RECEIPT: &str = "finance_guard_landed_cost_posted_receipt";
const GUARD_FINANCE_GUARD_LANDED_COST_POSTED_RECEIPT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_LANDED_COST_POSTED_RECEIPT, condition: r#"EXISTS(SELECT 1 FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id JOIN finance_journals j ON j.id=f.journal_id WHERE f.id=? AND f.version=? AND o.company_id=? AND o.kind='purchase' AND j.status='posted')"#, bind_count: 3 };
/// Native successor of the inventory-count open-period guard.
pub const FINANCE_GUARD_COUNT_OPEN_PERIOD: &str = "finance_guard_count_open_period";
const GUARD_FINANCE_GUARD_COUNT_OPEN_PERIOD: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_COUNT_OPEN_PERIOD, condition: "EXISTS(SELECT 1 FROM finance_periods WHERE id=? AND state='open')", bind_count: 1 };
/// Native successor of the hospitality tax current-invoice guard.
pub const FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT: &str = "finance_guard_hospitality_tax_invoice_current";
const GUARD_FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT, condition: r#"EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND source_type=? AND currency=? AND total_minor=? AND tax_minor=? AND status IN ('posted','partially_paid','paid'))"#, bind_count: 6 };
/// Native successor of the book-adjustment draft status/version guard.
pub const FINANCE_GUARD_BOOK_ADJUSTMENT_DRAFT: &str = "finance_guard_book_adjustment_draft";
const GUARD_FINANCE_GUARD_BOOK_ADJUSTMENT_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BOOK_ADJUSTMENT_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_book_adjustments WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
/// Native successor of the book-adjustment posted status/version guard.
pub const FINANCE_GUARD_BOOK_ADJUSTMENT_POSTED: &str = "finance_guard_book_adjustment_posted";
const GUARD_FINANCE_GUARD_BOOK_ADJUSTMENT_POSTED: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BOOK_ADJUSTMENT_POSTED, condition: "EXISTS(SELECT 1 FROM finance_book_adjustments WHERE id=? AND company_id=? AND status='posted' AND version=?)", bind_count: 3 };

/// Native successor of the billing-correction draft status/version guard.
pub const FINANCE_GUARD_BILLING_CORRECTION_DRAFT: &str = "finance_guard_billing_correction_draft";
const GUARD_FINANCE_GUARD_BILLING_CORRECTION_DRAFT: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BILLING_CORRECTION_DRAFT, condition: "EXISTS(SELECT 1 FROM finance_billing_corrections WHERE id=? AND company_id=? AND status='draft' AND version=?)", bind_count: 3 };
/// Native successor of the billing-correction posted invoice version guard.
pub const FINANCE_GUARD_BILLING_CORRECTION_INVOICE: &str = "finance_guard_billing_correction_invoice";
const GUARD_FINANCE_GUARD_BILLING_CORRECTION_INVOICE: NativeFinanceGuard = NativeFinanceGuard { kind: FINANCE_GUARD_BILLING_CORRECTION_INVOICE, condition: "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=? AND status IN ('posted','partially_paid','paid'))", bind_count: 3 };

pub const GUARDS: &[NativeFinanceGuard] = &[
    GUARD_FINANCE_GUARD_ACCOUNT_VERSION_5,
    GUARD_FINANCE_GUARD_ACCOUNT_VERSION_3,
    GUARD_FINANCE_GUARD_ACCOUNT_NEW,
    GUARD_FINANCE_GUARD_JOURNAL_EDITABLE,
    GUARD_FINANCE_GUARD_JOURNAL_BALANCED,
    GUARD_FINANCE_GUARD_PAYMENT_SETTLED,
    GUARD_FINANCE_GUARD_PAYMENT_BANK_MATCH,
    GUARD_FINANCE_GUARD_PAYMENT_NOT_REVERSED,
    GUARD_FINANCE_GUARD_PAYMENT_CREDITED_SOURCE,
    GUARD_FINANCE_GUARD_JOURNAL_ACTIVE_ACCOUNTS,
    GUARD_FINANCE_GUARD_JOURNAL_OPENING_SUBLEDGERS,
    GUARD_FINANCE_GUARD_INVOICE_DRAFT_STANDALONE,
    GUARD_FINANCE_GUARD_INVOICE_DRAFT_STATUS,
    GUARD_FINANCE_GUARD_PAYMENT_RELEASED_VERSION,
    GUARD_FINANCE_GUARD_FX_JOURNAL_POSTED,
    GUARD_FINANCE_GUARD_BANK_DUPLICATE_STATEMENT,
    GUARD_FINANCE_GUARD_BANK_ALREADY_MATCHED,
    GUARD_FINANCE_GUARD_PERIOD_OPEN_END_DATE,
    GUARD_FINANCE_GUARD_FX_RUN_POSTED,
    GUARD_FINANCE_GUARD_FX_RUN_PREPARED,
    GUARD_FINANCE_GUARD_ACCOUNT_UNUSED,
    GUARD_FINANCE_GUARD_PERIOD_OPEN_DATES,
    GUARD_FINANCE_GUARD_JOURNAL_BATCH_FINGERPRINT,
    GUARD_FINANCE_GUARD_PARTY_ACTIVE,
    GUARD_FINANCE_GUARD_INVOICE_SETTLEMENT_SOURCE,
    GUARD_FINANCE_GUARD_BANK_ACCOUNT_CURRENCY,
    GUARD_FINANCE_GUARD_PAYMENT_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_PAYMENT_APPROVED_VERSION,
    GUARD_FINANCE_GUARD_BANK_TRANSACTION_MATCH,
    GUARD_FINANCE_GUARD_INVOICE_ALLOCATABLE,
    GUARD_FINANCE_GUARD_INVOICE_OUTSTANDING_FLOOR,
    GUARD_FINANCE_GUARD_SUPPLIER_RESERVATION,
    GUARD_FINANCE_GUARD_PAYMENT_ALLOCATION_TARGETS,
    GUARD_FINANCE_GUARD_PAYMENT_ALLOCATION_HISTORY,
    GUARD_FINANCE_GUARD_BANK_EXTERNAL_ID_NEW,
    GUARD_FINANCE_GUARD_BANK_ACCOUNT_SECONDARY_CHART,
    GUARD_FINANCE_GUARD_BANK_PAYMENT_MATCH,
    GUARD_FINANCE_GUARD_BANK_GROUP_UNMATCHED,
    GUARD_FINANCE_GUARD_FX_RUN_PREPARED_SIMPLE,
    GUARD_FINANCE_GUARD_INVOICE_OUTSTANDING_EQUAL,
    GUARD_FINANCE_GUARD_COMMERCE_FULFILLMENT_INVOICED,
    GUARD_FINANCE_GUARD_COMMERCE_RETURN_POSTED,
    GUARD_FINANCE_GUARD_COMMERCE_RETURN_FX_JOURNAL,
    GUARD_FINANCE_GUARD_THAI_DOCUMENT_NUMBER,
    GUARD_FINANCE_GUARD_THAI_INVOICE_SOURCE,
    GUARD_FINANCE_GUARD_THAI_SINGLE_DOCUMENT,
    GUARD_FINANCE_GUARD_CONSOLIDATION_ELIMINATION_SOURCE_UNIQUE,
    GUARD_FINANCE_GUARD_CONSOLIDATION_ELIMINATION_VERSION,
    GUARD_FINANCE_GUARD_CONSOLIDATION_JOURNAL_NOT_REVERSED,
    GUARD_FINANCE_GUARD_CONSOLIDATION_JOURNAL_LINE_UNIQUE,
    GUARD_FINANCE_GUARD_CONSOLIDATION_RUN_UNIQUE,
    GUARD_FINANCE_GUARD_CONSOLIDATION_RUN_VERSION,
    GUARD_FINANCE_GUARD_INTERCOMPANY_ENTITY_UNIQUE,
    GUARD_FINANCE_GUARD_INTERCOMPANY_EVENT_INDEPENDENT,
    GUARD_FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT,
    GUARD_FINANCE_GUARD_GROUP_EDITION_VERSION,
    GUARD_FINANCE_GUARD_ASSET_POLICY_EDITION_VERSION,
    GUARD_FINANCE_GUARD_ASSET_POLICY_RUN_VERSION,
    GUARD_FINANCE_GUARD_WITHHOLDING_SOURCE_COUNT,
    GUARD_FINANCE_GUARD_WITHHOLDING_SOURCE_DOCUMENT,
    GUARD_FINANCE_GUARD_COLLECTIONS_TOOL,
    GUARD_FINANCE_GUARD_COLLECTION_INVOICE_PREPARE,
    GUARD_FINANCE_GUARD_COLLECTION_INVOICE_REVISE,
    GUARD_FINANCE_GUARD_COLLECTION_INVOICE_DECIDE,
    GUARD_FINANCE_GUARD_COMMERCE_JOURNAL_PERIODS_OPEN,
    GUARD_FINANCE_GUARD_COMMERCE_CHART_INVOICE_FX,
    GUARD_FINANCE_GUARD_COMMERCE_INVOICE_OUTSTANDING,
    GUARD_FINANCE_GUARD_REFUND_OBLIGATION_PENDING,
    GUARD_FINANCE_GUARD_REFUND_OBLIGATION_AVAILABLE,
    GUARD_FINANCE_GUARD_REFUND_INSTRUCTION_PREPARED,
    GUARD_FINANCE_GUARD_REFUND_INSTRUCTION_EXPORTED,
    GUARD_FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION,
    GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_SOURCE,
    GUARD_FINANCE_GUARD_WITHHOLDING_PACKAGE_PENDING,
    GUARD_FINANCE_GUARD_TAX_PARTY_VERSION,
    GUARD_FINANCE_GUARD_TAX_PROFILE_STATUTORY,
    GUARD_FINANCE_GUARD_TAX_CLOSE_PROFILE_ABSENT,
    GUARD_FINANCE_GUARD_TAX_CLOSE_PROFILE,
    GUARD_FINANCE_GUARD_TAX_FAMILY_CORRECTION_ABSENT,
    GUARD_FINANCE_GUARD_TAX_PROFILE_APPROVED,
    GUARD_FINANCE_GUARD_TAX_CALCULATION_PREPARED,
    GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_APPROVED,
    GUARD_FINANCE_GUARD_WITHHOLDING_INVOICE_POSTED,
    GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_ABSENT,
    GUARD_FINANCE_GUARD_ACCRUAL_RUN_PREPARED,
    GUARD_FINANCE_GUARD_ACCRUAL_PERIOD_OPEN,
    GUARD_FINANCE_GUARD_ASSET_POLICY_ABSENT,
    GUARD_FINANCE_GUARD_ASSET_DRAFT_DISPOSAL_ABSENT,
    GUARD_FINANCE_GUARD_COLLECTION_REVISE_PARENT,
    GUARD_FINANCE_GUARD_COLLECTION_CASE_VERSION,
    GUARD_FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY,
    GUARD_FINANCE_GUARD_COMMERCE_PARTY_VERSION,
    GUARD_FINANCE_GUARD_TAX_VAT_CORRECTION_VOLUME,
    GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_OPEN,
    GUARD_FINANCE_GUARD_SUPPLIER_BATCH_OWNER,
    GUARD_FINANCE_GUARD_TAX_FAMILY_EVIDENCE,
    GUARD_FINANCE_GUARD_TAX_REGISTER_JSON,
    GUARD_FINANCE_GUARD_BANK_TXN_OPEN_VERSION,
    GUARD_FINANCE_GUARD_BANK_TXN_MATCHED_GROUP,
    GUARD_FINANCE_GUARD_JOURNAL_POSTED_VERSION,
    GUARD_FINANCE_GUARD_THAI_DOCUMENT_ACTIVE,
    GUARD_FINANCE_GUARD_THAI_CHANGE_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_THAI_PAYMENT_SETTLED,
    GUARD_FINANCE_GUARD_THAI_INVOICE_POSTED,
    GUARD_FINANCE_GUARD_ACQUISITION_APPROVED_VERSION,
    GUARD_FINANCE_GUARD_ACQUISITION_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_WITHHOLDING_REMITTED_BIT,
    GUARD_FINANCE_GUARD_WITHHOLDING_PACKAGE_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_WITHHOLDING_PACKAGE_APPROVED_VERSION,
    GUARD_FINANCE_GUARD_WITHHOLDING_REMITTANCE_CONFIRMED_VERSION,
    GUARD_FINANCE_GUARD_ACTIVE_ACCOUNT_VERSION,
    GUARD_FINANCE_GUARD_TAX_RECONCILIATION_EVIDENCE,
    GUARD_FINANCE_GUARD_TAX_MISSING_SOURCES,
    GUARD_FINANCE_GUARD_TAX_PENDING_CORRECTIONS,
    GUARD_FINANCE_GUARD_ACTIVE_PARTY_VERSION,
    GUARD_FINANCE_GUARD_INVOICE_LINE_REVISION,
    GUARD_FINANCE_GUARD_STATEMENT_PACKAGE_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_YEAR_CLOSING_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_EARLIER_PERIODS_CLOSED,
    GUARD_FINANCE_GUARD_BUSINESS_CONTRACT_ACTIVE_VERSION,
    GUARD_FINANCE_GUARD_BUSINESS_CONTRACT_RETAINED_VERSION,
    GUARD_FINANCE_GUARD_CONTRACT_INVOICE_DRAFT_VOIDED,
    GUARD_FINANCE_GUARD_RECOGNITION_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_RECOGNITION_POSTED_VERSION,
    GUARD_FINANCE_GUARD_PLAN_EDITION_APPROVED_VERSION,
    GUARD_FINANCE_GUARD_PLAN_EDITION_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_AI_BUDGET,
    GUARD_FINANCE_GUARD_WITHHOLDING_BANK_MATCH,
    GUARD_FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT_ACTIVE,
    GUARD_FINANCE_GUARD_WITHHOLDING_UNREMITTED,
    GUARD_FINANCE_GUARD_WITHHOLDING_LIABILITY_ACCOUNT_ACTIVE,
    GUARD_FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT_CREATOR,
    GUARD_FINANCE_GUARD_ACCRUAL_SCHEDULE_VERSION,
    GUARD_FINANCE_GUARD_ASSET_VERSION,
    GUARD_FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE,
    GUARD_FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE,
    GUARD_FINANCE_GUARD_REFUND_INSTRUCTION_STATUS_VERSION,
    GUARD_FINANCE_GUARD_REFUND_OBLIGATION_APPROVED_FLOOR,
    GUARD_FINANCE_GUARD_TAX_VAT_CORRECTION_PREPARED,
    GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_PREPARED,
    GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_APPROVED_FOR_EXPORT,
    GUARD_FINANCE_GUARD_TAX_ENTRY_PREPARED,
    GUARD_FINANCE_GUARD_TAX_CURRENT_ENTRY_APPROVED,
    GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_CONSUMED,
    GUARD_FINANCE_GUARD_WITHHOLDING_ASSESSMENT_DRAFT,
    GUARD_FINANCE_GUARD_ACCRUAL_SCHEDULE_ACTIVE,
    GUARD_FINANCE_GUARD_ASSET_DISPOSAL_DRAFT,
    GUARD_FINANCE_GUARD_INSTRUMENT_EDITION_DRAFT,
    GUARD_FINANCE_GUARD_TAX_STATUTORY_PACKAGE_EXPORTED,
    GUARD_FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT,
    GUARD_FINANCE_GUARD_INSTRUMENT_RUN_DRAFT,
    GUARD_FINANCE_GUARD_AI_POLICY_ENABLED,
    GUARD_FINANCE_GUARD_AI_POLICY_VERSION,
    GUARD_FINANCE_GUARD_AI_LEASE,
    GUARD_FINANCE_GUARD_AI_PROPOSAL_EDITABLE,
    GUARD_FINANCE_GUARD_AI_PROPOSAL_READY,
    GUARD_FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION,
    GUARD_FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION,
    GUARD_FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT,
    GUARD_FINANCE_GUARD_ENGINE_RUN_VERSION,
    GUARD_FINANCE_GUARD_REPORTING_REVISION,
    GUARD_FINANCE_GUARD_REPORTING_PROFILE,
    GUARD_FINANCE_GUARD_STATEMENT_EDITION_NEW,
    GUARD_FINANCE_GUARD_YEAR_DRAFT_JOURNALS,
    GUARD_FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION,
    GUARD_FINANCE_GUARD_POSTING_CHART_ACTIVE,
    GUARD_FINANCE_GUARD_OPENING_JOURNAL_ABSENT,
    GUARD_FINANCE_GUARD_TAX_CORRECTION_FAMILY,
    GUARD_FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE,
    GUARD_FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING,
    GUARD_FINANCE_GUARD_INSTRUMENT_BANK_MATCH,
    GUARD_FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION,
    GUARD_FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY,
    GUARD_FINANCE_GUARD_TAX_IDENTITY_PREVIOUS,
    GUARD_FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT,
    GUARD_FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT,
    GUARD_FINANCE_GUARD_COMPANY_TOOL_VERSION,
    GUARD_FINANCE_GUARD_STARTER_CHART_ABSENT,
    GUARD_FINANCE_GUARD_INTERCOMPANY_VERSION,
    GUARD_FINANCE_GUARD_MARKETING_POSTED_EXPENSE,
    GUARD_FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION,
    GUARD_FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH,
    GUARD_FINANCE_GUARD_COMMERCE_RETURN_BALANCED,
    GUARD_FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM,
    GUARD_FINANCE_GUARD_SUPPLIER_BILL_DRAFT_UNPOSTED,
    GUARD_FINANCE_GUARD_INVOICE_PAYMENT_VERSION,
    GUARD_FINANCE_GUARD_ACCOUNTING_PROFILE_ACTIVE_THB_CHART,
    GUARD_FINANCE_GUARD_ACCOUNTING_PROFILE_NO_APPROVED,
    GUARD_FINANCE_GUARD_ACCOUNTING_PROFILE_DRAFT_VERSION,
    GUARD_FINANCE_GUARD_PAYROLL_OTHER_BANK_STATEMENT_VERSION,
    GUARD_FINANCE_GUARD_COMMERCE_INVOICE_VERSION,
    GUARD_FINANCE_GUARD_COMMERCE_PARTY_CREDIT_LIMIT,
    GUARD_FINANCE_GUARD_OWNED_REVERSAL_SOURCE_JOURNAL,
    GUARD_FINANCE_GUARD_TAX_IDENTITY_STATUS_VERSION,
    GUARD_FINANCE_GUARD_BOOK_ADJUSTMENT_DRAFT,
    GUARD_FINANCE_GUARD_BOOK_ADJUSTMENT_POSTED,
    GUARD_FINANCE_GUARD_BILLING_CORRECTION_DRAFT,
    GUARD_FINANCE_GUARD_BILLING_CORRECTION_INVOICE,
    GUARD_FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT,
    GUARD_FINANCE_GUARD_COUNT_OPEN_PERIOD,
    GUARD_FINANCE_GUARD_LANDED_COST_POSTED_RECEIPT,
    GUARD_FINANCE_GUARD_JOURNAL_OPEN_PERIOD,
    GUARD_FINANCE_GUARD_JOURNAL_POSTING_ACCOUNT,
    GUARD_FINANCE_GUARD_REFUND_BANK_MATCH,
    GUARD_FINANCE_GUARD_GOODS_ACCOUNT_CATEGORY,
    GUARD_FINANCE_GUARD_INVENTORY_CONSUMPTION_MAPPING,
];

pub fn guard_statement(kind: &str) -> Option<&'static NativeFinanceGuard> { GUARDS.iter().find(|guard| guard.kind == kind) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guards_declare_matching_placeholder_counts() {
        for guard in GUARDS {
            assert_eq!(guard.condition.matches('?').count(), guard.bind_count, "{}", guard.kind);
            assert!(!guard.condition.contains('$'), "{}", guard.kind);
        }
    }

    #[test]
    fn read_plan_is_holding_scoped_and_ledger_free() {
        for kind in [
            RD_ASSET_POLICY_ROW,
            RD_ASSET_POLICY_RUNS,
            RD_INSTRUMENT_EDITION,
            RD_INSTRUMENT_RUNS,
            RD_COLLECTION_CASE_ROW,
            RD_BUSINESS_BILL_ROW,
            RD_PERIOD_END_DATES,
            RD_ALL_PERIODS,
            RD_SUPPLIER_BATCH_ROW,
            RD_SUPPLIER_INSTRUCTION_ROW,
            RD_SUPPLIER_BATCH_LIST,
            RD_SUPPLIER_BATCH_WORK_LIST,
            RD_SUPPLIER_BATCH_ITEMS,
            RD_SUPPLIER_BATCH_INVOICES,
            RD_SUPPLIER_BATCH_INVOICE,
            RD_SUPPLIER_BATCH_ACCOUNTS,
            RD_SUPPLIER_BATCH_PERIODS,
            RD_SUPPLIER_BATCH_BANK,
            RD_TAX_PROFILE,
            RD_TAX_PACKAGE,
            RD_TAX_CORRECTION,
            RD_TAX_ENTRY,
            RD_TAX_PREVIOUS_ENTRY,
            RD_TAX_ORIGINAL_ENTRY,
            RD_TAX_PENDING_FAMILY,
            RD_TAX_PROFILES,
            RD_TAX_CHART,
            RD_TAX_CURRENT_ENTRY,
            RD_TAX_PENDING_CORRECTION_COUNT,
            RD_TAX_CLOSE_PROFILE,
            RD_BANK_IMPORTED_FILE,
            RD_TAX_IDENTITY_ACTIVE_PARTY,
            RD_TAX_IDENTITY_PREDECESSOR,
            RD_TAX_IDENTITY_ROW,
            RD_TAX_IDENTITY_REVIEWED,
            RD_TAX_IDENTITY_LIST,
            RD_TAX_IDENTITY_PARTY_LIST,
            RD_ASSET_ACCOUNT_ROWS,
            RD_ASSET_EVENT_LIST,
            RD_ASSET_DISPOSAL_LIST,
            RD_ASSET_REVIEWED_POLICY,
            RD_ASSET_DEPRECIATION_HISTORY,
            RD_ASSET_LATEST_DEPRECIATION,
            RD_ASSET_RETAINED_POLICY_HASH,
            RD_ASSET_DIMENSION_VALUES,
            RD_REPORT_REVISION,
            RD_REPORT_PROFILE,
            RD_REPORT_PACKAGE_LIST,
            RD_REPORT_CLOSING_LIST,
            RD_REPORT_ACCOUNT_LIST,
            RD_REPORT_STATEMENT_HISTORY,
            RD_REPORT_PREVIOUS_PACKAGE,
            RD_REPORT_NEXT_EDITION,
            RD_REPORT_CHART,
            RD_REPORT_CHART_EXISTS,
            RD_REPORT_EXISTING_CLOSING,
            RD_REPORT_PERIOD,
            RD_REPORT_PACKAGE,
            RD_REPORT_YEAR_CLOSING,
            RD_REPORT_EQUITY_ACCOUNT,
            RD_WITHHOLDING_BANK_ACCOUNT,
            RD_WITHHOLDING_LIABILITY_ACCOUNT,
            RD_WITHHOLDING_INVOICE,
            RD_WITHHOLDING_CONFIGURED_OWNER,
            RD_WITHHOLDING_APPROVED_ASSESSMENT,
            RD_WITHHOLDING_CONSUMED_ASSESSMENT,
            RD_WITHHOLDING_PAYMENT_DOCUMENTS,
            RD_WITHHOLDING_WORKSPACE_IDENTITIES,
            RD_WITHHOLDING_REMIT_PACKAGE,
            RD_WITHHOLDING_REMIT_DOCUMENT,
            RD_WITHHOLDING_REMIT_JOURNAL_VALUE,
            RD_WITHHOLDING_REMIT_BANK_TXN,
            RD_WITHHOLDING_REMIT_PACKAGE_EDITION,
            RD_WITHHOLDING_REMIT_ROW,
            RD_WITHHOLDING_REMIT_PACKAGE_LIST,
            RD_WITHHOLDING_REMIT_BANK_CANDIDATES,
            RD_PLAN_ACCOUNTS,
            RD_PLAN_DIMENSION,
            RD_PLAN_BANK_ACCOUNT,
            RD_PLAN_EDITIONS,
            RD_PLAN_SNAPSHOTS,
            RD_PLAN_CATEGORY,
            RD_PLAN_EXPORT_ROW,
            RD_PLAN_SOURCE_SNAPSHOT,
            RD_CONTRACT_CUSTOMER,
            RD_CONTRACT_DIMENSIONS,
            RD_CONTRACT_DIMENSION_VALUE,
            RD_CONTRACT_TAX_CODE,
            RD_CONTRACT_BILLING_RUN,
            RD_CONTRACT_BILLING_EXISTS,
            RD_CONTRACT_BILL_SOURCE,
            RD_CONTRACT_POSTED_CORRECTION,
            RD_CONTRACT_POINT,
            RD_CONTRACT_CHART_POINT,
            RD_CONTRACT_SECONDARY_RULE,
            RD_CONTRACT_BILLED_WINDOW,
            RD_CONTRACT_POSTED_CREDIT,
            RD_CONTRACT_CHILD_BILL,
            RD_CONTRACT_RECOGNITION_EXISTS,
            RD_CONTRACT_BILL_CONTRACT_ID,
            RD_CONTRACT_RECOGNITION_INVOICE,
            RD_CONTRACT_OPEN_PERIOD,
            RD_CONTRACT_RECOGNITION_ITEM_EXISTS,
            RD_CONTRACT_RECOGNITION_ROW,
            RD_CONTRACT_POSTED_RECOGNITION_ROW,
            RD_CONTRACT_ZERO_BILL_ROW,
            RD_CONTRACT_PARENT_BILL_ROW,
            RD_CONTRACT_WORKSPACE_CONTRACTS,
            RD_CONTRACT_WORKSPACE_BILLS,
            RD_CONTRACT_WORKSPACE_RECOGNITIONS,
            RD_CONTRACT_WORKSPACE_ACCOUNTS,
            RD_CONTRACT_WORKSPACE_CUSTOMERS,
            RD_CONTRACT_WORKSPACE_CHARTS,
            RD_CONTRACT_WORKSPACE_PERIODS,
            RD_CONTRACT_WORKSPACE_CORRECTIONS,
            RD_INVOICE_REPORT_CHARTS,
            RD_INVOICE_ACCOUNTS,
            RD_INVOICE_LINE_HISTORY,
            RD_INVOICE_THAI_DOCUMENTS,
            RD_INVOICE_PAYMENT_REVERSAL,
            RD_INVOICE_OPEN_PERIODS,
            RD_INVOICE_STATEMENT_ROWS,
            RD_INVOICE_OPEN_INVOICES,
            RD_INVOICE2_INVOICE_SNAPSHOT,
            RD_INVOICE2_INVOICE_ALLOCATIONS,
            RD_INVOICE2_PAYMENTS,
            RD_INVOICE2_PAYMENT_ALLOCATIONS,
            RD_INVOICE2_BANK_CANDIDATES,
            RD_INVOICE2_BANK_ACCOUNTS,
            RD_INVOICE2_BANK_STATEMENT,
            RD_AI_POLICY,
            RD_AI_PROPOSAL_EXACT,
            RD_AI_CLAIMABLE,
            RD_AI_EVENTS,
            RD_AI_DUE_POLICIES,
            RD_AI_BANK_CANDIDATES,
            RD_AI_REPORT_CHARTS,
            RD_AI_PROPOSAL_BY_SOURCE,
            RD_ASSET_POLICY_RULE,
            RD_ASSET_POLICY_MAPPINGS,
            RD_ASSET_POLICY_POSTED_RUNS,
            RD_ASSET_POLICY_LEGACY,
            RD_ASSET_POLICY_WORKSPACE_ASSETS,
            RD_ASSET_POLICY_WORKSPACE_BOOKS,
            RD_ASSET_POLICY_DISPOSAL,
            RD_ASSET_POLICY_GAIN_LOSS,
            RD_ASSET_POLICY_ASSET,
            RD_ASSET_POLICY_DISPOSAL_PENDING,
            RD_ASSET_POLICY_EDITION_ROW,
            RD_ASSET_POLICY_LEGACY_COUNT,
            RD_ASSET_POLICY_RUN_PENDING,
            RD_ASSET_POLICY_OPEN_PERIOD,
            RD_ASSET_POLICY_RUN_ROW,
            RD_ASSET_POLICY_EDITION_PENDING,
            RD_ASSET_POLICY_WORKSPACE_POLICIES,
            RD_ASSET_POLICY_WORKSPACE_RUNS,
            RD_ASSET_POLICY_WORKSPACE_PERIODS,
            RD_ASSET_POLICY_DISPOSAL_ASSET,
            RD_FIN_COMMAND_EXISTS,
            RD_FIN_CHART_ROW,
            RD_FIN_ACCOUNT_ROW,
            RD_FIN_ACCOUNT_BY_CODE,
            RD_FIN_JOURNAL_DEBIT,
            RD_FIN_JOURNAL_ROW,
            RD_FIN_JOURNAL_LINES,
            RD_FIN_OPEN_PERIOD,
            RD_FIN2_ACCOUNT_INVOICE,
            RD_FIN2_BUSINESS_BILLED,
            RD_FIN2_EDITABLE_INVOICE,
            RD_FIN2_POSTABLE_INVOICE,
            RD_FIN2_INVOICE_CHART,
            RD_FIN2_SETTLED_MONEY,
            RD_FIN2_APPROVED_PAYMENT,
            RD_FIN2_FX_RUNS,
            RD_FIN3_BANK_ACCOUNT,
            RD_FIN3_PAID_PAYMENT,
            RD_FIN3_PAYMENT_ALLOCATIONS,
            RD_FIN3_CORRECTION_EXISTS,
            RD_FIN3_FX_RUN_PERIOD,
            RD_FIN3_PERIOD_BY_ID,
            RD_FIN3_BOOK_MAPPING,
            RD_FIN3_OTHER_ACCOUNTS,
            RD_FIN5_PAYMENT_BANK_RECEIPTS,
            RD_FIN5_DRAFT_ACCOUNT_USAGE,
            RD_FIN5_CHART_CURRENCY,
            RD_FIN5_ACCOUNT_UNUSED,
            RD_FIN5_CONFIRMATION_PAYMENT,
            RD_FIN5_REALIZED_FX_ACCOUNTS,
            RD_FIN5_BANK_ACCOUNT,
            RD_FIN5_FX_EXPOSURE_ROWS,
            RD_FIN5_FX_CURRENCIES,
            RD_FIN5_CLOSE_SUBLEDGER,
            RD_TAX_REGISTER_RECONCILIATION_ROWS,
            RD_TAX_REGISTER_MISSING_SOURCES,
            RD_TAX_REGISTER_REPLACEMENT_ENTRIES,
            RD_TAX_REGISTER_WORKSPACE_ENTRIES,
            RD_TAX_REGISTER_WORKSPACE_CANDIDATES,
            RD_TAX_REGISTER_WORKSPACE_PACKAGES,
            RD_TAX_REGISTER_WORKSPACE_CORRECTIONS,
            RD_TAX_REGISTER_CORRECTION_DETAIL_ROWS,
            RD_TAX_REGISTER_ENTRY_HISTORY,
            RD_TAX_REGISTER_PACKAGE_EVENTS,
            RD_MONEY_SCALE,
            RD_MONEY_SETTINGS,
            RD_MONEY_PREFERENCE,
            RD_MONEY_CARRY_SOURCE,
            RD_MONEY_REVERSAL_SOURCE,
            RD_PROFILE_LIST,
            RD_PROFILE_APPROVED_EXISTS,
            RD_PROFILE_EVENTS,
            RD_WORKSPACE_DUE_AMOUNTS,
            RD_WORKSPACE_GENERIC_PAYMENTS,
            RD_WORKSPACE_SUPPLIER_BATCHES,
            RD_WORKSPACE_PARTIES,
            RD_WORKSPACE_PROFILE_COUNT,
            RD_WORKSPACE_CONTROL_COUNT,
            RD_COMMERCE_SETTINGS_IMAGE,
            RD_COMMERCE_SALES_DEFAULTS,
            RD_COMMERCE_ORDER_ROW,
            RD_COMMERCE_ORDER_LIST,
            RD_COMMERCE_ORDER_WORK_LIST,
            RD_COMMERCE_FULFILLMENT_LIST,
            RD_COMMERCE_RETURN_LIST,
            RD_COMMERCE_FULFILLMENT_ROW,
            RD_COMMERCE_RETURN_ROW,
            RD_COMMERCE_FULFILLMENT_JOURNAL,
            RD_COMMERCE_RETURN_INVOICE,
            RD_THAI_DOCUMENT_SEQUENCE,
            RD_THAI_INVOICE_SOURCE,
            RD_THAI_INVOICE_DOCUMENT_EXISTS,
            RD_THAI_DOCUMENT_IDENTITIES,
            RD_THAI_DOCUMENT_EXPORT,
            RD_CONSOLIDATION_ENTITIES,
            RD_CONSOLIDATION_PERIOD,
            RD_CONSOLIDATION_SNAPSHOT_ACCOUNTS,
            RD_CONSOLIDATION_ELIMINATION_ROW,
            RD_CONSOLIDATION_JOURNAL_LINE_COUNT,
            RD_CONSOLIDATION_RUN_DUPLICATE,
            RD_CONSOLIDATION_ELIMINATION_DETAIL,
            RD_INTERCOMPANY_ENTITIES,
            RD_INTERCOMPANY_JOURNAL,
            RD_INTERCOMPANY_WORKSPACE_ENTITIES,
            RD_INTERCOMPANY_AVAILABLE_COMPANIES,
            RD_INTERCOMPANY_EXISTING_ENTITY,
            RD_INTERCOMPANY_PREVIOUS_ACTOR,
            RD_BOOK_OPENING_BALANCES,
            RD_BOOK_SOURCE_POSTED_SINCE,
            RD_BOOK_SECONDARY_RULE_ACTIVE,
            RD_BOOK_POSTED_CHART,
            RD_BOOK_WORKSPACE_RULES,
            RD_BOOK_WORKSPACE_MAPPINGS,
            RD_BOOK_WORKSPACE_DEFINITIONS,
            RD_BOOK_WORKSPACE_VALUES,
            RD_BOOK_ACTIVE_CHARTS,
            RD_BOOK_WORKSPACE_ACCOUNTS,
            RD_BOOK_CHART_PAIR,
            RD_BOOK_CHAIN,
            RD_BOOK_PRIMARY_CHART_BY_RULE,
            RD_BOOK_OPEN_PERIOD,
            RD_BOOK_ACCOUNTS,
            RD_BOOK_MAPPING_CHANGED,
            RD_COLLECTION_BANK_OPENING,
            RD_PAYROLL_PAYMENT_BATCH_TRANSACTION,
            RD_DOCUMENT_LEGACY_FIELD_JOURNAL,
            RD_REFUND_BANK_RETAINED_RECEIPT,
            RD_REFUND_BANK_MARKED_INSTRUCTION,
            RD_ACCRUAL_EXISTING_RUN,
            RD_ACCRUAL_RUN_ROW,
            RD_INSTRUMENT_HISTORY,
            RD_INSTRUMENT_DRAFT_CHILD_EDITION,
            RD_REFUND_BANK_ACCOUNT_ROW,
            RD_REFUND_BANK_CHART_ROW,
            RD_ACCRUAL_SCHEDULE_POINT,
            RD_ASSET_ROW,
            RD_ASSET_DISPOSAL_ROW,
            RD_INSTRUMENT_EDITION_ROW,
            RD_INSTRUMENT_RUN_ROW,
            RD_INSTRUMENT_CHART_POINT,
            RD_ASSET_DEPRECIATIONS,
            RD_SECONDARY_CHART_RULE_APPROVED,
            RD_ACTIVE_ACCOUNT_LIST,
            RD_ACTIVE_ACCOUNT_CHART_ID,
            RD_COMMERCE_OPEN_PERIODS,
            RD_COMMERCE_ACTIVE_PARTIES,
            RD_REFUND_FX_ACCOUNTS,
            RD_REFUND_WORKSPACE_FX_ACCOUNTS,
            RD_WITHHOLDING_REMITTED,
            RD_REFUND_BANK_IMPORT_REPLAY,
            RD_REFUND_BANK_INSTRUCTION_MARKER,
            RD_REFUND_CONFIRM_REPLAY,
            RD_ACCRUAL_OPEN_PERIODS,
            RD_ACCRUAL_SCHEDULE_DETAIL,
            RD_ACCRUAL_RUN_DETAIL,
            RD_ASSET_REFERENCE_LIST,
            RD_ASSET_DRAFT_DISPOSAL,
            RD_COMMERCE_ACCOUNT_PROBE,
            RD_REFUND_ACTIVE_CHART_CURRENCY,
        ] {
            assert!(is_read(kind), "{kind}");
            let read = read_statement(kind).expect("read kind");
            let trimmed = read.sql.trim_start();
            assert!(
                trimmed.starts_with("SELECT") || trimmed.starts_with("WITH"),
                "{kind}"
            );
            assert!(!trimmed.starts_with("INSERT"), "{kind}");
            assert!(!trimmed.starts_with("UPDATE"), "{kind}");
            assert!(!trimmed.starts_with("DELETE"), "{kind}");
            assert_eq!(read.sql.matches('?').count(), read.bind_count, "{kind}");
            assert_eq!(read.scope, "holding", "{kind}");
        }
        assert_eq!(READS.len(), 747);
        assert!(!is_read("finance_stmt_1"));
        assert!(read_statement("finance_stmt_1").is_none());
    }

    /// Parity witness: each native plan is the exact statement the retired
    /// TypeScript literal bound, with the caller's unit binds intact.
    #[test]
    fn read_plans_match_retired_owner_statements() {
        let row = read_statement(RD_ASSET_POLICY_ROW).expect("read kind");
        assert_eq!(row.bind_count, 2);
        assert_eq!(row.sql, SQL_RD_ASSET_POLICY_ROW);
        assert!(row.sql.ends_with("WHERE company_id=? AND id=?"));

        let runs = read_statement(RD_ASSET_POLICY_RUNS).expect("read kind");
        assert_eq!(runs.bind_count, 2);
        assert_eq!(runs.sql, SQL_RD_ASSET_POLICY_RUNS);
        assert!(runs.sql.ends_with("WHERE company_id=? AND policy_id=? ORDER BY ordinal,id"));

        let edition = read_statement(RD_INSTRUMENT_EDITION).expect("read kind");
        assert_eq!(edition.bind_count, 2);
        assert_eq!(edition.sql, SQL_RD_INSTRUMENT_EDITION);
        assert!(edition.sql.ends_with("WHERE company_id=? AND id=?"));

        let instrument_runs = read_statement(RD_INSTRUMENT_RUNS).expect("read kind");
        assert_eq!(instrument_runs.bind_count, 2);
        assert_eq!(instrument_runs.sql, SQL_RD_INSTRUMENT_RUNS);
        assert!(instrument_runs.sql.ends_with("WHERE company_id=? AND instrument_id=? ORDER BY ordinal,id"));

        let case = read_statement(RD_COLLECTION_CASE_ROW).expect("read kind");
        assert_eq!(case.bind_count, 2);
        assert!(case.sql.starts_with("SELECT c.*,i.version current_invoice_version"));
        assert!(case.sql.contains(
            "CASE WHEN EXISTS(SELECT 1 FROM finance_collection_cases child WHERE child.parent_case_id=c.id) THEN 0 ELSE 1 END is_current"
        ));
        assert!(case.sql.ends_with("WHERE c.company_id=? AND c.id=?"));

        let bill = read_statement(RD_BUSINESS_BILL_ROW).expect("read kind");
        assert_eq!(bill.bind_count, 2);
        assert!(bill.sql.starts_with("SELECT b.*,COALESCE(b.contract_content_json,c.content_json) effective_contract_content_json"));
        assert!(bill.sql.contains(
            "COALESCE(i.status,b.no_charge_status) invoice_status"
        ));
        assert!(bill.sql.contains(
            "CASE WHEN EXISTS(SELECT 1 FROM finance_business_billing_runs child WHERE child.parent_run_id=b.id) THEN 0 ELSE 1 END is_current"
        ));
        assert!(bill.sql.ends_with("WHERE b.id=? AND b.company_id=?"));

        let ends = read_statement(RD_PERIOD_END_DATES).expect("read kind");
        assert_eq!(ends.bind_count, 1);
        assert_eq!(
            ends.sql,
            "SELECT id,end_date FROM finance_periods WHERE company_id=? ORDER BY start_date DESC"
        );
        let periods = read_statement(RD_ALL_PERIODS).expect("read kind");
        assert_eq!(periods.bind_count, 1);
        assert_eq!(
            periods.sql,
            "SELECT * FROM finance_periods WHERE company_id=? ORDER BY start_date DESC"
        );
    }

    /// The supplier-batch reads preserve the retired owner semantics: the
    /// purchase fence and bank reconciliation are bound, never inlined, and
    /// the work list drops the console row cap without weakening the Company.
    #[test]
    fn supplier_batch_read_plans_preserve_source_and_pay_fences() {
        for kind in [
            RD_SUPPLIER_BATCH_ROW,
            RD_SUPPLIER_INSTRUCTION_ROW,
            RD_SUPPLIER_BATCH_LIST,
            RD_SUPPLIER_BATCH_WORK_LIST,
            RD_SUPPLIER_BATCH_ITEMS,
            RD_SUPPLIER_BATCH_INVOICES,
            RD_SUPPLIER_BATCH_INVOICE,
            RD_SUPPLIER_BATCH_ACCOUNTS,
            RD_SUPPLIER_BATCH_PERIODS,
            RD_SUPPLIER_BATCH_BANK,
        ] {
            let read = read_statement(kind).expect("supplier read kind");
            assert_eq!(read.scope, "holding", "{kind}");
            assert_eq!(read.sql.matches('?').count(), read.bind_count, "{kind}");
        }
        // The instruction list is reached only after the batch was authorized
        // for the caller's Company; it is keyed by that exact batch id.
        assert!(read_statement(RD_SUPPLIER_BATCH_ITEMS)
            .expect("items")
            .sql
            .contains("WHERE s.batch_id=?"));
        for kind in [
            RD_SUPPLIER_BATCH_ROW,
            RD_SUPPLIER_INSTRUCTION_ROW,
            RD_SUPPLIER_BATCH_LIST,
            RD_SUPPLIER_BATCH_WORK_LIST,
            RD_SUPPLIER_BATCH_INVOICES,
            RD_SUPPLIER_BATCH_INVOICE,
            RD_SUPPLIER_BATCH_ACCOUNTS,
            RD_SUPPLIER_BATCH_PERIODS,
            RD_SUPPLIER_BATCH_BANK,
        ] {
            assert!(
                read_statement(kind).expect("supplier read kind").sql.contains("company_id"),
                "{kind}"
            );
        }

        let batch = read_statement(RD_SUPPLIER_BATCH_ROW).expect("row");
        assert_eq!(batch.bind_count, 2);
        assert!(batch.sql.ends_with("WHERE id=? AND company_id=?"));
        assert!(batch.sql.contains("\"approval_reason\""));

        let item = read_statement(RD_SUPPLIER_INSTRUCTION_ROW).expect("item");
        assert_eq!(item.bind_count, 2);
        assert!(item.sql.ends_with("WHERE i.id=? AND b.company_id=?"));

        let list = read_statement(RD_SUPPLIER_BATCH_LIST).expect("list");
        assert_eq!(list.bind_count, 2);
        assert!(list.sql.contains("owned_source"));
        assert!(list.sql.ends_with("ORDER BY b.updated_at DESC LIMIT 200"));

        let work = read_statement(RD_SUPPLIER_BATCH_WORK_LIST).expect("work");
        assert_eq!(work.bind_count, 2);
        assert_eq!(work.sql.replace(" LIMIT 200", ""), list.sql.replace(" LIMIT 200", ""));
        assert!(!work.sql.contains("LIMIT 200"));

        let invoices = read_statement(RD_SUPPLIER_BATCH_INVOICES).expect("invoices");
        assert_eq!(invoices.bind_count, 2);
        assert!(invoices.sql.contains("owner_invoice"));
        assert!(invoices.sql.contains("available_minor"));
        assert!(!invoices.sql.contains("i.id=?"));

        let invoice = read_statement(RD_SUPPLIER_BATCH_INVOICE).expect("invoice");
        assert_eq!(invoice.bind_count, 3);
        assert_eq!(
            invoice.sql.replace(" AND i.id=?", ""),
            invoices.sql
        );

        let accounts = read_statement(RD_SUPPLIER_BATCH_ACCOUNTS).expect("accounts");
        assert_eq!(accounts.bind_count, 1);
        assert!(accounts.sql.contains("cash_account_id"));

        let periods = read_statement(RD_SUPPLIER_BATCH_PERIODS).expect("periods");
        assert_eq!(periods.bind_count, 1);
        assert!(periods.sql.contains("state='open'"));

        let bank = read_statement(RD_SUPPLIER_BATCH_BANK).expect("bank");
        assert_eq!(bank.bind_count, 6);
        assert!(bank.sql.contains("t.amount_minor=-instruction.amount_minor"));
        assert!(bank.sql.contains("t.match_status IN ('unmatched','proposed')"));
        assert!(bank.sql.contains("NOT ?"));
    }

    /// Byte-for-byte witness against the retired TypeScript literals. The
    /// expected strings below are copied from `finance-tax-register.ts`; the
    /// owner plans must reproduce them exactly (no reformatting), with the
    /// caller's positional binds intact. Unknown kinds fail closed.
    #[test]
    fn tax_register_read_plans_are_byte_identical_to_retired_literals() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_TAX_PROFILE,
                "SELECT * FROM finance_accounting_profiles WHERE company_id=? AND statutory_chart_id=? AND status='approved' AND effective_date<=?",
                3,
            ),
            (
                RD_TAX_PACKAGE,
                "SELECT * FROM finance_statutory_packages WHERE id=? AND company_id=? AND form_code='PP30' AND filing_month IS NOT NULL",
                2,
            ),
            (
                RD_TAX_CORRECTION,
                "SELECT * FROM finance_vat_corrections WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_TAX_ENTRY,
                "SELECT * FROM finance_tax_entries WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_TAX_PREVIOUS_ENTRY,
                "SELECT * FROM finance_current_tax_entries WHERE id=? AND company_id=? AND status='approved'",
                2,
            ),
            (
                RD_TAX_ORIGINAL_ENTRY,
                "SELECT * FROM finance_current_tax_entries WHERE company_id=? AND source_type='invoice' AND source_id=? AND status='approved'",
                2,
            ),
            (
                RD_TAX_PENDING_FAMILY,
                "SELECT 1 FROM finance_vat_corrections WHERE company_id=? AND family_source_id=? AND status='prepared'",
                2,
            ),
            (
                RD_TAX_PROFILES,
                "SELECT * FROM finance_accounting_profiles WHERE company_id=? AND status='approved'",
                1,
            ),
            (
                RD_TAX_CHART,
                "SELECT 1 FROM finance_charts WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_TAX_CURRENT_ENTRY,
                "SELECT id FROM finance_current_tax_entries WHERE company_id=? AND source_type=? AND source_id=? AND status='approved'",
                3,
            ),
            (
                RD_TAX_PENDING_CORRECTION_COUNT,
                "SELECT COUNT(*) FROM finance_vat_corrections c JOIN finance_tax_entries t ON t.id=c.root_entry_id WHERE c.company_id=? AND c.chart_id=? AND c.status='prepared' AND t.accounting_date<=?",
                3,
            ),
            (
                RD_TAX_CLOSE_PROFILE,
                "SELECT id,statutory_chart_id,effective_date FROM finance_accounting_profiles WHERE company_id=? AND status='approved' AND effective_date<=?",
                2,
            ),
        ];
        assert_eq!(expected.len(), 12);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered read"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(
                read.sql.matches('?').count(),
                *binds,
                "{kind}: positional binds"
            );
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
        }
        assert!(read_statement("finance_rd_tax_unknown").is_none());
        assert!(!is_read("SELECT * FROM finance_current_tax_entries"));
        assert!(read_statement("").is_none());
    }

    /// The bank imported-file probe is byte-identical to the retired TS literal
    /// and stays a read-only point lookup on the caller's unit.
    #[test]
    fn bank_imported_file_read_matches_retired_owner_statement() {
        let read = read_statement(RD_BANK_IMPORTED_FILE).expect("registered read");
        assert_eq!(read.kind, "finance_rd_bank_imported_file");
        assert_eq!(read.bind_count, 3);
        assert_eq!(read.scope, "holding");
        assert_eq!(
            read.sql,
            "SELECT s.statement_number FROM finance_bank_import_files f JOIN finance_bank_statements s ON s.id=f.statement_id AND s.company_id=f.company_id WHERE f.company_id=? AND f.bank_account_id=? AND f.file_hash=?"
        );
        assert!(!read.sql.contains("FOR UPDATE"));
        assert!(!read.sql.contains("INSERT"));
        assert!(!read.sql.contains("UPDATE"));
        assert!(is_read(RD_BANK_IMPORTED_FILE));
    }

    /// The tax-identity family plans the exact retired literals, with the
    /// caller's positional binds intact and no write or lock text.
    #[test]
    fn tax_identity_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_TAX_IDENTITY_ACTIVE_PARTY,
                SQL_RD_TAX_IDENTITY_ACTIVE_PARTY,
                2usize,
            ),
            (
                RD_TAX_IDENTITY_PREDECESSOR,
                SQL_RD_TAX_IDENTITY_PREDECESSOR,
                3,
            ),
            (RD_TAX_IDENTITY_ROW, SQL_RD_TAX_IDENTITY_ROW, 2),
            (
                RD_TAX_IDENTITY_REVIEWED,
                SQL_RD_TAX_IDENTITY_REVIEWED,
                6,
            ),
            (RD_TAX_IDENTITY_LIST, SQL_RD_TAX_IDENTITY_LIST, 1),
            (
                RD_TAX_IDENTITY_PARTY_LIST,
                SQL_RD_TAX_IDENTITY_PARTY_LIST,
                1,
            ),
        ];
        assert_eq!(expected.len(), 6);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
            assert!(!read.sql.contains("UPDATE"), "{kind}");
        }
    }

    /// The finance-assets point/list family plans the exact retired literals;
    /// no lock or assertion text crosses the read-plan boundary.
    #[test]
    fn asset_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_ASSET_ACCOUNT_ROWS, SQL_RD_ASSET_ACCOUNT_ROWS, 4),
            (RD_ASSET_EVENT_LIST, SQL_RD_ASSET_EVENT_LIST, 1),
            (RD_ASSET_DISPOSAL_LIST, SQL_RD_ASSET_DISPOSAL_LIST, 1),
            (RD_ASSET_REVIEWED_POLICY, SQL_RD_ASSET_REVIEWED_POLICY, 1),
            (
                RD_ASSET_DEPRECIATION_HISTORY,
                SQL_RD_ASSET_DEPRECIATION_HISTORY,
                1,
            ),
            (
                RD_ASSET_LATEST_DEPRECIATION,
                SQL_RD_ASSET_LATEST_DEPRECIATION,
                1,
            ),
            (
                RD_ASSET_RETAINED_POLICY_HASH,
                SQL_RD_ASSET_RETAINED_POLICY_HASH,
                1,
            ),
            (
                RD_ASSET_DIMENSION_VALUES,
                SQL_RD_ASSET_DIMENSION_VALUES,
                1,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
            assert!(!read.sql.contains("UPDATE"), "{kind}");
        }
    }

    /// The finance-reporting point/list family plans the exact retired
    /// literals; no lock or assertion text crosses the read-plan boundary.
    #[test]
    fn report_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_REPORT_REVISION, SQL_RD_REPORT_REVISION, 1),
            (RD_REPORT_PROFILE, SQL_RD_REPORT_PROFILE, 3),
            (RD_REPORT_PACKAGE_LIST, SQL_RD_REPORT_PACKAGE_LIST, 2),
            (RD_REPORT_CLOSING_LIST, SQL_RD_REPORT_CLOSING_LIST, 2),
            (RD_REPORT_ACCOUNT_LIST, SQL_RD_REPORT_ACCOUNT_LIST, 2),
            (
                RD_REPORT_STATEMENT_HISTORY,
                SQL_RD_REPORT_STATEMENT_HISTORY,
                1,
            ),
            (
                RD_REPORT_PREVIOUS_PACKAGE,
                SQL_RD_REPORT_PREVIOUS_PACKAGE,
                5,
            ),
            (RD_REPORT_NEXT_EDITION, SQL_RD_REPORT_NEXT_EDITION, 3),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
            assert!(!read.sql.contains("UPDATE"), "{kind}");
        }
    }

    /// The finance-withholding point/list family plans the exact retired
    /// literals; assertion guards stay in the caller's command transaction.
    #[test]
    fn withholding_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_WITHHOLDING_BANK_ACCOUNT,
                SQL_RD_WITHHOLDING_BANK_ACCOUNT,
                2,
            ),
            (
                RD_WITHHOLDING_LIABILITY_ACCOUNT,
                SQL_RD_WITHHOLDING_LIABILITY_ACCOUNT,
                2,
            ),
            (RD_WITHHOLDING_INVOICE, SQL_RD_WITHHOLDING_INVOICE, 2),
            (
                RD_WITHHOLDING_CONFIGURED_OWNER,
                SQL_RD_WITHHOLDING_CONFIGURED_OWNER,
                3,
            ),
            (
                RD_WITHHOLDING_APPROVED_ASSESSMENT,
                SQL_RD_WITHHOLDING_APPROVED_ASSESSMENT,
                3,
            ),
            (
                RD_WITHHOLDING_CONSUMED_ASSESSMENT,
                SQL_RD_WITHHOLDING_CONSUMED_ASSESSMENT,
                2,
            ),
            (
                RD_WITHHOLDING_PAYMENT_DOCUMENTS,
                SQL_RD_WITHHOLDING_PAYMENT_DOCUMENTS,
                2,
            ),
            (
                RD_WITHHOLDING_WORKSPACE_IDENTITIES,
                SQL_RD_WITHHOLDING_WORKSPACE_IDENTITIES,
                1,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The finance-withholding-remittance point/list family plans the exact
    /// retired literals; assertions and row locks remain in caller units.
    #[test]
    fn withholding_remit_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_WITHHOLDING_REMIT_PACKAGE,
                SQL_RD_WITHHOLDING_REMIT_PACKAGE,
                2,
            ),
            (
                RD_WITHHOLDING_REMIT_DOCUMENT,
                SQL_RD_WITHHOLDING_REMIT_DOCUMENT,
                2,
            ),
            (
                RD_WITHHOLDING_REMIT_JOURNAL_VALUE,
                SQL_RD_WITHHOLDING_REMIT_JOURNAL_VALUE,
                2,
            ),
            (
                RD_WITHHOLDING_REMIT_BANK_TXN,
                SQL_RD_WITHHOLDING_REMIT_BANK_TXN,
                2,
            ),
            (
                RD_WITHHOLDING_REMIT_PACKAGE_EDITION,
                SQL_RD_WITHHOLDING_REMIT_PACKAGE_EDITION,
                3,
            ),
            (RD_WITHHOLDING_REMIT_ROW, SQL_RD_WITHHOLDING_REMIT_ROW, 2),
            (
                RD_WITHHOLDING_REMIT_PACKAGE_LIST,
                SQL_RD_WITHHOLDING_REMIT_PACKAGE_LIST,
                1,
            ),
            (
                RD_WITHHOLDING_REMIT_BANK_CANDIDATES,
                SQL_RD_WITHHOLDING_REMIT_BANK_CANDIDATES,
                1,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The finance-planning point/list family plans the exact retired
    /// literals; ledger and advisory-lock statements stay in caller units.
    #[test]
    fn planning_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_PLAN_ACCOUNTS, SQL_RD_PLAN_ACCOUNTS, 2),
            (RD_PLAN_DIMENSION, SQL_RD_PLAN_DIMENSION, 3),
            (RD_PLAN_BANK_ACCOUNT, SQL_RD_PLAN_BANK_ACCOUNT, 2),
            (RD_PLAN_EDITIONS, SQL_RD_PLAN_EDITIONS, 2),
            (RD_PLAN_SNAPSHOTS, SQL_RD_PLAN_SNAPSHOTS, 2),
            (RD_PLAN_CATEGORY, SQL_RD_PLAN_CATEGORY, 1),
            (RD_PLAN_EXPORT_ROW, SQL_RD_PLAN_EXPORT_ROW, 2),
            (
                RD_PLAN_SOURCE_SNAPSHOT,
                SQL_RD_PLAN_SOURCE_SNAPSHOT,
                3,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The finance-business-contracts point/list family plans the exact
    /// retired literals; command guards stay in caller transactions.
    #[test]
    fn contract_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_CONTRACT_CUSTOMER, SQL_RD_CONTRACT_CUSTOMER, 3),
            (RD_CONTRACT_DIMENSIONS, SQL_RD_CONTRACT_DIMENSIONS, 1),
            (
                RD_CONTRACT_DIMENSION_VALUE,
                SQL_RD_CONTRACT_DIMENSION_VALUE,
                3,
            ),
            (RD_CONTRACT_TAX_CODE, SQL_RD_CONTRACT_TAX_CODE, 5),
            (RD_CONTRACT_BILLING_RUN, SQL_RD_CONTRACT_BILLING_RUN, 3),
            (
                RD_CONTRACT_BILLING_EXISTS,
                SQL_RD_CONTRACT_BILLING_EXISTS,
                2,
            ),
            (RD_CONTRACT_BILL_SOURCE, SQL_RD_CONTRACT_BILL_SOURCE, 2),
            (
                RD_CONTRACT_POSTED_CORRECTION,
                SQL_RD_CONTRACT_POSTED_CORRECTION,
                1,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The finance-invoice-read point/list family plans the exact retired
    /// literals; field-invoice ownership helpers and locks stay in TS.
    #[test]
    fn invoice_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_INVOICE_REPORT_CHARTS, SQL_RD_INVOICE_REPORT_CHARTS, 1),
            (RD_INVOICE_ACCOUNTS, SQL_RD_INVOICE_ACCOUNTS, 2),
            (RD_INVOICE_LINE_HISTORY, SQL_RD_INVOICE_LINE_HISTORY, 2),
            (
                RD_INVOICE_THAI_DOCUMENTS,
                SQL_RD_INVOICE_THAI_DOCUMENTS,
                2,
            ),
            (
                RD_INVOICE_PAYMENT_REVERSAL,
                SQL_RD_INVOICE_PAYMENT_REVERSAL,
                1,
            ),
            (RD_INVOICE_OPEN_PERIODS, SQL_RD_INVOICE_OPEN_PERIODS, 1),
            (
                RD_INVOICE_STATEMENT_ROWS,
                SQL_RD_INVOICE_STATEMENT_ROWS,
                3,
            ),
            (
                RD_INVOICE_OPEN_INVOICES,
                SQL_RD_INVOICE_OPEN_INVOICES,
                6,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The second finance-invoice-read point/list family plans the exact
    /// retired literals; ownership helpers and guards stay in caller units.
    #[test]
    fn invoice_reads_second_family_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_INVOICE2_INVOICE_SNAPSHOT,
                SQL_RD_INVOICE2_INVOICE_SNAPSHOT,
                2,
            ),
            (
                RD_INVOICE2_INVOICE_ALLOCATIONS,
                SQL_RD_INVOICE2_INVOICE_ALLOCATIONS,
                2,
            ),
            (RD_INVOICE2_PAYMENTS, SQL_RD_INVOICE2_PAYMENTS, 2),
            (
                RD_INVOICE2_PAYMENT_ALLOCATIONS,
                SQL_RD_INVOICE2_PAYMENT_ALLOCATIONS,
                2,
            ),
            (
                RD_INVOICE2_BANK_CANDIDATES,
                SQL_RD_INVOICE2_BANK_CANDIDATES,
                5,
            ),
            (
                RD_INVOICE2_BANK_ACCOUNTS,
                SQL_RD_INVOICE2_BANK_ACCOUNTS,
                2,
            ),
            (
                RD_INVOICE2_BANK_STATEMENT,
                SQL_RD_INVOICE2_BANK_STATEMENT,
                2,
            ),
        ];
        assert_eq!(expected.len(), 7);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The finance-ai point/list family plans the exact retired literals;
    /// owner-write statements and assertion guards stay in caller units.
    #[test]
    fn ai_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_AI_POLICY, SQL_RD_AI_POLICY, 1),
            (RD_AI_PROPOSAL_EXACT, SQL_RD_AI_PROPOSAL_EXACT, 6),
            (RD_AI_CLAIMABLE, SQL_RD_AI_CLAIMABLE, 1),
            (RD_AI_EVENTS, SQL_RD_AI_EVENTS, 1),
            (RD_AI_DUE_POLICIES, SQL_RD_AI_DUE_POLICIES, 1),
            (RD_AI_BANK_CANDIDATES, SQL_RD_AI_BANK_CANDIDATES, 2),
            (RD_AI_REPORT_CHARTS, SQL_RD_AI_REPORT_CHARTS, 3),
            (
                RD_AI_PROPOSAL_BY_SOURCE,
                SQL_RD_AI_PROPOSAL_BY_SOURCE,
                8,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The finance-asset-policies point/list family plans the exact retired
    /// literals; two plans carry nested SELECT 1 subqueries.
    #[test]
    fn asset_policy_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_ASSET_POLICY_RULE, SQL_RD_ASSET_POLICY_RULE, 3),
            (RD_ASSET_POLICY_MAPPINGS, SQL_RD_ASSET_POLICY_MAPPINGS, 4),
            (
                RD_ASSET_POLICY_POSTED_RUNS,
                SQL_RD_ASSET_POLICY_POSTED_RUNS,
                1,
            ),
            (RD_ASSET_POLICY_LEGACY, SQL_RD_ASSET_POLICY_LEGACY, 2),
            (
                RD_ASSET_POLICY_WORKSPACE_ASSETS,
                SQL_RD_ASSET_POLICY_WORKSPACE_ASSETS,
                1,
            ),
            (
                RD_ASSET_POLICY_WORKSPACE_BOOKS,
                SQL_RD_ASSET_POLICY_WORKSPACE_BOOKS,
                1,
            ),
            (RD_ASSET_POLICY_DISPOSAL, SQL_RD_ASSET_POLICY_DISPOSAL, 2),
            (
                RD_ASSET_POLICY_GAIN_LOSS,
                SQL_RD_ASSET_POLICY_GAIN_LOSS,
                3,
            ),
            (RD_ASSET_POLICY_ASSET, SQL_RD_ASSET_POLICY_ASSET, 2),
            (
                RD_ASSET_POLICY_DISPOSAL_PENDING,
                SQL_RD_ASSET_POLICY_DISPOSAL_PENDING,
                1,
            ),
            (
                RD_ASSET_POLICY_EDITION_ROW,
                SQL_RD_ASSET_POLICY_EDITION_ROW,
                2,
            ),
            (
                RD_ASSET_POLICY_LEGACY_COUNT,
                SQL_RD_ASSET_POLICY_LEGACY_COUNT,
                1,
            ),
            (
                RD_ASSET_POLICY_RUN_PENDING,
                SQL_RD_ASSET_POLICY_RUN_PENDING,
                1,
            ),
            (
                RD_ASSET_POLICY_OPEN_PERIOD,
                SQL_RD_ASSET_POLICY_OPEN_PERIOD,
                4,
            ),
            (RD_ASSET_POLICY_RUN_ROW, SQL_RD_ASSET_POLICY_RUN_ROW, 2),
            (
                RD_ASSET_POLICY_EDITION_PENDING,
                SQL_RD_ASSET_POLICY_EDITION_PENDING,
                1,
            ),
            (
                RD_ASSET_POLICY_WORKSPACE_POLICIES,
                SQL_RD_ASSET_POLICY_WORKSPACE_POLICIES,
                1,
            ),
            (
                RD_ASSET_POLICY_WORKSPACE_RUNS,
                SQL_RD_ASSET_POLICY_WORKSPACE_RUNS,
                1,
            ),
            (
                RD_ASSET_POLICY_WORKSPACE_PERIODS,
                SQL_RD_ASSET_POLICY_WORKSPACE_PERIODS,
                1,
            ),
            (
                RD_ASSET_POLICY_DISPOSAL_ASSET,
                SQL_RD_ASSET_POLICY_DISPOSAL_ASSET,
                2,
            ),
        ];
        assert_eq!(expected.len(), 20);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, binds) in [
            (FINANCE_GUARD_ASSET_POLICY_EDITION_VERSION, 3),
            (FINANCE_GUARD_ASSET_POLICY_RUN_VERSION, 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The `finance` point/list family plans the exact retired literals;
    /// command guards, locks and owner writes stay in caller units.
    #[test]
    fn finance_reads_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_FIN_COMMAND_EXISTS, SQL_RD_FIN_COMMAND_EXISTS, 1),
            (RD_FIN_CHART_ROW, SQL_RD_FIN_CHART_ROW, 2),
            (RD_FIN_ACCOUNT_ROW, SQL_RD_FIN_ACCOUNT_ROW, 3),
            (RD_FIN_ACCOUNT_BY_CODE, SQL_RD_FIN_ACCOUNT_BY_CODE, 3),
            (RD_FIN_JOURNAL_DEBIT, SQL_RD_FIN_JOURNAL_DEBIT, 1),
            (RD_FIN_JOURNAL_ROW, SQL_RD_FIN_JOURNAL_ROW, 2),
            (RD_FIN_JOURNAL_LINES, SQL_RD_FIN_JOURNAL_LINES, 1),
            (RD_FIN_OPEN_PERIOD, SQL_RD_FIN_OPEN_PERIOD, 2),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The second `finance` point/list family plans the exact retired
    /// literals; owner writes and locks stay in caller transactions.
    #[test]
    fn finance_reads_second_family_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_FIN2_ACCOUNT_INVOICE,
                SQL_RD_FIN2_ACCOUNT_INVOICE,
                3,
            ),
            (RD_FIN2_BUSINESS_BILLED, SQL_RD_FIN2_BUSINESS_BILLED, 2),
            (
                RD_FIN2_EDITABLE_INVOICE,
                SQL_RD_FIN2_EDITABLE_INVOICE,
                3,
            ),
            (
                RD_FIN2_POSTABLE_INVOICE,
                SQL_RD_FIN2_POSTABLE_INVOICE,
                2,
            ),
            (RD_FIN2_INVOICE_CHART, SQL_RD_FIN2_INVOICE_CHART, 2),
            (RD_FIN2_SETTLED_MONEY, SQL_RD_FIN2_SETTLED_MONEY, 2),
            (
                RD_FIN2_APPROVED_PAYMENT,
                SQL_RD_FIN2_APPROVED_PAYMENT,
                2,
            ),
            (RD_FIN2_FX_RUNS, SQL_RD_FIN2_FX_RUNS, 2),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The third `finance` point/list family plans the exact retired
    /// literals; owner writes and locks stay in caller transactions.
    #[test]
    fn finance_reads_third_family_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (RD_FIN3_BANK_ACCOUNT, SQL_RD_FIN3_BANK_ACCOUNT, 2),
            (RD_FIN3_PAID_PAYMENT, SQL_RD_FIN3_PAID_PAYMENT, 2),
            (
                RD_FIN3_PAYMENT_ALLOCATIONS,
                SQL_RD_FIN3_PAYMENT_ALLOCATIONS,
                2,
            ),
            (
                RD_FIN3_CORRECTION_EXISTS,
                SQL_RD_FIN3_CORRECTION_EXISTS,
                2,
            ),
            (RD_FIN3_FX_RUN_PERIOD, SQL_RD_FIN3_FX_RUN_PERIOD, 2),
            (RD_FIN3_PERIOD_BY_ID, SQL_RD_FIN3_PERIOD_BY_ID, 1),
            (RD_FIN3_BOOK_MAPPING, SQL_RD_FIN3_BOOK_MAPPING, 3),
            (RD_FIN3_OTHER_ACCOUNTS, SQL_RD_FIN3_OTHER_ACCOUNTS, 1),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
    }

    /// The retirement batch plans the exact tax-register, withholding,
    /// refund bank-evidence, group-edition, instrument and commerce literals;
    /// dynamic cross-owner fragments and caller locks stay with their owners.
    #[test]
    fn finance_reads_retirement_batch_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_TAX_REGISTER_SOURCE_INVOICE,
                SQL_RD_TAX_REGISTER_SOURCE_INVOICE,
                2,
            ),
            (
                RD_TAX_REGISTER_SOURCE_BILLING_CREDIT,
                SQL_RD_TAX_REGISTER_SOURCE_BILLING_CREDIT,
                2,
            ),
            (
                RD_WITHHOLDING_PREVIOUS_INCOME,
                SQL_RD_WITHHOLDING_PREVIOUS_INCOME,
                2,
            ),
            (
                RD_WITHHOLDING_ASSESSMENT_ROW,
                SQL_RD_WITHHOLDING_ASSESSMENT_ROW,
                2,
            ),
            (
                RD_WITHHOLDING_CONFIGURED_SUPPLIER,
                SQL_RD_WITHHOLDING_CONFIGURED_SUPPLIER,
                5,
            ),
            (
                RD_WITHHOLDING_WORKSPACE_INVOICES,
                SQL_RD_WITHHOLDING_WORKSPACE_INVOICES,
                2,
            ),
            (
                RD_REFUND_BANK_EXPORT_RECEIPT,
                SQL_RD_REFUND_BANK_EXPORT_RECEIPT,
                2,
            ),
            (
                RD_REFUND_BANK_TRANSACTION_COUNT,
                SQL_RD_REFUND_BANK_TRANSACTION_COUNT,
                1,
            ),
            (RD_REFUND_BANK_MAPPINGS, SQL_RD_REFUND_BANK_MAPPINGS, 1),
            (
                RD_GROUP_EDITION_SOURCE_REGISTRATION,
                SQL_RD_GROUP_EDITION_SOURCE_REGISTRATION,
                3,
            ),
            (
                RD_GROUP_EDITION_SOURCE_OWNERSHIP,
                SQL_RD_GROUP_EDITION_SOURCE_OWNERSHIP,
                2,
            ),
            (
                RD_GROUP_EDITION_SOURCE_CALC,
                SQL_RD_GROUP_EDITION_SOURCE_CALC,
                3,
            ),
            (
                RD_GROUP_EDITION_SOURCE_CALC_CURRENCY,
                SQL_RD_GROUP_EDITION_SOURCE_CALC_CURRENCY,
                4,
            ),
            (RD_INSTRUMENT_BANK, SQL_RD_INSTRUMENT_BANK, 2),
            (
                RD_INSTRUMENT_WORKSPACE_BANK,
                SQL_RD_INSTRUMENT_WORKSPACE_BANK,
                1,
            ),
            (
                RD_COMMERCE_JOURNAL_LINES,
                SQL_RD_COMMERCE_JOURNAL_LINES,
                1,
            ),
            (
                RD_COMMERCE_JOURNAL_LINE_NET,
                SQL_RD_COMMERCE_JOURNAL_LINE_NET,
                3,
            ),
            (
                RD_COMMERCE_SUPPLIER_INSTRUCTION,
                SQL_RD_COMMERCE_SUPPLIER_INSTRUCTION,
                1,
            ),
        ];
        assert_eq!(expected.len(), 18);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, binds) in [
            (FINANCE_GUARD_WITHHOLDING_BANK_ACCOUNT, 3),
            (FINANCE_GUARD_GROUP_EDITION_VERSION, 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The collection, payroll, commerce, refund and document retirement batch
    /// plans the exact retired literals; dynamic snapshots, IN lists and caller
    /// locks stay with their owners.
    #[test]
    fn finance_reads_collection_payroll_refund_document_batch_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_COLLECTION_INVOICE_ROW,
                "SELECT i.*,p.name party_name,p.version party_version FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.kind='receivable' AND i.status IN ('posted','partially_paid') AND i.outstanding_minor>0",
                2,
            ),
            (
                RD_COLLECTION_EXISTING_STAGE,
                "SELECT 1 FROM finance_collection_cases WHERE company_id=? AND invoice_id=? AND invoice_version=? AND stage=?",
                4,
            ),
            (
                RD_COLLECTION_CASE_BY_ID,
                "SELECT * FROM finance_collection_cases WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_COLLECTION_CASE_CHILD,
                "SELECT 1 FROM finance_collection_cases WHERE parent_case_id=?",
                1,
            ),
            (
                RD_COLLECTION_CASE_DELIVERY,
                "SELECT 1 FROM finance_collection_deliveries d JOIN finance_collection_cases c ON c.id=d.case_id WHERE c.root_id=?",
                1,
            ),
            (
                RD_PAYROLL_PAYMENT_BATCH_INVOICE,
                "SELECT i.id,i.status,i.currency,i.total_minor,p.name AS legal_name\n      FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id\n      WHERE i.id=? AND i.company_id=? AND i.kind='payable' AND p.kind='supplier' AND p.person_id IS NULL AND i.source_type!='expense_claim'",
                2,
            ),
            (
                RD_PAYROLL_PAYABLES,
                "SELECT DISTINCT account_id FROM finance_journal_lines WHERE journal_id=? AND description IN ('Net payroll payable','Net pay payable to employees')",
                1,
            ),
            (
                RD_COMMERCE_INVOICE_ROW,
                "SELECT * FROM finance_invoices WHERE id=? AND company_id=? AND source_type IN ('commerce_fulfillment','standalone','expense_claim')",
                2,
            ),
            (
                RD_COMMERCE_JOURNAL_POSTED,
                "SELECT 1 FROM finance_journals WHERE id=? AND company_id=? AND status='posted'",
                2,
            ),
            (
                RD_COMMERCE_BANK_ACCOUNT,
                "SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category='asset' AND control_kind='bank' AND status='active'",
                4,
            ),
            (
                RD_REFUND_INSTRUCTION_POINT,
                "SELECT * FROM finance_refund_instructions WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_REFUND_WORKSPACE_INSTRUCTIONS,
                "SELECT * FROM finance_refund_instructions WHERE obligation_id=? ORDER BY created_at,id",
                1,
            ),
            (
                RD_DOCUMENT_COMMAND_RECEIPT_EXISTS,
                "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?",
                4,
            ),
            (
                RD_DOCUMENT_SOURCE_TYPE,
                "SELECT source_type FROM finance_invoices WHERE id=? AND company_id=?",
                2,
            ),
        ];
        assert_eq!(expected.len(), 14);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, condition, binds) in [
            (
                FINANCE_GUARD_WITHHOLDING_SOURCE_COUNT,
                "(SELECT COUNT(*) FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id JOIN finance_journals j ON j.id=p.journal_id WHERE a.company_id=? AND substring(j.entry_date,1,7)=? AND a.form_kind=? AND a.status='consumed' AND p.status='settled' AND a.tax_minor>0 AND j.status='posted')=?",
                4,
            ),
            (
                FINANCE_GUARD_WITHHOLDING_SOURCE_DOCUMENT,
                "EXISTS(SELECT 1 FROM finance_issued_thai_documents d WHERE d.id=? AND d.export_sha256=? AND NOT EXISTS(SELECT 1 FROM finance_thai_document_events e WHERE e.document_id=d.id AND e.action IN ('cancelled','superseded')))",
                2,
            ),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The next collection, commerce, refund, payroll and withholding batch
    /// plans the exact retired literals. Caller locks and dynamic fragments stay
    /// in TypeScript.
    #[test]
    fn finance_reads_next_family_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_COLLECTION_BANK_OPENING,
                "SELECT COALESCE(SUM(l.base_debit_minor-l.base_credit_minor),0) value FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts a ON a.id=l.account_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? AND a.control_kind='bank'",
                3,
            ),
            (
                RD_PAYROLL_PAYMENT_BATCH_TRANSACTION,
                "SELECT t.id,t.version,t.amount_minor,t.currency,t.match_status,t.transaction_date,t.external_id,s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id WHERE t.id=? AND t.company_id=?",
                2,
            ),
            (
                RD_DOCUMENT_LEGACY_FIELD_JOURNAL,
                "SELECT erpx_finance_field_journal_owned(?,?) AS native",
                2,
            ),
        ];
        assert_eq!(expected.len(), 3);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_COLLECTIONS_TOOL, "EXISTS(SELECT 1 FROM finance_company_tools WHERE company_id=? AND tool='collections' AND enabled=1)", 1),
            (FINANCE_GUARD_COLLECTION_INVOICE_PREPARE, "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status IN ('posted','partially_paid') AND p.version=?)", 5),
            (FINANCE_GUARD_COLLECTION_INVOICE_REVISE, "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id AND p.company_id=i.company_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status=? AND p.version=?)", 6),
            (FINANCE_GUARD_COLLECTION_INVOICE_DECIDE, "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status=? AND p.version=?)", 6),
            (FINANCE_GUARD_COMMERCE_JOURNAL_PERIODS_OPEN, "NOT EXISTS(SELECT 1 FROM finance_journals j JOIN finance_periods p ON p.id=j.period_id WHERE j.id IN (?,?) AND (p.company_id!=? OR p.state!='open'))", 3),
            (FINANCE_GUARD_COMMERCE_CHART_INVOICE_FX, "EXISTS(SELECT 1 FROM finance_charts WHERE id=? AND company_id=? AND base_currency=?) AND EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND fx_rate_micros=1000000)", 4),
            (FINANCE_GUARD_COMMERCE_INVOICE_OUTSTANDING, "EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND outstanding_minor>=?)", 2),
            (FINANCE_GUARD_REFUND_OBLIGATION_PENDING, "EXISTS(SELECT 1 FROM finance_refund_obligations WHERE id=? AND company_id=? AND status='pending' AND version=?)", 3),
            (FINANCE_GUARD_REFUND_OBLIGATION_AVAILABLE, "EXISTS(SELECT 1 FROM finance_refund_obligations o WHERE o.id=? AND o.company_id=? AND o.status='approved' AND o.version=? AND o.outstanding_minor-COALESCE((SELECT SUM(i.amount_minor) FROM finance_refund_instructions i WHERE i.obligation_id=o.id AND i.status IN ('prepared','exported','unknown')),0)>=?)", 4),
            (FINANCE_GUARD_REFUND_INSTRUCTION_PREPARED, "EXISTS(SELECT 1 FROM finance_refund_instructions WHERE id=? AND company_id=? AND status='prepared' AND version=?)", 3),
            (FINANCE_GUARD_REFUND_INSTRUCTION_EXPORTED, "EXISTS(SELECT 1 FROM finance_refund_instructions WHERE id=? AND company_id=? AND version=? AND status IN ('exported','unknown'))", 3),
            (FINANCE_GUARD_PAYROLL_SUPPLIER_INSTRUCTION, "NOT EXISTS(SELECT 1 FROM finance_supplier_instructions WHERE invoice_id=? AND status IN ('reserved','exported','unknown','confirmed'))", 1),
            (FINANCE_GUARD_WITHHOLDING_ASSESSMENT_SOURCE, "EXISTS(SELECT 1 FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id JOIN finance_journals j ON j.id=p.journal_id WHERE a.id=? AND a.company_id=? AND a.status='consumed' AND a.version=? AND a.source_fingerprint=? AND a.tax_minor=? AND p.id=? AND p.version=? AND p.status='settled' AND j.id=? AND j.status='posted')", 8),
            (FINANCE_GUARD_WITHHOLDING_PACKAGE_PENDING, "NOT EXISTS(SELECT 1 FROM finance_withholding_packages WHERE company_id=? AND month=? AND form_kind=? AND status IN ('draft','approved'))", 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The tax, withholding, refund-bank, accrual, asset, instrument and
    /// collection batch plans the exact retired literals; owner snapshots,
    /// pagination and caller locks stay in TypeScript.
    #[test]
    fn finance_reads_tax_refund_bank_accrual_asset_instrument_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_REFUND_BANK_RETAINED_RECEIPT,
                "SELECT c.command_id,c.actor_id,c.record_id,c.result_json,c.authority_json,to_jsonb(s)::text statement,to_jsonb(t)::text movement FROM command_receipts c JOIN finance_bank_statements s ON s.id=c.record_id AND s.company_id=? AND s.imported_by=c.actor_id JOIN finance_bank_transactions t ON t.statement_id=s.id AND t.company_id=s.company_id WHERE c.operation='finance.bank.import' AND c.authority_json::jsonb->>'companyId'=s.company_id AND t.id=? AND c.result_json::jsonb->'__refundInstructionBankEvidence'->>'instructionId'=?",
                3,
            ),
            (
                RD_REFUND_BANK_MARKED_INSTRUCTION,
                "SELECT c.result_json::jsonb->'__refundInstructionBankEvidence'->>'instructionId' instruction_id FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id AND s.company_id=t.company_id JOIN command_receipts c ON c.record_id=s.id AND c.operation='finance.bank.import' AND c.authority_json::jsonb->>'companyId'=s.company_id WHERE t.id=? AND t.company_id=? AND (c.result_json::jsonb->'__refundInstructionBankEvidence' IS NOT NULL OR c.result_json::jsonb->'refundInstructionId' IS NOT NULL)",
                2,
            ),
            (
                RD_ACCRUAL_EXISTING_RUN,
                "SELECT id FROM finance_accrual_schedule_runs WHERE schedule_id=? AND period_start=?",
                2,
            ),
            (
                RD_ACCRUAL_RUN_ROW,
                "SELECT r.*,s.description,s.frequency,s.start_date,s.end_date,s.next_run_date,s.version schedule_current_version,s.status schedule_status,j.chart_id,j.period_id,j.entry_date,j.status journal_status,j.journal_number FROM finance_accrual_schedule_runs r JOIN finance_accrual_schedules s ON s.id=r.schedule_id JOIN finance_journals j ON j.id=r.journal_id WHERE r.id=? AND r.company_id=?",
                2,
            ),
            (
                RD_INSTRUMENT_HISTORY,
                "SELECT r.id,r.ordinal,r.result_json,r.source_hash,j.status journal_status,j.entry_date FROM finance_instrument_runs r JOIN finance_journals j ON j.id=r.journal_id WHERE r.instrument_id=? AND r.status='posted' ORDER BY r.ordinal",
                1,
            ),
            (
                RD_INSTRUMENT_DRAFT_CHILD_EDITION,
                "SELECT 1 FROM finance_instrument_editions WHERE parent_id=? AND status='draft'",
                1,
            ),
        ];
        assert_eq!(expected.len(), 6);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_TAX_PARTY_VERSION, "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND version=?)", 3),
            (FINANCE_GUARD_TAX_PROFILE_STATUTORY, "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE company_id=? AND statutory_chart_id=? AND status='approved' AND effective_date<=?)", 3),
            (FINANCE_GUARD_TAX_CLOSE_PROFILE_ABSENT, "NOT EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE company_id=? AND status='approved' AND effective_date<=?)", 2),
            (FINANCE_GUARD_TAX_CLOSE_PROFILE, "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND statutory_chart_id=? AND status='approved' AND effective_date=?)", 4),
            (FINANCE_GUARD_TAX_FAMILY_CORRECTION_ABSENT, "NOT EXISTS(SELECT 1 FROM finance_vat_corrections WHERE company_id=? AND family_source_id=? AND status='prepared')", 2),
            (FINANCE_GUARD_TAX_PROFILE_APPROVED, "EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND status='approved')", 2),
            (FINANCE_GUARD_TAX_CALCULATION_PREPARED, "EXISTS(SELECT 1 FROM finance_calculation_runs WHERE id=? AND company_id=? AND status='prepared' AND version=1)", 2),
            (FINANCE_GUARD_WITHHOLDING_ASSESSMENT_APPROVED, "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='approved' AND version=? AND source_fingerprint=?)", 4),
            (FINANCE_GUARD_WITHHOLDING_INVOICE_POSTED, "EXISTS(SELECT 1 FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id WHERE i.id=? AND i.company_id=? AND i.version=? AND i.outstanding_minor=? AND i.status IN ('posted','partially_paid') AND j.status='posted')", 4),
            (FINANCE_GUARD_WITHHOLDING_ASSESSMENT_ABSENT, "NOT EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE payment_id=? AND status IN ('draft','approved','consumed'))", 1),
            (FINANCE_GUARD_ACCRUAL_RUN_PREPARED, "EXISTS(SELECT 1 FROM finance_accrual_schedule_runs WHERE id=? AND company_id=? AND status='prepared' AND version=? AND schedule_version=?)", 4),
            (FINANCE_GUARD_ACCRUAL_PERIOD_OPEN, "EXISTS(SELECT 1 FROM finance_periods WHERE id=? AND company_id=? AND state='open')", 2),
            (FINANCE_GUARD_ASSET_POLICY_ABSENT, "NOT EXISTS(SELECT 1 FROM finance_asset_policy_editions WHERE asset_id=? AND status IN ('active','superseded'))", 1),
            (FINANCE_GUARD_ASSET_DRAFT_DISPOSAL_ABSENT, "NOT EXISTS(SELECT 1 FROM finance_asset_disposals WHERE asset_id=? AND status='draft')", 1),
            (FINANCE_GUARD_COLLECTION_REVISE_PARENT, "EXISTS(SELECT 1 FROM finance_collection_cases WHERE id=? AND company_id=? AND version=? AND status=?) AND NOT EXISTS(SELECT 1 FROM finance_collection_cases WHERE parent_case_id=?) AND NOT EXISTS(SELECT 1 FROM finance_collection_deliveries d JOIN finance_collection_cases c ON c.id=d.case_id WHERE c.root_id=?)", 6),
            (FINANCE_GUARD_COLLECTION_CASE_VERSION, "EXISTS(SELECT 1 FROM finance_collection_cases WHERE id=? AND company_id=? AND version=? AND status=?)", 4),
            (FINANCE_GUARD_COMMERCE_PARTY_ACTIVE_CURRENCY, "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind=? AND status='active' AND currency=? AND person_id IS NULL)", 4),
            (FINANCE_GUARD_COMMERCE_PARTY_VERSION, "EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND kind=? AND version=? AND person_id IS NULL)", 4),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The tax, withholding, refund-bank, accrual, asset, instrument, commerce
    /// and refund batch plans the exact retired literals; dynamic tables, JSON
    /// aggregates, IN lists and locks stay in TypeScript.
    #[test]
    fn finance_reads_tax_withholding_refund_accrual_asset_instrument_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_REFUND_BANK_ACCOUNT_ROW,
                "SELECT * FROM finance_accounts WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_REFUND_BANK_CHART_ROW,
                "SELECT * FROM finance_charts WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_ACCRUAL_SCHEDULE_POINT,
                "SELECT * FROM finance_accrual_schedules WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_ASSET_ROW,
                "SELECT * FROM finance_assets WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_ASSET_DISPOSAL_ROW,
                "SELECT * FROM finance_asset_disposals WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_INSTRUMENT_EDITION_ROW,
                "SELECT * FROM finance_instrument_editions WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_INSTRUMENT_RUN_ROW,
                "SELECT * FROM finance_instrument_runs WHERE id=? AND company_id=?",
                2,
            ),
            (
                RD_INSTRUMENT_CHART_POINT,
                "SELECT id,base_currency,status FROM finance_charts WHERE id=? AND company_id=? AND status='active'",
                2,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_TAX_VAT_CORRECTION_VOLUME, "(SELECT COUNT(*) FROM finance_vat_corrections WHERE company_id=? AND status='prepared')<100", 1),
            (FINANCE_GUARD_TAX_STATUTORY_PACKAGE_OPEN, "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND version=? AND status IN ('prepared','approved_for_export','exported'))", 3),
            (FINANCE_GUARD_WITHHOLDING_UNREMITTED, "NOT EXISTS(SELECT 1 FROM finance_withholding_remittance_items i JOIN finance_withholding_remittances r ON r.id=i.remittance_id WHERE i.assessment_id=? AND r.status='confirmed')", 1),
            (FINANCE_GUARD_WITHHOLDING_LIABILITY_ACCOUNT_ACTIVE, "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND version=? AND status='active' AND category='liability' AND control_kind='none' AND currency='THB')", 3),
            (FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT_CREATOR, "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND version=? AND status='draft' AND created_by=?)", 4),
            (FINANCE_GUARD_ACCRUAL_SCHEDULE_VERSION, "EXISTS(SELECT 1 FROM finance_accrual_schedules WHERE id=? AND company_id=? AND version=? AND status=?)", 4),
            (FINANCE_GUARD_ASSET_VERSION, "EXISTS(SELECT 1 FROM finance_assets WHERE id=? AND company_id=? AND version=? AND status=?)", 4),
            (FINANCE_GUARD_COMMERCE_ACCOUNT_CHART_ACTIVE, "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND status='active')", 3),
            (FINANCE_GUARD_COMMERCE_BANK_CHART_ACTIVE, "EXISTS(SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category='asset' AND control_kind='bank' AND status='active')", 4),
            (FINANCE_GUARD_REFUND_INSTRUCTION_STATUS_VERSION, "EXISTS(SELECT 1 FROM finance_refund_instructions WHERE id=? AND company_id=? AND version=? AND status=?)", 4),
            (FINANCE_GUARD_REFUND_OBLIGATION_APPROVED_FLOOR, "EXISTS(SELECT 1 FROM finance_refund_obligations WHERE id=? AND company_id=? AND version=? AND status='approved' AND outstanding_minor>=?)", 4),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The tax, withholding, accrual, asset, instrument, commerce and refund
    /// batch plans the exact retired literals; dynamic tables, JSON aggregates,
    /// IN lists and locks stay in TypeScript.
    #[test]
    fn finance_reads_tax_status_refund_fx_commerce_period_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_ASSET_DEPRECIATIONS,
                "SELECT * FROM finance_asset_depreciations WHERE asset_id=? ORDER BY ordinal",
                1,
            ),
            (
                RD_SECONDARY_CHART_RULE_APPROVED,
                "SELECT 1 FROM finance_book_rules WHERE company_id=? AND secondary_chart_id=? AND status='approved'",
                2,
            ),
            (
                RD_ACTIVE_ACCOUNT_LIST,
                "SELECT id,code,name,currency FROM finance_accounts WHERE company_id=? AND status='active' ORDER BY code",
                1,
            ),
            (
                RD_ACTIVE_ACCOUNT_CHART_ID,
                "SELECT chart_id FROM finance_accounts WHERE id=? AND company_id=? AND status='active'",
                2,
            ),
            (
                RD_COMMERCE_OPEN_PERIODS,
                "SELECT id FROM finance_periods WHERE company_id=? AND start_date<=? AND end_date>=? AND state='open' AND (?::text IS NULL OR id=?)",
                5,
            ),
            (
                RD_COMMERCE_ACTIVE_PARTIES,
                "SELECT * FROM finance_parties WHERE company_id=? AND kind IN ('customer','supplier') AND person_id IS NULL ORDER BY name",
                1,
            ),
            (
                RD_REFUND_FX_ACCOUNTS,
                "SELECT id FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND currency=? AND ((id=? AND category='other_income') OR (id=? AND category='other_expense'))",
                5,
            ),
            (
                RD_REFUND_WORKSPACE_FX_ACCOUNTS,
                "SELECT a.id,a.code,a.name,a.category FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.chart_id=? AND a.status='active' AND a.currency=c.base_currency AND a.category IN ('other_income','other_expense') ORDER BY a.code",
                2,
            ),
        ];
        assert_eq!(expected.len(), 8);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_TAX_VAT_CORRECTION_PREPARED, "EXISTS(SELECT 1 FROM finance_vat_corrections WHERE id=? AND company_id=? AND status='prepared' AND version=?)", 3),
            (FINANCE_GUARD_TAX_STATUTORY_PACKAGE_PREPARED, "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND status='prepared' AND version=?)", 3),
            (FINANCE_GUARD_TAX_STATUTORY_PACKAGE_APPROVED_FOR_EXPORT, "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND status='approved_for_export' AND version=?)", 3),
            (FINANCE_GUARD_TAX_ENTRY_PREPARED, "EXISTS(SELECT 1 FROM finance_tax_entries WHERE id=? AND company_id=? AND status='prepared' AND version=?)", 3),
            (FINANCE_GUARD_TAX_CURRENT_ENTRY_APPROVED, "EXISTS(SELECT 1 FROM finance_current_tax_entries WHERE id=? AND company_id=? AND status='approved' AND version=?)", 3),
            (FINANCE_GUARD_WITHHOLDING_ASSESSMENT_CONSUMED, "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='consumed' AND version=?)", 3),
            (FINANCE_GUARD_WITHHOLDING_ASSESSMENT_DRAFT, "EXISTS(SELECT 1 FROM finance_withholding_assessments WHERE id=? AND company_id=? AND status='draft' AND version=?)", 3),
            (FINANCE_GUARD_ACCRUAL_SCHEDULE_ACTIVE, "EXISTS(SELECT 1 FROM finance_accrual_schedules WHERE id=? AND company_id=? AND status='active' AND version=?)", 3),
            (FINANCE_GUARD_ASSET_DISPOSAL_DRAFT, "EXISTS(SELECT 1 FROM finance_asset_disposals WHERE id=? AND company_id=? AND status='draft' AND version=?)", 3),
            (FINANCE_GUARD_INSTRUMENT_EDITION_DRAFT, "EXISTS(SELECT 1 FROM finance_instrument_editions WHERE id=? AND company_id=? AND status='draft' AND version=?)", 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    /// The final tax, withholding, refund-bank, accrual, asset, instrument and
    /// commerce batch plans the exact retired literals. Dynamic tables, JSON
    /// aggregates, IN lists and locks stay in TypeScript.
    #[test]
    fn finance_reads_final_tax_withholding_refund_accrual_asset_commerce_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (
                RD_WITHHOLDING_REMITTED,
                "SELECT 1 FROM finance_withholding_remittance_items i JOIN finance_withholding_remittances r ON r.id=i.remittance_id WHERE i.assessment_id=? AND r.status='confirmed'",
                1,
            ),
            (
                RD_REFUND_BANK_IMPORT_REPLAY,
                "SELECT 1 FROM command_receipts WHERE command_id=? AND operation='finance.bank.import' AND actor_id=? AND authority_json::jsonb->>'companyId'=?",
                3,
            ),
            (
                RD_REFUND_BANK_INSTRUCTION_MARKER,
                "SELECT 1 FROM command_receipts WHERE operation='finance.bank.import' AND authority_json::jsonb->>'companyId'=? AND result_json::jsonb->>'refundInstructionId'=?",
                2,
            ),
            (
                RD_REFUND_CONFIRM_REPLAY,
                "SELECT 1 FROM command_receipts WHERE command_id=? AND operation='finance.refund.confirm' AND actor_id=? AND authority_json::jsonb->>'companyId'=?",
                3,
            ),
            (
                RD_ACCRUAL_OPEN_PERIODS,
                "SELECT id FROM finance_periods WHERE company_id=? AND state='open' AND start_date<=? AND end_date>=?",
                3,
            ),
            (
                RD_ACCRUAL_SCHEDULE_DETAIL,
                "SELECT s.*,da.code debit_code,da.name debit_name,ca.code credit_code,ca.name credit_name FROM finance_accrual_schedules s JOIN finance_accounts da ON da.id=s.debit_account_id JOIN finance_accounts ca ON ca.id=s.credit_account_id WHERE s.id=? AND s.company_id=?",
                2,
            ),
            (
                RD_ACCRUAL_RUN_DETAIL,
                "SELECT r.*,s.description FROM finance_accrual_schedule_runs r JOIN finance_accrual_schedules s ON s.id=r.schedule_id WHERE r.id=? AND r.company_id=?",
                2,
            ),
            (
                RD_ASSET_REFERENCE_LIST,
                "SELECT * FROM finance_assets WHERE company_id=? ORDER BY asset_number,id",
                1,
            ),
            (
                RD_ASSET_DRAFT_DISPOSAL,
                "SELECT 1 FROM finance_asset_disposals WHERE asset_id=? AND status='draft'",
                1,
            ),
            (
                RD_COMMERCE_ACCOUNT_PROBE,
                "SELECT 1 FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND currency=? AND category=? AND status='active'",
                5,
            ),
            (
                RD_REFUND_ACTIVE_CHART_CURRENCY,
                "SELECT base_currency FROM finance_charts WHERE id=? AND company_id=? AND status='active'",
                2,
            ),
        ];
        assert_eq!(expected.len(), 11);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
            assert!(is_read(kind), "{kind}");
            assert!(!read.sql.contains("FOR UPDATE"), "{kind}");
            assert!(!read.sql.contains("INSERT"), "{kind}");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_TAX_STATUTORY_PACKAGE_EXPORTED, "EXISTS(SELECT 1 FROM finance_statutory_packages WHERE id=? AND company_id=? AND status='exported' AND version=?)", 3),
            (FINANCE_GUARD_WITHHOLDING_PAYMENT_DRAFT, "EXISTS(SELECT 1 FROM finance_payments WHERE id=? AND company_id=? AND status='draft' AND version=?)", 3),
            (FINANCE_GUARD_INSTRUMENT_RUN_DRAFT, "EXISTS(SELECT 1 FROM finance_instrument_runs WHERE id=? AND company_id=? AND status='draft' AND version=?)", 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }
    #[test]
    fn finance_reads_r10_fixed_batch_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (FINANCE_RD_AI_DAILY_EXISTS, r#"SELECT id FROM finance_ai_proposals WHERE company_id=? AND kind='today_brief' AND source_id=? AND policy_version=? LIMIT 1"#, 3),
            (FINANCE_RD_AI_SCAN_INVOICES, r#"SELECT id,version,kind,status,due_date FROM finance_invoices WHERE company_id=? AND ((status='draft' AND ?::boolean) OR (status IN ('posted','partially_paid') AND outstanding_minor>0 AND ((kind='receivable' AND ?::boolean) OR (kind='payable' AND due_date<=? AND ?::boolean)))) AND NOT EXISTS(SELECT 1 FROM finance_ai_proposals p WHERE p.company_id=finance_invoices.company_id AND p.source_id=finance_invoices.id AND p.kind=CASE WHEN finance_invoices.status='draft' THEN 'invoice_review' WHEN finance_invoices.kind='receivable' THEN 'collection_draft' ELSE 'payment_preparation' END AND p.policy_version=? AND p.source_version=finance_invoices.version) ORDER BY due_date,id LIMIT 30"#, 6),
            (FINANCE_RD_AI_PROPOSAL_LIST, r#"SELECT * FROM finance_ai_proposals WHERE company_id=? ORDER BY updated_at DESC,id LIMIT 30"#, 1),
            (FINANCE_RD_BOOK_ADJ_CHART_LIST, r#"SELECT DISTINCT c.id,c.name,c.base_currency FROM finance_charts c JOIN finance_book_rules r ON r.secondary_chart_id=c.id WHERE c.company_id=? AND c.status='active' AND r.status='approved' ORDER BY c.name"#, 1),
            (FINANCE_RD_BOOK_ADJ_ACCOUNT_OPTIONS, r#"SELECT id,chart_id,code,name FROM finance_accounts WHERE company_id=? AND status='active' AND is_control=0 AND control_kind='none' ORDER BY code"#, 1),
            (FINANCE_RD_BOOK_ADJ_POSTED_JOURNALS, r#"SELECT p.id,p.journal_number,p.entry_date,p.memo,s.chart_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id JOIN finance_journals s ON s.id=b.secondary_journal_id WHERE b.company_id=? AND p.status='posted' AND s.status='posted' ORDER BY p.entry_date DESC,p.id LIMIT 500"#, 1),
            (FINANCE_RD_BOOK_ADJ_OPEN_PERIODS, r#"SELECT id,name FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date DESC"#, 1),
            (FINANCE_RD_BOOK_ADJ_JOURNAL_ROW, r#"SELECT p.id,p.version,p.status,p.entry_date,p.chart_id,s.base_currency FROM finance_journals p JOIN finance_book_postings b ON b.primary_journal_id=p.id JOIN finance_journals j ON j.id=b.secondary_journal_id JOIN finance_charts s ON s.id=j.chart_id AND s.status='active' WHERE p.id=? AND p.company_id=? AND j.chart_id=? AND p.status='posted' AND j.status='posted'"#, 3),
            (FINANCE_RD_BOOK_ADJ_WORKSPACE_LIST, r#"SELECT * FROM finance_book_adjustments WHERE company_id=? ORDER BY created_at DESC LIMIT 200"#, 1),
            (FINANCE_RD_BILLING_CORRECTION_INVOICE_ROW, r#"SELECT i.*,j.chart_id,j.entry_date posted_date,j.status journal_status,j.version journal_version FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id WHERE i.id=? AND i.company_id=?"#, 2),
            (FINANCE_RD_BILLING_CORRECTION_RECOGNITION_RUNS, r#"SELECT * FROM finance_recognition_runs WHERE billing_run_id=? ORDER BY id"#, 1),
            (FINANCE_RD_BILLING_CORRECTION_JOURNAL_LINES, r#"SELECT j.*,l.id line_id,l.account_id,l.description,l.debit_minor,l.credit_minor,l.base_debit_minor,l.base_credit_minor,l.dimension_json,l.ordinal FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.company_id=? AND (j.id=? OR j.id IN (SELECT journal_id FROM finance_recognition_runs WHERE billing_run_id=? AND status='posted')) ORDER BY j.id,l.ordinal"#, 3),
            (FINANCE_RD_BILLING_CORRECTION_ALLOCATIONS, r#"SELECT x.*,p.status payment_status,p.version payment_version FROM finance_allocations x JOIN finance_payments p ON p.id=x.payment_id WHERE x.invoice_id=? ORDER BY x.id"#, 1),
            (FINANCE_RD_BILLING_CORRECTION_EXISTS, r#"SELECT 1 FROM finance_billing_corrections WHERE billing_run_id=? AND status IN ('draft','posted')"#, 1),
            (FINANCE_RD_ENGINE_RUN_COUNTS, r#"SELECT kind,status,count(*) count FROM finance_calculation_runs WHERE company_id=? GROUP BY kind,status ORDER BY kind,status"#, 1),
            (FINANCE_RD_ENGINE_POLICY_APPROVED, r#"SELECT 1 FROM finance_calculation_policies WHERE id=? AND company_id=? AND version=? AND status='approved'"#, 3),
            (FINANCE_RD_ENGINE_RUN_EVENTS, r#"SELECT * FROM finance_calculation_events WHERE run_id=? ORDER BY version"#, 1),
            (FINANCE_RD_ENGINE_RUN_LIST, r#"SELECT * FROM finance_calculation_runs WHERE company_id=? ORDER BY created_at DESC LIMIT 50"#, 1),
            (FINANCE_RD_REPORTING_SOURCE_LINES, r#"SELECT j.id,j.version,j.entry_date,j.source_type,j.source_id,j.currency,j.fx_rate_micros,l.id line_id,l.account_id,l.base_debit_minor,l.base_credit_minor,l.ordinal FROM finance_journals j JOIN finance_journal_lines l ON l.journal_id=j.id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? ORDER BY j.id,l.ordinal,l.id"#, 3),
            (FINANCE_RD_GROUP_EDITION_OWNERSHIP, r#"SELECT o.*,v.company_id investee_company,i.company_id investor_company FROM finance_ownership_interests o JOIN finance_group_entities v ON v.id=o.investee_entity_id JOIN finance_group_entities i ON i.id=o.investor_entity_id WHERE o.id=? AND o.holding_id=? AND o.approved_by IS NOT NULL AND o.status IN ('approved','retired') AND o.effective_from<=? AND (o.effective_to IS NULL OR o.effective_to>=?)"#, 4),
            (FINANCE_RD_GROUP_EDITION_APPROVED_RUNS, r#"SELECT * FROM finance_calculation_runs WHERE holding_id=? AND company_id=? AND kind='consolidation' AND status='approved' ORDER BY created_at DESC,id LIMIT 200"#, 2),
            (FINANCE_RD_INTERCOMPANY_PAIR_LINES, r#"SELECT l.*,a.code,a.category,a.version account_version FROM finance_journal_lines l JOIN finance_accounts a ON a.id=l.account_id WHERE l.journal_id=? AND l.account_id=? AND a.company_id=? ORDER BY l.ordinal"#, 3),
            (FINANCE_RD_OPENING_JOURNAL_EXISTS, r#"SELECT id FROM finance_journals WHERE company_id=? AND chart_id=? AND is_opening=1 AND status IN ('draft','in_review','posted') LIMIT 1"#, 2),
            (FINANCE_RD_TAX_SOURCE_VERSION_INVOICE, r#"SELECT version FROM finance_invoices WHERE id=? AND company_id=?"#, 2),
            (FINANCE_RD_TAX_SOURCE_VERSION_BILLING, r#"SELECT version FROM finance_billing_corrections WHERE id=? AND company_id=?"#, 2),
            (FINANCE_RD_WITHHOLDING_WORKSPACE_ACCOUNTS, r#"SELECT a.id,a.code,a.name,a.chart_id FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND a.category='liability' AND a.control_kind='none' AND a.currency='THB' AND c.base_currency='THB' ORDER BY a.code"#, 1),
            (FINANCE_RD_INSTRUMENT_PENDING_RUNS, r#"SELECT 1 FROM finance_instrument_runs WHERE instrument_id=? AND status='draft'"#, 1),
            (FINANCE_RD_INSTRUMENT_LATER_RUNS, r#"SELECT 1 FROM finance_instrument_runs WHERE instrument_id=? AND ((status='posted' AND ordinal>?) OR status='draft')"#, 2),
            (FINANCE_RD_INSTRUMENT_EDITION_LIST, r#"SELECT * FROM finance_instrument_editions WHERE company_id=? ORDER BY created_at DESC,id LIMIT 500"#, 1),
            (FINANCE_RD_INSTRUMENT_RUN_LIST, r#"SELECT * FROM finance_instrument_runs WHERE company_id=? ORDER BY created_at DESC,id LIMIT 500"#, 1),
            (FINANCE_RD_INSTRUMENT_ACCOUNT_OPTIONS, r#"SELECT a.id,a.chart_id,a.code,a.name,a.currency,a.category,a.control_kind,c.name chart_name FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND a.status='active' AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved') ORDER BY a.chart_id,a.code"#, 1),
            (FINANCE_RD_ASSET_PERIOD_OPTIONS, r#"SELECT id,name,start_date,end_date,state FROM finance_periods WHERE company_id=? ORDER BY end_date DESC,id"#, 1),
            (FINANCE_RD_ASSET_DIMENSION_OPTIONS, r#"SELECT id,code,name,required FROM finance_dimension_definitions WHERE company_id=? AND status='active' ORDER BY code"#, 1),
            (FINANCE_RD_INVOICE_WORKSPACE_ACCOUNTS, r#"SELECT * FROM finance_accounts WHERE company_id=? AND status='active' ORDER BY code"#, 1),
            (FINANCE_RD_BANK_CSV_MAPPING_LIST, r#"SELECT * FROM finance_bank_csv_mappings WHERE company_id=? ORDER BY name"#, 1),
            (FINANCE_RD_WORKSPACE_CHART_LIST, r#"SELECT * FROM finance_charts WHERE company_id=? ORDER BY created_at"#, 1),
            (FINANCE_RD_RECORD_ACCOUNT_LIST, r#"SELECT * FROM finance_accounts WHERE chart_id=? AND company_id=? ORDER BY code,id"#, 2),
            (FINANCE_RD_RECORD_PERIOD_LIST, r#"SELECT * FROM finance_periods WHERE company_id=? ORDER BY start_date DESC,id"#, 1),
            (FINANCE_RD_COMPANY_TOOL_LIST, r#"SELECT * FROM finance_company_tools WHERE company_id=? ORDER BY tool"#, 1),
        ];
        assert_eq!(expected.len(), 39);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_AI_POLICY_ENABLED, r#"EXISTS(SELECT 1 FROM finance_ai_policies WHERE company_id=? AND enabled AND version=?)"#, 2),
            (FINANCE_GUARD_AI_POLICY_VERSION, r#"COALESCE((SELECT version FROM finance_ai_policies WHERE company_id=?),0)=?"#, 2),
            (FINANCE_GUARD_AI_LEASE, r#"EXISTS(SELECT 1 FROM finance_ai_proposals WHERE id=? AND state='running' AND lease_token=? AND claim_until>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)"#, 2),
            (FINANCE_GUARD_AI_PROPOSAL_EDITABLE, r#"EXISTS(SELECT 1 FROM finance_ai_proposals WHERE id=? AND company_id=? AND version=? AND state<>'applied')"#, 3),
            (FINANCE_GUARD_AI_PROPOSAL_READY, r#"EXISTS(SELECT 1 FROM finance_ai_proposals WHERE id=? AND company_id=? AND state='ready' AND version=?)"#, 3),
            (FINANCE_GUARD_BUSINESS_CONTRACT_STATUS_VERSION, r#"EXISTS(SELECT 1 FROM finance_business_contracts WHERE id=? AND company_id=? AND status=? AND version=?)"#, 4),
            (FINANCE_GUARD_BUSINESS_BILLING_RUN_VERSION, r#"EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE id=? AND company_id=? AND version=?) AND NOT EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE parent_run_id=?)"#, 4),
            (FINANCE_GUARD_BUSINESS_BILLING_RUN_DRAFT, r#"EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE id=? AND company_id=? AND version=? AND invoice_id IS NULL AND no_charge_status='draft') AND NOT EXISTS(SELECT 1 FROM finance_business_billing_runs WHERE parent_run_id=?)"#, 4),
            (FINANCE_GUARD_ENGINE_RUN_VERSION, r#"EXISTS(SELECT 1 FROM finance_calculation_runs WHERE id=? AND company_id=? AND status=? AND version=?)"#, 4),
            (FINANCE_GUARD_REPORTING_REVISION, r#"EXISTS(SELECT 1 FROM finance_reporting_revisions WHERE chart_id=? AND revision=?)"#, 2),
            (FINANCE_GUARD_REPORTING_PROFILE, r#"EXISTS(SELECT 1 FROM finance_accounting_profiles WHERE id=? AND company_id=? AND statutory_chart_id=? AND status='approved' AND version=?)"#, 4),
            (FINANCE_GUARD_STATEMENT_EDITION_NEW, r#"NOT EXISTS(SELECT 1 FROM finance_statement_packages WHERE chart_id=? AND start_date=? AND end_date=? AND edition=?)"#, 4),
            (FINANCE_GUARD_YEAR_DRAFT_JOURNALS, r#"NOT EXISTS(SELECT 1 FROM finance_journals WHERE company_id=? AND chart_id=? AND entry_date BETWEEN ? AND ? AND status IN ('draft','in_review'))"#, 4),
            (FINANCE_GUARD_INTERCOMPANY_PAIR_VERSION, r#"EXISTS(SELECT 1 FROM finance_intercompany_document_pairs WHERE id=? AND holding_id=? AND company_id=? AND status=? AND version=?)"#, 5),
            (FINANCE_GUARD_POSTING_CHART_ACTIVE, r#"EXISTS(SELECT 1 FROM finance_charts WHERE id=? AND company_id=? AND status='active')"#, 2),
            (FINANCE_GUARD_OPENING_JOURNAL_ABSENT, r#"NOT EXISTS(SELECT 1 FROM finance_journals WHERE company_id=? AND chart_id=? AND is_opening=1 AND status IN ('draft','in_review','posted'))"#, 2),
            (FINANCE_GUARD_TAX_CORRECTION_FAMILY, r#"COALESCE((SELECT jsonb_agg(to_jsonb(t) ORDER BY t.id) FROM finance_tax_entries t WHERE correction_id=?),'[]'::jsonb)=?::jsonb"#, 2),
            (FINANCE_GUARD_TAX_SOURCE_VERSION_INVOICE, r#"EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND company_id=? AND version=?)"#, 3),
            (FINANCE_GUARD_TAX_SOURCE_VERSION_BILLING, r#"EXISTS(SELECT 1 FROM finance_billing_corrections WHERE id=? AND company_id=? AND version=?)"#, 3),
            (FINANCE_GUARD_INSTRUMENT_BANK_MATCH, r#"EXISTS(SELECT 1 FROM finance_bank_transactions WHERE id=? AND company_id=? AND match_status='matched' AND matched_type='journal' AND matched_id=?)"#, 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }

    #[test]
    fn finance_reads_r11_fixed_batch_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (FINANCE_RD_SUPPLIER_CORRECTION_ORIGINAL_PROBE, r#"SELECT 1 FROM finance_payments payment JOIN finance_supplier_instructions instruction ON instruction.payment_id=payment.id AND instruction.status='confirmed' WHERE payment.id=? AND payment.company_id=?"#, 2),
            (FINANCE_RD_SUPPLIER_CORRECTION_CREATED_RECEIPT, r#"SELECT receipt.result_json::jsonb->>'correctionPaymentId' correction_id,receipt.result_json::jsonb->>'settlementInvoiceId' invoice_id FROM command_receipts receipt JOIN finance_payments payment ON payment.id=receipt.record_id AND payment.company_id=? AND receipt.actor_id=payment.created_by WHERE receipt.record_id=? AND receipt.operation='finance.payment.create' AND receipt.authority_json::jsonb->>'companyId'=?"#, 3),
            (FINANCE_RD_SUPPLIER_CORRECTION_PAYMENT_ROW, r#"SELECT * FROM finance_payments WHERE id=? AND company_id=? AND party_id=? AND currency=? AND kind='payment' AND bank_account=? AND amount_minor=? AND NOT EXISTS(SELECT 1 FROM finance_allocations allocation WHERE allocation.payment_id=? AND (allocation.invoice_id<>? OR allocation.company_id<>?))"#, 9),
            (FINANCE_RD_SUPPLIER_CORRECTION_RECEIPT_REPLAY, r#"SELECT result_json FROM command_receipts WHERE command_id=? AND operation=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?"#, 4),
            (FINANCE_RD_SUPPLIER_CORRECTION_BANK_PROBE, r#"SELECT 1 FROM finance_bank_transactions WHERE id=? AND company_id=? AND currency=? AND amount_minor=? AND match_status IN ('unmatched','proposed')"#, 4),
            (FINANCE_RD_SUPPLIER_CORRECTION_PENDING_PROBE, r#"SELECT 1 FROM command_receipts receipt JOIN finance_payments payment ON payment.id=receipt.record_id AND payment.company_id=? AND payment.status<>'voided' WHERE receipt.operation='finance.payment.create' AND receipt.authority_json::jsonb->>'companyId'=? AND receipt.result_json::jsonb->>'correctionPaymentId'=?"#, 3),
            (FINANCE_RD_SUPPLIER_CORRECTION_CAPTURED_PAYMENT, r#"SELECT payment.* FROM command_receipts receipt JOIN finance_payments payment ON payment.id=receipt.record_id WHERE receipt.command_id=? AND receipt.operation='finance.payment.create' AND receipt.actor_id=? AND receipt.authority_json::jsonb->>'companyId'=? AND receipt.result_json::jsonb->>'correctionPaymentId'=? AND receipt.result_json::jsonb->>'settlementInvoiceId'=? AND payment.company_id=? AND payment.party_id=? AND payment.currency=? AND payment.bank_account=? AND payment.kind='payment' AND payment.amount_minor=?"#, 10),
            (FINANCE_RD_AI_SOURCE_INVOICE_CHART, r#"SELECT c.id,c.name,c.base_currency FROM finance_charts c JOIN finance_accounts a ON a.chart_id=c.id AND a.company_id=c.company_id WHERE a.id=? AND c.company_id=?"#, 2),
            (FINANCE_RD_AI_SOURCE_INVOICE_ACCOUNTS, r#"SELECT id,code,name,category,currency,control_kind FROM finance_accounts WHERE company_id=? AND chart_id=? AND currency=? AND status='active' ORDER BY code LIMIT 200"#, 3),
            (FINANCE_RD_AI_SOURCE_COMPATIBLE_PAYMENTS, r#"SELECT p.id,p.version,p.payment_number,p.payment_date,p.currency,p.amount_minor,p.kind,p.bank_account FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id AND j.company_id=p.company_id WHERE p.company_id=? AND p.currency=? AND p.bank_account=? AND p.status IN ('released','settled') AND j.status='posted' AND CASE WHEN p.kind='receipt' THEN p.amount_minor ELSE -p.amount_minor END=? AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t WHERE t.company_id=p.company_id AND t.matched_type='payment' AND t.matched_id=p.id AND t.match_status='matched') ORDER BY p.payment_date,p.id LIMIT 100"#, 4),
            (FINANCE_RD_AI_SOURCE_PERIOD_VERSION, r#"SELECT close_version FROM finance_periods WHERE company_id=? AND id=?"#, 2),
            (FINANCE_RD_AI_SOURCE_REPORT_CHART, r#"SELECT id,name,base_currency,accounting_basis FROM finance_charts WHERE id=? AND company_id=?"#, 2),
            (FINANCE_RD_ASSET_CARRYING_RUNS, r#"SELECT id,ordinal,status,result_json,journal_ids_json,reversal_ids_json,entry_date,reversal_entry_date FROM finance_asset_policy_runs WHERE asset_id=? AND status IN ('posted','reversed') ORDER BY ordinal,id"#, 1),
            (FINANCE_RD_ASSET_CARRYING_OPENING_RULE, r#"SELECT * FROM finance_book_rules WHERE company_id=? AND primary_chart_id=? AND secondary_chart_id=? AND status='approved' ORDER BY effective_date,id LIMIT 1"#, 3),
            (FINANCE_RD_ASSET_CARRYING_MAPPED_OPENING, r#"SELECT l.account_id,l.dimension_json,l.base_debit_minor-l.base_credit_minor minor,m.primary_account_id FROM finance_journal_lines l JOIN finance_book_account_mappings m ON m.rule_id=? AND m.secondary_account_id=l.account_id JOIN finance_journals j ON j.id=l.journal_id WHERE j.id=? AND j.company_id=? AND j.status='posted' AND j.source_type='book_opening' ORDER BY m.primary_account_id,l.dimension_json"#, 3),
            (FINANCE_RD_INVOICE_WORK_ROWS, r#"SELECT i.* FROM finance_invoices i JOIN finance_parties p ON p.id=i.party_id WHERE i.company_id=? AND NOT erpx_finance_field_invoice_owned(i.id,i.company_id) ORDER BY i.updated_at DESC"#, 1),
            (FINANCE_RD_INVOICE_PAYMENT_POINT, r#"SELECT p.*,f.code AS party_code,f.name AS party_name,
      (SELECT r.result_json::jsonb->>'settlementInvoiceId' FROM command_receipts r
        WHERE r.record_id=p.id AND r.operation='finance.payment.create' AND r.authority_json::jsonb->>'companyId'=p.company_id LIMIT 1) settlement_invoice_id
    FROM finance_payments p LEFT JOIN finance_parties f ON f.id=p.party_id
    WHERE p.id=? AND p.company_id=?"#, 2),
            (FINANCE_RD_INVOICE_RELEASED_PAYMENTS, r#"SELECT p.* FROM finance_payments p JOIN finance_journals j ON j.id=p.journal_id WHERE p.company_id=? AND p.status IN ('released','settled') AND j.status='posted' AND NOT EXISTS(SELECT 1 FROM finance_bank_transactions t WHERE t.company_id=p.company_id AND t.matched_type='payment' AND t.matched_id=p.id AND t.match_status='matched') ORDER BY p.payment_date DESC"#, 1),
            (FINANCE_RD_HOSPITALITY_TAX_DOCUMENT, r#"SELECT * FROM hospitality_tax_documents WHERE id=? AND invoice_id=?"#, 2),
            (FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS, r#"SELECT * FROM hospitality_tax_documents WHERE company_id=? AND invoice_id=? ORDER BY created_at DESC,id DESC"#, 2),
            (FINANCE_RD_INVOICE_LINE_PARTY, r#"SELECT id,code,name,kind,currency,tax_registration,version,status FROM finance_parties WHERE id=? AND company_id=? AND status='active'"#, 2),
            (FINANCE_RD_INVOICE_LINE_BILLING_CONTENT, r#"SELECT COALESCE(b.contract_content_json,c.content_json) content_json FROM finance_business_billing_runs b JOIN finance_business_contracts c ON c.id=b.contract_id WHERE b.invoice_id=? AND b.company_id=?"#, 2),
            (FINANCE_RD_COMPANY_TOOL_ENABLED, r#"SELECT 1 FROM finance_company_tools WHERE company_id=? AND tool=? AND enabled=1"#, 2),
            (FINANCE_RD_ASSET_JOURNAL_IDS, r#"SELECT activation_journal_id id FROM finance_assets WHERE id=? AND company_id=? AND activation_journal_id IS NOT NULL UNION SELECT journal_id id FROM finance_asset_disposals WHERE asset_id=? AND company_id=? AND journal_id IS NOT NULL UNION SELECT journal_id id FROM finance_asset_depreciations WHERE asset_id=? AND company_id=? UNION SELECT run_journal.value->>'id' id FROM finance_asset_policy_runs p CROSS JOIN LATERAL jsonb_array_elements(p.journal_ids_json::jsonb) AS run_journal(value) WHERE p.asset_id=? AND p.company_id=? UNION SELECT jsonb_array_elements_text(p.reversal_ids_json::jsonb) id FROM finance_asset_policy_runs p WHERE p.asset_id=? AND p.company_id=? ORDER BY id"#, 10),
            (FINANCE_RD_ASSET_FINANCIAL_INVALID, r#"SELECT EXISTS(SELECT 1 FROM finance_assets a LEFT JOIN finance_accounts c ON c.id=a.account_id AND c.company_id=a.company_id WHERE a.id=? AND a.company_id=? AND c.id IS NULL) OR EXISTS(SELECT 1 FROM finance_asset_disposals d JOIN finance_assets a ON a.id=d.asset_id WHERE a.id=? AND a.company_id=? AND d.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_events e JOIN finance_assets a ON a.id=e.asset_id WHERE a.id=? AND a.company_id=? AND e.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_depreciations d JOIN finance_assets a ON a.id=d.asset_id WHERE a.id=? AND a.company_id=? AND d.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_policy_editions p JOIN finance_assets a ON a.id=p.asset_id WHERE a.id=? AND a.company_id=? AND p.company_id<>a.company_id)
 OR EXISTS(SELECT 1 FROM finance_asset_policy_runs r JOIN finance_assets a ON a.id=r.asset_id JOIN finance_asset_policy_editions p ON p.id=r.policy_id WHERE a.id=? AND a.company_id=? AND (r.company_id<>a.company_id OR p.company_id<>a.company_id OR p.asset_id<>a.id)) invalid"#, 12),
            (FINANCE_RD_COMMERCE_EDITED_PARTY_KIND, r#"SELECT kind FROM finance_parties WHERE id=? AND company_id=? AND person_id IS NULL"#, 2),
            (FINANCE_RD_COMMERCE_POSTING_CHARTS, r#"SELECT c.id,c.name,c.base_currency,c.status,c.version,to_jsonb(c)::text source FROM finance_charts c WHERE c.company_id=? ORDER BY c.id"#, 1),
            (FINANCE_RD_COMMERCE_POSTING_ACCOUNTS, r#"SELECT a.id,a.chart_id,a.code,a.name,a.category,a.currency,a.control_kind,a.status,a.version,to_jsonb(a)::text source FROM finance_accounts a WHERE a.company_id=? ORDER BY a.id"#, 1),
            (FINANCE_RD_STARTER_CHART_EXISTS, r#"SELECT 1 FROM finance_charts WHERE company_id=?"#, 1),
            (FINANCE_RD_PMS_IMPORT_RECEIVABLE_COUNT, r#"SELECT count(*) count FROM finance_invoices WHERE company_id=? AND journal_id=? AND kind='receivable' AND outstanding_minor>0"#, 2),
            (FINANCE_RD_PMS_IMPORT_ACCOUNT_BALANCE, r#"SELECT COALESCE(sum(debit_minor-credit_minor),0) value FROM finance_journal_lines WHERE journal_id=? AND account_id=?"#, 2),
            (FINANCE_RD_BETA_AI_USAGE_COUNT, r#"SELECT count(*)::int count FROM finance_ai_usage WHERE company_id=? AND month=?"#, 2),
            (FINANCE_RD_CUSTOMER_RECEIPT_ALLOCATIONS, r#"SELECT i.id invoice_id,i.invoice_number,a.amount_minor FROM finance_allocations a JOIN finance_invoices i ON i.id=a.invoice_id WHERE a.payment_id=? AND a.company_id=? ORDER BY a.created_at,a.id"#, 2),
            (FINANCE_RD_APPROVED_SALES_DEFAULTS, r#"SELECT d.id,d.version,d.status,d.chart_id,d.currency,d.receivable_account_id,d.revenue_account_id,d.tax_account_id,to_jsonb(d)::text source FROM finance_sales_defaults d WHERE d.company_id=? ORDER BY d.id"#, 1),
            (FINANCE_RD_CRM_ATTACHMENT_CUSTOMER_IMAGE, r#"SELECT to_jsonb(customer)::text image FROM finance_parties customer WHERE customer.id=? AND customer.company_id=? AND customer.kind='customer'"#, 2),
            (FINANCE_RD_ASSET_UNIT_COMMAND_RECEIPT, r#"SELECT to_jsonb(r)::text image FROM command_receipts r WHERE r.command_id=? AND r.operation=? AND r.actor_id=? AND r.authority_json::jsonb->>'companyId'=?"#, 4),
            (FINANCE_RD_EXPENSE_NATIVE_SNAPSHOT, r#"SELECT 1 FROM money_transaction_snapshots WHERE company_id=? AND source_type=? AND source_id=? AND amount_kind=?"#, 4),
            (FINANCE_RD_ACCRUAL_ACCOUNT_PAIR, r#"SELECT a.id,a.chart_id,a.currency,a.status,c.base_currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.id IN (?,?) AND a.company_id=? AND a.status='active'"#, 3),
            (FINANCE_RD_GROUP_OWNERSHIP_SOURCE_OVERLAP, r#"SELECT 1 FROM finance_ownership_interests WHERE holding_id=? AND investor_entity_id=? AND investee_entity_id=? AND status='approved' AND id<>? AND effective_from<=? AND (effective_to IS NULL OR effective_to>=?)"#, 6),
            (FINANCE_RD_DUE_DRAFT_ROW, r#"SELECT * FROM finance_due_drafts WHERE id=? AND company_id=?"#, 2),
            (FINANCE_RD_TAX_SIGNATURE_APPROVAL, r#"SELECT 1 FROM finance_tax_identities identity JOIN attachment_links link ON link.id=identity.signature_link_id JOIN attachments source ON source.id=link.attachment_id AND source.company_id=identity.company_id
    JOIN command_receipts receipt ON receipt.command_id=? AND receipt.operation='finance.tax-identity.approve' AND receipt.record_id=identity.id AND receipt.actor_id=identity.reviewed_by AND receipt.authority_json::jsonb->>'companyId'=identity.company_id
    WHERE identity.id=? AND identity.company_id=? AND identity.status='approved' AND identity.reviewed_by=? AND identity.signature_link_id=? AND identity.signature_sha256=source.checksum_sha256 AND receipt.result_json::jsonb->>'signatureSha256'=source.checksum_sha256 AND identity.version=?"#, 6),
        ];
        assert_eq!(expected.len(), 41);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_TAX_IDENTITY_APPROVED_VERSION, r#"EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='approved' AND version=? AND rule_pack_version=?)"#, 4),
            (FINANCE_GUARD_TAX_IDENTITY_DRAFT_VERSION, r#"EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='draft' AND version=? AND created_by=?)"#, 4),
            (FINANCE_GUARD_TAX_IDENTITY_ACTIVE_PARTY, r#"EXISTS(SELECT 1 FROM finance_parties WHERE id=? AND company_id=? AND status='active' AND person_id IS NULL)"#, 2),
            (FINANCE_GUARD_TAX_IDENTITY_PREVIOUS, r#"EXISTS(SELECT 1 FROM finance_tax_identities WHERE id=? AND company_id=? AND status='approved' AND party_id IS NOT DISTINCT FROM ?::text)"#, 3),
            (FINANCE_GUARD_TAX_IDENTITY_ONE_CURRENT, r#"NOT EXISTS(SELECT 1 FROM finance_tax_identities WHERE company_id=? AND party_id IS NOT DISTINCT FROM ?::text AND status='approved')"#, 2),
            (FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT, r#"EXISTS(SELECT 1 FROM hospitality_tax_documents WHERE id=? AND company_id=? AND invoice_id=? AND version=? AND state=? AND currency=? AND total_minor=? AND tax_minor=?)"#, 8),
            (FINANCE_GUARD_COMPANY_TOOL_VERSION, r#"COALESCE((SELECT version FROM finance_company_tools WHERE company_id=? AND tool=?),0)=?"#, 3),
            (FINANCE_GUARD_STARTER_CHART_ABSENT, r#"NOT EXISTS(SELECT 1 FROM finance_charts WHERE company_id=?)"#, 1),
            (FINANCE_GUARD_INTERCOMPANY_VERSION, r#"EXISTS(SELECT 1 FROM finance_intercompany_transactions WHERE id=? AND holding_id=? AND status=? AND version=?)"#, 4),
            (FINANCE_GUARD_MARKETING_POSTED_EXPENSE, r#"EXISTS(SELECT 1 FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id JOIN finance_accounts acc ON acc.id=l.account_id WHERE l.id=? AND j.company_id=? AND j.status='posted' AND acc.company_id=j.company_id AND acc.category='expense' AND l.debit_minor>l.credit_minor)"#, 2),
            (FINANCE_GUARD_GROUP_OWNERSHIP_DRAFT_VERSION, r#"EXISTS(SELECT 1 FROM finance_ownership_interests WHERE id=? AND holding_id=? AND company_id=? AND status='draft' AND version=?)"#, 4),
            (FINANCE_GUARD_DUE_DRAFT_SCHEDULE_VERSION, r#"EXISTS(SELECT 1 FROM finance_due_drafts WHERE id=? AND company_id=? AND version=? AND status IN ('scheduled','blocked'))"#, 3),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }    #[test]
    fn finance_reads_r12_fixed_batch_match_retired_owner_statements() {
        let expected: &[(&str, &str, usize)] = &[
            (FINANCE_RD_ASSET_OPTIONS_ACCOUNTS, r#"SELECT a.id,a.chart_id,a.code,a.name,a.category,a.status,a.currency FROM finance_accounts a JOIN finance_charts c ON c.id=a.chart_id WHERE a.company_id=? AND c.status='active' AND NOT EXISTS(SELECT 1 FROM finance_book_rules r WHERE r.company_id=a.company_id AND r.secondary_chart_id=a.chart_id AND r.status='approved') ORDER BY a.code,a.id"#, 1),
            (FINANCE_RD_ASSET_DISPOSAL_ACCOUNTS, r#"SELECT id,category FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND id IN (?,?,?)"#, 5),
            (FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS, r#"SELECT a.*,p.payment_number,p.status payment_status FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id WHERE a.company_id=? ORDER BY a.created_at DESC LIMIT 100"#, 1),
            (FINANCE_RD_WITHHOLDING_WORKSPACE_ASSESSMENTS_PAYMENT, r#"SELECT a.*,p.payment_number,p.status payment_status FROM finance_withholding_assessments a JOIN finance_payments p ON p.id=a.payment_id WHERE a.company_id=? AND a.payment_id=? ORDER BY a.created_at DESC LIMIT 100"#, 2),
            (FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS, r#"SELECT id,document_number,document_kind,payment_id,invoice_id,issue_date,edition,previous_document_id,export_sha256 FROM finance_issued_thai_documents WHERE company_id=? ORDER BY created_at DESC LIMIT 100"#, 1),
            (FINANCE_RD_WITHHOLDING_WORKSPACE_DOCUMENTS_PAYMENT, r#"SELECT id,document_number,document_kind,payment_id,invoice_id,issue_date,edition,previous_document_id,export_sha256 FROM finance_issued_thai_documents WHERE company_id=? AND payment_id=? ORDER BY created_at DESC LIMIT 100"#, 2),
            (FINANCE_RD_TAX_REGISTER_SOURCE_COMMERCE_RETURN, r#"SELECT r.id,r.version,i.kind,r.number document_number,r.return_date document_date,i.currency,r.subtotal_minor,r.tax_minor,i.tax_account_id,r.credit_journal_id journal_id,
      i.party_id,p.name party_name,p.tax_registration,p.version party_version,j.chart_id,j.entry_date accounting_date,j.status journal_status,j.currency journal_currency,c.base_currency,
      e.id financial_event_id,e.evidence_json financial_evidence,r.invoice_id
      FROM (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r JOIN finance_invoices i ON i.id=r.invoice_id JOIN finance_parties p ON p.id=i.party_id
      JOIN finance_journals j ON j.id=r.credit_journal_id JOIN finance_charts c ON c.id=j.chart_id JOIN finance_financial_events e ON e.journal_id=j.id
      WHERE r.id=? AND r.company_id=? AND r.status='posted'"#, 2),
            (FINANCE_RD_REFUND_OBLIGATION_POINT_OBLIGATION, r#"SELECT o.*,COALESCE(r.requested_by,c.prepared_by) return_requested_by,COALESCE(r.return_date,c.entry_date) return_date,r.order_id,COALESCE(r.number,c.number) return_number,p.name party_name FROM finance_refund_obligations o LEFT JOIN (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r ON r.id=o.return_id LEFT JOIN finance_billing_corrections c ON c.id=o.billing_correction_id AND c.company_id=o.company_id JOIN finance_parties p ON p.id=o.party_id WHERE o.id=? AND o.company_id=? AND (?::text IS NULL OR o.branch_id=?) AND (?::text IS NULL OR o.department_id=?)"#, 6),
            (FINANCE_RD_REFUND_BANK_DUPLICATE_MARKER, r#"SELECT 1 FROM command_receipts WHERE operation='finance.bank.import' AND authority_json::jsonb->>'companyId'=? AND result_json::jsonb->'__refundInstructionBankEvidence'->>'instructionId'=?"#, 2),
            (FINANCE_RD_PLAN_ACTUAL, r#"SELECT COALESCE(SUM(jl.base_debit_minor-jl.base_credit_minor),0) value FROM finance_journal_lines jl JOIN finance_journals j ON j.id=jl.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND NOT (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) AND jl.account_id=? AND left(j.entry_date,7)=? AND jl.dimension_json::jsonb @> ?::jsonb"#, 5),
            (FINANCE_RD_PLAN_LEDGER, r#"SELECT l.id,j.id AS "journalId",l.account_id AS "accountId",j.entry_date AS "entryDate",l.base_debit_minor AS debit,l.base_credit_minor AS credit,l.dimension_json AS dimensions,j.source_type AS "sourceType",CASE WHEN (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) THEN 1 ELSE 0 END AS "isFiscalClose",j.source_id AS "sourceId" FROM finance_journal_lines l JOIN finance_journals j ON j.id=l.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND j.entry_date<=? ORDER BY j.entry_date,j.id,l.ordinal"#, 3),
            (FINANCE_RD_PLAN_BUDGET_SOURCE, r#"SELECT jl.*,j.id journal_id,j.journal_number,j.entry_date,j.currency,j.status FROM finance_journal_lines jl JOIN finance_journals j ON j.id=jl.journal_id WHERE j.company_id=? AND j.chart_id=? AND j.status IN ('posted','reversed') AND NOT (j.source_type='fiscal_close' OR (j.source_type='book_projection' AND EXISTS (SELECT 1 FROM finance_journals fiscal_origin WHERE fiscal_origin.id=j.source_id AND fiscal_origin.company_id=j.company_id AND fiscal_origin.source_type='fiscal_close'))) AND jl.account_id=? AND left(j.entry_date,7)=? AND jl.dimension_json::jsonb @> ?::jsonb ORDER BY j.entry_date,j.id,jl.ordinal LIMIT 31 OFFSET ?"#, 6),
            (FINANCE_RD_PAYROLL_REMITTANCE_CREDITS, r#"SELECT account_id,SUM(credit_minor-debit_minor) AS amount_minor
    FROM finance_journal_lines WHERE journal_id=? AND description=?
    GROUP BY account_id"#, 2),
            (FINANCE_RD_PAYROLL_REMITTANCE_BANK_TRANSACTION, r#"SELECT t.id,t.version,t.transaction_date,t.external_id,t.amount_minor,t.currency,t.match_status,
      s.bank_account FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id
    WHERE t.id=? AND t.company_id=?"#, 2),
            (FINANCE_RD_PAYROLL_REMITTANCE_BANK_ACCOUNT, r#"SELECT id FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=?
    AND category='asset' AND currency=? AND status='active'"#, 4),
            (FINANCE_RD_PAYROLL_OTHER_JOURNAL_IMAGE, r#"SELECT to_jsonb(j)::text image FROM finance_journals j WHERE j.id=? AND j.company_id=? AND j.status='posted' AND j.source_type='payroll' AND j.source_id=? AND j.currency=?"#, 4),
            (FINANCE_RD_PAYROLL_OTHER_BANK_EVIDENCE, r#"SELECT c.command_id,c.actor_id,c.request_hash,c.result_json,c.authority_json,to_jsonb(s)::text statement,to_jsonb(t)::text movement,(SELECT jsonb_agg(to_jsonb(ignored) ORDER BY ignored.command_id)::text FROM command_receipts ignored WHERE ignored.operation='payroll.liability.bank-evidence.ignore' AND ignored.record_id=t.id AND ignored.authority_json::jsonb->>'companyId'=s.company_id) ignored_receipts FROM command_receipts c JOIN finance_bank_statements s ON s.id=c.record_id AND s.company_id=? JOIN finance_bank_transactions t ON t.statement_id=s.id AND t.company_id=s.company_id WHERE c.operation='finance.bank.import' AND c.authority_json::jsonb->>'companyId'=s.company_id AND c.result_json::jsonb->'__payrollOtherLiabilityBankEvidence'->>'runId'=? ORDER BY c.command_id,t.id"#, 2),
            (FINANCE_RD_COMMERCE_RETURN_INVOICE_CONTROL, r#"SELECT i.id,i.company_id,i.kind,i.currency,i.total_minor,i.fx_rate_micros,i.debit_account_id,i.credit_account_id,
  j.id journal_id,j.chart_id,j.status,c.base_currency,
  (SELECT SUM(CASE WHEN i.kind='receivable' THEN l.base_debit_minor-l.base_credit_minor ELSE l.base_credit_minor-l.base_debit_minor END)
   FROM finance_journal_lines l WHERE l.journal_id=j.id AND l.account_id=CASE WHEN i.kind='receivable' THEN i.debit_account_id ELSE i.credit_account_id END) control_base
  FROM finance_invoices i JOIN finance_journals j ON j.id=i.journal_id AND j.company_id=i.company_id JOIN finance_charts c ON c.id=j.chart_id
  WHERE i.id=? AND i.company_id=?"#, 2),
            (FINANCE_RD_COMMERCE_RETURN_TRANSACTION_TOTAL, r#"SELECT COALESCE(SUM(r.total_minor),0) transaction_total,
  COALESCE(SUM((SELECT SUM(CASE WHEN ? THEN l.base_credit_minor-l.base_debit_minor ELSE l.base_debit_minor-l.base_credit_minor END)
   FROM finance_journal_lines l WHERE l.journal_id=r.credit_journal_id AND l.account_id=?)),0) base_total
  FROM (SELECT "id","company_id","branch_id","order_id","fulfillment_id","invoice_id","kind","number","return_date","reason","status","subtotal_minor","tax_minor","total_minor","stock_journal_id","credit_journal_id","version","requested_by","approved_by","created_at","updated_at","credited_minor","refund_minor","base_credit_minor","base_credited_minor","base_refund_minor","fx_journal_id","goods_fx_journal_id" FROM commerce_returns) r WHERE r.invoice_id=? AND r.id<>? AND r.status IN ('approved','posted')"#, 4),
            (FINANCE_RD_COMMERCE_RETURN_JOURNAL_LINES, r#"SELECT account_id,SUM(debit_minor-credit_minor) transaction_amount,
   SUM(base_debit_minor-base_credit_minor) base_amount FROM finance_journal_lines WHERE journal_id=? GROUP BY account_id"#, 1),
            (FINANCE_RD_LANDED_COST_CREDIT_ACCOUNTS, r#"SELECT id,code,name,category FROM finance_accounts WHERE company_id=? AND chart_id=? AND status='active' AND category IN ('expense','liability') ORDER BY category,code"#, 2),
            (FINANCE_RD_LANDED_COST_CREDIT_ACCOUNT, r#"SELECT * FROM finance_accounts WHERE id=? AND company_id=? AND chart_id=? AND status='active' AND category IN ('expense','liability')"#, 3),
            (FINANCE_RD_OWNED_REVERSAL_SOURCE_JOURNAL, r#"SELECT version,entry_date FROM finance_journals WHERE id=? AND company_id=? AND source_type=? AND source_id=? AND status='posted'"#, 4),
            (FINANCE_RD_LANDED_COST_RECEIPT_JOURNAL, r#"SELECT id,chart_id,currency,status FROM finance_journals WHERE id=? AND company_id=? AND source_type='goods_receipt' AND source_id=?"#, 3),
            (FINANCE_RD_TRANSIT_OPEN_PERIODS, r#"SELECT id,name FROM finance_periods WHERE company_id=? AND state='open' ORDER BY start_date"#, 1),
            (FINANCE_RD_TRANSIT_LOSS_ACCOUNTS, r#"SELECT id,code,name FROM finance_accounts WHERE company_id=? AND chart_id=? AND category='expense' AND status='active' ORDER BY code"#, 2),
            (FINANCE_RD_SALES_EDITOR_CUSTOMERS, r#"SELECT id,name,kind,status,currency FROM finance_parties WHERE company_id=? AND kind='customer' AND person_id IS NULL AND status='active' AND currency=? ORDER BY name"#, 2),
            (FINANCE_RD_SALES_POSTING_DEFAULTS, r#"SELECT d.*,to_jsonb(d)::text source FROM finance_sales_defaults d WHERE d.company_id=? ORDER BY d.id"#, 1),
            (FINANCE_RD_SALES_POSTING_PARTIES, r#"SELECT id,name,kind,status FROM finance_parties WHERE company_id=? AND kind='customer' AND person_id IS NULL ORDER BY name,id"#, 1),
            (FINANCE_RD_SALES_LINE_INVOICE_ACCOUNTS, r#"SELECT currency,credit_account_id,tax_account_id FROM finance_invoices WHERE id=? AND company_id=? AND kind='receivable' AND source_type='commerce_fulfillment'"#, 2),
            (FINANCE_RD_PMS_ROLLOUT_FINANCE_READY, r#"SELECT 1 FROM finance_charts c WHERE c.company_id=? AND c.base_currency='THB'
      AND EXISTS(SELECT 1 FROM finance_periods p WHERE p.company_id=c.company_id AND p.state='open') LIMIT 1"#, 1),
            (FINANCE_RD_INVOICE_PAYMENT_NATIVE_MARKER, r#"SELECT EXISTS(SELECT 1 FROM finance_invoices WHERE id=? AND source_type='field_service') native"#, 1),
            (FINANCE_RD_SERVICE_NO_CHARGE_SCHEMA, r#"SELECT to_regclass('public.finance_service_no_charge_completed') IS NOT NULL present"#, 0),
            (FINANCE_RD_SUPPLIER_PAYMENT_BATCH_INVOICE_IDS, r#"SELECT DISTINCT invoice_id FROM finance_supplier_instructions WHERE batch_id=? ORDER BY invoice_id"#, 1),
            (FINANCE_RD_EXPANSION_WORK_CLOSE_PERIODS, r#"SELECT id,name,start_date,end_date FROM finance_periods WHERE company_id=? AND state IN ('open','closing') AND end_date<=? ORDER BY start_date,id LIMIT 6"#, 2),
            (FINANCE_RD_GROUP_EDITION_CONTENT, r#"SELECT content_json FROM finance_group_report_editions WHERE id=? AND holding_id=? AND company_id=?"#, 3),
            (FINANCE_RD_POS_STARTUP_CHART, r#"SELECT id,base_currency,status,to_jsonb(c)::text source FROM finance_charts c WHERE id=? AND company_id=?"#, 2),
            (FINANCE_RD_POS_STARTUP_ACCOUNTS, r#"SELECT id,code,name,category,currency,control_kind,status,to_jsonb(a)::text source FROM finance_accounts a WHERE company_id=? AND chart_id=? ORDER BY id"#, 2),
            (FINANCE_RD_RECORD_PRESENTATION_JOURNAL_POINT, r#"SELECT id,journal_number number,entry_date::text date,status,version FROM finance_journals WHERE id=? AND company_id=?"#, 2),
            (FINANCE_RD_DOCUMENT_SERVICE_PARTS_JOURNAL, r#"SELECT 1 FROM finance_journals d WHERE d.id=? AND d.company_id=? AND EXISTS(SELECT 1 FROM (SELECT d.id,d.company_id UNION SELECT p.id,p.company_id FROM finance_book_postings b JOIN finance_journals p ON p.id=b.primary_journal_id AND p.company_id=d.company_id WHERE b.secondary_journal_id=d.id) root JOIN (SELECT service.company_id,journal.id
 FROM operational_inventory_consumptions consumption
 JOIN field_service_orders service ON service.id=consumption.source_id AND service.company_id=consumption.company_id AND service.branch_id=consumption.branch_id AND service.department_id IS NOT DISTINCT FROM consumption.department_id AND service.version>=consumption.source_version
 JOIN field_service_order_events event ON event.order_id=service.id AND event.version=consumption.source_version AND event.action='issue-part' AND event.details_json->>'consumptionId'=consumption.id AND event.details_json->>'journalId'=consumption.journal_id
 JOIN field_service_part_reservations reservation ON reservation.id=event.details_json->>'reservationId' AND reservation.order_id=service.id AND reservation.warehouse_id=consumption.warehouse_id AND reservation.product_id=consumption.product_id
 JOIN command_receipts receipt ON consumption.id='operational-part-'||receipt.command_id AND event.id='service-order-event-'||receipt.command_id AND receipt.operation='field.order.issue-part' AND receipt.record_id=service.id AND receipt.actor_id=event.actor_id AND receipt.actor_id=consumption.created_by AND receipt.authority_json::jsonb->>'companyId'=service.company_id
 JOIN finance_journals journal ON journal.id=consumption.journal_id AND journal.company_id=service.company_id AND journal.source_type='field_service_parts' AND journal.source_id=consumption.id AND journal.currency=consumption.currency
 JOIN money_transaction_snapshots money ON money.company_id=service.company_id AND money.source_type='operational_inventory_consumption' AND money.source_id=consumption.id AND money.amount_kind='stock_cost' AND money.currency=consumption.currency AND money.amount_units=consumption.value_minor
 WHERE consumption.source_kind='field_service' AND consumption.quantity_milli>0 AND consumption.value_minor>0
 AND event.details_json->>'quantityMilli'=consumption.quantity_milli::text AND event.details_json->>'costMinor'=consumption.value_minor::text
 AND (SELECT sum(debit_minor) FROM finance_journal_lines WHERE journal_id=journal.id)=consumption.value_minor
 AND (SELECT sum(credit_minor) FROM finance_journal_lines WHERE journal_id=journal.id)=consumption.value_minor) owner_source ON owner_source.id=root.id AND owner_source.company_id=root.company_id)"#, 2),
            (FINANCE_RD_TAX_SIGNATURE_APPROVAL, r#"SELECT 1 FROM finance_tax_identities identity JOIN attachment_links link ON link.id=identity.signature_link_id JOIN attachments source ON source.id=link.attachment_id AND source.company_id=identity.company_id
    JOIN command_receipts receipt ON receipt.command_id=? AND receipt.operation='finance.tax-identity.approve' AND receipt.record_id=identity.id AND receipt.actor_id=identity.reviewed_by AND receipt.authority_json::jsonb->>'companyId'=identity.company_id
    WHERE identity.id=? AND identity.company_id=? AND identity.status='approved' AND identity.reviewed_by=? AND identity.signature_link_id=? AND identity.signature_sha256=source.checksum_sha256 AND receipt.result_json::jsonb->>'signatureSha256'=source.checksum_sha256 AND identity.version=?"#, 6),
        ];
        assert_eq!(expected.len(), 41);
        for (kind, sql, binds) in expected {
            let read = read_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(read.kind, *kind, "{kind}: discriminator");
            assert_eq!(read.sql, *sql, "{kind}: byte-identical SQL");
            assert_eq!(read.bind_count, *binds, "{kind}: bind count");
            assert_eq!(read.sql.matches('?').count(), *binds, "{kind}: binds");
            assert_eq!(read.scope, "holding", "{kind}: scope");
        }
        for (kind, condition, binds) in [
            (FINANCE_GUARD_PAYROLL_REMITTANCE_BANK_MATCH, r#"EXISTS(SELECT 1 FROM finance_bank_transactions t JOIN finance_bank_statements s ON s.id=t.statement_id
      WHERE t.id=? AND t.company_id=? AND t.version=? AND t.match_status IN ('unmatched','proposed') AND
        t.amount_minor=? AND t.currency=? AND t.external_id=? AND t.transaction_date>=? AND s.bank_account=?)"#, 8),
            (FINANCE_GUARD_COMMERCE_RETURN_BALANCED, r#"(SELECT SUM(base_debit_minor)=SUM(base_credit_minor) FROM finance_journal_lines WHERE journal_id=?)"#, 1),
            (FINANCE_GUARD_COMMERCE_PAYMENT_SLIP_CHECKSUM, r#"NOT EXISTS(SELECT 1 FROM finance_payments p JOIN (SELECT "id","upload_id","owner_type","owner_id","purpose","object_key","revision","original_name","media_type","bytes","checksum_sha256","created_by","legal_hold","created_at","revoked_at","company_id","detected_media_type","source_state","scanned_at","scanner_definition_at","preview_object_key","preview_media_type","preview_checksum_sha256","preview_bytes","destroyed_at","legacy_sanitized_only" FROM attachments) used ON used.id=p.payment_slip_id JOIN (SELECT "id","upload_id","owner_type","owner_id","purpose","object_key","revision","original_name","media_type","bytes","checksum_sha256","created_by","legal_hold","created_at","revoked_at","company_id","detected_media_type","source_state","scanned_at","scanner_definition_at","preview_object_key","preview_media_type","preview_checksum_sha256","preview_bytes","destroyed_at","legacy_sanitized_only" FROM attachments) proposed ON proposed.id=? WHERE p.company_id=? AND used.checksum_sha256=proposed.checksum_sha256)"#, 2),
        ] {
            let guard = guard_statement(kind).unwrap_or_else(|| panic!("{kind}: unregistered"));
            assert_eq!(guard.kind, kind, "{kind}: discriminator");
            assert_eq!(guard.condition, condition, "{kind}: byte-identical condition");
            assert_eq!(guard.bind_count, binds, "{kind}: bind count");
            assert_eq!(guard.condition.matches('?').count(), binds, "{kind}: binds");
        }
    }
}
