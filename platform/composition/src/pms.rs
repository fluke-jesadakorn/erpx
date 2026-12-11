//! Native PMS room-board and front-desk HTTP assembly. Current Account/Holding
//! authority remains with the selected coordinator; owner ports supply the PMS
//! workspace, staff and package entitlement facts.
use crate::business_http::BusinessScopeSlugs;
use erpx_identity_access_server::public::{
    AccountPolicy, DeviceProof, RequestAudience,
    account_inbound_http::parse_inbound_account_request,
    effective_authority::{
        AuthorizedWorkContext, HoldingWorkAuthorizer, HoldingWorkSourcePreparation,
        WorkAuthorizationRequest,
    },
    work_context::{ExpectedWorkSelection, HoldingWorkspaceRequest, WorkScopeKind},
};
use erpx_pms_server::public::booking::{
    PgPmsBookingMailRepository, PmsBookingMailCipher, PmsBookingMailConfig,
    PmsBookingPurchaseGuard, PmsPublicBookingCheckoutFacts, PmsPublicBookingPaymentIntentFacts,
    PmsPublicBookingStripeReader, PublicBookingPaymentStatus, PublicQuoteResponse,
    booking_payment_status, public_quote,
};
use erpx_pms_server::public::front_desk::{
    PgPmsFrontDeskRead, PmsFrontDeskSelection, lock_front_desk_sources, pms_front_desk,
};
use erpx_pms_server::public::guest_account::{
    PgPmsGuestAccountRepository, PmsGuestAccountActor, PmsGuestAccountCommand,
    PmsGuestAccountHttpBackend, PmsGuestAccountHttpCommandRequest, PmsGuestAccountHttpContext,
    PmsGuestAccountHttpFuture, PmsGuestAccountHttpResponse, lock_guest_account_sources,
    pms_guest_account,
};
use erpx_pms_server::public::pms_http::{
    PmsHttpBackend, PmsHttpFrontDeskRequest, PmsHttpFuture, PmsHttpPublicQuoteRequest,
    PmsHttpReadRequest, PmsHttpRefundContextRequest, PmsHttpRefundRequest, PmsHttpResponse,
    PmsRefundContextSelection,
};
use erpx_finance_server::public::{
    FinanceActor, FinanceCollation, JournalAuthority, JournalDraft, JournalError, JournalLineInput,
    JournalStatus, PgJournalPreparation, PgJournalStore, embedded_currency_rules, prepare_journal,
};
use erpx_pms_server::public::refund::{
    PgPmsRefundRepository, PmsBoardFuture, PmsProviderReceipt, PmsProviderRefund, PmsRefundEffects,
    PmsRefundEffectsOut, PmsRefundMail, PmsRefundPart, PmsRefundPayment, PmsRefundProperty,
    PmsRefundProvider, PmsRefundPurchaseGuard, PmsRefundRepository, PmsRefundRequest,
    PmsRefundResult, PmsRefundSelection, approve_refund, recover_receipt, refunds_for_finance,
    request_refund, retry_refund, settle_refund,
};
use erpx_pms_server::public::stripe_refund::{
    PgPmsStripeRefundPurchaseGuard, PgPmsStripeRefundRepository, PmsStripeRefundEffectsPoster,
    PmsStripeRefundRepository, StripeRefundApproveFacts, approve_stripe_refund,
};
use erpx_pms_server::public::payment_status::{
    PgPmsPaymentStatusRead, PmsPaymentStatusFacts, PmsPaymentStatusHttpBackend,
    PmsPaymentStatusFuture, PmsPaymentStatusRequest, PmsPaymentStatusView,
    pms_payment_status,
};
use erpx_pms_server::public::report::{
    PgPmsReportRead, PmsReportEntries, PmsReportEntriesRequest, PmsReportHttpBackend,
    PmsReportHttpFuture, PmsReportHttpResponse, PmsReportRange, PmsReportRangeRequest,
    pms_range_report, pms_report_entries,
};
use erpx_pms_server::public::reservation::{
    PgPmsReservationRepository, PmsReservationActor, PmsReservationCommand,
    PmsReservationHttpBackend, PmsReservationHttpCommandRequest, PmsReservationHttpContext,
    PmsReservationHttpFuture, PmsReservationHttpResponse, lock_reservation_sources,
    pms_reservation,
};
use erpx_pms_server::public::room_board::{
    PgPmsBoardRead, PmsBoardActor, PmsBoardEntitlement, PmsBoardEntitlementPort, PmsBoardSelection,
    PmsStaff, PmsStaffDirectory, pms_room_board,
};
use erpx_pms_server::public::room_command::{
    PgPmsRoomCommandRepository, PmsRoomAssigneeScopePort, PmsRoomCommandActor,
    PmsRoomCommandHttpBackend, PmsRoomCommandHttpCommandRequest, PmsRoomCommandHttpContext,
    PmsRoomCommandHttpFuture, PmsRoomCommandHttpResponse, PmsRoomCommandInput,
    lock_room_command_sources, pms_room_command,
};
use erpx_pms_server::public::stay_room::{
    PgPmsStayRoomRepository, PmsStayRoomActor, PmsStayRoomCommand, PmsStayRoomEntitlement,
    PmsStayRoomEntitlementPort, PmsStayRoomHttpBackend, PmsStayRoomHttpCommandRequest,
    PmsStayRoomHttpContext, PmsStayRoomHttpFuture, PmsStayRoomHttpResponse, lock_stay_room_sources,
    pms_stay_room,
};
use erpx_pos_server::public::stripe::StripeMode;
use erpx_pos_server::public::stripe_provider::{
    StripeApiClient, StripeHttpMethod, StripeProviderPort, StripeProviderRequest,
};
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{
    PersistenceError, PgTransactionError, PgWorkFuture,
};
use erpx_platform_shared_server::public::{
    AssignmentId, BusinessError, Clock, CommandKey, CompanyId, FailureKind, HoldingId,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::{Connection, PgConnection};
use std::collections::BTreeMap;
use std::sync::Arc;

type Error = PgTransactionError<BusinessError>;

fn scope() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PMS_SCOPE_REQUIRED",
        "Choose the current authorized Company workspace.",
    )
}

fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_UNAVAILABLE",
        "The PMS workspace is unavailable.",
    )
}

/// Existing fail-closed code for refund actions whose verified provider
/// transport is not yet usable from composition (see `PmsRefundProviderImpl`).
fn refund_provider_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_REFUND_UNAVAILABLE",
        "The native Stripe refund provider is unavailable.",
    )
}

/// Fail-closed code for booking Stripe settlement reads whose configured
/// POS credential is absent for the attempt's mode (see
/// `PmsBookingStripeReaderImpl`); matches the owner port's unavailable code.
fn booking_stripe_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_STRIPE_UNAVAILABLE",
        "Booking payment status needs the Stripe reader port.",
    )
}

/// Existing fail-closed code for the refund mail queue (see
/// `PmsRefundMailImpl`).
fn refund_mail_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_REFUND_MAIL_UNAVAILABLE",
        "The native refund mail queue is unavailable.",
    )
}

fn refund_command_invalid() -> BusinessError {
    BusinessError::invalid(
        "PMS_REFUND_COMMAND_INVALID",
        "Use one bounded booking refund command.",
    )
}

fn refund_field<'a>(command: &'a Value, key: &str) -> Result<&'a str, BusinessError> {
    command
        .get(key)
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .ok_or_else(refund_command_invalid)
}

/// One refund outcome as HTTP data: the retained `{id,state,...}` result plus
/// the declarative Finance effects, which no sibling command in this module
/// posts yet (see `PmsService::refund`); the poster slice consumes them.
fn refund_outcome_value(result: &PmsRefundResult, effects: &PmsRefundEffectsOut) -> Value {
    let mut value = serde_json::to_value(result).unwrap_or(Value::Null);
    if let Value::Object(fields) = &mut value {
        let mut effects_value = serde_json::Map::new();
        effects_value.insert(
            "postings".into(),
            serde_json::to_value(&effects.postings).unwrap_or(Value::Null),
        );
        effects_value.insert(
            "documents".into(),
            serde_json::to_value(&effects.documents).unwrap_or(Value::Null),
        );
        fields.insert("effects".into(), Value::Object(effects_value));
    }
    value
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

#[derive(Clone, Copy)]
struct PmsSources;

impl HoldingWorkSourcePreparation for PmsSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move { lock_front_desk_sources(c).await })
    }
}

#[derive(Clone, Copy)]
struct PmsGuestAccountSources;

impl HoldingWorkSourcePreparation for PmsGuestAccountSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move { lock_guest_account_sources(c).await })
    }
}

#[derive(Clone, Copy)]
struct PmsReservationSources;

impl HoldingWorkSourcePreparation for PmsReservationSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move { lock_reservation_sources(c).await })
    }
}

#[derive(Clone, Copy)]
struct PmsRoomCommandSources;

impl HoldingWorkSourcePreparation for PmsRoomCommandSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move { lock_room_command_sources(c).await })
    }
}

/// Assignment-scope fact resolved by composition in the same serializable
/// snapshot as the PMS unit. The retained `readAssignments2` is a read-only
/// Identity fact; the PMS adapter never claims Identity authority.
struct PmsRoomAssigneeScope(bool);

impl PmsRoomAssigneeScopePort for PmsRoomAssigneeScope {
    type Error = BusinessError;
    fn assignee_in_scope<'a>(
        &'a mut self,
        _company_id: &'a str,
        _branch_id: &'a str,
        _assignee_id: &'a str,
        _now: i64,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, bool, Self::Error> {
        let allowed = self.0;
        Box::pin(async move { Ok(allowed) })
    }
}

#[derive(Clone, Copy)]
struct PmsStayRoomSources;

impl HoldingWorkSourcePreparation for PmsStayRoomSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move { lock_stay_room_sources(c).await })
    }
}

/// Commercial `pms.front-desk` settlement entitlement. The current runtime has
/// no enforced package document for PMS, so this preserves the retained
/// disabled contract instead of inventing a grant. A configured enforcement
/// mode must replace it through the Commercial capability-decision port.
struct PmsStayRoomEntitlementImpl;

impl PmsStayRoomEntitlementPort for PmsStayRoomEntitlementImpl {
    type Error = BusinessError;
    fn entitlement<'a>(
        &'a mut self,
        _company_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, PmsStayRoomEntitlement, Self::Error>
    {
        Box::pin(async {
            Ok(PmsStayRoomEntitlement {
                enforced: false,
                settle_existing_allowed: true,
            })
        })
    }
}

#[derive(Clone, Copy)]
struct PmsRefundSources;

/// Pre-snapshot fence for the booking-refund tables. The PMS owner exports
/// no `lock_refund_sources`, so composition takes the same reviewed fence
/// shape as `lock_stay_room_sources` (`SHARE ROW EXCLUSIVE ... NOWAIT` over
/// a serializable unit) across every table `PgPmsRefundRepository` touches;
/// NOWAIT contention maps to the caller-retryable
/// `PRE_SNAPSHOT_LOCK_CONTENDED`.
impl HoldingWorkSourcePreparation for PmsRefundSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move {
            if !c.is_in_transaction() {
                return Err(PersistenceError::new("PMS_REFUND_TRANSACTION_REQUIRED").into());
            }
            if sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
                .fetch_one(&mut *c)
                .await?
                != "serializable"
            {
                return Err(PersistenceError::new("PMS_REFUND_SERIALIZABLE_REQUIRED").into());
            }
            sqlx::query(
                "LOCK TABLE pms_properties,pms_records,pms_booking_payments,\
                 pms_booking_refund_requests,pms_booking_allocations,\
                 pms_booking_refund_attempts IN SHARE ROW EXCLUSIVE MODE NOWAIT",
            )
            .execute(&mut *c)
            .await
            .map_err(PersistenceError::pre_snapshot_lock_conflict)?;
            Ok(())
        })
    }
}

#[derive(Clone, Copy)]
struct PmsStripeRefundSources;

/// Pre-snapshot fence for the counter-Stripe refund tables. The PMS owner
/// exports no `lock_stripe_refund_sources`, so composition takes the same
/// reviewed fence shape as `PmsRefundSources` above (`SHARE ROW EXCLUSIVE
/// ... NOWAIT` over a serializable unit) across every table
/// `PgPmsStripeRefundRepository` touches (`pms_stripe_payments`,
/// `pms_properties`, `pms_records`); NOWAIT contention maps to the
/// caller-retryable `PRE_SNAPSHOT_LOCK_CONTENDED`.
impl HoldingWorkSourcePreparation for PmsStripeRefundSources {
    fn prepare<'c>(&'c self, c: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move {
            if !c.is_in_transaction() {
                return Err(PersistenceError::new("PMS_REFUND_TRANSACTION_REQUIRED").into());
            }
            if sqlx::query_scalar::<_, String>("SHOW transaction_isolation")
                .fetch_one(&mut *c)
                .await?
                != "serializable"
            {
                return Err(PersistenceError::new("PMS_REFUND_SERIALIZABLE_REQUIRED").into());
            }
            sqlx::query(
                "LOCK TABLE pms_properties,pms_records,pms_stripe_payments \
                 IN SHARE ROW EXCLUSIVE MODE NOWAIT",
            )
            .execute(&mut *c)
            .await
            .map_err(PersistenceError::pre_snapshot_lock_conflict)?;
            Ok(())
        })
    }
}

/// Settle-existing purchase guard for refund approval/settle/retry/recovery.
/// No enforced package document exists for this capability yet, so this
/// preserves the retained disabled contract
/// (`settle_existing_allowed: true`), exactly like
/// `PmsStayRoomEntitlementImpl`; a configured enforcement mode must replace
/// it through the Commercial capability-decision port.
struct PmsRefundPurchaseGuardImpl;

impl PmsRefundPurchaseGuard for PmsRefundPurchaseGuardImpl {
    fn require_settle_existing<'a>(
        &'a self,
        _property_id: &'a str,
        _permission: Option<&'a str>,
        _now: i64,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, (), BusinessError> {
        Box::pin(async move { Ok(()) })
    }
}

/// Refund mail queue. The retained `queue_booking_mail` semantics (one
/// sealed private-link mail written in the caller's unit) need a
/// `PmsBookingMailConfig` (secret/from/origin), an at-rest
/// `PmsBookingMailCipher` and the property id; `PmsService` holds none of
/// them and the trait carries only reservation/holding_slug, while the
/// refund repository already borrows the unit connection. Fail closed so a
/// settlement rolls back instead of dropping the guest notice silently.
/// Replacing this needs the booking-mail config/cipher composition slice.
struct PmsRefundMailImpl;

impl PmsRefundMail for PmsRefundMailImpl {
    fn queue_refund<'a>(
        &'a self,
        _reservation_id: &'a str,
        _holding_slug: &'a str,
        _now: i64,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, (), BusinessError> {
        Box::pin(async move { Err(refund_mail_unavailable()) })
    }
}

/// Stripe refund provider. No composition-usable PMS refund client exists
/// yet: the POS `StripeApiClient` transport is test-secret-only, POS-shaped
/// and behind an optional feature, and `PmsService` holds no Stripe secret
/// or client (its construction site is outside this slice), while the PMS
/// facts mapping (checkout session → PaymentIntent → latest charge
/// PromptPay, guest-email lookup, verified receipt time, publishable
/// metadata/idempotency) belongs to that provider adapter. Fail closed with
/// the existing unavailable code; never invent HTTP or a provider result.
struct PmsRefundProviderImpl;

impl PmsRefundProvider for PmsRefundProviderImpl {
    fn provider_refund<'a>(
        &'a self,
        _payment: &'a PmsRefundPayment,
        _refund_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, PmsProviderRefund, BusinessError>
    {
        Box::pin(async move { Err(refund_provider_unavailable()) })
    }

    fn create_refund<'a>(
        &'a self,
        _payment: &'a PmsRefundPayment,
        _request: &'a PmsRefundRequest,
        _part: &'a [PmsRefundPart],
        _promptpay: bool,
        _email: &'a str,
        _idempotency_key: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, PmsProviderRefund, BusinessError>
    {
        Box::pin(async move { Err(refund_provider_unavailable()) })
    }

    fn promptpay<'a>(
        &'a self,
        _payment: &'a PmsRefundPayment,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, bool, BusinessError> {
        Box::pin(async move { Err(refund_provider_unavailable()) })
    }

    fn receipt<'a>(
        &'a self,
        _payment: &'a PmsRefundPayment,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, PmsProviderReceipt, BusinessError>
    {
        Box::pin(async move { Err(refund_provider_unavailable()) })
    }

    fn guest_email<'a>(
        &'a self,
        _payment: &'a PmsRefundPayment,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, String, BusinessError> {
        Box::pin(async move { Err(refund_provider_unavailable()) })
    }
}

/// History purchase guard for booking payment-status reads (retained
/// `requirePurchase({purpose: "history"})`, `pms-booking.ts:663`). No
/// enforced package document exists for this capability yet, so this
/// preserves the retained disabled contract
/// (`settle_existing_allowed: true`), exactly like
/// `PmsRefundPurchaseGuardImpl` above; a configured enforcement mode must
/// replace it through the Commercial capability-decision port. Bound inline
/// at the booking-payment-status call site, like the refund guard at the
/// refund command site.
struct PmsBookingPurchaseGuardImpl;

impl PmsBookingPurchaseGuard for PmsBookingPurchaseGuardImpl {
    fn require_history<'a>(
        &'a self,
        _property_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, (), BusinessError> {
        Box::pin(async move { Ok(()) })
    }
}

/// Fail-closed code for a booking-mail payload that cannot be sealed or
/// opened under the retained TS envelope; mirrors the owner
/// `record_invalid` code for unreadable booking-mail facts.
fn booking_mail_cipher_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_BOOKING_RECORD_INVALID",
        "The booking mail payload could not be sealed safely.",
    )
}

/// At-rest booking-mail cipher matching the retained TS format exactly
/// (`pms-booking.ts:48-66`): AES-256-GCM, key
/// `sha256("pms-mail:" + BETTER_AUTH_SECRET)`, 12-byte random IV, the mail
/// id as AAD, and the `{"iv","body","tag"}` base64 envelope with the tag
/// split out of the sealed body — so a mail sealed by either runtime opens
/// in the other. Key material derives per construction from the same
/// retained env secret as `PmsService::booking_mail_config` and is never
/// stored at rest or logged. Bound inline at the booking-payment-status
/// call site, like the guard above and the refund guard at `:1519`.
struct PmsBookingMailCipherImpl {
    key: [u8; 32],
}

impl PmsBookingMailCipherImpl {
    /// Runtime cipher from the retained `BETTER_AUTH_SECRET`; absent or
    /// empty secret fails closed at the call site.
    fn from_env() -> Option<Self> {
        let secret = std::env::var("BETTER_AUTH_SECRET")
            .ok()
            .filter(|value| !value.is_empty())?;
        let mut key = [0u8; 32];
        key.copy_from_slice(&Sha256::digest(format!("pms-mail:{secret}").as_bytes()));
        Some(Self { key })
    }

    fn key(&self) -> Result<LessSafeKey, BusinessError> {
        Ok(LessSafeKey::new(
            UnboundKey::new(&AES_256_GCM, &self.key).map_err(|_| booking_mail_cipher_invalid())?,
        ))
    }
}

impl PmsBookingMailCipher for PmsBookingMailCipherImpl {
    fn protect(&self, mail_id: &str, plaintext: &str) -> Result<String, BusinessError> {
        let mut nonce = [0u8; 12];
        SecureRandom::fill(&SystemRandom::new(), &mut nonce)
            .map_err(|_| booking_mail_cipher_invalid())?;
        let mut sealed = plaintext.as_bytes().to_vec();
        self.key()?
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(mail_id.as_bytes()),
                &mut sealed,
            )
            .map_err(|_| booking_mail_cipher_invalid())?;
        let tag = sealed.split_off(sealed.len() - 16);
        Ok(serde_json::json!({
            "iv": STANDARD.encode(nonce),
            "body": STANDARD.encode(&sealed),
            "tag": STANDARD.encode(&tag),
        })
        .to_string())
    }

    fn unprotect(&self, mail_id: &str, sealed: &str) -> Result<String, BusinessError> {
        let envelope: Value =
            serde_json::from_str(sealed).map_err(|_| booking_mail_cipher_invalid())?;
        let field = |name: &str| {
            envelope
                .get(name)
                .and_then(Value::as_str)
                .ok_or_else(booking_mail_cipher_invalid)
        };
        let nonce_bytes =
            STANDARD.decode(field("iv")?).map_err(|_| booking_mail_cipher_invalid())?;
        let mut body =
            STANDARD.decode(field("body")?).map_err(|_| booking_mail_cipher_invalid())?;
        let tag = STANDARD.decode(field("tag")?).map_err(|_| booking_mail_cipher_invalid())?;
        if nonce_bytes.len() != 12 || tag.len() != 16 {
            return Err(booking_mail_cipher_invalid());
        }
        let nonce = <[u8; 12]>::try_from(nonce_bytes.as_slice())
            .map_err(|_| booking_mail_cipher_invalid())?;
        body.extend_from_slice(&tag);
        let plain = self
            .key()?
            .open_in_place(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(mail_id.as_bytes()),
                &mut body,
            )
            .map_err(|_| booking_mail_cipher_invalid())?;
        String::from_utf8(plain.to_vec()).map_err(|_| booking_mail_cipher_invalid())
    }
}

/// Real Stripe reader for booking payment settlement (retained session /
/// PaymentIntent reads and open-session expiry, `pms-booking.ts:680-692`).
/// Delegates to the POS `StripeApiClient` transport (the same client TS
/// `stripeCall` wraps) with the per-mode secret pair
/// (`POS_STRIPE_TEST_SECRET_KEY` / `POS_STRIPE_LIVE_SECRET_KEY`, cf.
/// `stripe-provider.ts:6-11`); a mode without a configured client fails
/// closed and mints no provider fact. The verified-time leg returns the
/// retained row value when known, otherwise fails closed: the POS client
/// path allowlist has no `events` read yet, so the retained
/// `payment_intent.succeeded` event lookup (`stripe-payment-time.ts:26-40`)
/// cannot run through it — extending that allowlist is the remaining slice.
struct PmsBookingStripeReaderImpl {
    test: Option<Arc<StripeApiClient>>,
    live: Option<Arc<StripeApiClient>>,
}

impl PmsBookingStripeReaderImpl {
    /// Runtime reader from the retained env pair, mirroring
    /// `PmsService::booking_mail_config`; either mode may be absent and
    /// then fails closed per attempt mode.
    fn from_env() -> Self {
        Self {
            test: std::env::var("POS_STRIPE_TEST_SECRET_KEY")
                .ok()
                .filter(|value| !value.is_empty())
                .and_then(|secret| StripeApiClient::test(secret).ok())
                .map(Arc::new),
            live: std::env::var("POS_STRIPE_LIVE_SECRET_KEY")
                .ok()
                .filter(|value| !value.is_empty())
                .and_then(|secret| StripeApiClient::live(secret).ok())
                .map(Arc::new),
        }
    }

    fn client(&self, livemode: bool) -> Option<&Arc<StripeApiClient>> {
        if livemode {
            self.live.as_ref()
        } else {
            self.test.as_ref()
        }
    }

    fn request(
        livemode: bool,
        method: StripeHttpMethod,
        path: String,
        account_id: &str,
        idempotency_key: Option<String>,
    ) -> StripeProviderRequest {
        StripeProviderRequest {
            mode: if livemode {
                StripeMode::Live
            } else {
                StripeMode::Test
            },
            method,
            path,
            account_id: Some(account_id.to_owned()),
            idempotency_key,
            form: vec![],
        }
    }
}

impl PmsPublicBookingStripeReader for PmsBookingStripeReaderImpl {
    fn checkout_session<'a>(
        &'a self,
        livemode: bool,
        account_id: &'a str,
        checkout_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<
        'a,
        PmsPublicBookingCheckoutFacts,
        BusinessError,
    > {
        let Some(client) = self.client(livemode).cloned() else {
            return Box::pin(async move { Err(booking_stripe_unavailable()) });
        };
        let request = Self::request(
            livemode,
            StripeHttpMethod::Get,
            format!("checkout/sessions/{checkout_id}"),
            account_id,
            None,
        );
        Box::pin(async move {
            let value = client.execute(&request).await?;
            Ok(PmsPublicBookingCheckoutFacts {
                payment_status: value
                    .get("payment_status")
                    .and_then(Value::as_str)
                    .ok_or_else(booking_stripe_unavailable)?
                    .to_owned(),
                status: value
                    .get("status")
                    .and_then(Value::as_str)
                    .ok_or_else(booking_stripe_unavailable)?
                    .to_owned(),
                payment_intent_id: value
                    .get("payment_intent")
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            })
        })
    }

    fn expire_checkout_session<'a>(
        &'a self,
        livemode: bool,
        account_id: &'a str,
        checkout_id: &'a str,
        payment_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, (), BusinessError> {
        let Some(client) = self.client(livemode).cloned() else {
            return Box::pin(async move { Err(booking_stripe_unavailable()) });
        };
        let request = Self::request(
            livemode,
            StripeHttpMethod::Post,
            format!("checkout/sessions/{checkout_id}/expire"),
            account_id,
            Some(format!("pms-expire-{payment_id}")),
        );
        Box::pin(async move {
            client.execute(&request).await?;
            Ok(())
        })
    }

    fn payment_intent<'a>(
        &'a self,
        livemode: bool,
        account_id: &'a str,
        intent_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<
        'a,
        PmsPublicBookingPaymentIntentFacts,
        BusinessError,
    > {
        let Some(client) = self.client(livemode).cloned() else {
            return Box::pin(async move { Err(booking_stripe_unavailable()) });
        };
        let request = Self::request(
            livemode,
            StripeHttpMethod::Get,
            format!("payment_intents/{intent_id}"),
            account_id,
            None,
        );
        Box::pin(async move {
            let value = client.execute(&request).await?;
            Ok(PmsPublicBookingPaymentIntentFacts {
                id: value
                    .get("id")
                    .and_then(Value::as_str)
                    .ok_or_else(booking_stripe_unavailable)?
                    .to_owned(),
                status: value
                    .get("status")
                    .and_then(Value::as_str)
                    .ok_or_else(booking_stripe_unavailable)?
                    .to_owned(),
                amount_received: value
                    .get("amount_received")
                    .and_then(Value::as_i64)
                    .ok_or_else(booking_stripe_unavailable)?,
                currency: value
                    .get("currency")
                    .and_then(Value::as_str)
                    .ok_or_else(booking_stripe_unavailable)?
                    .to_owned(),
                payment_id: value
                    .get("metadata")
                    .and_then(|metadata| metadata.get("pms_booking_payment_id"))
                    .and_then(Value::as_str)
                    .map(str::to_owned),
            })
        })
    }

    fn verified_payment_time<'a>(
        &'a self,
        _livemode: bool,
        _account_id: &'a str,
        _intent_id: &'a str,
        known: Option<i64>,
        _created_at: i64,
        _now: i64,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, i64, BusinessError> {
        Box::pin(async move {
            match known {
                Some(value) if value > 0 => Ok(value),
                _ => Err(BusinessError::new(
                    FailureKind::Conflict,
                    "PMS_SUCCESS_TIME_PENDING",
                    "Waiting for verified provider completion time",
                )),
            }
        })
    }
}

struct PmsStaffDirectoryImpl;

impl PmsStaffDirectory for PmsStaffDirectoryImpl {
    type Error = BusinessError;
    fn staff<'a>(
        &'a mut self,
        _company_id: &'a str,
        _branch_id: Option<&'a str>,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, Vec<PmsStaff>, Self::Error> {
        Box::pin(async { Ok(Vec::new()) })
    }
}

struct PmsEntitlementImpl;

impl PmsBoardEntitlementPort for PmsEntitlementImpl {
    type Error = BusinessError;
    fn entitlement<'a>(
        &'a mut self,
        _company_id: &'a str,
    ) -> erpx_pms_server::public::room_board::PmsBoardFuture<'a, PmsBoardEntitlement, Self::Error>
    {
        Box::pin(async {
            Ok(PmsBoardEntitlement {
                enforced: false,
                history_allowed: false,
            })
        })
    }
}

#[derive(Clone)]
pub struct PmsConfiguration {
    holding: HoldingId,
    company: CompanyId,
}

impl PmsConfiguration {
    pub fn new(holding: HoldingId, company: CompanyId) -> Self {
        Self { holding, company }
    }

    pub fn company(&self) -> &CompanyId {
        &self.company
    }
}

fn pms_actor(current: &AuthorizedWorkContext) -> Result<PmsBoardActor, BusinessError> {
    let selected = current.selection();
    let workspace = selected.workspace();
    Ok(PmsBoardActor {
        user_id: current.user_id().as_str().to_owned(),
        company_id: workspace.company_id.as_str().to_owned(),
        branch_id: workspace
            .branch_id
            .as_ref()
            .map(|value| value.as_str().to_owned()),
        department_id: workspace
            .department_id
            .as_ref()
            .map(|value| value.as_str().to_owned()),
        permissions: current.command_iam_metadata().permissions.clone(),
        modules: current.modules().to_vec(),
        expires_at: current.expires_at(),
    })
}

fn context(current: &AuthorizedWorkContext) -> Value {
    let selected = current.selection();
    let workspace = selected.workspace();
    let assignment = selected.assignment();
    serde_json::json!({
        "userId": current.user_id().as_str(),
        "holdingId": current.holding_id().as_str(),
        "companyId": workspace.company_id.as_str(),
        "branchId": workspace.branch_id.as_ref().map(|value| value.as_str()),
        "departmentId": workspace.department_id.as_ref().map(|value| value.as_str()),
        "branchSlug": workspace.branch_slug,
        "departmentSlug": workspace.department_slug,
        "assignmentId": assignment.id.as_str(),
        "assignmentVersion": assignment.version,
        "revision": selected.revision(),
        "role": assignment.role,
        "assignmentScopeKind": match assignment.scope_kind {
            WorkScopeKind::Holding => "holding",
            WorkScopeKind::Branch => "branch",
            WorkScopeKind::Department => "department",
        },
        "modules": current.modules(),
        "permissions": current.command_iam_metadata().permissions,
        "expiresAt": current.expires_at(),
    })
}

/// Real Finance poster for counter-Stripe refund approval effects (TS
/// `post`/`effects`, `application/pms.ts:1400-1434,1465-1466`): for each
/// posting, exactly one open Company period for the business date
/// (`PMS_PERIOD_CLOSED`), then a posted `pms` journal built from the
/// property config (`chartId`, `currency`, account resolution incl.
/// `onlineAccounting.refundPayable`, `minorToDecimal` scale-2 amounts,
/// branch/property/record dimensions), the PMS posting row (`pms_w074`)
/// and the command-assertion clear. Runs on the caller's connection, so
/// any failure rolls back the PMS writes. Approval effects carry no
/// documents/stock/sources (domain `PmsRefundEffects` postings only);
/// a document-bearing effect fails closed instead of being dropped.
struct PmsStripeRefundFinancePoster<C> {
    finance_actor: FinanceActor,
    clock: Arc<C>,
}

struct PmsStripeRefundJournalAuthority {
    actor: FinanceActor,
    draft: JournalDraft,
}

impl JournalAuthority for PmsStripeRefundJournalAuthority {
    type Error = PgTransactionError<JournalError>;

    async fn authorize(
        &mut self,
        actor: &FinanceActor,
        draft: &JournalDraft,
    ) -> Result<(), Self::Error> {
        let lines = draft.lines.len() == self.draft.lines.len()
            && draft.lines.iter().zip(&self.draft.lines).all(|(a, b)| {
                a.account_id == b.account_id
                    && a.debit == b.debit
                    && a.credit == b.credit
                    && a.description == b.description
                    && a.dimensions == b.dimensions
            });
        if actor != &self.actor
            || !lines
            || draft.chart_id != self.draft.chart_id
            || draft.period_id != self.draft.period_id
            || draft.entry_date != self.draft.entry_date
            || draft.currency != self.draft.currency
            || draft.fx_rate != self.draft.fx_rate
            || draft.memo != self.draft.memo
            || draft.source_type != self.draft.source_type
            || draft.source_id != self.draft.source_id
            || draft.is_opening
        {
            return Err(JournalError {
                kind: FailureKind::Forbidden,
                code: "PMS_FINANCE_BINDING_REQUIRED",
                message: "Use the currently authorized PMS posting.".into(),
            }
            .into());
        }
        Ok(())
    }
}

fn pms_journal_error(error: PgTransactionError<JournalError>) -> BusinessError {
    match error {
        PgTransactionError::Persistence(_) => refund_provider_unavailable(),
        PgTransactionError::Business(error) => {
            BusinessError::new(error.kind, error.code, "The PMS Finance posting was rejected.")
        }
    }
}

/// TS `minorToDecimal(value)` at scale 2 (`finance-money.ts:13`).
fn pms_minor_decimal(value: i64) -> String {
    let absolute = value.unsigned_abs();
    format!(
        "{}{}.{:02}",
        if value < 0 { "-" } else { "" },
        absolute / 100,
        absolute % 100
    )
}

/// TS account resolution (`pms.ts:1416`): cancellation fees and the online
/// liability accounts resolve outside `accounts`.
fn pms_posting_account(config: &Value, account: &str) -> Option<String> {
    let resolved = if account == "cancellationFee" {
        config.get("bookingFees").and_then(|value| value.get("account"))
    } else if account == "refundPayable" || account == "unallocated" {
        config.get("onlineAccounting").and_then(|value| value.get(account))
    } else {
        config.get("accounts").and_then(|value| value.get(account))
    };
    resolved
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

impl<C: Clock + Send + Sync + 'static> PmsStripeRefundEffectsPoster
    for PmsStripeRefundFinancePoster<C>
{
    fn post_effects<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a PmsBoardActor,
        property: &'a PmsRefundProperty,
        effects: &'a PmsRefundEffects,
        allocation_facts: &'a erpx_pms_server::public::stripe_refund::PmsRefundAllocationFacts,
    ) -> PmsBoardFuture<'a, (), BusinessError> {
        Box::pin(async move {
            if property.company_id != actor.company_id {
                return Err(scope());
            }
            // Approval returns postings only; TS `document` needs snapshot
            // guest/entry facts this port does not carry. Never drop one.
            if !effects.documents.is_empty() {
                return Err(refund_provider_unavailable());
            }
            let config: Value =
                serde_json::from_str(&property.config_json).map_err(|_| refund_provider_unavailable())?;
            let text = |key: &str| {
                config
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            };
            let chart_id = text("chartId").ok_or_else(refund_provider_unavailable)?;
            let currency = text("currency").ok_or_else(refund_provider_unavailable)?;
            for posting in &effects.postings {
                let periods: Vec<String> = sqlx::query_scalar(
                    "SELECT id FROM finance_periods WHERE company_id=$1 AND state='open' \
                     AND start_date<=$2 AND end_date>=$2 FOR SHARE",
                )
                .bind(actor.company_id.as_str())
                .bind(&posting.date)
                .bind(&posting.date)
                .fetch_all(&mut *connection)
                .await
                .map_err(|_| refund_provider_unavailable())?;
                if periods.len() != 1 {
                    return Err(BusinessError::new(
                        FailureKind::Conflict,
                        "PMS_PERIOD_CLOSED",
                        "An open accounting period is required for this business date.",
                    ));
                }
                let mut lines = Vec::with_capacity(posting.lines.len());
                for line in &posting.lines {
                    let account_id = pms_posting_account(&config, &line.account)
                        .ok_or_else(refund_provider_unavailable)?;
                    lines.push(JournalLineInput {
                        account_id,
                        description: Some(posting.source.clone()),
                        debit: pms_minor_decimal(line.debit),
                        credit: pms_minor_decimal(line.credit),
                        dimensions: Some(BTreeMap::from([
                            ("branchId".to_owned(), property.branch_id.clone()),
                            ("propertyId".to_owned(), property.id.clone()),
                            ("recordId".to_owned(), posting.record_id.clone()),
                        ])),
                    });
                }
                let draft = JournalDraft {
                    chart_id: chart_id.clone(),
                    period_id: periods.into_iter().next().unwrap_or_default(),
                    entry_date: posting.date.clone(),
                    currency: currency.clone(),
                    fx_rate: None,
                    is_opening: false,
                    memo: posting.source.clone(),
                    source_type: "pms".to_owned(),
                    source_id: Some(property.id.clone()),
                    lines,
                };
                let journal_key = uuid::Uuid::new_v4().to_string();
                let key =
                    CommandKey::new(journal_key.clone()).map_err(|_| refund_provider_unavailable())?;
                let rules = embedded_currency_rules().map_err(|_| refund_provider_unavailable())?;
                let collation =
                    FinanceCollation::english().map_err(|_| refund_provider_unavailable())?;
                let mut authority = PmsStripeRefundJournalAuthority {
                    actor: self.finance_actor.clone(),
                    draft: draft.clone(),
                };
                let plan = {
                    let mut ports = PgJournalPreparation::new(
                        connection,
                        &self.finance_actor,
                        &mut authority,
                        &*self.clock,
                        &rules,
                        &collation,
                    )
                    .map_err(pms_journal_error)?;
                    prepare_journal(
                        &mut ports,
                        &self.finance_actor,
                        &draft,
                        &key,
                        JournalStatus::Posted,
                    )
                    .await
                    .map_err(pms_journal_error)?
                };
                PgJournalStore::new(
                    self.finance_actor.holding_id.clone(),
                    self.finance_actor.company_id.clone(),
                    connection,
                )
                .persist(&plan)
                .await
                .map_err(pms_journal_error)?;
                sqlx::query(
                    "INSERT INTO pms_postings(id,property_id,source_key,record_id,journal_id,business_date) \
                     VALUES($1,$2,$3,$4,$5,$6)",
                )
                .bind(&journal_key)
                .bind(property.id.as_str())
                .bind(&posting.source)
                .bind(&posting.record_id)
                .bind(plan.journal_id())
                .bind(&posting.date)
                .execute(&mut *connection)
                .await
                .map_err(|_| refund_provider_unavailable())?;
                sqlx::query("DELETE FROM command_assertions WHERE command_id=$1")
                    .bind(&journal_key)
                    .execute(&mut *connection)
                    .await
                    .map_err(|_| refund_provider_unavailable())?;
            }
            // Allocation tail (TS `effects` tail + `syncAllocations`,
            // `pms.ts:1468-1470,1518-1574`): rebuild Finance allocations for
            // qualifying guests from opening balances and issued receipts,
            // after the postings above, on this same connection.
            use erpx_pms_server::public::stripe_refund::{
                PmsAllocationGuestData, PmsAllocationReceipt, plan_sync_allocations,
            };
            let has_effects =
                !effects.postings.is_empty() || !effects.documents.is_empty();
            if has_effects {
                let mut data: BTreeMap<String, PmsAllocationGuestData> = BTreeMap::new();
                for guest in &allocation_facts.guests {
                    let qualifies = guest.invoice_id.is_some()
                        || allocation_facts.entries.iter().any(|entry| {
                            entry.guest_account_id == guest.id
                                && entry.method == "opening"
                                && entry.kind == "charge"
                        });
                    if !qualifies {
                        continue;
                    }
                    let opening: Vec<(String, i64)> = sqlx::query_as::<_, (String, i64)>(
                        "SELECT b.finance_invoice_id,b.amount_minor \
                         FROM pms_import_balances b \
                         JOIN pms_records r ON r.id=b.entry_id AND r.property_id=b.property_id \
                         WHERE b.property_id=$1 AND r.data_json::jsonb->>'guestAccountId'=$2 \
                         AND b.pocket='due' AND b.finance_invoice_id IS NOT NULL \
                         ORDER BY b.source_key",
                    )
                    .bind(property.id.as_str())
                    .bind(&guest.id)
                    .fetch_all(&mut *connection)
                    .await
                    .map_err(|_| refund_provider_unavailable())?;
                    if guest.invoice_id.is_none() && opening.is_empty() {
                        continue;
                    }
                    let receipt_rows: Vec<(String, String)> =
                        sqlx::query_as::<_, (String, String)>(
                            "SELECT COALESCE(finance_id,id),snapshot_json FROM pms_documents \
                             WHERE property_id=$1 AND guest_account_id=$2 \
                             AND (kind='receipt' OR (kind='opening' AND finance_id IS NOT NULL)) \
                             ORDER BY created_at,id",
                        )
                        .bind(property.id.as_str())
                        .bind(&guest.id)
                        .fetch_all(&mut *connection)
                        .await
                        .map_err(|_| refund_provider_unavailable())?;
                    let mut receipts = Vec::with_capacity(receipt_rows.len());
                    for (document_id, snapshot_json) in receipt_rows {
                        let snapshot: Value = serde_json::from_str(&snapshot_json)
                            .map_err(|_| refund_provider_unavailable())?;
                        let Some(source) = snapshot
                            .get("entries")
                            .and_then(Value::as_array)
                            .and_then(|entries| entries.first())
                        else {
                            continue;
                        };
                        let (Some(entry_id), Some(kind)) = (
                            source.get("id").and_then(Value::as_str),
                            source.pointer("/data/kind").and_then(Value::as_str),
                        ) else {
                            continue;
                        };
                        receipts.push(PmsAllocationReceipt {
                            document_id,
                            entry_id: entry_id.to_owned(),
                            kind: kind.to_owned(),
                            total: source
                                .pointer("/data/total")
                                .and_then(Value::as_i64)
                                .unwrap_or(0),
                        });
                    }
                    data.insert(
                        guest.id.clone(),
                        PmsAllocationGuestData { opening, receipts },
                    );
                }
                let plans = plan_sync_allocations(allocation_facts, has_effects, &data)?;
                for plan in plans {
                    for target in plan.targets {
                        sqlx::query(
                            "DELETE FROM finance_allocations \
                             WHERE invoice_id=$1 AND company_id=$2",
                        )
                        .bind(&target.invoice_id)
                        .bind(actor.company_id.as_str())
                        .execute(&mut *connection)
                        .await
                        .map_err(|_| refund_provider_unavailable())?;
                        sqlx::query(
                            "UPDATE finance_invoices SET outstanding_minor=$1,\
                             base_outstanding_minor=$2,\
                             status=CASE WHEN $3=0 THEN 'paid' \
                             WHEN $4<total_minor THEN 'partially_paid' ELSE 'posted' END,\
                             version=version+1,updated_at=$5 WHERE id=$6 AND company_id=$7",
                        )
                        .bind(target.outstanding)
                        .bind(target.outstanding)
                        .bind(target.outstanding)
                        .bind(target.outstanding)
                        .bind(self.clock.now().get())
                        .bind(&target.invoice_id)
                        .bind(actor.company_id.as_str())
                        .execute(&mut *connection)
                        .await
                        .map_err(|_| refund_provider_unavailable())?;
                        for (payment_id, amount) in target.allocations {
                            sqlx::query(
                                "INSERT INTO finance_allocations(id,company_id,payment_id,\
                                 invoice_id,amount_minor,created_by,created_at) \
                                 VALUES($1,$2,$3,$4,$5,$6,$7)",
                            )
                            .bind(uuid::Uuid::new_v4().to_string())
                            .bind(actor.company_id.as_str())
                            .bind(&payment_id)
                            .bind(&target.invoice_id)
                            .bind(amount)
                            .bind(actor.user_id.as_str())
                            .bind(self.clock.now().get())
                            .execute(&mut *connection)
                            .await
                            .map_err(|_| refund_provider_unavailable())?;
                        }
                    }
                }
            }
            Ok(())
        })
    }
}

pub struct PmsService<C> {
    authorizer: Arc<HoldingWorkAuthorizer>,
    configuration: PmsConfiguration,
    clock: Arc<C>,
    booking_mail: Option<Arc<PmsBookingMailConfig>>,
}

impl<C: Clock + Send + Sync + 'static> PmsService<C> {
    pub fn new(
        authorizer: Arc<HoldingWorkAuthorizer>,
        configuration: PmsConfiguration,
        clock: Arc<C>,
    ) -> Self {
        Self {
            authorizer,
            configuration,
            clock,
            booking_mail: None,
        }
    }

    pub fn with_booking_mail_config(mut self, config: Arc<PmsBookingMailConfig>) -> Self {
        self.booking_mail = Some(config);
        self
    }

    /// Runtime booking-mail config from the retained env pair
    /// (`BETTER_AUTH_SECRET`/`RESEND_FROM`, cf. `pms-booking.ts`); the
    /// origin is the Holding's public URL supplied by the gateway.
    pub fn booking_mail_config(origin: String) -> Option<Arc<PmsBookingMailConfig>> {
        let secret = std::env::var("BETTER_AUTH_SECRET")
            .ok()
            .filter(|value| !value.is_empty())?;
        let from = std::env::var("RESEND_FROM")
            .ok()
            .filter(|value| !value.is_empty())?;
        Some(Arc::new(PmsBookingMailConfig::new(secret, from, origin)))
    }

    pub fn company(&self) -> &CompanyId {
        self.configuration.company()
    }

    fn access() -> WorkAuthorizationRequest {
        WorkAuthorizationRequest {
            permission: "pms.read".into(),
            module: Some("pms".into()),
            destination: "pms".into(),
            api: true,
        }
    }

    fn input<Input>(
        &self,
        input: Input,
    ) -> impl FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static
    where
        Input: FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static,
    {
        let company = self.configuration.company.clone();
        move || {
            let mut request = input()?;
            if request.company_id != company {
                return Err(scope());
            }
            request.mutation = false;
            Ok(request)
        }
    }

    /// Native PromptPay payment-status read on the caller's Holding unit.
    pub async fn payment_status(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        id: String,
    ) -> Result<PmsPaymentStatusView, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(move || Ok(selection)),
                Self::access(),
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let id = id.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        let facts = PmsPaymentStatusFacts {
                            company_id: company.as_str().to_owned(),
                            id,
                        };
                        let mut repository = PgPmsPaymentStatusRead::new(connection);
                        Ok(pms_payment_status(&facts, &mut repository).await?)
                    })
                },
            )
            .await
    }

    /// Native public-quote issuance on the caller's Holding unit. The
    /// booking-mail config is held as an `Arc` like the clock (the deferred
    /// executor requires a `Clone` closure) and bound at construction via
    /// `with_booking_mail_config`/`booking_mail_config`; fail closed when
    /// the runtime env pair is absent.
    pub async fn public_quote(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        property_id: String,
        raw: Value,
    ) -> Result<PublicQuoteResponse, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        let config = self.booking_mail.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(move || Ok(selection)),
                Self::access(),
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let config = config.clone();
                    let property_id = property_id.clone();
                    let raw = raw.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        let Some(config) = config else {
                            return Err(unavailable().into());
                        };
                        let mut repository = PgPmsBookingMailRepository::new(connection);
                        let now = clock.now().get();
                        public_quote(&mut repository, &config, &property_id, &raw, now).await
                    })
                },
            )
            .await
    }

    /// Native public booking payment-status read (and the settlement
    /// reconcile it drives) on the caller's Holding unit, mirroring
    /// `public_quote` above. The history guard, Stripe reader and
    /// booking-mail cipher are bound inline here exactly like the refund
    /// guard/provider/mail at the refund command site (`:1519` precedent):
    /// the guard preserves the retained disabled contract, the reader
    /// fails closed per mode without its configured credential, and the
    /// cipher derives from the same retained env secret as the booking-mail
    /// config. Fail closed when the runtime config/cipher env is absent.
    pub async fn booking_payment_status(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        token: String,
    ) -> Result<PublicBookingPaymentStatus, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        let config = self.booking_mail.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(move || Ok(selection)),
                Self::access(),
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let config = config.clone();
                    let token = token.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        let Some(config) = config else {
                            return Err(unavailable().into());
                        };
                        let Some(cipher) = PmsBookingMailCipherImpl::from_env() else {
                            return Err(unavailable().into());
                        };
                        let guard = PmsBookingPurchaseGuardImpl;
                        let stripe = PmsBookingStripeReaderImpl::from_env();
                        let mut repository = PgPmsBookingMailRepository::new(connection);
                        let now = clock.now().get();
                        booking_payment_status(
                            &mut repository,
                            &stripe,
                            &cipher,
                            &guard,
                            &config,
                            &token,
                            now,
                        )
                        .await
                    })
                },
            )
            .await
    }

    pub async fn read<Input>(
        &self,
        host: &str,
        proof: DeviceProof,
        input: Input,
        selection: PmsBoardSelection,
    ) -> Result<PmsHttpResponse, Error>
    where
        Input: FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static,
    {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(input),
                Self::access(),
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let selection = selection.clone();
                    let clock = clock.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        let actor = pms_actor(current)?;
                        let mut repository = PgPmsBoardRead::new(connection);
                        let mut staff = PmsStaffDirectoryImpl;
                        let mut entitlement = PmsEntitlementImpl;
                        let now = clock.now().get();
                        let data = pms_room_board(
                            &actor,
                            &selection,
                            &mut repository,
                            &mut staff,
                            &mut entitlement,
                            now,
                        )
                        .await?;
                        Ok(PmsHttpResponse {
                            data: data.value(),
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }

    pub async fn front_desk<Input>(
        &self,
        host: &str,
        proof: DeviceProof,
        input: Input,
        selection: PmsFrontDeskSelection,
    ) -> Result<PmsHttpResponse, Error>
    where
        Input: FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static,
    {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(input),
                Self::access(),
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let selection = selection.clone();
                    let clock = clock.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        let actor = pms_actor(current)?;
                        let mut repository = PgPmsFrontDeskRead::new(connection);
                        let mut entitlement = PmsEntitlementImpl;
                        let now = clock.now().get();
                        let data = pms_front_desk(
                            &actor,
                            &selection,
                            &mut repository,
                            &mut entitlement,
                            now,
                        )
                        .await?;
                        Ok(PmsHttpResponse {
                            data: data.value(),
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Native PMS refund request-context read (request + payment property,
    /// account and livemode) over the caller's owner connection. Read-only;
    /// no unit, lock or write. The mutation that consumes the context keeps
    /// its own permission and transaction in the caller.
    pub async fn refund_context<Input>(
        &self,
        host: &str,
        proof: DeviceProof,
        input: Input,
        selection: PmsRefundContextSelection,
    ) -> Result<PmsHttpResponse, Error>
    where
        Input: FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static,
    {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(input),
                Self::access(),
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let selection = selection.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        let mut repository = PgPmsRefundRepository::new(connection);
                        let refund_context = repository
                            .request_with_payment_context(
                                &selection.request_id,
                                company.as_str(),
                            )
                            .await?
                            .ok_or_else(|| {
                                BusinessError::new(
                                    FailureKind::NotFound,
                                    "PMS_REFUND_CONTEXT_ABSENT",
                                    "No such refund request for the current Company.",
                                )
                            })?;
                        Ok(PmsHttpResponse {
                            data: serde_json::to_value(&refund_context)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Apply one native booking-refund command (`request`, `approve`,
    /// `settle`, `retry`, `recover-receipt`, `finance`) over PMS-owned rows.
    /// The transport action/command were already bounded at ingress; the
    /// actor, Company scope, purchase guard and IAM linked-person snapshot
    /// (`command_iam_metadata().person_user_ids`, for the independent
    /// approval/retry `samePerson` gate) come from the authorized context,
    /// never from the command. `requestedBy` is likewise session-derived.
    /// The Stripe provider and refund mail ports fail closed (above), so
    /// settle/retry/recover-receipt roll back at the provider/mail step
    /// until their composition clients land. Declarative Finance effects
    /// are returned in the outcome data: no sibling command in this module
    /// posts them after commit yet, so posting them is the next slice.
    pub async fn refund(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        action: String,
        command: Value,
    ) -> Result<PmsHttpResponse, Error> {
        // Retained permission table (`operationPermission` / route gates):
        // refund.request is cashier work, approve/retry are PMS approval,
        // recovery is Finance approval, the finance list is Finance read.
        // HTTP settle has no retained actor (the TS path is the provider
        // worker), so it takes approver-grade PMS permission.
        let permission = match action.as_str() {
            "request" => "pms.cashier",
            "approve" | "settle" | "retry" => "pms.approve",
            "recover-receipt" => "finance.approve",
            "finance" => "finance.read",
            _ => return Err(refund_command_invalid().into()),
        };
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources(
                host,
                proof,
                selection,
                WorkAuthorizationRequest {
                    permission: permission.into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsRefundSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let action = action.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(Error::from(scope()));
                        }
                        current.require_permission(permission)?;
                        let actor = pms_actor(current)?;
                        let person_ids: Vec<String> = current
                            .command_iam_metadata()
                            .person_user_ids
                            .iter()
                            .map(|id| id.as_str().to_owned())
                            .collect();
                        let now = clock.now().get();
                        let guard = PmsRefundPurchaseGuardImpl;
                        let provider = PmsRefundProviderImpl;
                        let mail = PmsRefundMailImpl;
                        let mut repository = PgPmsRefundRepository::new(connection);
                        let data = match action.as_str() {
                            "request" => {
                                let wanted = command
                                    .get("wanted")
                                    .and_then(Value::as_array)
                                    .ok_or_else(refund_command_invalid)?;
                                let mut selections = Vec::with_capacity(wanted.len());
                                for part in wanted {
                                    selections.push(PmsRefundSelection {
                                        stay_id: refund_field(part, "stayId")?.to_owned(),
                                        amount: part
                                            .get("amount")
                                            .and_then(Value::as_i64)
                                            .filter(|amount| *amount > 0)
                                            .ok_or_else(refund_command_invalid)?,
                                    });
                                }
                                let request_id = command
                                    .get("requestId")
                                    .and_then(Value::as_str)
                                    .filter(|value| !value.is_empty())
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
                                let result = request_refund(
                                    &mut repository,
                                    refund_field(&command, "paymentId")?,
                                    refund_field(&command, "propertyId")?,
                                    &selections,
                                    refund_field(&command, "reason")?,
                                    &actor.user_id,
                                    &request_id,
                                    now,
                                )
                                .await?;
                                serde_json::to_value(&result)
                                    .map_err(|_| Error::from(unavailable()))?
                            }
                            "approve" => {
                                let outcome = approve_refund(
                                    &mut repository,
                                    &guard,
                                    &actor,
                                    &person_ids,
                                    refund_field(&command, "id")?,
                                    now,
                                )
                                .await?;
                                refund_outcome_value(&outcome.result, &outcome.effects)
                            }
                            "settle" => {
                                let outcomes = settle_refund(
                                    &mut repository,
                                    &provider,
                                    &guard,
                                    &mail,
                                    refund_field(&command, "id")?,
                                    now,
                                )
                                .await?;
                                Value::Array(
                                    outcomes
                                        .iter()
                                        .map(|outcome| {
                                            refund_outcome_value(&outcome.result, &outcome.effects)
                                        })
                                        .collect(),
                                )
                            }
                            "retry" => {
                                let result = retry_refund(
                                    &mut repository,
                                    &provider,
                                    &guard,
                                    &actor,
                                    &person_ids,
                                    refund_field(&command, "id")?,
                                    refund_field(&command, "reason")?,
                                    now,
                                )
                                .await?;
                                serde_json::to_value(&result)
                                    .map_err(|_| Error::from(unavailable()))?
                            }
                            "recover-receipt" => {
                                let outcome = recover_receipt(
                                    &mut repository,
                                    &provider,
                                    &guard,
                                    &actor,
                                    refund_field(&command, "id")?,
                                    refund_field(&command, "reason")?,
                                    now,
                                )
                                .await?;
                                refund_outcome_value(&outcome.result, &outcome.effects)
                            }
                            "finance" => {
                                let rows =
                                    refunds_for_finance(&mut repository, &actor, now).await?;
                                serde_json::to_value(&rows)
                                    .map_err(|_| Error::from(unavailable()))?
                            }
                            _ => return Err(Error::from(refund_command_invalid())),
                        };
                        Ok(PmsHttpResponse {
                            data,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Approve one requested counter-Stripe refund (TS
    /// `approvePmsStripeRefund`, `application/pms-stripe.ts:491-518`) over
    /// PMS-owned rows. The purchased unit is held across
    /// `approve_stripe_refund` and the effects post: `execute_with_sources`
    /// commits only when this closure returns `Ok`, so a poster failure
    /// rolls back the PMS writes exactly as TS `tx.persistEffects`
    /// (`pms-stripe.ts:512`, inside the approval transaction) rolling back
    /// on failure. The Rust service defers its PMS writes until after the
    /// accounting gate and returns the effects declaratively
    /// (`application/stripe_refund.rs:262-274`), so posting them here,
    /// before commit, is the only point where rollback still covers both.
    /// The purchase guard is the w220 `PgPmsStripeRefundPurchaseGuard`
    /// default (retained disabled contract until enforced facts are bound).
    /// The bound poster is the real Finance poster
    /// (`PmsStripeRefundFinancePoster` above): it posts each effect through
    /// the Finance journal on this same connection (TS `post`,
    /// `application/pms.ts:1400-1431`) before commit, so any failure —
    /// closed period, unresolvable account, journal/persist error — rolls
    /// back the PMS writes; empty effects are the TS no-op loops
    /// (`application/pms.ts:1432-1434,1465-1466`).
    pub async fn stripe_refund_approve(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        payment_id: String,
    ) -> Result<PmsHttpResponse, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources(
                host,
                proof,
                selection,
                WorkAuthorizationRequest {
                    permission: "pms.approve".into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsStripeRefundSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let payment_id = payment_id.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(Error::from(scope()));
                        }
                        current.require_permission("pms.approve")?;
                        let actor = pms_actor(current)?;
                        let person_ids: Vec<String> = current
                            .command_iam_metadata()
                            .person_user_ids
                            .iter()
                            .map(|id| id.as_str().to_owned())
                            .collect();
                        let now = clock.now().get();
                        let guard = PgPmsStripeRefundPurchaseGuard::default();
                        let finance_actor = FinanceActor {
                            user_id: current.user_id().clone(),
                            holding_id: current.holding_id().clone(),
                            company_id: company.clone(),
                            assignment_id: current.selection().assignment().id.clone(),
                        };
                        let mut poster = PmsStripeRefundFinancePoster {
                            finance_actor,
                            clock: clock.clone(),
                        };
                        let facts = StripeRefundApproveFacts {
                            company_id: company.as_str().to_owned(),
                            payment_id,
                        };
                        let mut repository = PgPmsStripeRefundRepository::new(connection);
                        let outcome = approve_stripe_refund(
                            &mut repository,
                            &guard,
                            &actor,
                            &person_ids,
                            &facts,
                            now,
                        )
                        .await?;
                        // The service resolves the property internally but
                        // returns only `{id,state}`; the poster needs the
                        // full property (TS snapshot property). Approval
                        // succeeded, so the locked reads must still resolve
                        // inside this same unit.
                        let property_id = repository
                            .approval_property(&facts.payment_id, company.as_str())
                            .await?
                            .ok_or_else(|| {
                                BusinessError::new(
                                    FailureKind::NotFound,
                                    "PMS_PAYMENT_NOT_FOUND",
                                    "Payment not found",
                                )
                            })?;
                        let property = repository
                            .property(&property_id)
                            .await?
                            .ok_or_else(|| {
                                BusinessError::new(
                                    FailureKind::NotFound,
                                    "PMS_NOT_FOUND",
                                    "Hotel not found in this workspace.",
                                )
                            })?;
                        drop(repository);
                        poster
                            .post_effects(
                                connection,
                                &actor,
                                &property,
                                &outcome.effects,
                                &outcome.allocation_facts,
                            )
                            .await?;
                        Ok(PmsHttpResponse {
                            data: serde_json::to_value(&outcome.result)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Apply one native `stay.assign`/`stay.move` command. Context selectors
    /// supplied by transport are compared with the retained Account selection;
    /// they never become authority. The commercial entitlement is the retained
    /// disabled contract until a package enforcement document exists.
    pub async fn stay_room(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        selected_context: PmsStayRoomHttpContext,
        key: CommandKey,
        command: PmsStayRoomCommand,
    ) -> Result<PmsStayRoomHttpResponse, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources(
                host,
                proof,
                selection,
                WorkAuthorizationRequest {
                    permission: "pms.frontdesk".into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsStayRoomSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let selected_context = selected_context.clone();
                    let key = key.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(Error::from(scope()));
                        }
                        current.require_permission("pms.frontdesk")?;
                        let selected = current.selection();
                        let workspace = selected.workspace();
                        let assignment = selected.assignment();
                        if selected_context.company_id != workspace.company_id.as_str()
                            || selected_context.branch_slug.as_deref()
                                != workspace.branch_slug.as_deref()
                            || selected_context.department_slug.as_deref()
                                != workspace.department_slug.as_deref()
                            || selected_context.assignment_id != assignment.id.as_str()
                            || selected_context.revision != selected.revision()
                            || selected_context.assignment_version != assignment.version
                        {
                            return Err(Error::from(BusinessError::new(
                                FailureKind::Conflict,
                                "WORK_CONTEXT_CHANGED",
                                "Your selected work context changed. Review the current workspace and role.",
                            )));
                        }
                        let actor = PmsStayRoomActor {
                            board: pms_actor(current)?,
                            assignment_id: assignment.id.as_str().to_owned(),
                            role: assignment.role.clone(),
                            revision: selected.revision(),
                            assignment_version: assignment.version,
                        };
                        let mut repository = PgPmsStayRoomRepository::new(connection);
                        let mut entitlement = PmsStayRoomEntitlementImpl;
                        let now = clock.now().get();
                        let result = pms_stay_room(
                            &actor,
                            &key,
                            &command,
                            &mut repository,
                            &mut entitlement,
                            now,
                        )
                        .await?;
                        Ok(PmsStayRoomHttpResponse {
                            data: serde_json::to_value(result)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Apply one native room/housekeeping command. Permission and People
    /// assignment scope follow the retained PMS operation table; the context
    /// selectors are compared with the retained Account selection and never
    /// become authority.
    pub async fn room_command(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        selected_context: PmsRoomCommandHttpContext,
        key: CommandKey,
        command: erpx_pms_server::public::room_command::PmsRoomCommand,
    ) -> Result<PmsRoomCommandHttpResponse, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        let permission = command.operation().permission();
        self.authorizer
            .execute_with_sources(
                host,
                proof,
                selection,
                WorkAuthorizationRequest {
                    permission: permission.into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsRoomCommandSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let selected_context = selected_context.clone();
                    let key = key.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(Error::from(scope()));
                        }
                        current.require_permission(permission)?;
                        let selected = current.selection();
                        let workspace = selected.workspace();
                        let assignment = selected.assignment();
                        if selected_context.company_id != workspace.company_id.as_str()
                            || selected_context.branch_slug.as_deref()
                                != workspace.branch_slug.as_deref()
                            || selected_context.department_slug.as_deref()
                                != workspace.department_slug.as_deref()
                            || selected_context.assignment_id != assignment.id.as_str()
                            || selected_context.revision != selected.revision()
                            || selected_context.assignment_version != assignment.version
                        {
                            return Err(Error::from(BusinessError::new(
                                FailureKind::Conflict,
                                "WORK_CONTEXT_CHANGED",
                                "Your selected work context changed. Review the current workspace and role.",
                            )));
                        }
                        let board = pms_actor(current)?;
                        let now = clock.now().get();
                        // Retained `readAssignments2`: the selected owner must be
                        // a current assignment for this company/branch. The read
                        // runs before the PMS repository borrows the connection
                        // and stays inside the same serializable snapshot.
                        let assignee_allowed = match &command.input {
                            PmsRoomCommandInput::TaskAssign { assignee_id, .. } => {
                                let branch = board.branch_id.as_deref().unwrap_or("");
                                sqlx::query_scalar::<_, i32>(
                                    "SELECT 1 FROM assignments \
                                     WHERE user_id=$1 AND company_id=$2 AND revoked_at IS NULL \
                                     AND valid_from<=$3 AND valid_until>$3 \
                                     AND (scope_kind='holding' OR (scope_kind='branch' AND scope_node_id=$4))",
                                )
                                .bind(assignee_id)
                                .bind(&board.company_id)
                                .bind(now)
                                .bind(branch)
                                .fetch_optional(&mut *connection)
                                .await?
                                .is_some()
                            }
                            _ => true,
                        };
                        let actor = PmsRoomCommandActor {
                            board,
                            assignment_id: assignment.id.as_str().to_owned(),
                            role: assignment.role.clone(),
                            revision: selected.revision(),
                            assignment_version: assignment.version,
                        };
                        let mut repository = PgPmsRoomCommandRepository::new(connection);
                        let mut scope = PmsRoomAssigneeScope(assignee_allowed);
                        let result = pms_room_command(
                            &actor,
                            &key,
                            &command,
                            &mut repository,
                            &mut scope,
                            now,
                        )
                        .await?;
                        Ok(PmsRoomCommandHttpResponse {
                            data: serde_json::to_value(result)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Native PMS range report (occupancy/ADR/RevPAR/flow/balances) over the
    /// caller's owner connection. Read-only; no unit, lock or write.
    pub async fn report_range<Input>(
        &self,
        host: &str,
        proof: DeviceProof,
        input: Input,
        selection: PmsReportRange,
    ) -> Result<PmsReportHttpResponse, Error>
    where
        Input: FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static,
    {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(input),
                WorkAuthorizationRequest {
                    permission: "pms.reports".into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let selection = selection.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        current.require_permission("pms.reports")?;
                        let actor = pms_actor(current)?;
                        let mut repository = PgPmsReportRead::new(connection);
                        let now = clock.now().get();
                        let data =
                            pms_range_report(&actor, &selection, &mut repository, now).await?;
                        Ok(PmsReportHttpResponse {
                            data: serde_json::to_value(data)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }

    /// Native PMS charge-entry history read for one property/business date.
    pub async fn report_entries<Input>(
        &self,
        host: &str,
        proof: DeviceProof,
        input: Input,
        selection: PmsReportEntries,
    ) -> Result<PmsReportHttpResponse, Error>
    where
        Input: FnOnce() -> Result<HoldingWorkspaceRequest, BusinessError> + Send + 'static,
    {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                self.input(input),
                WorkAuthorizationRequest {
                    permission: "pms.reports".into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let selection = selection.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        current.require_permission("pms.read")?;
                        current.require_permission("pms.reports")?;
                        let actor = pms_actor(current)?;
                        let mut repository = PgPmsReportRead::new(connection);
                        let now = clock.now().get();
                        let data =
                            pms_report_entries(&actor, &selection, &mut repository, now).await?;
                        Ok(PmsReportHttpResponse {
                            data: serde_json::to_value(data)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Apply one native staff reservation command (create/change/cancel).
    /// Public booking, payment providers, email delivery and Finance posting
    /// remain outside this owner slice.
    pub async fn reservation_command(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        selected_context: PmsReservationHttpContext,
        key: CommandKey,
        command: PmsReservationCommand,
    ) -> Result<PmsReservationHttpResponse, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        let permission = command.operation().permission();
        self.authorizer
            .execute_with_sources(
                host,
                proof,
                selection,
                WorkAuthorizationRequest {
                    permission: permission.into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsReservationSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let selected_context = selected_context.clone();
                    let key = key.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(Error::from(scope()));
                        }
                        current.require_permission(permission)?;
                        let selected = current.selection();
                        let workspace = selected.workspace();
                        let assignment = selected.assignment();
                        if selected_context.company_id != workspace.company_id.as_str()
                            || selected_context.branch_slug.as_deref()
                                != workspace.branch_slug.as_deref()
                            || selected_context.department_slug.as_deref()
                                != workspace.department_slug.as_deref()
                            || selected_context.assignment_id != assignment.id.as_str()
                            || selected_context.revision != selected.revision()
                            || selected_context.assignment_version != assignment.version
                        {
                            return Err(Error::from(BusinessError::new(
                                FailureKind::Conflict,
                                "WORK_CONTEXT_CHANGED",
                                "Your selected work context changed. Review the current workspace and role.",
                            )));
                        }
                        let actor = PmsReservationActor {
                            board: pms_actor(current)?,
                            assignment_id: assignment.id.as_str().to_owned(),
                            role: assignment.role.clone(),
                            revision: selected.revision(),
                            assignment_version: assignment.version,
                        };
                        let mut repository = PgPmsReservationRepository::new(connection);
                        let now = clock.now().get();
                        let result =
                            pms_reservation(&actor, &key, &command, &mut repository, now).await?;
                        Ok(PmsReservationHttpResponse {
                            data: serde_json::to_value(result)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
    /// Apply one native guest-account/charge command over PMS-owned rows.
    /// Journal posting, cash/card settlement, refunds and invoice issuance stay
    /// with their owner/provider ports and fail closed inside the domain.
    pub async fn guest_account(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        selected_context: PmsGuestAccountHttpContext,
        key: CommandKey,
        command: PmsGuestAccountCommand,
    ) -> Result<PmsGuestAccountHttpResponse, Error> {
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        let permission = command.operation().permission();
        self.authorizer
            .execute_with_sources(
                host,
                proof,
                selection,
                WorkAuthorizationRequest {
                    permission: permission.into(),
                    module: Some("pms".into()),
                    destination: "pms".into(),
                    api: true,
                },
                PmsGuestAccountSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let selected_context = selected_context.clone();
                    let key = key.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(Error::from(scope()));
                        }
                        current.require_permission(permission)?;
                        let selected = current.selection();
                        let workspace = selected.workspace();
                        let assignment = selected.assignment();
                        if selected_context.company_id != workspace.company_id.as_str()
                            || selected_context.branch_slug.as_deref()
                                != workspace.branch_slug.as_deref()
                            || selected_context.department_slug.as_deref()
                                != workspace.department_slug.as_deref()
                            || selected_context.assignment_id != assignment.id.as_str()
                            || selected_context.revision != selected.revision()
                            || selected_context.assignment_version != assignment.version
                        {
                            return Err(Error::from(BusinessError::new(
                                FailureKind::Conflict,
                                "WORK_CONTEXT_CHANGED",
                                "Your selected work context changed. Review the current workspace and role.",
                            )));
                        }
                        let actor = PmsGuestAccountActor {
                            board: pms_actor(current)?,
                            assignment_id: assignment.id.as_str().to_owned(),
                            role: assignment.role.clone(),
                            revision: selected.revision(),
                            assignment_version: assignment.version,
                        };
                        let mut repository = PgPmsGuestAccountRepository::new(connection);
                        let now = clock.now().get();
                        let result =
                            pms_guest_account(&actor, &key, &command, &mut repository, now).await?;
                        Ok(PmsGuestAccountHttpResponse {
                            data: serde_json::to_value(result)
                                .map_err(|_| Error::from(unavailable()))?,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
}

pub struct PmsBackend<C> {
    policy: Arc<AccountPolicy>,
    scopes: Arc<dyn BusinessScopeSlugs>,
    service: Arc<PmsService<C>>,
}

impl<C: Clock + Send + Sync + 'static> PmsBackend<C> {
    pub fn new(
        policy: Arc<AccountPolicy>,
        scopes: Arc<dyn BusinessScopeSlugs>,
        service: Arc<PmsService<C>>,
    ) -> Self {
        Self {
            policy,
            scopes,
            service,
        }
    }

    fn context(
        &self,
        headers: &HeaderMap,
    ) -> Result<(DeviceProof, HoldingWorkspaceRequest), BusinessError> {
        let inbound = parse_inbound_account_request(&self.policy, headers)?;
        if !matches!(inbound.audience(), RequestAudience::Holding { .. }) {
            return Err(not_found());
        }
        let (branch, department) = self.scopes.slugs(headers)?;
        Ok((
            inbound.into_proof(),
            HoldingWorkspaceRequest {
                company_id: self.service.company().clone(),
                branch_slug: branch,
                department_slug: department,
                expected: None,
                mutation: false,
            },
        ))
    }
}

impl<C: Clock + Send + Sync + 'static> PmsStayRoomHttpBackend for PmsBackend<C> {
    fn command<'a>(
        &'a self,
        request: PmsStayRoomHttpCommandRequest<'a>,
    ) -> PmsStayRoomHttpFuture<'a, PmsStayRoomHttpResponse> {
        Box::pin(async move {
            let (proof, mut selection) = self.context(request.headers)?;
            selection.mutation = true;
            selection.expected = Some(ExpectedWorkSelection {
                revision: request.context.revision,
                assignment_id: AssignmentId::new(request.context.assignment_id.clone())
                    .map_err(|_| {
                        BusinessError::new(
                            FailureKind::Conflict,
                            "WORK_CONTEXT_CHANGED",
                            "Your selected work context changed. Review the current workspace and role.",
                        )
                    })?,
                assignment_version: request.context.assignment_version,
            });
            self.service
                .stay_room(
                    request.host,
                    proof,
                    selection,
                    request.context,
                    request.key,
                    request.command,
                )
                .await
                .map_err(business)
        })
    }
}

impl<C: Clock + Send + Sync + 'static> PmsRoomCommandHttpBackend for PmsBackend<C> {
    fn command<'a>(
        &'a self,
        request: PmsRoomCommandHttpCommandRequest<'a>,
    ) -> PmsRoomCommandHttpFuture<'a, PmsRoomCommandHttpResponse> {
        Box::pin(async move {
            let (proof, mut selection) = self.context(request.headers)?;
            selection.mutation = true;
            selection.expected = Some(ExpectedWorkSelection {
                revision: request.context.revision,
                assignment_id: AssignmentId::new(request.context.assignment_id.clone())
                    .map_err(|_| {
                        BusinessError::new(
                            FailureKind::Conflict,
                            "WORK_CONTEXT_CHANGED",
                            "Your selected work context changed. Review the current workspace and role.",
                        )
                    })?,
                assignment_version: request.context.assignment_version,
            });
            self.service
                .room_command(
                    request.host,
                    proof,
                    selection,
                    request.context,
                    request.key,
                    request.command,
                )
                .await
                .map_err(business)
        })
    }
}

impl<C: Clock + Send + Sync + 'static> PmsGuestAccountHttpBackend for PmsBackend<C> {
    fn command<'a>(
        &'a self,
        request: PmsGuestAccountHttpCommandRequest<'a>,
    ) -> PmsGuestAccountHttpFuture<'a, PmsGuestAccountHttpResponse> {
        Box::pin(async move {
            let (proof, mut selection) = self.context(request.headers)?;
            selection.mutation = true;
            selection.expected = Some(ExpectedWorkSelection {
                revision: request.context.revision,
                assignment_id: AssignmentId::new(request.context.assignment_id.clone())
                    .map_err(|_| {
                        BusinessError::new(
                            FailureKind::Conflict,
                            "WORK_CONTEXT_CHANGED",
                            "Your selected work context changed. Review the current workspace and role.",
                        )
                    })?,
                assignment_version: request.context.assignment_version,
            });
            self.service
                .guest_account(
                    request.host,
                    proof,
                    selection,
                    request.context,
                    request.key,
                    request.command,
                )
                .await
                .map_err(business)
        })
    }
}

impl<C: Clock + Send + Sync + 'static> PmsReservationHttpBackend for PmsBackend<C> {
    fn command<'a>(
        &'a self,
        request: PmsReservationHttpCommandRequest<'a>,
    ) -> PmsReservationHttpFuture<'a, PmsReservationHttpResponse> {
        Box::pin(async move {
            let (proof, mut selection) = self.context(request.headers)?;
            selection.mutation = true;
            selection.expected = Some(ExpectedWorkSelection {
                revision: request.context.revision,
                assignment_id: AssignmentId::new(request.context.assignment_id.clone())
                    .map_err(|_| {
                        BusinessError::new(
                            FailureKind::Conflict,
                            "WORK_CONTEXT_CHANGED",
                            "Your selected work context changed. Review the current workspace and role.",
                        )
                    })?,
                assignment_version: request.context.assignment_version,
            });
            self.service
                .reservation_command(
                    request.host,
                    proof,
                    selection,
                    request.context,
                    request.key,
                    request.command,
                )
                .await
                .map_err(business)
        })
    }
}

impl<C: Clock + Send + Sync + 'static> PmsReportHttpBackend for PmsBackend<C> {
    fn range<'a>(
        &'a self,
        request: PmsReportRangeRequest<'a>,
    ) -> PmsReportHttpFuture<'a, PmsReportHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            self.service
                .report_range(
                    request.host,
                    proof,
                    move || Ok(selection),
                    request.selection,
                )
                .await
                .map_err(business)
        })
    }

    fn entries<'a>(
        &'a self,
        request: PmsReportEntriesRequest<'a>,
    ) -> PmsReportHttpFuture<'a, PmsReportHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            self.service
                .report_entries(
                    request.host,
                    proof,
                    move || Ok(selection),
                    request.selection,
                )
                .await
                .map_err(business)
        })
    }
}

impl<C: Clock + Send + Sync + 'static> PmsHttpBackend for PmsBackend<C> {
    fn read<'a>(&'a self, request: PmsHttpReadRequest<'a>) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            let board_selection = request.selection.clone();
            self.service
                .read(request.host, proof, move || Ok(selection), board_selection)
                .await
                .map_err(business)
        })
    }

    fn front_desk<'a>(
        &'a self,
        request: PmsHttpFrontDeskRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            let desk_selection = request.selection.clone();
            self.service
                .front_desk(request.host, proof, move || Ok(selection), desk_selection)
                .await
                .map_err(business)
        })
    }

    fn refund_context<'a>(
        &'a self,
        request: PmsHttpRefundContextRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            let context_selection = request.selection.clone();
            self.service
                .refund_context(request.host, proof, move || Ok(selection), context_selection)
                .await
                .map_err(business)
        })
    }

    fn refund<'a>(
        &'a self,
        request: PmsHttpRefundRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async move {
            let (proof, mut selection) = self.context(request.headers)?;
            selection.mutation = true;
            self.service
                .refund(
                    request.host,
                    proof,
                    selection,
                    request.action.to_owned(),
                    request.command,
                )
                .await
                .map_err(business)
        })
    }

    fn public_quote<'a>(
        &'a self,
        request: PmsHttpPublicQuoteRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            let result = self
                .service
                .public_quote(
                    request.host,
                    proof,
                    selection,
                    request.property_id.to_owned(),
                    request.raw,
                )
                .await
                .map_err(business)?;
            Ok(PmsHttpResponse {
                data: serde_json::json!({
                    "quote": result.quote,
                    "token": result.token,
                }),
                context: serde_json::json!({}),
            })
        })
    }
}

pub struct PmsPaymentStatusBackend<C> {
    policy: Arc<AccountPolicy>,
    scopes: Arc<dyn BusinessScopeSlugs>,
    service: Arc<PmsService<C>>,
}

impl<C: Clock + Send + Sync + 'static> PmsPaymentStatusBackend<C> {
    pub fn new(
        policy: Arc<AccountPolicy>,
        scopes: Arc<dyn BusinessScopeSlugs>,
        service: Arc<PmsService<C>>,
    ) -> Self {
        Self { policy, scopes, service }
    }

    fn context(
        &self,
        headers: &erpx_platform_runtime_server::public::http_support::HeaderMap,
    ) -> Result<(DeviceProof, HoldingWorkspaceRequest), BusinessError> {
        let inbound = parse_inbound_account_request(&self.policy, headers)?;
        if !matches!(inbound.audience(), RequestAudience::Holding { .. }) {
            return Err(not_found());
        }
        let (branch, department) = self.scopes.slugs(headers)?;
        Ok((
            inbound.into_proof(),
            HoldingWorkspaceRequest {
                company_id: self.service.company().clone(),
                branch_slug: branch,
                department_slug: department,
                expected: None,
                mutation: false,
            },
        ))
    }
}

impl<C: Clock + Send + Sync + 'static> PmsPaymentStatusHttpBackend
    for PmsPaymentStatusBackend<C>
{
    fn status<'a>(
        &'a self,
        request: PmsPaymentStatusRequest<'a>,
    ) -> PmsPaymentStatusFuture<'a, PmsPaymentStatusView, BusinessError> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            self.service
                .payment_status(request.host, proof, selection, request.facts.id)
                .await
                .map_err(business)
        })
    }
}

impl<C: Clock + Send + Sync + 'static> PmsPaymentStatusHttpBackend for PmsBackend<C> {
    fn status<'a>(
        &'a self,
        request: PmsPaymentStatusRequest<'a>,
    ) -> PmsPaymentStatusFuture<'a, PmsPaymentStatusView, BusinessError> {
        Box::pin(async move {
            let (proof, selection) = self.context(request.headers)?;
            self.service
                .payment_status(request.host, proof, selection, request.facts.id)
                .await
                .map_err(business)
        })
    }
}
