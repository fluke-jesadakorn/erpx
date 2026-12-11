//! Native Commerce fulfillment invoicing and invoice settlement
//! (owner-local successor of TS `invoiceFulfillment` / `settleInvoice`).
//!
//! Commerce-owned state: fulfillment invoice links (owner-write
//! `fulfillment.invoice-link`), invoice outstanding/version guarded
//! settlement application and the command receipts. Finance journal
//! creation, money snapshots, payment-slip bindings, supplier-bill
//! matching, permission and purchased-capability gates stay with the
//! composition backend, which supplies the invoice/payment ids bound
//! here (see the HTTP transport).
use crate::domain::commerce_invoicing::{
    INVOICE_OPERATION, SETTLE_OPERATION, parse_invoice_from_delivery, parse_settlement, settleable,
};
use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection, Row};

type Error = PgTransactionError<BusinessError>;

fn unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "COMMERCE_INVOICING_UNAVAILABLE",
        "The Commerce invoicing service is unavailable.",
    )
    .into()
}
fn changed() -> Error {
    BusinessError::new(
        FailureKind::Conflict,
        "INVOICING_SOURCE_CHANGED",
        "The original invoicing source changed before completion.",
    )
    .into()
}

async fn serializable(c: &mut PgConnection) -> Result<(), Error> {
    if !c.is_in_transaction() {
        return Err(PersistenceError::new("COMMERCE_INVOICING_TRANSACTION_REQUIRED").into());
    }
    let isolation: String = sqlx::query_scalar("SHOW transaction_isolation")
        .fetch_one(&mut *c)
        .await?;
    if isolation != "serializable" {
        return Err(PersistenceError::new("COMMERCE_INVOICING_SERIALIZABLE_REQUIRED").into());
    }
    Ok(())
}

fn hash(value: &str) -> String {
    let mut h = Sha256::new();
    h.update(value.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

async fn receipt(
    c: &mut PgConnection,
    key: &str,
    operation: &str,
    record_id: &str,
    actor_id: &str,
    company_id: &str,
    request_hash: &str,
) -> Result<Option<Value>, Error> {
    let text: Option<String> = sqlx::query_scalar(
        "SELECT to_jsonb(r)::text FROM command_receipts r WHERE command_id=$1 AND operation=$2 \
         AND record_id=$3 AND actor_id=$4 AND authority_json::jsonb->>'companyId'=$5",
    )
    .bind(key)
    .bind(operation)
    .bind(record_id)
    .bind(actor_id)
    .bind(company_id)
    .fetch_optional(&mut *c)
    .await?;
    match text {
        Some(t) => {
            let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
            if v.get("request_hash").and_then(Value::as_str) != Some(request_hash) {
                return Err(changed());
            }
            let result: Value = v
                .get("result_json")
                .and_then(Value::as_str)
                .and_then(|s| serde_json::from_str(s).ok())
                .unwrap_or(Value::Null);
            Ok(Some(result))
        }
        None => Ok(None),
    }
}

async fn write_receipt(
    c: &mut PgConnection,
    key: &str,
    operation: &str,
    actor_id: &str,
    company_id: &str,
    record_id: &str,
    request_hash: &str,
    result: &Value,
    now: i64,
) -> Result<(), Error> {
    let authority = json!({"companyId": company_id});
    let rows = sqlx::query(
        "INSERT INTO command_receipts(command_id,operation,actor_id,request_hash,record_id,result_json,authority_json,created_at) \
         VALUES($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT(command_id) DO NOTHING",
    )
    .bind(key)
    .bind(operation)
    .bind(actor_id)
    .bind(request_hash)
    .bind(record_id)
    .bind(result)
    .bind(&authority)
    .bind(now)
    .execute(&mut *c)
    .await
    .map_err(|_| unavailable())?
    .rows_affected();
    if rows != 1 {
        return Err(changed());
    }
    Ok(())
}

/// Invoice one fulfillment (`POST fulfillments/{id}/invoice`).
/// `invoice_id` is the Finance invoice id (`invoice-{key}`) minted by the
/// composition backend inside the same unit.
pub async fn invoice_fulfillment(
    c: &mut PgConnection,
    company_id: &str,
    actor_id: &str,
    fulfillment_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
) -> Result<Value, Error> {
    let input = parse_invoice_from_delivery(raw).map_err(Error::from)?;
    serializable(c).await?;
    let invoice_id = format!("invoice-{key}");
    let request_hash = hash(&json!({"fulfillmentId":fulfillment_id,"input":raw}).to_string());
    if let Some(prev) = receipt(c, key, INVOICE_OPERATION, fulfillment_id, actor_id, company_id, &request_hash).await? {
        return Ok(prev);
    }
    let mut sources: Vec<(String, i64)> = vec![(fulfillment_id.to_owned(), input.expected_version)];
    for extra in &input.additional_fulfillments {
        if sources.iter().any(|(id, _)| id == &extra.id) {
            return Err(BusinessError::invalid(
                "INVOICE_SOURCES_INVALID",
                "Combine distinct sales completions from one order.",
            )
            .into());
        }
        sources.push((extra.id.clone(), extra.expected_version));
    }
    let mut order_id: Option<String> = None;
    let mut subtotal: i64 = 0;
    let mut tax: i64 = 0;
    for (source_id, expected_version) in &sources {
        let row = sqlx::query(
            "SELECT f.id,f.order_id,f.invoice_id,f.version,f.fulfillment_date,f.completion_kind \
             FROM commerce_fulfillments f JOIN commerce_orders o ON o.id=f.order_id \
             WHERE f.id=$1 AND o.company_id=$2",
        )
        .bind(source_id)
        .bind(company_id)
        .fetch_optional(&mut *c)
        .await?;
        let row = match row {
            Some(r) => r,
            None => {
                return Err(BusinessError::new(
                    FailureKind::NotFound,
                    "DELIVERY_NOT_FOUND",
                    "Delivery or service completion not found.",
                )
                .into())
            }
        };
        let version: i64 = row.try_get("version").unwrap_or(0);
        let already: Option<String> = row.try_get("invoice_id").ok();
        if version != *expected_version || already.is_some() {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "VERSION_CONFLICT",
                "A completion changed or is already invoiced. Refresh the order.",
            )
            .into());
        }
        let this_order: String = row.try_get("order_id").unwrap_or_default();
        if let Some(existing) = &order_id {
            if existing != &this_order {
                return Err(BusinessError::invalid(
                    "INVOICE_SOURCES_INVALID",
                    "All completions must belong to this sales order.",
                )
                .into());
            }
        } else {
            order_id = Some(this_order);
        }
        let fulfillment_date: String = row.try_get("fulfillment_date").unwrap_or_default();
        if input.due_date < input.date || input.date < fulfillment_date {
            return Err(BusinessError::invalid(
                "INVALID_DATES",
                "Invoice and due dates must follow every completion date.",
            )
            .into());
        }
        let amounts = sqlx::query(
            "SELECT COALESCE(SUM(subtotal_minor),0) subtotal,COALESCE(SUM(tax_minor),0) tax \
             FROM commerce_fulfillment_lines WHERE fulfillment_id=$1",
        )
        .bind(source_id)
        .fetch_one(&mut *c)
        .await?;
        let s: i64 = amounts.try_get("subtotal").unwrap_or(0);
        let t: i64 = amounts.try_get("tax").unwrap_or(0);
        if s == 0 && t == 0 {
            return Err(BusinessError::invalid("EMPTY_DELIVERY", "There are no billable lines.").into());
        }
        subtotal += s;
        tax += t;
    }
    for (source_id, expected_version) in &sources {
        let rows = sqlx::query(
            "UPDATE commerce_fulfillments SET invoice_id=$1,version=version+1 WHERE id=$2 AND version=$3 AND invoice_id IS NULL",
        )
        .bind(&invoice_id)
        .bind(source_id)
        .bind(expected_version)
        .execute(&mut *c)
        .await
        .map_err(|_| unavailable())?
        .rows_affected();
        if rows != 1 {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "VERSION_CONFLICT",
                "A completion changed or is already invoiced. Refresh the order.",
            )
            .into());
        }
    }
    let result = json!({
        "id": order_id.unwrap_or_default(),
        "invoiceId": invoice_id,
        "subtotalMinor": subtotal,
        "taxMinor": tax,
        "totalMinor": subtotal + tax,
    });
    write_receipt(c, key, INVOICE_OPERATION, actor_id, company_id, fulfillment_id, &request_hash, &result, now).await?;
    Ok(result)
}

/// Settle an invoice (`POST invoices/{id}/settle`): guarded outstanding
/// application. Journal/payment rows stay with the composition backend,
/// which supplies `payment_id` (`payment-{key}`) inside the same unit.
pub async fn settle_invoice(
    c: &mut PgConnection,
    company_id: &str,
    actor_id: &str,
    invoice_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
    payment_id: &str,
) -> Result<Value, Error> {
    let input = parse_settlement(raw).map_err(Error::from)?;
    serializable(c).await?;
    let request_hash = hash(&raw.to_string());
    if let Some(prev) = receipt(c, key, SETTLE_OPERATION, invoice_id, actor_id, company_id, &request_hash).await? {
        return Ok(prev);
    }
    let invoice = sqlx::query(
        "SELECT id,invoice_date,currency,outstanding_minor,version,status,kind \
         FROM finance_invoices WHERE id=$1 AND company_id=$2",
    )
    .bind(invoice_id)
    .bind(company_id)
    .fetch_optional(&mut *c)
    .await?;
    let invoice = match invoice {
        Some(r) => r,
        None => {
            return Err(BusinessError::new(
                FailureKind::NotFound,
                "INVOICE_NOT_FOUND",
                "Connected workflow invoice not found.",
            )
            .into())
        }
    };
    let invoice_date: String = invoice.try_get("invoice_date").unwrap_or_default();
    if input.date < invoice_date {
        return Err(BusinessError::invalid(
            "INVALID_PAYMENT_DATE",
            "Payment date cannot precede the invoice.",
        )
        .into());
    }
    let outstanding: i64 = invoice.try_get("outstanding_minor").unwrap_or(0);
    if !settleable(input.amount_minor, outstanding) {
        return Err(BusinessError::invalid(
            "PAYMENT_EXCEEDS_BALANCE",
            "Amount must be positive and no greater than the outstanding balance.",
        )
        .into());
    }
    let new_outstanding = outstanding - input.amount_minor;
    let new_status = if new_outstanding == 0 { "paid" } else { "partially_paid" };
    let rows = sqlx::query(
        "UPDATE finance_invoices SET outstanding_minor=$1,status=$2,version=version+1,updated_at=$3 \
         WHERE id=$4 AND company_id=$5 AND version=$6 AND outstanding_minor=$7 AND status IN ('posted','partially_paid')",
    )
    .bind(new_outstanding)
    .bind(new_status)
    .bind(now)
    .bind(invoice_id)
    .bind(company_id)
    .bind(input.expected_version)
    .bind(outstanding)
    .execute(&mut *c)
    .await
    .map_err(|_| unavailable())?
    .rows_affected();
    if rows != 1 {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "VERSION_CONFLICT",
            "The invoice changed. Refresh and try again.",
        )
        .into());
    }
    let result = json!({
        "id": invoice_id,
        "paymentId": payment_id,
        "outstandingMinor": new_outstanding,
    });
    write_receipt(c, key, SETTLE_OPERATION, actor_id, company_id, invoice_id, &request_hash, &result, now).await?;
    Ok(result)
}
