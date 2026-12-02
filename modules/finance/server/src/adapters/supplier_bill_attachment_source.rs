//! Finance facts retained during a private Supplier Bill attachment read.
use super::supplier_bill::lock_supplier_bill_read_sources;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, CompanyId};
use sqlx::PgConnection;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SupplierBillAttachmentSource {
    pub image: String,
    pub party_id: String,
    pub journal_id: Option<String>,
}

/// Read the exact scoped payable invoice image on the caller's serializable
/// connection. The caller must acquire all relevant source leases before the
/// first snapshot and apply the selected actor's authority separately.
pub async fn read_supplier_bill_attachment_source(
    connection: &mut PgConnection,
    company: &CompanyId,
    invoice_id: &str,
) -> Result<Option<SupplierBillAttachmentSource>, PgTransactionError<BusinessError>> {
    lock_supplier_bill_read_sources(connection).await?;
    let row: Option<(String, String, Option<String>)> = sqlx::query_as(
        "SELECT to_jsonb(i)::text, i.party_id, i.journal_id \
         FROM public.finance_invoices i WHERE i.id=$1 AND i.company_id=$2 AND i.kind='payable'",
    )
    .bind(invoice_id)
    .bind(company.as_str())
    .fetch_optional(connection)
    .await?;
    Ok(row.map(
        |(image, party_id, journal_id)| SupplierBillAttachmentSource {
            image,
            party_id,
            journal_id,
        },
    ))
}
