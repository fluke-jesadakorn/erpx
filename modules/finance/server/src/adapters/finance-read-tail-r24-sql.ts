/**
 * G4 / retire.finance.read-tail-r24 byte-identical read families.
 *
 * Every fragment below is rendered byte-for-byte as the pre-dedupe inline SQL.
 * All transaction lock and row-lock statements stay inline in the calling adapters.
 */

export const TAX_SOURCE_APPROVED_INVOICE_SQL = "NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=i.company_id AND t.source_type='invoice' AND t.source_id=i.id AND t.status='approved')";
export const TAX_SOURCE_APPROVED_COMMERCE_RETURN_SQL = "NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='commerce_return' AND t.source_id=r.id AND t.status='approved')";
export const TAX_SOURCE_APPROVED_BILLING_CREDIT_SQL = "NOT EXISTS(SELECT 1 FROM finance_current_tax_entries t WHERE t.company_id=r.company_id AND t.source_type='billing_credit' AND t.source_id=r.id AND t.status='approved')";
