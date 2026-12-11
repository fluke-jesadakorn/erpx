//! Native Commerce returns (owner-local successor of TS
//! `requestCommerceReturn` / `decideCommerceReturn` /
//! `completeCommerceReturn` in `application/commerce.ts`).
//!
//! Commerce-owned state only: `commerce_returns` + `commerce_return_lines`
//! writes (same shapes as owner-write `return.create` / `return.line` /
//! `return.reject` / `return.approve` / `return.post`), the fulfillment
//! version bump, remaining-quantity guards and the command receipts.
//! Finance credit/stock journals, lot/serial stock moves, quality holds,
//! refund obligations, attachment bindings, permission and
//! purchased-capability gates stay with the composition backend, which
//! supplies the journal ids bound on approve (see the HTTP transport).
use crate::domain::commerce_returns::{
    APPROVE_OPERATION, COMPLETE_OPERATION, REJECT_OPERATION, REQUEST_OPERATION, ReturnCompleteInput,
    ReturnDecisionInput, ReturnRequestInput, conflict, parse_return_complete, parse_return_decision,
    parse_return_request, quantity_milli, return_completion_values, scaled_amount,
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
        "COMMERCE_RETURN_UNAVAILABLE",
        "The Commerce return service is unavailable.",
    )
    .into()
}
fn changed() -> Error {
    conflict(
        "RETURN_SOURCE_CHANGED",
        "The original return source changed before completion.",
    )
    .into()
}

async fn serializable(c: &mut PgConnection) -> Result<(), Error> {
    if !c.is_in_transaction() {
        return Err(PersistenceError::new("COMMERCE_RETURN_TRANSACTION_REQUIRED").into());
    }
    let isolation: String = sqlx::query_scalar("SHOW transaction_isolation")
        .fetch_one(&mut *c)
        .await?;
    if isolation != "serializable" {
        return Err(PersistenceError::new("COMMERCE_RETURN_SERIALIZABLE_REQUIRED").into());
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

/// Request a return against an invoiced fulfillment
/// (`POST fulfillments/{id}/returns`). Lot allocation validation and
/// Quality evidence stay with the composition backend.
pub async fn request_return(
    c: &mut PgConnection,
    company_id: &str,
    actor_id: &str,
    fulfillment_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
) -> Result<Value, Error> {
    let input: ReturnRequestInput = parse_return_request(raw).map_err(Error::from)?;
    serializable(c).await?;
    let return_id = format!("return-{key}");
    let request_hash = hash(&json!({"fulfillmentId":fulfillment_id,"input":raw}).to_string());
    if let Some(prev) = receipt(c, key, REQUEST_OPERATION, &return_id, actor_id, company_id, &request_hash).await? {
        return Ok(prev);
    }
    let fulfillment = sqlx::query(
        "SELECT f.id,f.order_id,f.invoice_id,f.kind,f.fulfillment_date,f.warehouse_id,f.branch_id, \
         f.version, i.status invoice_status, i.party_id \
         FROM commerce_fulfillments f \
         JOIN commerce_orders o ON o.id=f.order_id \
         LEFT JOIN finance_invoices i ON i.id=f.invoice_id \
         WHERE f.id=$1 AND o.company_id=$2",
    )
    .bind(fulfillment_id)
    .bind(company_id)
    .fetch_optional(&mut *c)
    .await?;
    let f = match fulfillment {
        Some(row) => row,
        None => {
            return Err(BusinessError::new(
                FailureKind::NotFound,
                "INVOICED_FULFILLMENT_NOT_FOUND",
                "An invoiced receipt or delivery was not found.",
            )
            .into())
        }
    };
    let invoice_status: String = f.try_get("invoice_status").unwrap_or_default();
    if !["posted", "partially_paid", "paid"].contains(&invoice_status.as_str()) {
        return Err(conflict(
            "POSTED_INVOICE_REQUIRED",
            "Post the related invoice before requesting a return.",
        )
        .into());
    }
    let fulfillment_date: String = f.try_get("fulfillment_date").unwrap_or_default();
    if input.date < fulfillment_date {
        return Err(BusinessError::invalid(
            "INVALID_RETURN_DATE",
            "Return date cannot precede the original stock movement.",
        )
        .into());
    }
    let version: i64 = f.try_get("version").unwrap_or(0);
    if version != input.expected_version {
        return Err(conflict("VERSION_CONFLICT", "The fulfillment changed. Refresh the order.").into());
    }
    let kind: String = f.try_get("kind").unwrap_or_default();
    let return_kind = if kind == "purchase" { "supplier_return" } else { "customer_return" };
    let err = crate::domain::commerce_returns::request_invalid();
    let mut subtotal: i64 = 0;
    let mut tax: i64 = 0;
    let mut prepared: Vec<(String, String, i64, i64, i64, i64, i64)> = Vec::new();
    for (index, line) in input.lines.iter().enumerate() {
        let row = sqlx::query(
            "SELECT fl.id,fl.product_id,fl.quantity_milli,fl.value_minor,fl.subtotal_minor,fl.tax_minor, \
             COALESCE(prior.q,0) prior_q,COALESCE(prior.v,0) prior_v, \
             COALESCE(prior.s,0) prior_s,COALESCE(prior.t,0) prior_t \
             FROM commerce_fulfillment_lines fl \
             LEFT JOIN (SELECT rl.fulfillment_line_id id,SUM(rl.quantity_milli) q,SUM(rl.value_minor) v, \
               SUM(rl.subtotal_minor) s,SUM(rl.tax_minor) t FROM commerce_return_lines rl \
               JOIN commerce_returns r ON r.id=rl.return_id WHERE r.status<>'rejected' \
               GROUP BY rl.fulfillment_line_id) prior ON prior.id=fl.id \
             WHERE fl.id=$1 AND fl.fulfillment_id=$2",
        )
        .bind(&line.line_id)
        .bind(fulfillment_id)
        .fetch_optional(&mut *c)
        .await?;
        let row = match row {
            Some(r) => r,
            None => {
                return Err(BusinessError::invalid(
                    "RETURN_LINE_INVALID",
                    "Fulfillment line not found.",
                )
                .into())
            }
        };
        let qty = quantity_milli(&line.quantity, &err).map_err(Error::from)?;
        let qty_total: i64 = row.try_get("quantity_milli").unwrap_or(0);
        let remaining = qty_total - row.try_get::<i64, _>("prior_q").unwrap_or(0);
        if qty > remaining {
            return Err(BusinessError::invalid(
                "OVER_RETURN",
                "Return quantity exceeds the unreturned fulfillment quantity.",
            )
            .into());
        }
        let exact = qty == remaining;
        let value = if exact {
            row.try_get::<i64, _>("value_minor").unwrap_or(0)
                - row.try_get::<i64, _>("prior_v").unwrap_or(0)
        } else {
            scaled_amount(row.try_get("value_minor").unwrap_or(0), qty, qty_total).ok_or_else(unavailable)?
        };
        let line_subtotal = if exact {
            row.try_get::<i64, _>("subtotal_minor").unwrap_or(0)
                - row.try_get::<i64, _>("prior_s").unwrap_or(0)
        } else {
            scaled_amount(row.try_get("subtotal_minor").unwrap_or(0), qty, qty_total).ok_or_else(unavailable)?
        };
        let line_tax = if exact {
            row.try_get::<i64, _>("tax_minor").unwrap_or(0)
                - row.try_get::<i64, _>("prior_t").unwrap_or(0)
        } else {
            scaled_amount(row.try_get("tax_minor").unwrap_or(0), qty, qty_total).ok_or_else(unavailable)?
        };
        subtotal += line_subtotal;
        tax += line_tax;
        prepared.push((
            format!("{return_id}-{index}"),
            row.try_get::<String, _>("product_id").unwrap_or_default(),
            qty,
            value,
            line_subtotal,
            line_tax,
            index as i64,
        ));
    }
    let total = subtotal + tax;
    let number = format!(
        "{}-{}",
        if return_kind == "supplier_return" { "SR" } else { "CR" },
        hash(key)[..24].to_uppercase()
    );
    let order_id: String = f.try_get("order_id").unwrap_or_default();
    let invoice_id: Option<String> = f.try_get("invoice_id").ok();
    let branch_id: Option<String> = f.try_get("branch_id").ok();
    let inserted = sqlx::query(
        "INSERT INTO commerce_returns(id,company_id,branch_id,order_id,fulfillment_id,invoice_id,kind,number,return_date,reason,subtotal_minor,tax_minor,total_minor,requested_by,created_at,updated_at) \
         VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14,$15,$16) ON CONFLICT(id) DO NOTHING",
    )
    .bind(&return_id)
    .bind(company_id)
    .bind(&branch_id)
    .bind(&order_id)
    .bind(fulfillment_id)
    .bind(&invoice_id)
    .bind(return_kind)
    .bind(&number)
    .bind(&input.date)
    .bind(&input.reason)
    .bind(subtotal)
    .bind(tax)
    .bind(total)
    .bind(actor_id)
    .bind(now)
    .bind(now)
    .execute(&mut *c)
    .await
    .map_err(|_| unavailable())?
    .rows_affected();
    if inserted != 1 {
        return Err(changed());
    }
    for (index, line) in input.lines.iter().enumerate() {
        let p = &prepared[index];
        sqlx::query(
            "INSERT INTO commerce_return_lines(id,return_id,fulfillment_line_id,product_id,quantity_milli,value_minor,subtotal_minor,tax_minor,ordinal,condition_code,condition_note,quality_due_date,expected_subtotal_minor) \
             VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)",
        )
        .bind(&p.0)
        .bind(&return_id)
        .bind(&line.line_id)
        .bind(&p.1)
        .bind(p.2)
        .bind(p.3)
        .bind(p.4)
        .bind(p.5)
        .bind(p.6)
        .bind(&line.condition)
        .bind(if line.condition_note.is_empty() { None } else { Some(&line.condition_note) })
        .bind(if line.quality_due_date.is_empty() { None } else { Some(&line.quality_due_date) })
        .bind(p.4)
        .execute(&mut *c)
        .await
        .map_err(|_| unavailable())?;
    }
    let bumped = sqlx::query("UPDATE commerce_fulfillments SET version=version+1 WHERE id=$1 AND version=$2")
        .bind(fulfillment_id)
        .bind(input.expected_version)
        .execute(&mut *c)
        .await
        .map_err(|_| unavailable())?
        .rows_affected();
    if bumped != 1 {
        return Err(conflict("VERSION_CONFLICT", "The fulfillment changed. Refresh the order.").into());
    }
    let result = json!({"id": return_id, "orderId": order_id, "status": "requested", "version": 1});
    write_receipt(c, key, REQUEST_OPERATION, actor_id, company_id, &return_id, &request_hash, &result, now).await?;
    Ok(result)
}

async fn return_row(c: &mut PgConnection, company_id: &str, return_id: &str) -> Result<Option<sqlx::postgres::PgRow>, Error> {
    Ok(sqlx::query(
        "SELECT r.id,r.order_id,r.invoice_id,r.kind,r.status,r.version,r.requested_by,r.total_minor,r.subtotal_minor,r.tax_minor,r.return_date \
         FROM commerce_returns r WHERE r.id=$1 AND r.company_id=$2",
    )
    .bind(return_id)
    .bind(company_id)
    .fetch_optional(&mut *c)
    .await?)
}

/// Decide a return (`POST returns/{id}/approve|reject`).
/// Approve binds backend-supplied journal ids; stock/journal effects stay
/// with the composition backend inside the same unit.
pub async fn decide_return(
    c: &mut PgConnection,
    company_id: &str,
    actor_id: &str,
    return_id: &str,
    approve: bool,
    raw: &Value,
    key: &str,
    now: i64,
    stock_journal_id: Option<&str>,
    credit_journal_id: Option<&str>,
) -> Result<Value, Error> {
    let input: ReturnDecisionInput = parse_return_decision(raw).map_err(Error::from)?;
    serializable(c).await?;
    let operation = if approve { APPROVE_OPERATION } else { REJECT_OPERATION };
    let request_hash = hash(&raw.to_string());
    let result_version = input.expected_version + 1;
    let result = if approve {
        json!({"id": return_id, "status": "approved", "version": result_version,
               "stockJournalId": stock_journal_id, "creditJournalId": credit_journal_id})
    } else {
        json!({"id": return_id, "status": "rejected", "version": result_version})
    };
    if let Some(prev) = receipt(c, key, operation, return_id, actor_id, company_id, &request_hash).await? {
        return Ok(prev);
    }
    let row = match return_row(c, company_id, return_id).await? {
        Some(r) => r,
        None => {
            return Err(BusinessError::new(
                FailureKind::NotFound,
                "RETURN_NOT_FOUND",
                "Return request not found.",
            )
            .into())
        }
    };
    let order_id: String = row.try_get("order_id").unwrap_or_default();
    let result = {
        let mut v = result;
        v.as_object_mut().unwrap().insert("orderId".into(), json!(order_id));
        v
    };
    let rows = if approve {
        sqlx::query(
            "UPDATE commerce_returns SET status='approved',approved_by=$1,stock_journal_id=$2,credit_journal_id=$3,version=version+1,updated_at=$4 \
             WHERE id=$5 AND company_id=$6 AND version=$7 AND status='requested'",
        )
        .bind(actor_id)
        .bind(stock_journal_id)
        .bind(credit_journal_id)
        .bind(now)
        .bind(return_id)
        .bind(company_id)
        .bind(input.expected_version)
        .execute(&mut *c)
        .await
        .map_err(|_| unavailable())?
        .rows_affected()
    } else {
        sqlx::query(
            "UPDATE commerce_returns SET status='rejected',approved_by=$1,reason=reason||'\nRejected: '||$2,version=version+1,updated_at=$3 \
             WHERE id=$4 AND company_id=$5 AND version=$6 AND status='requested'",
        )
        .bind(actor_id)
        .bind(&input.reason)
        .bind(now)
        .bind(return_id)
        .bind(company_id)
        .bind(input.expected_version)
        .execute(&mut *c)
        .await
        .map_err(|_| unavailable())?
        .rows_affected()
    };
    if rows != 1 {
        return Err(conflict("VERSION_CONFLICT", "The return changed. Refresh and try again.").into());
    }
    write_receipt(c, key, operation, actor_id, company_id, return_id, &request_hash, &result, now).await?;
    Ok(result)
}

/// Complete a return (`POST returns/{id}/complete`): applies the pure
/// credit/refund split, posts the Commerce return state and receipt.
/// Invoice credit application and refund obligations stay with the
/// composition backend in the same unit.
pub async fn complete_return(
    c: &mut PgConnection,
    company_id: &str,
    actor_id: &str,
    return_id: &str,
    raw: &Value,
    key: &str,
    now: i64,
    carried_base_credit_minor: i64,
    invoice_outstanding_minor: i64,
    invoice_base_outstanding_minor: i64,
) -> Result<Value, Error> {
    let input: ReturnCompleteInput = parse_return_complete(raw).map_err(Error::from)?;
    serializable(c).await?;
    let request_hash = hash(&raw.to_string());
    if let Some(prev) = receipt(c, key, COMPLETE_OPERATION, return_id, actor_id, company_id, &request_hash).await? {
        return Ok(prev);
    }
    let row = match return_row(c, company_id, return_id).await? {
        Some(r) => r,
        None => {
            return Err(BusinessError::new(
                FailureKind::NotFound,
                "RETURN_NOT_FOUND",
                "Return request not found.",
            )
            .into())
        }
    };
    let total: i64 = row.try_get("total_minor").unwrap_or(0);
    let order_id: String = row.try_get("order_id").unwrap_or_default();
    let (credited, refund, base_credited, base_refund, _fx) = return_completion_values(
        total,
        carried_base_credit_minor,
        invoice_outstanding_minor,
        invoice_base_outstanding_minor,
    );
    let refund_id = if refund != 0 {
        Some(format!("refund-{return_id}"))
    } else {
        None
    };
    let rows = sqlx::query(
        "UPDATE commerce_returns SET status='posted',credited_minor=$1,refund_minor=$2,base_credit_minor=$3,base_credited_minor=$4,base_refund_minor=$5,version=version+1,updated_at=$6 \
         WHERE id=$7 AND company_id=$8 AND version=$9 AND status='approved'",
    )
    .bind(credited)
    .bind(refund)
    .bind(carried_base_credit_minor)
    .bind(base_credited)
    .bind(base_refund)
    .bind(now)
    .bind(return_id)
    .bind(company_id)
    .bind(input.expected_version)
    .execute(&mut *c)
    .await
    .map_err(|_| unavailable())?
    .rows_affected();
    if rows != 1 {
        return Err(conflict("VERSION_CONFLICT", "The return changed. Refresh and try again.").into());
    }
    let result = json!({
        "id": return_id, "orderId": order_id, "status": "posted",
        "version": input.expected_version + 1,
        "creditedMinor": credited, "refundMinor": refund, "refundId": refund_id
    });
    write_receipt(c, key, COMPLETE_OPERATION, actor_id, company_id, return_id, &request_hash, &result, now).await?;
    Ok(result)
}
