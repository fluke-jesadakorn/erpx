//! Native PMS counter-Stripe refund approval service.
//!
//! Ports retained TS `approvePmsStripeRefund` (`application/pms-stripe.ts:491`,
//! adapter `adapters/pms-stripe.ts:265`). The repository owns only PMS rows
//! under the caller's transaction (the `found` property read, the locked
//! counter payment, the guest account/entry writes, the remaining-receipt
//! read and the `pms_w062` approved mark). Property purchase authority is a
//! caller guard; Finance effects are returned declaratively for composition
//! to post, exactly as the booking-refund outcome does.
//!
//! Approval makes no provider or mail call in TS, so none is made here. The
//! provider/mail ports below exist only as the settle path's boundary and
//! their `Unavailable*` implementations fail closed with
//! `PMS_REFUND_UNAVAILABLE` until composition binds the real Stripe provider.
//! The effects poster port is likewise fail-closed (`Unavailable*`) as the
//! default; composition binds the real Finance poster on its transaction
//! (see `PmsStripeRefundEffectsPoster`).
use crate::application::refund::PmsRefundProperty;
use crate::application::room_board::PmsBoardFuture;
use crate::domain::refund::{PmsRefundEffects, conflict, reserve_refund};
use serde_json::Value;
use std::collections::BTreeMap;
use crate::domain::room_board::{PmsBoardActor, PmsRecord, record_not_found};
use crate::domain::stripe_refund::{
    StripeRefundApproveFacts, StripeRefundApproveResult, StripeRefundPaymentRow,
    apply_counter_refund_liability, exceeds_balance, payment_not_found, pocket, provider_unavailable,
    require_accounting, require_approval_permission, require_independent, require_receipt_entry,
    require_scope, validate,
};
use erpx_platform_shared_server::public::BusinessError;
use sqlx::PgConnection;

/// Counter-refund provider port for the future settle path. Approval never
/// calls it; composition binds the verified Stripe transport later.
pub trait PmsStripeRefundProvider: Send + Sync {
    fn create_refund<'a>(
        &'a self,
        row: &'a StripeRefundPaymentRow,
    ) -> PmsBoardFuture<'a, String, BusinessError>;
    fn provider_refund<'a>(
        &'a self,
        row: &'a StripeRefundPaymentRow,
        refund_id: &'a str,
    ) -> PmsBoardFuture<'a, String, BusinessError>;
}

/// Fail-closed default provider: no credential, no result is ever minted.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableStripeRefundProvider;

impl PmsStripeRefundProvider for UnavailableStripeRefundProvider {
    fn create_refund<'a>(
        &'a self,
        _row: &'a StripeRefundPaymentRow,
    ) -> PmsBoardFuture<'a, String, BusinessError> {
        Box::pin(async { Err(provider_unavailable()) })
    }

    fn provider_refund<'a>(
        &'a self,
        _row: &'a StripeRefundPaymentRow,
        _refund_id: &'a str,
    ) -> PmsBoardFuture<'a, String, BusinessError> {
        Box::pin(async { Err(provider_unavailable()) })
    }
}

/// Refund mail queue port for the future settle path; approval queues none.
pub trait PmsStripeRefundMail: Send + Sync {
    fn queue_refund<'a>(
        &'a self,
        row: &'a StripeRefundPaymentRow,
        now: i64,
    ) -> PmsBoardFuture<'a, (), BusinessError>;
}

/// Fail-closed default mail port until composition binds the mail queue.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableStripeRefundMail;

impl PmsStripeRefundMail for UnavailableStripeRefundMail {
    fn queue_refund<'a>(
        &'a self,
        _row: &'a StripeRefundPaymentRow,
        _now: i64,
    ) -> PmsBoardFuture<'a, (), BusinessError> {
        Box::pin(async { Err(provider_unavailable()) })
    }
}

/// Guest-account snapshot projection the effects tail (`syncAllocations`,
/// `application/pms.ts:1468-1470,1518-1574`) reads: only `invoiceId`, `due`
/// and the advance refund holds (`GuestAccount`, `domain/pms-model.ts:254`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PmsRefundAllocationGuest {
    pub id: String,
    pub invoice_id: Option<String>,
    pub due: i64,
    pub advance_holds: Vec<(String, i64)>,
}

/// Entry snapshot projection the tail reads (`Entry`,
/// `domain/pms-model.ts:274`): kinds/method/totals for the filter and the
/// bill sums, funding parts for the refund/applied maps.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PmsRefundAllocationEntry {
    pub id: String,
    pub guest_account_id: String,
    pub kind: String,
    pub method: String,
    pub total: i64,
    pub description: String,
    pub reference: String,
    pub funding: Vec<(String, i64)>,
    pub refund_pocket: Option<String>,
    pub original_id: Option<String>,
}

/// Property snapshot facts for the tail: every guest account and entry of
/// the property plus each refund record's pocket (the TS fallback
/// `record(s, "refund", entry.originalId).data.pocket` at `pms.ts:1534`).
/// TS loads them with the full booking snapshot (`pms_rd_booking_records`);
/// a missing refund pocket projects as `None`, never a fabricated pocket.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PmsRefundAllocationFacts {
    pub guests: Vec<PmsRefundAllocationGuest>,
    pub entries: Vec<PmsRefundAllocationEntry>,
    pub refund_pockets: Vec<(String, String)>,
}

fn allocation_text(data: &Value, key: &str) -> String {
    data.get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

fn allocation_guest(record: &PmsRecord) -> PmsRefundAllocationGuest {
    let data = &record.data;
    let invoice_id = data
        .get("invoiceId")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned);
    let advance_holds = data
        .get("refundHolds")
        .and_then(Value::as_array)
        .map(|holds| {
            holds
                .iter()
                .filter(|hold| hold.get("pocket").and_then(Value::as_str) == Some("advance"))
                .filter_map(|hold| {
                    Some((
                        hold.get("entryId")?.as_str()?.to_owned(),
                        hold.get("amount")?.as_i64()?,
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    PmsRefundAllocationGuest {
        id: record.id.clone(),
        invoice_id,
        due: data.get("due").and_then(Value::as_i64).unwrap_or(0),
        advance_holds,
    }
}

fn allocation_entry(record: &PmsRecord) -> PmsRefundAllocationEntry {
    let data = &record.data;
    let funding = data
        .get("funding")
        .and_then(Value::as_array)
        .map(|parts| {
            parts
                .iter()
                .filter_map(|part| {
                    Some((
                        part.get("entryId")?.as_str()?.to_owned(),
                        part.get("amount")?.as_i64()?,
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    PmsRefundAllocationEntry {
        id: record.id.clone(),
        guest_account_id: allocation_text(data, "guestAccountId"),
        kind: allocation_text(data, "kind"),
        method: allocation_text(data, "method"),
        total: data.get("total").and_then(Value::as_i64).unwrap_or(0),
        description: allocation_text(data, "description"),
        reference: allocation_text(data, "reference"),
        funding,
        refund_pocket: data
            .get("refundPocket")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
        original_id: data
            .get("originalId")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_owned),
    }
}

impl PmsRefundAllocationFacts {
    /// Project loaded property records (guest accounts, entries, refunds)
    /// into tail facts; the PostgreSQL adapter is the fact source.
    pub fn from_records(records: &[PmsRecord]) -> Self {
        let mut facts = Self::default();
        for record in records {
            match record.kind.as_str() {
                "guest_account" => facts.guests.push(allocation_guest(record)),
                "entry" => facts.entries.push(allocation_entry(record)),
                "refund" => {
                    if let Some(pocket) = record
                        .data
                        .get("pocket")
                        .and_then(Value::as_str)
                        .filter(|value| !value.is_empty())
                    {
                        facts
                            .refund_pockets
                            .push((record.id.clone(), pocket.to_owned()));
                    }
                }
                _ => {}
            }
        }
        facts
    }
}

/// One issued receipt document the tail allocates from: the document's
/// Finance payment id plus its snapshot entry (`pms_rd_guest_documents`
/// `snapshot_json.entries[0]`, `pms.ts:1555`), read by the poster.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PmsAllocationReceipt {
    pub document_id: String,
    pub entry_id: String,
    pub kind: String,
    pub total: i64,
}

/// Per-guest Finance rows the tail reads by SQL: opening import balances
/// (`pms_rd_import_balances`) and issued receipt documents.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PmsAllocationGuestData {
    pub opening: Vec<(String, i64)>,
    pub receipts: Vec<PmsAllocationReceipt>,
}

/// One invoice target rebuilt by the tail: outstanding after the paid
/// share, and the `(payment document id, amount)` allocations to insert
/// after deleting the target's prior allocations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PmsAllocationTarget {
    pub invoice_id: String,
    pub outstanding: i64,
    pub allocations: Vec<(String, i64)>,
}

/// Rebuilt allocations for one qualifying guest account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PmsAllocationGuestPlan {
    pub guest_account_id: String,
    pub targets: Vec<PmsAllocationTarget>,
}

fn entry_pocket(
    facts: &PmsRefundAllocationFacts,
    entry: &PmsRefundAllocationEntry,
) -> Option<String> {
    if let Some(pocket) = &entry.refund_pocket {
        return Some(pocket.clone());
    }
    let original_id = entry.original_id.as_ref()?;
    facts
        .refund_pockets
        .iter()
        .find(|(id, _)| id == original_id)
        .map(|(_, pocket)| pocket.clone())
}

/// Pure `syncAllocations` tail (`pms.ts:1468-1470,1518-1574`): guests whose
/// account carries an `invoiceId` or an opening charge entry resync only
/// when the effects carry a posting or a document, and still skip when they
/// have neither an invoice nor an opening balance row. Returns the
/// delete/update/insert plan per guest; `PMS_ALLOCATION_TRACE` when payment
/// evidence cannot cover a paid share. The poster executes the plan on its
/// connection (allocation delete, invoice outstanding update, allocation
/// inserts) after reading each guest's opening/receipt rows into `data`.
pub fn plan_sync_allocations(
    facts: &PmsRefundAllocationFacts,
    has_effects: bool,
    data: &BTreeMap<String, PmsAllocationGuestData>,
) -> Result<Vec<PmsAllocationGuestPlan>, BusinessError> {
    if !has_effects {
        return Ok(Vec::new());
    }
    let empty = PmsAllocationGuestData::default();
    let mut plans = Vec::new();
    for guest in &facts.guests {
        let entries: Vec<&PmsRefundAllocationEntry> = facts
            .entries
            .iter()
            .filter(|entry| entry.guest_account_id == guest.id)
            .collect();
        let qualifies = guest.invoice_id.is_some()
            || entries
                .iter()
                .any(|entry| entry.method == "opening" && entry.kind == "charge");
        if !qualifies {
            continue;
        }
        let guest_data = data.get(&guest.id).unwrap_or(&empty);
        if guest.invoice_id.is_none() && guest_data.opening.is_empty() {
            continue;
        }
        let mut refunds: BTreeMap<String, i64> = BTreeMap::new();
        let mut applied: BTreeMap<String, i64> = BTreeMap::new();
        for entry in &entries {
            let is_refund = (entry.kind == "refund"
                && entry.description != "payment.refund_settle")
                || entry.description == "payment.refund_liability";
            let target = if is_refund {
                &mut refunds
            } else if entry.reference == "deposit-application" {
                &mut applied
            } else {
                continue;
            };
            for (part_id, amount) in &entry.funding {
                if (entry.kind == "refund"
                    || entry.description == "payment.refund_liability")
                    && entries
                        .iter()
                        .any(|candidate| &candidate.id == part_id && candidate.kind == "deposit")
                    && entry_pocket(facts, entry).as_deref() == Some("deposit")
                {
                    continue;
                }
                let budget = target.entry(part_id.clone()).or_default();
                *budget = budget.saturating_add(*amount);
            }
        }
        let bill = |entry: &PmsRefundAllocationEntry| {
            matches!(entry.kind.as_str(), "charge" | "adjustment" | "transfer")
        };
        let bill_total: i64 = entries
            .iter()
            .filter(|entry| bill(entry))
            .map(|entry| entry.total)
            .fold(0i64, i64::saturating_add);
        let mut remaining = bill_total.saturating_sub(guest.due).max(0);
        let current_total: i64 = entries
            .iter()
            .filter(|entry| bill(entry) && entry.method != "opening")
            .map(|entry| entry.total)
            .fold(0i64, i64::saturating_add);
        let mut raw = guest_data.opening.clone();
        if let Some(invoice_id) = &guest.invoice_id {
            raw.push((invoice_id.clone(), current_total));
        }
        struct Target {
            invoice_id: String,
            outstanding: i64,
            remaining: i64,
            allocations: Vec<(String, i64)>,
        }
        let mut targets: Vec<Target> = Vec::new();
        for (invoice_id, total) in raw {
            let paid = remaining.min(total);
            remaining -= paid;
            targets.push(Target {
                invoice_id,
                outstanding: total - paid,
                remaining: paid,
                allocations: Vec::new(),
            });
        }
        for receipt in &guest_data.receipts {
            if receipt.kind != "payment" && receipt.kind != "deposit" {
                continue;
            }
            let available = if receipt.kind == "deposit" {
                applied.get(&receipt.entry_id).copied().unwrap_or(0)
            } else {
                receipt.total
            };
            let held: i64 = guest
                .advance_holds
                .iter()
                .filter(|(entry_id, _)| entry_id == &receipt.entry_id)
                .map(|(_, amount)| *amount)
                .fold(0i64, i64::saturating_add);
            let mut budget = available
                .saturating_sub(refunds.get(&receipt.entry_id).copied().unwrap_or(0))
                .saturating_sub(held)
                .max(0);
            for target in &mut targets {
                let amount = target.remaining.min(budget);
                if amount <= 0 {
                    continue;
                }
                target
                    .allocations
                    .push((receipt.document_id.clone(), amount));
                target.remaining -= amount;
                budget -= amount;
            }
        }
        if targets.iter().any(|target| target.remaining > 0) {
            return Err(conflict(
                "PMS_ALLOCATION_TRACE",
                "Allocation does not match payment evidence",
            ));
        }
        plans.push(PmsAllocationGuestPlan {
            guest_account_id: guest.id.clone(),
            targets: targets
                .into_iter()
                .map(|target| PmsAllocationTarget {
                    invoice_id: target.invoice_id,
                    outstanding: target.outstanding,
                    allocations: target.allocations,
                })
                .collect(),
        });
    }
    Ok(plans)
}

/// Finance effects poster for the approval outcome (TS
/// `tx.persistEffects(actor, s, outcome.effects)` at `pms-stripe.ts:512`,
/// inside the approval transaction after `tx.persist` and before the
/// accounting gate/`pms_w062` mark). The TS `effects` sink
/// (`application/pms.ts:1432`) posts each posting, then each document, in
/// order, then runs the allocation tail (`pms.ts:1468-1470`); an empty
/// effects value is a no-op. This Rust port carries only the declarative
/// `PmsRefundEffects` the approval returns (postings and documents; no
/// stock/sources in this step) plus the actor (Company/user, TS arg0), the
/// full property (TS snapshot property: branch and the
/// `chartId`/`currency`/`accounts`/`onlineAccounting` config the journal
/// draft is built from) and the snapshot allocation facts the tail reads
/// from `s` (guest accounts, entries and refund pockets).
/// [`plan_sync_allocations`] computes the tail; the bound poster executes
/// it on the caller's connection so a posting or allocation failure rolls
/// back the PMS writes, exactly as TS; `approve_stripe_refund` itself stays
/// declarative and calls neither. The bound poster holds the Finance
/// actor/clock; this port carries only owner facts.
pub trait PmsStripeRefundEffectsPoster: Send + Sync {
    fn post_effects<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a PmsBoardActor,
        property: &'a PmsRefundProperty,
        effects: &'a PmsRefundEffects,
        allocation_facts: &'a PmsRefundAllocationFacts,
    ) -> PmsBoardFuture<'a, (), BusinessError>;
}

/// Fail-closed default poster until composition binds the Finance poster:
/// never silently drops a posting/document it cannot post. Empty effects
/// succeed, mirroring the TS no-op loops over empty postings/documents.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableStripeRefundEffectsPoster;

fn unavailable_effects_outcome(effects: &PmsRefundEffects) -> Result<(), BusinessError> {
    if effects.postings.is_empty() && effects.documents.is_empty() {
        Ok(())
    } else {
        Err(provider_unavailable())
    }
}

impl PmsStripeRefundEffectsPoster for UnavailableStripeRefundEffectsPoster {
    fn post_effects<'a>(
        &'a mut self,
        _connection: &'a mut PgConnection,
        _actor: &'a PmsBoardActor,
        _property: &'a PmsRefundProperty,
        effects: &'a PmsRefundEffects,
        _allocation_facts: &'a PmsRefundAllocationFacts,
    ) -> PmsBoardFuture<'a, (), BusinessError> {
        Box::pin(async move { unavailable_effects_outcome(effects) })
    }
}

/// Property purchase/`pms.approve` authority for the approval transaction
/// (TS `tx.authorize(actor, 'pms.approve')` plus the transaction purchase).
pub trait PmsStripeRefundPurchaseGuard: Send + Sync {
    fn require_approve<'a>(
        &'a self,
        property_id: &'a str,
        permission: Option<&'a str>,
        now: i64,
    ) -> PmsBoardFuture<'a, (), BusinessError>;
}

pub trait PmsStripeRefundRepository: Send {
    type Error: From<BusinessError> + Send;
    /// Company-scoped existence read resolving the payment's property
    /// (TS `readPmsStripePayments9`); `None` is the retained 404.
    fn approval_property<'a>(
        &'a mut self,
        payment_id: &'a str,
        company_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<String>, Self::Error>;
    fn property<'a>(
        &'a mut self,
        property_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundProperty>, Self::Error>;
    /// `set_config('erpx.pms_write','on',true)` for the write-scoped unit.
    fn write_context<'a>(&'a mut self) -> PmsBoardFuture<'a, (), Self::Error>;
    /// Locked counter payment of the Company (TS `readPmsStripePayments10`).
    fn locked_payment<'a>(
        &'a mut self,
        payment_id: &'a str,
        company_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<StripeRefundPaymentRow>, Self::Error>;
    /// Unused amount of the original receipt entry in one pocket
    /// (TS `availableReceiptSources(...).find(entry)?.amount ?? 0`).
    fn remaining_receipt<'a>(
        &'a mut self,
        property_id: &'a str,
        guest_account_id: &'a str,
        pocket: &'a str,
        entry_id: &'a str,
    ) -> PmsBoardFuture<'a, i64, Self::Error>;
    fn account<'a>(
        &'a mut self,
        property_id: &'a str,
        account_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRecord>, Self::Error>;
    fn save_account<'a>(
        &'a mut self,
        account: &'a PmsRecord,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn insert_entry<'a>(
        &'a mut self,
        property_id: &'a str,
        entry: &'a PmsRecord,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    /// Property snapshot facts for the effects tail: every guest account,
    /// entry and refund pocket of the property (TS `bookingSnapshot` at
    /// `pms-stripe.ts:497`, read as `pms_rd_booking_records`).
    fn allocation_facts<'a>(
        &'a mut self,
        property_id: &'a str,
    ) -> PmsBoardFuture<'a, PmsRefundAllocationFacts, Self::Error>;
    /// `pms_w062`: approved, unreserved, liability posted, approver + time.
    fn mark_approved<'a>(
        &'a mut self,
        payment_id: &'a str,
        approver_user_id: &'a str,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
}

/// Approval result plus the declarative Finance effects of the liability
/// step (empty when the liability was already posted) and the snapshot
/// allocation facts the effects tail reads (empty when no posting or
/// document was produced, mirroring the TS tail filter).
#[derive(Clone, Debug)]
pub struct StripeRefundApproveOutcome {
    pub result: StripeRefundApproveResult,
    pub effects: PmsRefundEffects,
    pub allocation_facts: PmsRefundAllocationFacts,
}

/// Approve one requested counter-Stripe refund. `person_ids` is the actor's
/// IAM linked-person snapshot for the TS `samePerson` independence gate.
pub async fn approve_stripe_refund<R, G>(
    repository: &mut R,
    guard: &G,
    actor: &PmsBoardActor,
    person_ids: &[String],
    facts: &StripeRefundApproveFacts,
    now: i64,
) -> Result<StripeRefundApproveOutcome, R::Error>
where
    R: PmsStripeRefundRepository,
    G: PmsStripeRefundPurchaseGuard,
{
    validate(facts)?;
    // TS checks approval permission before the payment lookup.
    require_approval_permission(actor)?;
    let property_id = repository
        .approval_property(&facts.payment_id, &actor.company_id)
        .await?
        .ok_or_else(payment_not_found)?;
    let property = repository
        .property(&property_id)
        .await?
        .ok_or_else(crate::domain::stripe_refund::scope_not_found)?;
    require_scope(actor, &property.company_id, &property.branch_id)?;
    guard.require_approve(&property_id, Some("pms.approve"), now).await?;
    repository.write_context().await?;
    let row = repository
        .locked_payment(&facts.payment_id, &actor.company_id)
        .await?;
    require_independent(row.as_ref(), actor, person_ids)?;
    let row = row.ok_or_else(crate::domain::stripe_refund::independent_approval)?;
    let pocket = pocket(&row.kind);
    let mut effects = PmsRefundEffects::default();
    // Deferred until the accounting gate passes: TS persists inside the
    // transaction and rolls back on that gate, so no write may escape a 409.
    let mut pending: Option<(PmsRecord, PmsRecord)> = None;
    if row.state == "succeeded" && !row.refund_liability_posted {
        let entry_id = require_receipt_entry(row.entry_id.as_deref())?.to_owned();
        let amount = row.refund_amount_minor.unwrap_or(0);
        let remaining = repository
            .remaining_receipt(&property_id, &row.guest_account_id, pocket, &entry_id)
            .await?;
        if amount > remaining {
            return Err(R::Error::from(exceeds_balance()));
        }
        let mut account = repository
            .account(&property_id, &row.guest_account_id)
            .await?
            .ok_or_else(record_not_found)?;
        if !row.refund_reserved {
            reserve_refund(&mut account, pocket, amount, &entry_id, now)?;
        }
        let entry = apply_counter_refund_liability(
            &mut account,
            &row,
            &entry_id,
            &property.business_date,
            now,
            &mut effects,
        )?;
        pending = Some((account, entry));
    }
    require_accounting(&property.config_json, row.entry_id.as_deref())?;
    let mut allocation_facts = PmsRefundAllocationFacts::default();
    if let Some((account, entry)) = pending {
        // TS persists the mutated snapshot before `persistEffects` reads
        // it (`pms-stripe.ts:511-512`): load the property facts before the
        // deferred writes, then overlay the mutated account and the new
        // liability entry so the tail sees the post-step snapshot.
        allocation_facts = repository.allocation_facts(&property_id).await?;
        allocation_facts
            .guests
            .retain(|guest| guest.id != account.id);
        allocation_facts.guests.push(allocation_guest(&account));
        allocation_facts
            .entries
            .retain(|existing| existing.id != entry.id);
        allocation_facts.entries.push(allocation_entry(&entry));
        allocation_facts.guests.sort_by(|a, b| a.id.cmp(&b.id));
        allocation_facts.entries.sort_by(|a, b| a.id.cmp(&b.id));
        repository.save_account(&account).await?;
        repository.insert_entry(&property.id, &entry).await?;
    }
    repository.mark_approved(&facts.payment_id, &actor.user_id, now).await?;
    Ok(StripeRefundApproveOutcome {
        result: StripeRefundApproveResult {
            id: facts.payment_id.clone(),
            state: "approved".into(),
        },
        effects,
        allocation_facts,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Fake {
        property: Option<PmsRefundProperty>,
        row: Option<StripeRefundPaymentRow>,
        account: Option<PmsRecord>,
        remaining: i64,
        reads: usize,
        saves: usize,
        entries: usize,
        approved: bool,
    }

    struct AllowGuard;
    impl PmsStripeRefundPurchaseGuard for AllowGuard {
        fn require_approve<'a>(
            &'a self,
            _property_id: &'a str,
            _permission: Option<&'a str>,
            _now: i64,
        ) -> PmsBoardFuture<'a, (), BusinessError> {
            Box::pin(async { Ok(()) })
        }
    }

    impl PmsStripeRefundRepository for Fake {
        type Error = BusinessError;

        fn approval_property<'a>(&'a mut self, _payment_id: &'a str, _company_id: &'a str) -> PmsBoardFuture<'a, Option<String>, Self::Error> {
            self.reads += 1;
            let property_id = self.property.as_ref().map(|property| property.id.clone());
            Box::pin(async move { Ok(property_id) })
        }

        fn property<'a>(&'a mut self, _property_id: &'a str) -> PmsBoardFuture<'a, Option<PmsRefundProperty>, Self::Error> {
            let property = self.property.clone();
            Box::pin(async move { Ok(property) })
        }

        fn write_context<'a>(&'a mut self) -> PmsBoardFuture<'a, (), Self::Error> {
            Box::pin(async { Ok(()) })
        }

        fn locked_payment<'a>(&'a mut self, _payment_id: &'a str, _company_id: &'a str) -> PmsBoardFuture<'a, Option<StripeRefundPaymentRow>, Self::Error> {
            let row = self.row.clone();
            Box::pin(async move { Ok(row) })
        }

        fn remaining_receipt<'a>(&'a mut self, _property_id: &'a str, _guest_account_id: &'a str, _pocket: &'a str, _entry_id: &'a str) -> PmsBoardFuture<'a, i64, Self::Error> {
            let remaining = self.remaining;
            Box::pin(async move { Ok(remaining) })
        }

        fn account<'a>(&'a mut self, _property_id: &'a str, _account_id: &'a str) -> PmsBoardFuture<'a, Option<PmsRecord>, Self::Error> {
            let account = self.account.clone();
            Box::pin(async move { Ok(account) })
        }

        fn save_account<'a>(&'a mut self, _account: &'a PmsRecord) -> PmsBoardFuture<'a, (), Self::Error> {
            self.saves += 1;
            Box::pin(async { Ok(()) })
        }

        fn insert_entry<'a>(&'a mut self, _property_id: &'a str, _entry: &'a PmsRecord) -> PmsBoardFuture<'a, (), Self::Error> {
            self.entries += 1;
            Box::pin(async { Ok(()) })
        }

        fn mark_approved<'a>(&'a mut self, _payment_id: &'a str, _approver_user_id: &'a str, _now: i64) -> PmsBoardFuture<'a, (), Self::Error> {
            self.approved = true;
            Box::pin(async { Ok(()) })
        }

        fn allocation_facts<'a>(&'a mut self, _property_id: &'a str) -> PmsBoardFuture<'a, PmsRefundAllocationFacts, Self::Error> {
            Box::pin(async { Ok(PmsRefundAllocationFacts::default()) })
        }
    }

    fn actor() -> PmsBoardActor {
        PmsBoardActor {
            user_id: "manager".into(),
            company_id: "company".into(),
            branch_id: None,
            department_id: None,
            permissions: vec!["pms.approve".into()],
            modules: vec!["pms".into()],
            expires_at: i64::MAX,
        }
    }

    fn fake(config_json: &str) -> Fake {
        Fake {
            property: Some(PmsRefundProperty {
                id: "property-1".into(),
                company_id: "company".into(),
                branch_id: "branch-1".into(),
                business_date: "2026-12-11".into(),
                config_json: config_json.into(),
            }),
            row: Some(StripeRefundPaymentRow {
                id: "payment-1".into(),
                company_id: "company".into(),
                property_id: "property-1".into(),
                guest_account_id: "guest-1".into(),
                state: "succeeded".into(),
                kind: "receipt".into(),
                entry_id: Some("entry-1".into()),
                refund_state: Some("requested".into()),
                refund_amount_minor: Some(1000),
                refund_requested_by: Some("cashier".into()),
                refund_reserved: true,
                refund_liability_posted: false,
            }),
            account: Some(PmsRecord {
                id: "guest-1".into(),
                kind: "guest_account".into(),
                version: 1,
                updated_at: 0,
                data: json!({
                    "state": "open", "due": 0, "advance": 5000, "advanceTax": 350,
                    "deposit": 0, "refundReserved": 1000, "depositRefundReserved": 0,
                    "refundHolds": [{"entryId": "entry-1", "amount": 1000, "pocket": "advance"}],
                }),
            }),
            remaining: 5000,
            reads: 0,
            saves: 0,
            entries: 0,
            approved: false,
        }
    }

    fn facts() -> StripeRefundApproveFacts {
        StripeRefundApproveFacts { company_id: "company".into(), payment_id: "payment-1".into() }
    }

    #[tokio::test]
    async fn happy_path_posts_liability_and_marks_approved() {
        let mut repo = fake(r#"{"onlineAccounting":{"approvedBy":"finance"}}"#);
        let outcome = approve_stripe_refund(&mut repo, &AllowGuard, &actor(), &[], &facts(), 20).await.unwrap();
        assert_eq!(outcome.result.state, "approved");
        assert!(repo.approved && repo.saves == 1 && repo.entries == 1);
        assert_eq!(outcome.effects.postings.len(), 2);
        assert_eq!(outcome.effects.postings[0].lines[0].account, "advance");
        // The tail facts carry the mutated account and liability entry.
        assert_eq!(outcome.allocation_facts.guests.len(), 1);
        assert_eq!(outcome.allocation_facts.guests[0].id, "guest-1");
        assert_eq!(outcome.allocation_facts.guests[0].advance_holds, vec![("entry-1".to_owned(), 0)]);
        assert_eq!(outcome.allocation_facts.entries.len(), 1);
        assert_eq!(outcome.allocation_facts.entries[0].description, "payment.refund_liability");
        assert_eq!(outcome.allocation_facts.entries[0].funding, vec![("entry-1".to_owned(), 1000)]);
    }

    #[tokio::test]
    async fn permission_precedes_reads_and_accounting_writes_nothing() {
        let mut repo = fake(r#"{"onlineAccounting":{"approvedBy":"finance"}}"#);
        let mut denied_actor = actor();
        denied_actor.permissions.clear();
        let error = approve_stripe_refund(&mut repo, &AllowGuard, &denied_actor, &[], &facts(), 20).await.unwrap_err();
        assert_eq!(error.code, "PMS_APPROVAL_REQUIRED");
        assert_eq!(repo.reads, 0);

        let mut repo = fake("{}");
        let error = approve_stripe_refund(&mut repo, &AllowGuard, &actor(), &[], &facts(), 20).await.unwrap_err();
        assert_eq!(error.code, "PMS_REFUND_ACCOUNTING_REQUIRED");
        assert!(!repo.approved && repo.saves == 0 && repo.entries == 0);
    }

    #[tokio::test]
    async fn self_approval_and_missing_payment_keep_retained_codes() {
        let mut repo = fake(r#"{"onlineAccounting":{"approvedBy":"finance"}}"#);
        let error = approve_stripe_refund(&mut repo, &AllowGuard, &actor(), &["cashier".into()], &facts(), 20).await.unwrap_err();
        assert_eq!(error.code, "PMS_INDEPENDENT_REFUND_APPROVAL");

        let mut repo = fake(r#"{"onlineAccounting":{"approvedBy":"finance"}}"#);
        repo.property = None;
        let error = approve_stripe_refund(&mut repo, &AllowGuard, &actor(), &[], &facts(), 20).await.unwrap_err();
        assert_eq!(error.code, "PMS_PAYMENT_NOT_FOUND");
    }

    #[tokio::test]
    async fn unavailable_provider_and_mail_fail_closed() {
        let row = fake("{}").row.unwrap();
        let provider = UnavailableStripeRefundProvider;
        assert_eq!(provider.create_refund(&row).await.unwrap_err().code, "PMS_REFUND_UNAVAILABLE");
        let mail = UnavailableStripeRefundMail;
        assert_eq!(mail.queue_refund(&row, 1).await.unwrap_err().code, "PMS_REFUND_UNAVAILABLE");
    }

    #[tokio::test]
    async fn unavailable_effects_poster_never_drops_nonempty_effects() {
        // `UnavailableStripeRefundEffectsPoster::post_effects` delegates to
        // this outcome (it needs no connection to decide); the real poster
        // is bound in composition and exercised by the lead gate.
        // TS `effects` over empty postings/documents is a no-op.
        unavailable_effects_outcome(&PmsRefundEffects::default()).unwrap();
        // The w197 happy-path liability effects must fail closed, not drop.
        let mut repo = fake(r#"{"onlineAccounting":{"approvedBy":"finance"}}"#);
        let outcome = approve_stripe_refund(&mut repo, &AllowGuard, &actor(), &[], &facts(), 20).await.unwrap();
        assert_eq!(
            unavailable_effects_outcome(&outcome.effects).unwrap_err().code,
            "PMS_REFUND_UNAVAILABLE"
        );
    }

    fn allocation_facts_fixture() -> PmsRefundAllocationFacts {
        PmsRefundAllocationFacts {
            guests: vec![
                PmsRefundAllocationGuest {
                    id: "guest-1".into(),
                    invoice_id: Some("invoice-1".into()),
                    due: 0,
                    advance_holds: vec![],
                },
                PmsRefundAllocationGuest {
                    id: "guest-2".into(),
                    invoice_id: None,
                    due: 0,
                    advance_holds: vec![],
                },
            ],
            entries: vec![
                PmsRefundAllocationEntry {
                    id: "charge-1".into(),
                    guest_account_id: "guest-1".into(),
                    kind: "charge".into(),
                    method: "stripe".into(),
                    total: 10000,
                    description: String::new(),
                    reference: String::new(),
                    funding: vec![],
                    refund_pocket: None,
                    original_id: None,
                },
                PmsRefundAllocationEntry {
                    id: "pay-1".into(),
                    guest_account_id: "guest-1".into(),
                    kind: "payment".into(),
                    method: "stripe".into(),
                    total: 10000,
                    description: String::new(),
                    reference: String::new(),
                    funding: vec![],
                    refund_pocket: None,
                    original_id: None,
                },
            ],
            refund_pockets: vec![],
        }
    }

    #[test]
    fn allocation_tail_rebuilds_invoice_allocations_and_skips_quiet_guests() {
        let facts = allocation_facts_fixture();
        let mut data: BTreeMap<String, PmsAllocationGuestData> = BTreeMap::new();
        data.insert(
            "guest-1".into(),
            PmsAllocationGuestData {
                opening: vec![],
                receipts: vec![PmsAllocationReceipt {
                    document_id: "receipt-doc-1".into(),
                    entry_id: "pay-1".into(),
                    kind: "payment".into(),
                    total: 10000,
                }],
            },
        );
        // No posting/document: the TS tail never runs.
        assert!(plan_sync_allocations(&facts, false, &data).unwrap().is_empty());
        let plans = plan_sync_allocations(&facts, true, &data).unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].guest_account_id, "guest-1");
        assert_eq!(plans[0].targets.len(), 1);
        assert_eq!(plans[0].targets[0].invoice_id, "invoice-1");
        assert_eq!(plans[0].targets[0].outstanding, 0);
        assert_eq!(
            plans[0].targets[0].allocations,
            vec![("receipt-doc-1".to_owned(), 10000)]
        );
        // Short payment evidence cannot cover the paid share.
        data.get_mut("guest-1").unwrap().receipts[0].total = 6000;
        let error = plan_sync_allocations(&facts, true, &data).unwrap_err();
        assert_eq!(error.code, "PMS_ALLOCATION_TRACE");
    }
}
