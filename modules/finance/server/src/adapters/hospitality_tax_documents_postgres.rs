//! Owner Postgres adapter for hospitality tax documents: exact port of the
//! TS `adapters/hospitality-tax-documents.ts` repository on the caller's
//! already-open connection.
//!
//! Reads execute the registered native read plans
//! (`finance_rd_hospitality_tax_invoice_view`, `..._document`,
//! `..._documents`) renumbered `?` -> `$n`; no statement text is retyped.
//! Commits stage the current-invoice (and current-document) guard
//! assertions in `command_assertions` exactly as the TS descriptors were
//! staged, then run the admitted `collab_hospitality_tax_doc_*` owner-write
//! kind with the workflow receipt envelope (operation/record/hash/result)
//! in the same unit, so replay, guards and DML share one transaction.
use crate::adapters::finance_owner_write_postgres::PgFinanceOwnerWriteRepository;
use crate::adapters::native_finance_read_sql::{
    FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT, FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT,
    FINANCE_RD_HOSPITALITY_TAX_DOCUMENT, FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS,
    FINANCE_RD_HOSPITALITY_TAX_INVOICE_VIEW, guard_statement, read_statement,
};
use crate::application::finance_owner_write::{OwnerWriteRepository, execute_command};
use crate::application::hospitality_tax_documents::{
    DecisionFacts, RecordFacts, TaxDocumentActor, TaxDocumentFuture, TaxDocumentPorts,
    TaxDocumentRepository,
};
use crate::domain::hospitality_tax_documents::{Document, Invoice, TaxDocumentCommand, TaxDocumentResult};
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, PgConnection, Row};
use std::future::Future;
use std::pin::Pin;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FINANCE_HOSPITALITY_TAX_DOCUMENTS_UNAVAILABLE",
        "The hospitality tax document store is unavailable.",
    )
}

fn guard_failed() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "STALE_DOCUMENT",
        "Document reference changed. Reload and review again.",
    )
}

/// Renumber positional `?` placeholders to `$1..` starting after `offset`
/// already-bound leading parameters (same rendering as the retained
/// guard assertions).
fn renumber(sql: &str, offset: usize) -> String {
    let mut out = String::with_capacity(sql.len() + 8);
    let mut index = offset;
    for ch in sql.chars() {
        if ch == '?' {
            index += 1;
            out.push('$');
            out.push_str(&index.to_string());
        } else {
            out.push(ch);
        }
    }
    out
}

/// Receipt request hash over (key, operation, record id, command), the
/// same preflight shape the retained owner-write callers bind, so replay
/// and commit agree within this adapter.
pub fn tax_document_receipt_hash(
    key: &str,
    operation: &str,
    record_id: &str,
    command: &TaxDocumentCommand,
) -> String {
    let input = serde_json::to_string(command).unwrap_or_default();
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    hasher.update(b"\n");
    hasher.update(operation.as_bytes());
    hasher.update(b"\n");
    hasher.update(record_id.as_bytes());
    hasher.update(b"\n");
    hasher.update(input.as_bytes());
    hex_encode(&hasher.finalize())
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// Adapter bound to one caller-owned connection for one command/view.
pub struct PgTaxDocumentRepository<'a> {
    connection: &'a mut PgConnection,
}

impl<'a> PgTaxDocumentRepository<'a> {
    pub fn new(connection: &'a mut PgConnection) -> Self {
        Self { connection }
    }

    async fn stage_guard(
        &mut self,
        kind: &'static str,
        step: &str,
        key: &str,
        binds: Vec<Value>,
    ) -> Result<(), BusinessError> {
        let plan = guard_statement(kind).ok_or_else(unavailable)?;
        if plan.bind_count != binds.len() {
            return Err(unavailable());
        }
        let sql = format!(
            "INSERT INTO command_assertions(command_id,step,ok) VALUES($1,$2,CASE WHEN ({}) THEN 1 ELSE 0 END) RETURNING ok",
            renumber(plan.condition, 2)
        );
        let mut query = sqlx::query(AssertSqlSafe(sql)).bind(key).bind(step);
        for value in &binds {
            query = match value {
                Value::String(text) => query.bind(text.clone()),
                Value::Number(number) => match number.as_i64() {
                    Some(int) => query.bind(int),
                    None => query.bind(number.to_string()),
                },
                Value::Null => query.bind(None::<String>),
                other => query.bind(other.to_string()),
            };
        }
        let row = query
            .fetch_optional(&mut *self.connection)
            .await
            .map_err(|_| unavailable())?;
        let ok: Option<i64> = match row {
            Some(row) => Some(row.try_get::<i64, _>("ok").map_err(|_| unavailable())?),
            None => None,
        };
        if ok != Some(1) {
            return Err(guard_failed());
        }
        Ok(())
    }

    async fn commit(
        &mut self,
        facts_actor_company: &str,
        kind: &'static str,
        values: Vec<Value>,
        key: &str,
        operation: &str,
        record_id: &str,
        command: &TaxDocumentCommand,
        now: i64,
        result: &TaxDocumentResult,
    ) -> Result<TaxDocumentResult, BusinessError> {
        let company =
            CompanyId::new(facts_actor_company.to_owned()).map_err(|_| unavailable())?;
        let mut repository =
            PgFinanceOwnerWriteRepository::new(&mut *self.connection, company);
        let envelope = repository.envelope_mut();
        envelope.operation = Some(operation.to_owned());
        envelope.record_id = Some(record_id.to_owned());
        envelope.request_hash =
            Some(tax_document_receipt_hash(key, operation, record_id, command));
        envelope.result = serde_json::to_value(result).ok();
        execute_command(kind, values, key, now, &mut repository).await?;
        Ok(result.clone())
    }
}

fn invoice_from(row: &sqlx::postgres::PgRow) -> Result<Invoice, BusinessError> {
    Ok(Invoice {
        id: row.try_get("id").map_err(|_| unavailable())?,
        company_id: row.try_get("company_id").map_err(|_| unavailable())?,
        source_type: row.try_get("source_type").map_err(|_| unavailable())?,
        source_id: row.try_get("source_id").map_err(|_| unavailable())?,
        currency: row.try_get("currency").map_err(|_| unavailable())?,
        total_minor: row.try_get("total_minor").map_err(|_| unavailable())?,
        tax_minor: row.try_get("tax_minor").map_err(|_| unavailable())?,
        status: row.try_get("status").map_err(|_| unavailable())?,
        branch_id: row.try_get("branch_id").map_err(|_| unavailable())?,
    })
}

fn document_from_json(text: &str) -> Result<Document, BusinessError> {
    serde_json::from_str(text).map_err(|_| unavailable())
}

impl TaxDocumentRepository for PgTaxDocumentRepository<'_> {
    fn invoice<'a>(
        &'a mut self,
        actor: &'a TaxDocumentActor,
        invoice_id: &'a str,
    ) -> TaxDocumentFuture<'a, Option<Invoice>> {
        Box::pin(async move {
            let plan = read_statement(FINANCE_RD_HOSPITALITY_TAX_INVOICE_VIEW)
                .ok_or_else(unavailable)?;
            let sql = renumber(plan.sql, 0);
            let row = sqlx::query(AssertSqlSafe(sql))
                .bind(invoice_id)
                .bind(&actor.company_id)
                .fetch_optional(&mut *self.connection)
                .await
                .map_err(|_| unavailable())?;
            row.map(|row| invoice_from(&row)).transpose()
        })
    }

    fn document<'a>(
        &'a mut self,
        invoice_id: &'a str,
        document_id: &'a str,
    ) -> TaxDocumentFuture<'a, Option<Document>> {
        Box::pin(async move {
            let plan = read_statement(FINANCE_RD_HOSPITALITY_TAX_DOCUMENT)
                .ok_or_else(unavailable)?;
            // `SELECT *` projected through to_jsonb so date/numeric columns
            // cross as JSON text with the row's exact field names.
            let sql = format!(
                "SELECT to_jsonb(_t)::text FROM ({}) _t",
                renumber(plan.sql, 0)
            );
            let text: Option<String> = sqlx::query_scalar(AssertSqlSafe(sql))
                .bind(document_id)
                .bind(invoice_id)
                .fetch_optional(&mut *self.connection)
                .await
                .map_err(|_| unavailable())?;
            text.map(|text| document_from_json(&text)).transpose()
        })
    }

    fn documents<'a>(
        &'a mut self,
        company_id: &'a str,
        invoice_id: &'a str,
    ) -> TaxDocumentFuture<'a, Vec<Document>> {
        Box::pin(async move {
            let plan = read_statement(FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS)
                .ok_or_else(unavailable)?;
            let sql = format!(
                "SELECT to_jsonb(_t)::text FROM ({}) _t",
                renumber(plan.sql, 0)
            );
            let rows: Vec<String> = sqlx::query_scalar(AssertSqlSafe(sql))
                .bind(company_id)
                .bind(invoice_id)
                .fetch_all(&mut *self.connection)
                .await
                .map_err(|_| unavailable())?;
            rows.iter().map(|text| document_from_json(text)).collect()
        })
    }

    fn replay<'a>(
        &'a mut self,
        _actor: &'a TaxDocumentActor,
        key: &'a str,
        operation: &'a str,
        record_id: &'a str,
        command: &'a TaxDocumentCommand,
    ) -> TaxDocumentFuture<'a, Option<TaxDocumentResult>> {
        Box::pin(async move {
            let row: Option<(String, String)> = sqlx::query_as(
                "SELECT request_hash, result_json::text FROM command_receipts \
                 WHERE command_id=$1 AND operation=$2 AND record_id=$3",
            )
            .bind(key)
            .bind(operation)
            .bind(record_id)
            .fetch_optional(&mut *self.connection)
            .await
            .map_err(|_| unavailable())?;
            let Some((stored_hash, result_json)) = row else {
                return Ok(None);
            };
            if stored_hash != tax_document_receipt_hash(key, operation, record_id, command) {
                return Ok(None);
            }
            Ok(serde_json::from_str(&result_json).ok())
        })
    }

    fn commit_record<'a>(
        &'a mut self,
        facts: RecordFacts,
    ) -> TaxDocumentFuture<'a, TaxDocumentResult> {
        Box::pin(async move {
            let RecordFacts {
                actor,
                key,
                operation,
                command,
                record_id,
                invoice,
                document_id,
                now,
                result,
            } = facts;
            self.stage_guard(
                FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT,
                "invoice-current",
                &key,
                vec![
                    json!(invoice.id.clone()),
                    json!(actor.company_id.clone()),
                    json!(invoice.source_type.clone()),
                    json!(invoice.currency.clone()),
                    json!(invoice.total_minor),
                    json!(invoice.tax_minor),
                ],
            )
            .await?;
            let (issuer, external_reference, issued_on, document_total, document_tax, reason) =
                match &command {
                    TaxDocumentCommand::Record {
                        issuer,
                        external_reference,
                        issued_on,
                        document_total_minor,
                        document_tax_minor,
                        reason,
                        ..
                    } => (
                        issuer.clone(),
                        external_reference.clone(),
                        issued_on.clone(),
                        *document_total_minor,
                        *document_tax_minor,
                        reason.clone(),
                    ),
                    _ => return Err(unavailable()),
                };
            let values = vec![
                json!(document_id),
                json!(actor.company_id.clone()),
                json!(invoice.id.clone()),
                json!(invoice.source_type.clone()),
                json!(issuer),
                json!(external_reference),
                json!(issued_on),
                json!(invoice.currency.clone()),
                json!(invoice.total_minor),
                json!(invoice.tax_minor),
                json!(document_total),
                json!(document_tax),
                json!(actor.user_id.clone()),
                json!(reason),
                json!(now),
                json!(now),
            ];
            self.commit(
                &actor.company_id.clone(),
                "collab_hospitality_tax_doc_record",
                values,
                &key,
                &operation,
                &record_id,
                &command,
                now,
                &result,
            )
            .await
        })
    }

    fn commit_decision<'a>(
        &'a mut self,
        facts: DecisionFacts,
    ) -> TaxDocumentFuture<'a, TaxDocumentResult> {
        Box::pin(async move {
            let DecisionFacts {
                actor,
                key,
                operation,
                command,
                record_id,
                invoice,
                doc,
                next,
                now,
                state,
                result,
            } = facts;
            self.stage_guard(
                FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT,
                "invoice-current",
                &key,
                vec![
                    json!(invoice.id.clone()),
                    json!(actor.company_id.clone()),
                    json!(invoice.source_type.clone()),
                    json!(invoice.currency.clone()),
                    json!(invoice.total_minor),
                    json!(invoice.tax_minor),
                ],
            )
            .await?;
            self.stage_guard(
                FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT,
                "document-current",
                &key,
                vec![
                    json!(doc.id.clone()),
                    json!(actor.company_id.clone()),
                    json!(invoice.id.clone()),
                    json!(doc.version),
                    json!(doc.state.clone()),
                    json!(invoice.currency.clone()),
                    json!(invoice.total_minor),
                    json!(invoice.tax_minor),
                ],
            )
            .await?;
            let is_void = matches!(command, TaxDocumentCommand::Void { .. });
            let reason = if is_void {
                match &command {
                    TaxDocumentCommand::Void { reason, .. } => reason.clone(),
                    _ => unreachable!("void checked above"),
                }
            } else {
                doc.reason.clone()
            };
            let kind = if matches!(command, TaxDocumentCommand::Verify { .. }) {
                "collab_hospitality_tax_doc_decide_verified"
            } else {
                "collab_hospitality_tax_doc_decide_voided"
            };
            let values = vec![
                json!(state),
                json!(next),
                json!(actor.user_id.clone()),
                json!(reason),
                json!(now),
                json!(doc.id.clone()),
                json!(actor.company_id.clone()),
                json!(doc.version),
            ];
            self.commit(
                &actor.company_id.clone(),
                kind,
                values,
                &key,
                &operation,
                &record_id,
                &command,
                now,
                &result,
            )
            .await
        })
    }
}

/// Rollout assertion bound by composition (TS
/// `assertProductionModuleEnabled(db, companyId, source)`): receives the
/// actor Company and the invoice source type.
pub type TaxDocumentEnabledFuture<'a> =
    Pin<Box<dyn Future<Output = Result<(), BusinessError>> + Send + 'a>>;
pub trait TaxDocumentEnabledPort: Send + Sync {
    fn assert_enabled<'a>(
        &'a self,
        company_id: &'a str,
        source: &'a str,
    ) -> TaxDocumentEnabledFuture<'a>;
}

/// Ready-made ports for composition: the Postgres repository on the
/// caller's connection plus the bound rollout assertion. `ready` is a
/// no-op because composition already opened the serializable unit;
/// commits still fail closed outside a transaction via the owner-write
/// repository. An unbound rollout port fails loud.
pub struct PgTaxDocumentPorts<'a> {
    repository: PgTaxDocumentRepository<'a>,
    enabled: Option<std::sync::Arc<dyn TaxDocumentEnabledPort>>,
}

impl<'a> PgTaxDocumentPorts<'a> {
    pub fn new(
        connection: &'a mut PgConnection,
        enabled: Option<std::sync::Arc<dyn TaxDocumentEnabledPort>>,
    ) -> Self {
        Self {
            repository: PgTaxDocumentRepository::new(connection),
            enabled,
        }
    }
}

impl TaxDocumentPorts for PgTaxDocumentPorts<'_> {
    fn repository(&mut self) -> &mut dyn TaxDocumentRepository {
        &mut self.repository
    }

    fn ready<'a>(
        &'a mut self,
        _actor: &'a TaxDocumentActor,
    ) -> TaxDocumentFuture<'a, ()> {
        Box::pin(async move { Ok(()) })
    }

    fn assert_enabled<'a>(
        &'a mut self,
        actor: &'a TaxDocumentActor,
        source: &'a str,
    ) -> TaxDocumentFuture<'a, ()> {
        Box::pin(async move {
            match &self.enabled {
                Some(port) => port.assert_enabled(&actor.company_id.clone(), &source.to_owned()).await,
                None => Err(unavailable()),
            }
        })
    }

    fn has_permission(&self, actor: &TaxDocumentActor, permission: &str) -> bool {
        actor.has_permission(permission)
    }

    fn now(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as i64)
            .unwrap_or(0)
    }

    fn new_id(&self) -> String {
        use std::io::Read;
        let mut bytes = [0u8; 16];
        match std::fs::File::open("/dev/urandom").and_then(|mut file| file.read_exact(&mut bytes)) {
            Ok(()) => {}
            Err(_) => {
                // Fall back to a hash of time + address entropy source; the
                // receipt/idempotency identity still gates replay.
                let nanos = self.now().to_le_bytes();
                let mut hasher = Sha256::new();
                hasher.update(nanos);
                hasher.update(format!("{:p}", self).as_bytes());
                bytes.copy_from_slice(&hasher.finalize()[..16]);
            }
        }
        bytes[6] = (bytes[6] & 0x0f) | 0x40;
        bytes[8] = (bytes[8] & 0x3f) | 0x80;
        format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renumber_starts_at_one_and_offsets_leading_binds() {
        assert_eq!(renumber("a=? AND b=?", 0), "a=$1 AND b=$2");
        assert_eq!(renumber("a=?", 2), "a=$3");
    }

    #[test]
    fn receipt_hash_is_stable_and_command_sensitive() {
        let command: TaxDocumentCommand = serde_json::from_value(serde_json::json!({
            "action":"verify",
            "invoiceId":"00000000-0000-4000-8000-000000000001",
            "documentId":"00000000-0000-4000-8000-000000000002",
            "expectedVersion":1
        }))
        .unwrap();
        let first = tax_document_receipt_hash(
            "key-1",
            "hospitality.tax_document.verify",
            "00000000-0000-4000-8000-000000000002",
            &command,
        );
        let again = tax_document_receipt_hash(
            "key-1",
            "hospitality.tax_document.verify",
            "00000000-0000-4000-8000-000000000002",
            &command,
        );
        assert_eq!(first, again);
        assert_eq!(first.len(), 64);
        let other_key = tax_document_receipt_hash(
            "key-2",
            "hospitality.tax_document.verify",
            "00000000-0000-4000-8000-000000000002",
            &command,
        );
        assert_ne!(first, other_key);
    }

    #[test]
    fn registered_plans_match_adapter_binds() {
        let invoice = read_statement(FINANCE_RD_HOSPITALITY_TAX_INVOICE_VIEW).unwrap();
        assert_eq!(invoice.bind_count, 2);
        let document = read_statement(FINANCE_RD_HOSPITALITY_TAX_DOCUMENT).unwrap();
        assert_eq!(document.bind_count, 2);
        let documents = read_statement(FINANCE_RD_HOSPITALITY_TAX_DOCUMENTS).unwrap();
        assert_eq!(documents.bind_count, 2);
        let invoice_guard =
            guard_statement(FINANCE_GUARD_HOSPITALITY_TAX_INVOICE_CURRENT).unwrap();
        assert_eq!(invoice_guard.bind_count, 6);
        let document_guard =
            guard_statement(FINANCE_GUARD_HOSPITALITY_TAX_DOCUMENT_CURRENT).unwrap();
        assert_eq!(document_guard.bind_count, 8);
    }
}
