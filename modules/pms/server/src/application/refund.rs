//! Native PMS booking-refund orchestration.
//!
//! The repository owns only PMS rows under the caller's transaction: booking
//! payment/request/attempt/refund rows and the guest-account records the refund
//! moves. Provider authority, property purchase, mail delivery and Finance
//! journal/document posting are caller ports; this owner never mints a provider
//! result, a Company, a permission or a journal.
use crate::application::room_board::PmsBoardFuture;
use crate::domain::refund::{
    MAX_REFUND_ROWS, PmsPosting, PmsProviderReceipt, PmsProviderRefund, PmsRefundAccount,
    PmsRefundDocument, PmsRefundEffects, PmsRefundFinanceRow, PmsRefundPart, PmsRefundPayment,
    PmsRefundPrior, PmsRefundRequest, PmsRefundRequestContext, PmsRefundResult, PmsRefundSelection,
    PmsRefundSource, account_facts, apply_refund_liability, apply_refund_settle,
    apply_unallocated_receipt, conflict, forbidden, invalid, not_found, parse_parts, parts_json,
    plan_refund_request, require_finance_scope, require_online_accounting,
    require_unallocated_receipt, require_verified_receipt,
    reserve_refund, unavailable, valid_reason,
};
use crate::domain::room_board::{PmsBoardActor, PmsRecord, cp_len, ecma_trim, record_not_found};
use erpx_platform_shared_server::public::BusinessError;

/// One verified provider refund result.
pub trait PmsRefundProvider: Send + Sync {
    /// Query one provider refund for the original payment. Return the raw
    /// provider facts (amount, currency when present, status, and the
    /// `pms_booking_payment_id` / `pms_booking_refund_id` metadata); the
    /// domain layer validates them against the approved request exactly as
    /// the retained TS settle path does, so the port must not pre-filter a
    /// mismatch into a success.
    fn provider_refund<'a>(
        &'a self,
        payment: &'a PmsRefundPayment,
        refund_id: &'a str,
    ) -> PmsBoardFuture<'a, PmsProviderRefund, BusinessError>;
    /// Create one provider refund for an approved request. Composition
    /// contract (retained TS settle order): before POSTing, verify the
    /// original PaymentIntent succeeded with `amount_received` equal to the
    /// payment amount and metadata `pms_booking_payment_id` equal to the
    /// payment id, else Conflict `PMS_REFUND_PAYMENT_MISMATCH`; determine
    /// PromptPay from the latest charge / retained payment methods; send the
    /// guest `instructions_email` only for PromptPay; send metadata
    /// `pms_booking_payment_id` and `pms_booking_refund_id` plus the caller
    /// idempotency key.
    fn create_refund<'a>(
        &'a self,
        payment: &'a PmsRefundPayment,
        request: &'a PmsRefundRequest,
        part: &'a [PmsRefundPart],
        promptpay: bool,
        email: &'a str,
        idempotency_key: &'a str,
    ) -> PmsBoardFuture<'a, PmsProviderRefund, BusinessError>;
    /// Whether the original payment method is a PromptPay instruction
    /// refund (retained TS rule: the latest charge's
    /// `payment_method_details.type` is `promptpay`, or the retained payment
    /// methods join to exactly `promptpay`).
    fn promptpay<'a>(
        &'a self,
        payment: &'a PmsRefundPayment,
    ) -> PmsBoardFuture<'a, bool, BusinessError>;
    /// Paid Checkout session and PaymentIntent facts of the original
    /// payment. `succeeded_at` is the verified provider completion time in
    /// milliseconds: the retained `provider_succeeded_at` when it is a safe
    /// positive integer, otherwise the verified `payment_intent.succeeded`
    /// event time, else Conflict `PMS_SUCCESS_TIME_PENDING` — never a local
    /// receipt/redirect time. The domain layer re-checks session-paid,
    /// PaymentIntent success, amount, currency, metadata and intent id.
    fn receipt<'a>(
        &'a self,
        payment: &'a PmsRefundPayment,
    ) -> PmsBoardFuture<'a, PmsProviderReceipt, BusinessError>;
    /// Contact e-mail of the reservation guest (`reservation.guestId` →
    /// guest record), called only for a PromptPay create so the provider
    /// refund can carry it as `instructions_email`.
    fn guest_email<'a>(
        &'a self,
        payment: &'a PmsRefundPayment,
    ) -> PmsBoardFuture<'a, String, BusinessError>;
}

/// Property/Company purchase authority for settle-existing work.
pub trait PmsRefundPurchaseGuard: Send + Sync {
    fn require_settle_existing<'a>(
        &'a self,
        property_id: &'a str,
        permission: Option<&'a str>,
        now: i64,
    ) -> PmsBoardFuture<'a, (), BusinessError>;
}

/// Refund mail queue side effect (the native mail producer owns the row).
pub trait PmsRefundMail: Send + Sync {
    fn queue_refund<'a>(
        &'a self,
        reservation_id: &'a str,
        holding_slug: &'a str,
        now: i64,
    ) -> PmsBoardFuture<'a, (), BusinessError>;
}

pub trait PmsRefundRepository: Send {
    type Error: From<BusinessError> + Send;
    /// Lock and load one booking payment of the property.
    fn payment<'a>(
        &'a mut self,
        payment_id: &'a str,
        property_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundPayment>, Self::Error>;
    fn payment_by_id<'a>(
        &'a mut self,
        payment_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundPayment>, Self::Error>;
    fn request<'a>(
        &'a mut self,
        request_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundRequest>, Self::Error>;
    fn locked_request<'a>(
        &'a mut self,
        request_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundRequest>, Self::Error>;
    /// Locked `status` of one booking payment (status-only read for update).
    fn payment_status_for_update<'a>(
        &'a mut self,
        payment_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<String>, Self::Error>;
    /// Refund request joined with its payment's property, account and
    /// livemode facts (single replacement for the TS combined row).
    fn request_with_payment_context<'a>(
        &'a mut self,
        request_id: &'a str,
        company_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundRequestContext>, Self::Error>;
    fn sources<'a>(
        &'a mut self,
        payment_id: &'a str,
    ) -> PmsBoardFuture<'a, Vec<PmsRefundSource>, Self::Error>;
    fn previous<'a>(
        &'a mut self,
        payment_id: &'a str,
    ) -> PmsBoardFuture<'a, Vec<PmsRefundPrior>, Self::Error>;
    fn account<'a>(
        &'a mut self,
        property_id: &'a str,
        account_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRecord>, Self::Error>;
    fn property<'a>(
        &'a mut self,
        property_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundProperty>, Self::Error>;
    fn save_account<'a>(
        &'a mut self,
        account: &'a PmsRecord,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn insert_entry<'a>(
        &'a mut self,
        property_id: &'a str,
        entry: &'a PmsRecord,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn insert_request<'a>(
        &'a mut self,
        request: &'a PmsRefundRequest,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn mark_payment_refund<'a>(
        &'a mut self,
        payment_id: &'a str,
        state: &'a str,
        requested_at: Option<i64>,
        approved_by: Option<&'a str>,
        refund_id: Option<&'a str>,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn update_request<'a>(
        &'a mut self,
        request_id: &'a str,
        state: &'a str,
        approved_by: Option<&'a str>,
        provider_id: Option<&'a str>,
        last_error: Option<&'a str>,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn insert_attempt<'a>(
        &'a mut self,
        request_id: &'a str,
        generation: i64,
        provider_id: &'a str,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    /// Set the provider refund on the request and payment exactly once.
    fn bind_provider_refund<'a>(
        &'a mut self,
        request_id: &'a str,
        payment_id: &'a str,
        provider_id: &'a str,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    fn finance_rows<'a>(
        &'a mut self,
        company_id: &'a str,
    ) -> PmsBoardFuture<'a, Vec<PmsRefundFinanceRow>, Self::Error>;
    /// Requests awaiting provider settlement for one request id or payment id.
    fn refundable_requests<'a>(
        &'a mut self,
        request_id: &'a str,
    ) -> PmsBoardFuture<'a, Vec<PmsRefundRequest>, Self::Error>;
    /// Approved/requested refund row of one Company by request or payment id.
    fn approval_target<'a>(
        &'a mut self,
        id: &'a str,
        company_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<(String, String)>, Self::Error>;
    /// Original unassigned receipt awaiting Finance recovery.
    fn recovery_payment<'a>(
        &'a mut self,
        request_id: &'a str,
        company_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRefundPayment>, Self::Error>;
    /// Guest account of the reservation stay, when one is retained.
    fn stay_account<'a>(
        &'a mut self,
        property_id: &'a str,
        reservation_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<String>, Self::Error>;
    /// Entry tagged `online-payment:<payment>` for the original payment.
    fn receipt_entry<'a>(
        &'a mut self,
        property_id: &'a str,
        payment_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRecord>, Self::Error>;
    /// The recovered unallocated receipt: tagged `online-payment:<payment>`
    /// with description `payment.unallocated`. Retained TS scans every
    /// Property entry for both facts (approve `.some`, settle `.find`), so
    /// the adapter must predicate both in SQL; a first-by-sourceKey read
    /// filtered afterwards would let an allocated entry sharing the tag
    /// mask the recovered one.
    fn unallocated_receipt_entry<'a>(
        &'a mut self,
        property_id: &'a str,
        payment_id: &'a str,
    ) -> PmsBoardFuture<'a, Option<PmsRecord>, Self::Error>;
    /// Retain the verified provider success time and PaymentIntent of the
    /// recovered original receipt.
    fn mark_receipt_recovered<'a>(
        &'a mut self,
        payment_id: &'a str,
        provider_intent_id: &'a str,
        succeeded_at: i64,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    /// Append one reservation history line and bump its version.
    fn append_reservation_history<'a>(
        &'a mut self,
        property_id: &'a str,
        reservation_id: &'a str,
        actor_id: &'a str,
        action: &'a str,
        now: i64,
    ) -> PmsBoardFuture<'a, (), Self::Error>;
    /// `set_config('erpx.pms_write','on',true)` for the write-scoped unit.
    fn write_context<'a>(&'a mut self) -> PmsBoardFuture<'a, (), Self::Error>;
}

/// Property facts a refund step needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PmsRefundProperty {
    pub id: String,
    pub company_id: String,
    pub branch_id: String,
    pub business_date: String,
    pub config_json: String,
}

/// Finance effects the caller must post after the repository commit.
#[derive(Clone, Debug, Default)]
pub struct PmsRefundEffectsOut {
    pub postings: Vec<PmsPosting>,
    pub documents: Vec<PmsRefundDocument>,
}

impl PmsRefundEffectsOut {
    pub fn from(effects: PmsRefundEffects) -> Self {
        Self {
            postings: effects.postings,
            documents: effects.documents,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PmsRefundOutcome {
    pub result: PmsRefundResult,
    pub effects: PmsRefundEffectsOut,
}

fn truncated_reason(reason: &str) -> String {
    // Retained TS records `reason.trim()`; use the ECMA trim set (the retry
    // note in `retry_refund` already does) instead of Rust's Unicode trim.
    ecma_trim(reason).chars().take(500).collect()
}

/// Retry/recovery reasons must name the recovery (retained TS rule: a trimmed
/// reason shorter than three characters is not accepted).
fn recovery_reason(reason: &str) -> bool {
    valid_reason(reason) && cp_len(ecma_trim(reason)) >= 3
}

/// Retained TS `samePerson(actor, other)`: the actor's own user id or one of
/// the linked-person ids in their IAM snapshot (`iam.personUserIds`, which
/// composition passes here from the command IAM metadata; the snapshot
/// already contains the actor's own id). `PmsBoardActor` carries no alias
/// list, so the caller-owned snapshot enters as this parameter instead of
/// widening every PMS actor.
fn same_person(actor: &PmsBoardActor, person_ids: &[String], other: &str) -> bool {
    actor.user_id == other || person_ids.iter().any(|id| id == other)
}

/// Reserve original receipt funding and record one refund request.
#[allow(clippy::too_many_arguments)]
pub async fn request_refund<R>(
    repository: &mut R,
    payment_id: &str,
    property_id: &str,
    wanted: &[PmsRefundSelection],
    reason: &str,
    requested_by: &str,
    request_id: &str,
    now: i64,
) -> Result<PmsRefundResult, R::Error>
where
    R: PmsRefundRepository,
{
    // Retained TS folds a missing payment row into the same 409 as a
    // non-confirmed/cancelled one (`if (!payment || !['confirmed',
    // 'cancelled'].includes(payment.status))`); the domain emits that
    // conflict for a present payment with a wrong status, so a missing
    // row must not surface as a 404 here.
    let payment = repository
        .payment(payment_id, property_id)
        .await?
        .ok_or_else(|| {
            conflict(
                "PMS_REFUND_NOT_AVAILABLE",
                "Choose a confirmed original payment",
            )
        })?;
    let prior = repository.request(request_id).await?;
    if let Some(prior) = prior {
        // Retained TS returns the prior row before reading allocation
        // sources or previous refunds, and the domain replay branch likewise
        // ignores both slices. A replay must not depend on them (the
        // PostgreSQL `previous` read fails closed past its row bound), and
        // it returns the stored row's state and amount verbatim.
        plan_refund_request(
            &payment,
            Some(&prior),
            &[],
            &[],
            wanted,
            reason,
            requested_by,
            request_id,
        )?;
        return Ok(PmsRefundResult {
            id: request_id.to_owned(),
            state: prior.state,
            amount_minor: Some(prior.amount_minor),
            version: None,
        });
    }
    let sources = repository.sources(payment_id).await?;
    let previous = repository.previous(payment_id).await?;
    let parts = plan_refund_request(
        &payment,
        None,
        &sources,
        &previous,
        wanted,
        reason,
        requested_by,
        request_id,
    )?;
    let amount: i64 = parts.iter().map(|part| part.amount).sum();
    // Write-scoped unit before the guest-account records are persisted
    // (same guard the settle/recover steps take before their record writes).
    repository.write_context().await?;
    // Persist each reserve as its own version step: several parts can land
    // on one guest account, and the repository save is a one-step CAS, so a
    // grouped save would be rejected against the PostgreSQL adapter.
    let mut accounts: Vec<PmsRecord> = Vec::new();
    for part in &parts {
        let mut account = match accounts
            .iter()
            .position(|account| account.id == part.guest_account_id)
        {
            Some(index) => accounts.remove(index),
            None => repository
                .account(property_id, &part.guest_account_id)
                .await?
                .ok_or_else(record_not_found)?,
        };
        reserve_refund(&mut account, "advance", part.amount, &part.entry_id, now)?;
        repository.save_account(&account).await?;
        accounts.push(account);
    }
    let request = PmsRefundRequest {
        id: request_id.to_owned(),
        payment_id: payment_id.to_owned(),
        amount_minor: amount,
        allocations_json: parts_json(&parts)?,
        reason: reason.to_owned(),
        requested_by: requested_by.to_owned(),
        approved_by: None,
        provider_id: None,
        state: "requested".to_owned(),
        generation: 0,
        legacy_review: false,
    };
    repository.insert_request(&request, now).await?;
    repository
        .mark_payment_refund(payment_id, "requested", Some(now), None, None, now)
        .await?;
    Ok(PmsRefundResult {
        id: request_id.to_owned(),
        state: "requested".to_owned(),
        amount_minor: Some(amount),
        version: None,
    })
}

/// Record the guest-account refund liability after an independent approval.
/// `person_ids` is the actor's retained IAM linked-person snapshot for the
/// `samePerson` independence gate (see [`same_person`]).
pub async fn approve_refund<R, G>(
    repository: &mut R,
    guard: &G,
    actor: &PmsBoardActor,
    person_ids: &[String],
    id: &str,
    now: i64,
) -> Result<PmsRefundOutcome, R::Error>
where
    R: PmsRefundRepository,
    G: PmsRefundPurchaseGuard,
{
    actor.require_action("pms.approve", now)?;
    // Retained TS gate: a Company (no branch) or Branch actor may approve;
    // only a department workspace is refused. `require_action` already
    // refuses departments, so this restates the TS error at this entry point.
    if actor.department_id.is_some() {
        return Err(R::Error::from(forbidden(
            "PMS_BRANCH_REQUIRED",
            "Choose a Company or Branch.",
        )));
    }
    let (request_id, property_id) = repository
        .approval_target(id, &actor.company_id)
        .await?
        .ok_or_else(|| {
            conflict(
                "PMS_REFUND_NOT_REQUESTED",
                "No refund request awaits approval",
            )
        })?;
    guard
        .require_settle_existing(&property_id, Some("pms.approve"), now)
        .await?;
    let property = repository
        .property(&property_id)
        .await?
        .ok_or_else(|| not_found(false))?;
    if property.company_id != actor.company_id
        || actor
            .branch_id
            .as_deref()
            .is_some_and(|branch| branch != property.branch_id)
    {
        return Err(R::Error::from(not_found(false)));
    }
    // Retained TS sets the write context inside the transaction (after
    // authorize/scope, before the locked request read) so the liability
    // record writes run in the PMS write-scoped unit.
    repository.write_context().await?;
    // Retained TS folds a vanished locked row into the independence gate
    // (`if (!request || request.state !== 'requested' || samePerson(...))`),
    // so a missing row is PMS_INDEPENDENT_REFUND_APPROVAL, never the
    // not-requested conflict reserved for the target lookup above.
    let request = repository
        .locked_request(&request_id)
        .await?
        .ok_or_else(|| {
            conflict(
                "PMS_INDEPENDENT_REFUND_APPROVAL",
                "A different PMS manager must approve the refund",
            )
        })?;
    // Retained TS gate (409): a non-requested row or the requester
    // approving their own refund is the same conflict, not a 403.
    if request.state != "requested" || same_person(actor, person_ids, &request.requested_by) {
        return Err(R::Error::from(conflict(
            "PMS_INDEPENDENT_REFUND_APPROVAL",
            "A different PMS manager must approve the refund",
        )));
    }
    require_online_accounting(&property.config_json)?;
    // Retained TS approve never reads the payment row: the Company-scoped
    // approval target already joined it, and the property load above proved
    // the actor's Company/branch scope. Re-reading the payment here would
    // only add a SELECT whose absence TS tolerates (its snapshot approves
    // from the request and property facts alone), so approval must not
    // depend on the payment row still being present.
    let parts = parse_parts(&request.allocations_json)?;
    let mut effects = PmsRefundEffects::default();
    if parts.is_empty() {
        // A legacy review row without reserved parts still needs the recovered
        // original unallocated receipt before Finance may approve it. The
        // retained TS gate scans the whole Property snapshot for that entry
        // (`records(s, 'entry').some(sourceKey ...)`), not only the stay
        // account's entries, so read the tagged receipt directly. Both tag
        // facts are SQL predicates (see `unallocated_receipt_entry`), so an
        // earlier allocated entry sharing the tag cannot mask it.
        let entries = repository
            .unallocated_receipt_entry(&property_id, &request.payment_id)
            .await?
            .into_iter()
            .collect::<Vec<_>>();
        require_unallocated_receipt(&parts, &entries, &request.payment_id)?;
    }
    let mut accounts: Vec<PmsRecord> = Vec::new();
    for part in &parts {
        let mut account = match accounts
            .iter()
            .position(|account| account.id == part.guest_account_id)
        {
            Some(index) => accounts.remove(index),
            None => repository
                .account(&property_id, &part.guest_account_id)
                .await?
                .ok_or_else(record_not_found)?,
        };
        if request.legacy_review {
            reserve_refund(&mut account, "advance", part.amount, &part.entry_id, now)?;
            // The reserve is its own version step; persist it before the
            // liability touch or the one-step CAS save below rejects it.
            repository.save_account(&account).await?;
        }
        let entry = apply_refund_liability(
            &mut account,
            part,
            &request.id,
            &property.business_date,
            &actor.user_id,
            now,
            &mut effects,
        )?;
        repository.save_account(&account).await?;
        accounts.push(account);
        repository.insert_entry(&property.id, &entry).await?;
    }
    repository
        .update_request(
            &request.id,
            "approved",
            Some(&actor.user_id),
            None,
            None,
            now,
        )
        .await?;
    repository
        .mark_payment_refund(
            &request.payment_id,
            "approved",
            None,
            Some(&actor.user_id),
            None,
            now,
        )
        .await?;
    Ok(PmsRefundOutcome {
        result: PmsRefundResult {
            id: request.id,
            state: "approved".to_owned(),
            amount_minor: Some(request.amount_minor),
            version: None,
        },
        effects: PmsRefundEffectsOut::from(effects),
    })
}

/// Company Finance review list. Branch and department workspaces see nothing.
pub async fn refunds_for_finance<R>(
    repository: &mut R,
    actor: &PmsBoardActor,
    now: i64,
) -> Result<Vec<PmsRefundFinanceRow>, R::Error>
where
    R: PmsRefundRepository,
{
    require_finance_scope(actor, now)?;
    if actor.branch_id.is_some() || actor.department_id.is_some() {
        return Ok(Vec::new());
    }
    let rows = repository.finance_rows(&actor.company_id).await?;
    if rows.len() > MAX_REFUND_ROWS {
        return Err(R::Error::from(unavailable(
            "PMS_REFUND_READ_LIMIT",
            "There are more refunds than this view can read.",
        )));
    }
    Ok(rows)
}

/// Settle approved provider refunds and post the PMS refund entries.
pub async fn settle_refund<R, P, M, G>(
    repository: &mut R,
    provider: &P,
    purchase: &G,
    mail: &M,
    request_id: &str,
    now: i64,
) -> Result<Vec<PmsRefundOutcome>, R::Error>
where
    R: PmsRefundRepository,
    P: PmsRefundProvider,
    M: PmsRefundMail,
    G: PmsRefundPurchaseGuard,
{
    let requests = repository.refundable_requests(request_id).await?;
    let mut outcomes = Vec::new();
    for request in requests {
        // Retained TS folds a missing payment row into the same conflict
        // (`if (!payment?.checkout_id)`): no row, a NULL checkout or an
        // empty checkout id all mean the provider session is unavailable.
        let payment = repository.payment_by_id(&request.payment_id).await?;
        let Some(payment) = payment.filter(|payment| {
            payment
                .checkout_id
                .as_deref()
                .is_some_and(|checkout| !checkout.is_empty())
        }) else {
            return Err(R::Error::from(conflict(
                "PMS_REFUND_PROVIDER_MISSING",
                "Original Checkout session is missing",
            )));
        };
        purchase
            .require_settle_existing(&payment.property_id, None, now)
            .await?;
        let mut provider_id = request.provider_id.clone();
        if provider_id.is_none() {
            let parts = parse_parts(&request.allocations_json)?;
            let promptpay = provider.promptpay(&payment).await?;
            let email = if promptpay {
                provider.guest_email(&payment).await?
            } else {
                String::new()
            };
            let key = format!("pms-refund-{}-{}", request.id, request.generation);
            let created = provider
                .create_refund(&payment, &request, &parts, promptpay, &email, &key)
                .await?;
            provider_id = Some(created.id.clone());
            repository
                .insert_attempt(&request.id, request.generation, &created.id, now)
                .await?;
            repository
                .bind_provider_refund(&request.id, &payment.id, &created.id, now)
                .await?;
        }
        let Some(refund_id) = provider_id else {
            return Err(R::Error::from(conflict(
                "PMS_REFUND_PROVIDER_MISSING",
                "Original Checkout session is missing",
            )));
        };
        let current = provider.provider_refund(&payment, &refund_id).await?;
        // Retained TS settle match: amount, currency when present, payment
        // metadata and request metadata when present must match. Any other
        // non-succeeded/non-failed status (e.g. Stripe `pending`) is not a
        // mismatch: it settles as `processing` below, exactly as the TS
        // `status !== 'succeeded'` branch does.
        if current.amount != request.amount_minor
            || current
                .currency
                .as_deref()
                .is_some_and(|currency| currency != "thb")
            || current.payment_id.as_deref() != Some(payment.id.as_str())
            || current
                .request_id
                .as_deref()
                .is_some_and(|request_id| request_id != request.id.as_str())
        {
            return Err(R::Error::from(conflict(
                "PMS_REFUND_PROVIDER_MISMATCH",
                "Refund amount or payment reference does not match",
            )));
        }
        if current.failed() {
            repository
                .update_request(
                    &request.id,
                    "failed",
                    None,
                    None,
                    Some("Provider refund failed; liability remains outstanding"),
                    now,
                )
                .await?;
            repository
                .mark_payment_refund(&payment.id, "failed", None, None, None, now)
                .await?;
            continue;
        }
        if !current.succeeded() {
            let state = if current.status == "requires_action" {
                "requires_action"
            } else {
                "processing"
            };
            repository
                .update_request(&request.id, state, None, None, None, now)
                .await?;
            continue;
        }
        let property = repository
            .property(&payment.property_id)
            .await?
            .ok_or_else(|| not_found(false))?;
        // Retained TS sets the write context inside the settle transaction
        // before the locked request re-read, so the entry writes below run
        // in the PMS write-scoped unit.
        repository.write_context().await?;
        // Retained TS folds a vanished locked row into the same state
        // conflict (`if (!current || !['processing', 'requires_action']
        // .includes(current.state))`), so a missing row is
        // PMS_REFUND_STATE, never a record-not-found.
        let current = repository
            .locked_request(&request.id)
            .await?
            .ok_or_else(|| conflict("PMS_REFUND_STATE", "Refund state changed"))?;
        if current.state == "succeeded" {
            continue;
        }
        if !matches!(current.state.as_str(), "processing" | "requires_action") {
            return Err(R::Error::from(conflict(
                "PMS_REFUND_STATE",
                "Refund state changed",
            )));
        }
        let mut effects = PmsRefundEffects::default();
        let mut parts = parse_parts(&current.allocations_json)?;
        if parts.is_empty() {
            // A legacy review row settles the recovered unallocated receipt.
            let account_id = repository
                .stay_account(&payment.property_id, &payment.reservation_id)
                .await?
                .ok_or_else(|| {
                    conflict(
                        "PMS_UNALLOCATED_RECEIPT_MISSING",
                        "Unallocated receipt requires recovery",
                    )
                })?;
            // Retained TS `.find` requires the tag and the unallocated
            // description together; both are SQL predicates on this read so
            // an allocated entry sharing the tag cannot mask the receipt.
            let receipt = repository
                .unallocated_receipt_entry(&payment.property_id, &payment.id)
                .await?
                .ok_or_else(|| {
                    conflict(
                        "PMS_UNALLOCATED_RECEIPT_MISSING",
                        "Unallocated receipt requires recovery",
                    )
                })?;
            parts.push(PmsRefundPart {
                stay_id: String::new(),
                guest_account_id: account_id,
                entry_id: receipt.id,
                amount: current.amount_minor,
            });
        }
        // Retained TS posts each settle entry through the engine, whose
        // `payment.refund_settle` case refuses to post without Finance
        // approval of the online liability accounts. A legacy row can reach
        // settle without the approve-time gate, so the posting step gates
        // here too — after the receipt resolution above, exactly where the
        // engine `need` runs inside the transaction.
        require_online_accounting(&property.config_json)?;
        for part in parts {
            let entry = apply_refund_settle(
                &part,
                &request.id,
                &refund_id,
                &property.business_date,
                "system:stripe",
                now,
                &mut effects,
            )?;
            repository
                .insert_entry(&payment.property_id, &entry)
                .await?;
        }
        repository
            .update_request(&request.id, "succeeded", None, None, None, now)
            .await?;
        repository
            .mark_payment_refund(&payment.id, "succeeded", None, None, None, now)
            .await?;
        mail.queue_refund(&payment.reservation_id, &payment.holding_slug, now)
            .await?;
        outcomes.push(PmsRefundOutcome {
            result: PmsRefundResult {
                id: request.id,
                state: "succeeded".to_owned(),
                amount_minor: Some(request.amount_minor),
                version: None,
            },
            effects: PmsRefundEffectsOut::from(effects),
        });
    }
    Ok(outcomes)
}

/// Recover the original unallocated receipt before Finance approves a legacy
/// refund review row. Never collects money again.
pub async fn recover_receipt<R, P, G>(
    repository: &mut R,
    provider: &P,
    purchase: &G,
    actor: &PmsBoardActor,
    request_id: &str,
    reason: &str,
    now: i64,
) -> Result<PmsRefundOutcome, R::Error>
where
    R: PmsRefundRepository,
    P: PmsRefundProvider,
    G: PmsRefundPurchaseGuard,
{
    actor.require_action("finance.approve", now)?;
    if actor.branch_id.is_some() || actor.department_id.is_some() || !recovery_reason(reason) {
        return Err(R::Error::from(invalid(
            "PMS_RECEIPT_RECOVERY_INPUT",
            "Use company Finance and enter a recovery reason",
        )));
    }
    let payment = repository
        .recovery_payment(request_id, &actor.company_id)
        .await?
        .ok_or_else(|| {
            conflict(
                "PMS_RECEIPT_RECOVERY_UNAVAILABLE",
                "Select an original unassigned payment awaiting Finance review",
            )
        })?;
    // Retained TS rejects `!found?.checkout_id`, so an empty checkout id
    // is unavailable too, not only a missing one.
    if payment.checkout_id.as_deref().is_none_or(str::is_empty) {
        return Err(R::Error::from(conflict(
            "PMS_RECEIPT_RECOVERY_UNAVAILABLE",
            "Select an original unassigned payment awaiting Finance review",
        )));
    }
    purchase
        .require_settle_existing(&payment.property_id, Some("finance.approve"), now)
        .await?;
    let verified = provider.receipt(&payment).await?;
    require_verified_receipt(&payment, &verified)?;
    // Retained TS loads the booking snapshot (the property) inside the
    // recovery transaction, after the provider receipt has been verified:
    // a mismatched receipt is PMS_PAYMENT_MISMATCH even when the property
    // row is gone, so the property load must not precede verification.
    let property = repository
        .property(&payment.property_id)
        .await?
        .ok_or_else(|| not_found(false))?;
    if property.company_id != actor.company_id {
        return Err(R::Error::from(not_found(false)));
    }
    repository.write_context().await?;
    // Retained TS recheck inside the transaction: lock the payment row and
    // refuse recovery if its status moved out of `refund_review` after the
    // provider facts were verified (the initial load is not a lock).
    if repository
        .payment_status_for_update(&payment.id)
        .await?
        .as_deref()
        != Some("refund_review")
    {
        return Err(R::Error::from(conflict(
            "PMS_PAYMENT_CHANGED",
            "Reload the original payment before recovery",
        )));
    }
    let mut effects = PmsRefundEffects::default();
    if let Some(existing) = repository
        .receipt_entry(&payment.property_id, &payment.id)
        .await?
    {
        let description = existing
            .data
            .get("description")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        if description != "payment.unallocated" {
            return Err(R::Error::from(conflict(
                "PMS_RECEIPT_RECOVERY_UNAVAILABLE",
                "Recover the original allocated receipt through its owner",
            )));
        }
        return Ok(PmsRefundOutcome {
            result: PmsRefundResult {
                id: request_id.to_owned(),
                state: "receipt_recovered".to_owned(),
                amount_minor: None,
                version: None,
            },
            effects: PmsRefundEffectsOut::default(),
        });
    }
    // Retained TS always targets the stay of the payment's reservation
    // (`records(s, 'stay').find(...)` in snapshot id order); the request's
    // allocations never redirect the recovered receipt to another account.
    let Some(guest_account_id) = repository
        .stay_account(&payment.property_id, &payment.reservation_id)
        .await?
    else {
        return Err(R::Error::from(conflict(
            "PMS_RECEIPT_TARGET_MISSING",
            "The original booking needs owner review",
        )));
    };
    // Retained TS posts the recovered receipt through the engine, whose
    // `payment.unallocated` case refuses to post without Finance approval
    // of the online liability accounts. The existing-receipt return above
    // posts nothing and stays ungated, matching the TS order.
    require_online_accounting(&property.config_json)?;
    let entry = apply_unallocated_receipt(
        &guest_account_id,
        &payment.id,
        payment.amount_minor,
        &verified.payment_intent_id,
        &property.business_date,
        "system:stripe",
        now,
        &mut effects,
    );
    repository
        .insert_entry(&payment.property_id, &entry)
        .await?;
    repository
        .append_reservation_history(
            &payment.property_id,
            &payment.reservation_id,
            &actor.user_id,
            &format!(
                "Recovered original unallocated receipt: {}",
                truncated_reason(reason)
            ),
            now,
        )
        .await?;
    repository
        .mark_receipt_recovered(
            &payment.id,
            &verified.payment_intent_id,
            verified.succeeded_at,
            now,
        )
        .await?;
    Ok(PmsRefundOutcome {
        result: PmsRefundResult {
            id: request_id.to_owned(),
            state: "receipt_recovered".to_owned(),
            amount_minor: Some(payment.amount_minor),
            version: None,
        },
        effects: PmsRefundEffectsOut::from(effects),
    })
}

/// Approve one retry only after the provider confirms the previous refund
/// failed or was cancelled. `person_ids` is the actor's retained IAM
/// linked-person snapshot for the `samePerson` independence gate (see
/// [`same_person`]).
pub async fn retry_refund<R, P, G>(
    repository: &mut R,
    provider: &P,
    purchase: &G,
    actor: &PmsBoardActor,
    person_ids: &[String],
    id: &str,
    reason: &str,
    now: i64,
) -> Result<PmsRefundResult, R::Error>
where
    R: PmsRefundRepository,
    P: PmsRefundProvider,
    G: PmsRefundPurchaseGuard,
{
    actor.require_action("pms.approve", now)?;
    if actor.department_id.is_some() || !recovery_reason(reason) {
        return Err(R::Error::from(invalid(
            "PMS_REFUND_RETRY_INPUT",
            "Use PMS and enter a recovery reason",
        )));
    }
    // Retained TS reads the Company-scoped request context first
    // (`refundRequestContext`): a missing row, another Company's payment or
    // a vanished payment row all fold into the same unavailable conflict.
    // The context read takes no lock, so none is held across the provider
    // verification below; the locked re-read after it stays authoritative.
    let context = repository
        .request_with_payment_context(id, &actor.company_id)
        .await?
        .ok_or_else(|| {
            conflict(
                "PMS_REFUND_RETRY_UNAVAILABLE",
                "An independent PMS reviewer must select a failed provider refund",
            )
        })?;
    let request = context.request;
    let property_id = context.property_id;
    let Some(provider_id) = request.provider_id.clone() else {
        return Err(R::Error::from(conflict(
            "PMS_REFUND_RETRY_UNAVAILABLE",
            "An independent PMS reviewer must select a failed provider refund",
        )));
    };
    // Retained TS gate (409): a non-failed row or the requester seeking a
    // retry of their own refund is the same conflict, not a 403.
    if request.state != "failed" || same_person(actor, person_ids, &request.requested_by) {
        return Err(R::Error::from(conflict(
            "PMS_REFUND_RETRY_UNAVAILABLE",
            "An independent PMS reviewer must select a failed provider refund",
        )));
    }
    purchase
        .require_settle_existing(&property_id, Some("pms.approve"), now)
        .await?;
    // The context join proved this payment exists in the actor's Company;
    // load its provider facts only now, for the verification call.
    let payment = repository
        .payment_by_id(&request.payment_id)
        .await?
        .ok_or_else(record_not_found)?;
    let provider_state = provider.provider_refund(&payment, &provider_id).await?;
    if !provider_state.failed() {
        return Err(R::Error::from(conflict(
            "PMS_REFUND_PROVIDER_PENDING",
            "Recover the current provider refund without creating another",
        )));
    }
    // Retained TS checks the workspace branch inside the retry transaction,
    // after the provider verification above; a branch mismatch is the 404
    // only once the provider has confirmed the failed refund.
    let property = repository
        .property(&property_id)
        .await?
        .ok_or_else(|| not_found(false))?;
    if property.company_id != actor.company_id
        || actor
            .branch_id
            .as_deref()
            .is_some_and(|branch| branch != property.branch_id)
    {
        return Err(R::Error::from(not_found(false)));
    }
    // Retained TS recheck: the locked row must still be the failed refund the
    // provider just confirmed; a concurrent change aborts the retry instead
    // of recording an attempt against the new state.
    let current = repository
        .locked_request(&request.id)
        .await?
        .ok_or_else(|| {
            conflict(
                "PMS_REFUND_CHANGED",
                "Refund changed; refresh before retrying",
            )
        })?;
    if current.state != "failed" || current.provider_id.as_deref() != Some(provider_id.as_str()) {
        return Err(R::Error::from(conflict(
            "PMS_REFUND_CHANGED",
            "Refund changed; refresh before retrying",
        )));
    }
    repository
        .insert_attempt(&request.id, current.generation, &provider_id, now)
        .await?;
    // Retained TS caps the whole recovery note at 500 characters.
    let note = format!(
        "Recovery approved by {}: {}",
        actor.user_id,
        ecma_trim(reason)
    );
    let note: String = note.chars().take(500).collect();
    repository
        .update_request(&request.id, "approved", None, None, Some(&note), now)
        .await?;
    repository
        .mark_payment_refund(&request.payment_id, "approved", None, None, None, now)
        .await?;
    Ok(PmsRefundResult {
        id: request.id,
        state: "approved".to_owned(),
        amount_minor: Some(request.amount_minor),
        version: None,
    })
}

/// Read the current guest-account refund facts (used by the approval view).
pub fn account_refund_facts(record: &PmsRecord) -> Result<PmsRefundAccount, BusinessError> {
    account_facts(record)
}
