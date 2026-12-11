//! Native PMS room-board and front-desk HTTP ingress.
//!
//! Transport facts only: registered Host/Holding target, one bounded read
//! selection and business-error mapping. Normal Account session resolution,
//! selected Company/branch scope, the serializable unit, the People staff port
//! and the Commercial package entitlement remain composition responsibilities
//! behind [`PmsHttpBackend`].
use crate::domain::front_desk::PmsFrontDeskSelection;
use crate::domain::pms_workspace::{
    PmsWorkspaceChoicesKind, PmsWorkspaceListSection, PmsWorkspaceSelection, PmsWorkspaceView,
    invalid as workspace_invalid, valid_id_field,
};
use crate::domain::refund::{MAX_MONEY, MAX_REFUND_PARTS, PmsRefundContextSelection, valid_reason};
use crate::domain::room_board::{PmsBoardSection, PmsBoardSelection, cp_len, ecma_trim};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode,
    body::to_bytes,
    header,
    routing::{get, post},
    serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::{collections::BTreeMap, future::Future, pin::Pin, sync::Arc};

const QUERY_LIMIT: usize = 4 * 1024;

pub type PmsHttpFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct PmsHttpReadRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub selection: PmsBoardSelection,
}

pub struct PmsHttpFrontDeskRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub selection: PmsFrontDeskSelection,
}

/// One bare workspace read on the exact `/pms` path. Transport facts only:
/// the registered Holding target and the bounded workspace selection
/// (property, day-controls flag, view). Composition resolves the Account
/// session, Company scope, actor, package purchases and assembles the
/// retained workspace payload; this owner mints none of them.
pub struct PmsHttpWorkspaceRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub selection: PmsWorkspaceSelection,
}

/// One bare workspace command on the exact `/pms` path. Transport facts
/// only: the registered Holding target, the bounded `operation` name, the
/// bounded idempotency key already enforced at ingress and the JSON command
/// forwarded untouched. Guest-account operations are native on the separate
/// `/pms/guest-account` router and must never be claimed here.
pub struct PmsHttpWorkspaceCommandRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub operation: &'a str,
    pub idempotency_key: String,
    pub command: serde_json::Value,
}

pub struct PmsHttpRefundContextRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub selection: PmsRefundContextSelection,
}

/// One native booking-refund command. Transport facts only: the registered
/// Holding target, the validated action name and the bounded JSON command.
/// Composition resolves the Account session, Company scope, actor, purchase
/// guard, verified provider transport, mail queue and Finance journal/document
/// effect port; this owner mints none of them. The action allow-list here is a
/// transport guard, not an authority decision.
pub struct PmsHttpRefundRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub action: &'a str,
    pub command: serde_json::Value,
}

/// One unauthenticated public-booking quote request. Transport facts only:
/// the registered Holding target, the bounded `propertyId` and the `rooms`
/// value forwarded untouched for the backend pricing owner. The router checks
/// the browser origin; no Account session or staff permission is minted here.
pub struct PmsHttpPublicQuoteRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub property_id: &'a str,
    pub raw: serde_json::Value,
}

/// One unauthenticated public-booking offers request. Transport facts
/// only: the registered Holding target, the bounded `search` value
/// forwarded untouched for the backend pricing owner and the optional
/// bounded `propertyId` selector.
pub struct PmsHttpPublicOffersRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub search: serde_json::Value,
    pub property_id: Option<String>,
}

/// One unauthenticated public-booking payment-status poll. Transport
/// facts only: the registered Holding target and the bounded attempt
/// token (already capped at the native 200-char limit at ingress).
pub struct PmsHttpBookingPaymentStatusRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub attempt: String,
}

/// One booking-payment reconcile command (POS Stripe drain caller).
/// Transport facts only: the registered Holding target and the bounded
/// `paymentId` (already capped at the native 128-char limit at ingress).
pub struct PmsHttpBookingReconcileRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub payment_id: String,
}

/// One booking-payment drain command (Holding jobs caller). Transport
/// facts only: the registered Holding target; the command consumes no
/// field beyond the bounded empty body.
pub struct PmsHttpBookingDrainRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
}

/// One unauthenticated public reservation creation. Transport facts
/// only: the registered Holding target, the bounded `Idempotency-Key`
/// header and the JSON body forwarded untouched for the backend owner
/// (its request schema still gates every field).
pub struct PmsHttpCreateReservationRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub raw: serde_json::Value,
    pub idempotency_key: String,
}

/// One unauthenticated guest change/cancel quote. Transport facts only:
/// the registered Holding target, the presented management token
/// (already collapsed to empty by the ingress when oversized or
/// whitespace-bearing, exactly as the public route presents it), the
/// proposal kind and the JSON body forwarded untouched for the backend
/// owner (its item schema still gates every field).
pub struct PmsHttpPublicChangeQuoteRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub kind: &'a str,
    pub token: String,
    pub raw: serde_json::Value,
}

/// One unauthenticated guest change/cancel confirm. Transport facts
/// only: the presented token, the bounded signed proposal token and
/// the bounded `Idempotency-Key` header.
pub struct PmsHttpPublicChangeConfirmRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub kind: &'a str,
    pub token: String,
    pub proposal_token: String,
    pub idempotency_key: String,
}

/// One unauthenticated guest whole-booking cancel (the retained
/// composite over the cancel quote/confirm producers).
pub struct PmsHttpPublicCancelRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub token: String,
}

#[derive(Clone, Debug)]
pub struct PmsHttpResponse {
    /// Owner read data. The backend adds the validated current context.
    pub data: serde_json::Value,
    pub context: serde_json::Value,
}
impl PmsHttpResponse {
    pub fn value(self) -> serde_json::Value {
        serde_json::json!({"data": self.data, "context": self.context})
    }
}

/// Composition-owned Account session, scope and owner-unit adapter. The router
/// never mints a session, actor, Company, permission or staff label.
pub trait PmsHttpBackend: Send + Sync {
    fn read<'a>(&'a self, request: PmsHttpReadRequest<'a>) -> PmsHttpFuture<'a, PmsHttpResponse>;
    /// Front-desk reads are added without forcing an existing room-board
    /// backend to serve a queue it does not implement. Composition must opt in
    /// explicitly; the default fails closed.
    fn front_desk<'a>(
        &'a self,
        _request: PmsHttpFrontDeskRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_FRONT_DESK_UNAVAILABLE",
                "The native hotel front desk is unavailable.",
            ))
        })
    }
    /// Bare workspace reads (complete/dashboard/setup/report/choices/
    /// calendar/detail and the non-native list sections) on the exact
    /// `/pms` path. Rooms/housekeeping/front-desk list views never reach
    /// this method: the ingress refuses them and the native subpaths own
    /// them. Composition must opt in explicitly; the default fails closed.
    /// An in-crate Pg backend cannot supply this yet: the request carries
    /// no Account proof, Company scope or actor (composition's authorizer
    /// owns that execution), there is no Rust port assembling the
    /// selection views (dashboard/list/choices/calendar/detail/setup/
    /// report) or the cross-owner sections (branches, Finance
    /// accounts/charts/parties/ledger, Commerce products/warehouses,
    /// staff assignments), and the room-board projection renders those
    /// sections empty, so serving it here would degrade the retained TS
    /// payload. Composition opts in once those ports exist behind its
    /// authorizer-bound unit.
    fn workspace<'a>(
        &'a self,
        _request: PmsHttpWorkspaceRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_WORKSPACE_UNAVAILABLE",
                "The native Hotel workspace is unavailable.",
            ))
        })
    }
    /// Bare workspace commands on the exact `/pms` path. The default fails
    /// closed for every operation. Composition may opt in only for branches
    /// it can mirror exactly; the retained blockers stay lead-owned:
    /// guest-account operations (native on `/pms/guest-account`),
    /// `charge.import_pos` (TS-internal rejection), attachment-bearing and
    /// department/beta commands (TS exact errors), and every
    /// `refund.*`/`booking.save` effect behind the published-booking flags.
    fn workspace_command<'a>(
        &'a self,
        _request: PmsHttpWorkspaceCommandRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_WORKSPACE_COMMAND_UNAVAILABLE",
                "The native Hotel workspace command is unavailable.",
            ))
        })
    }
    /// Refund request-context reads are added without forcing an existing
    /// room-board backend to serve a queue it does not implement.
    /// Composition must opt in explicitly; the default fails closed.
    fn refund_context<'a>(
        &'a self,
        _request: PmsHttpRefundContextRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_REFUND_CONTEXT_UNAVAILABLE",
                "The native refund request context is unavailable.",
            ))
        })
    }
    /// Booking-refund commands (request/approve/settle/retry/recover/finance)
    /// run the native refund orchestration. Composition posts the returned
    /// declarative Finance postings and refund documents after the owner unit
    /// commits. For `approve` and `retry`, composition passes the actor's IAM
    /// linked-person snapshot (`command_iam_metadata().person_user_ids`) to
    /// the owner so the independent-approval gate matches the retained TS
    /// `samePerson` rule. The default fails closed until a backend opts in
    /// explicitly.
    fn refund<'a>(
        &'a self,
        _request: PmsHttpRefundRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_REFUND_UNAVAILABLE",
                "The native booking refund is unavailable.",
            ))
        })
    }
    /// Public-booking quote issuance. Composition opts in explicitly by
    /// binding the owner unit and the booking-mail config; the default fails
    /// closed until a backend does so.
    fn public_quote<'a>(
        &'a self,
        _request: PmsHttpPublicQuoteRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_PUBLIC_QUOTE_UNAVAILABLE",
                "The native public booking quote is unavailable.",
            ))
        })
    }
    /// Public-booking offers (availability). Composition opts in
    /// explicitly; the default fails closed until a backend does so.
    fn public_offers<'a>(
        &'a self,
        _request: PmsHttpPublicOffersRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_PUBLIC_OFFERS_UNAVAILABLE",
                "The native public booking offers are unavailable.",
            ))
        })
    }
    /// Public-booking payment-status poll (settlement reconcile plus
    /// status read). Composition opts in explicitly; the default fails
    /// closed until a backend does so.
    fn booking_payment_status<'a>(
        &'a self,
        _request: PmsHttpBookingPaymentStatusRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_BOOKING_PAYMENT_STATUS_UNAVAILABLE",
                "The native booking payment status is unavailable.",
            ))
        })
    }
    /// Booking-payment reconcile by payment id (POS Stripe drain
    /// caller; settlement outcome `{status, paid}`). Composition opts
    /// in explicitly; the default fails closed until a backend does so.
    fn reconcile_booking_payment<'a>(
        &'a self,
        _request: PmsHttpBookingReconcileRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_BOOKING_RECONCILE_UNAVAILABLE",
                "The native booking payment reconcile is unavailable.",
            ))
        })
    }
    /// Booking-payment drain turn (Holding jobs caller; outcome
    /// `{reconciled, reconcileFailed, refundsProcessed, refundsFailed}`).
    /// Composition opts in explicitly; the default fails closed until a
    /// backend does so.
    fn drain_booking_payments<'a>(
        &'a self,
        _request: PmsHttpBookingDrainRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_BOOKING_DRAIN_UNAVAILABLE",
                "The native booking payment drain is unavailable.",
            ))
        })
    }
    /// Public reservation creation. Composition opts in explicitly;
    /// the default fails closed until a backend does so.
    fn create_reservation<'a>(
        &'a self,
        _request: PmsHttpCreateReservationRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_PUBLIC_RESERVATION_UNAVAILABLE",
                "The native public reservation creation is unavailable.",
            ))
        })
    }
    /// Guest change/cancel quote issuance. Composition opts in
    /// explicitly; the default fails closed until a backend does so.
    fn public_change_quote<'a>(
        &'a self,
        _request: PmsHttpPublicChangeQuoteRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_PUBLIC_CHANGE_QUOTE_UNAVAILABLE",
                "The native public booking change quote is unavailable.",
            ))
        })
    }
    /// Guest change/cancel confirm. Composition opts in explicitly;
    /// the default fails closed until a backend does so.
    fn public_change_confirm<'a>(
        &'a self,
        _request: PmsHttpPublicChangeConfirmRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_PUBLIC_CHANGE_CONFIRM_UNAVAILABLE",
                "The native public booking change confirm is unavailable.",
            ))
        })
    }
    /// Guest whole-booking cancel composite. Composition opts in
    /// explicitly; the default fails closed until a backend does so.
    fn public_cancel<'a>(
        &'a self,
        _request: PmsHttpPublicCancelRequest<'a>,
    ) -> PmsHttpFuture<'a, PmsHttpResponse> {
        Box::pin(async {
            Err(BusinessError::new(
                FailureKind::Unavailable,
                "PMS_PUBLIC_CANCEL_UNAVAILABLE",
                "The native public booking cancel is unavailable.",
            ))
        })
    }
}

pub struct PmsHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding, for example
    /// `https://acme.jesadakorn.com`.
    pub origin: String,
    pub backend: Arc<dyn PmsHttpBackend>,
}

struct PmsHttpState {
    targets: BTreeMap<(String, String), PmsHttpTarget>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_BOARD_REQUEST_INVALID",
        "Use one bounded room board selection.",
    )
}
fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(malformed());
    }
    first
        .map(|value| value.to_str().map_err(|_| malformed()))
        .transpose()
}
fn valid_origin(origin: &str) -> bool {
    origin.strip_prefix("https://").is_some_and(|rest| {
        let (host, port) = match rest.rsplit_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (rest, None),
        };
        !host.is_empty()
            && !host
                .bytes()
                .any(|byte| matches!(byte, b'/' | b'?' | b'#' | b'@' | b':'))
            && port.is_none_or(|port| {
                (1..=5).contains(&port.len())
                    && port.bytes().all(|byte| byte.is_ascii_digit())
                    && port.parse::<u16>().is_ok_and(|value| value > 0)
            })
    })
}
fn status(kind: FailureKind) -> StatusCode {
    match kind {
        FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY,
        FailureKind::Unauthenticated => StatusCode::UNAUTHORIZED,
        FailureKind::Forbidden => StatusCode::FORBIDDEN,
        FailureKind::NotFound => StatusCode::NOT_FOUND,
        FailureKind::Conflict => StatusCode::CONFLICT,
        FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
    }
}
fn error_response(error: BusinessError) -> Response {
    (
        status(error.kind),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}
fn bounded(body: serde_json::Value) -> Response {
    let mut response = (StatusCode::OK, Json(body)).into_response();
    for (name, value) in [
        (header::CACHE_CONTROL, "private, no-store"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
    ] {
        response
            .headers_mut()
            .insert(name, HeaderValue::from_static(value));
    }
    response
}
fn target<'a>(
    state: &'a PmsHttpState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a PmsHttpTarget, BusinessError> {
    let host = unique_header(headers, header::HOST)?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)
}
fn hex(value: u8) -> Option<u8> {
    match value {
        b'0'..=b'9' => Some(value - b'0'),
        b'a'..=b'f' => Some(value - b'a' + 10),
        b'A'..=b'F' => Some(value - b'A' + 10),
        _ => None,
    }
}
fn percent_decode(value: &str) -> Result<String, BusinessError> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let high = bytes.get(index + 1).copied().and_then(hex);
            let low = bytes.get(index + 2).copied().and_then(hex);
            let (Some(high), Some(low)) = (high, low) else {
                return Err(malformed());
            };
            out.push(high * 16 + low);
            index += 3;
        } else if bytes[index] == b'+' {
            out.push(b' ');
            index += 1;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).map_err(|_| malformed())
}

fn id(value: &str, code: &'static str) -> Result<String, BusinessError> {
    // Retained `idField` measures Unicode scalars (Zod 4.6.7), matching
    // the domain `cp_len` rule. `RecordId` is byte-capped and would reject
    // non-ASCII ids the domain accepts.
    if value.is_empty() || cp_len(value) > 200 || value.chars().any(char::is_control) {
        return Err(BusinessError::invalid(
            code,
            "Use a valid bounded identifier.",
        ));
    }
    Ok(value.to_owned())
}

fn selection(request: &Request) -> Result<PmsBoardSelection, BusinessError> {
    let Some(query) = request.uri().query() else {
        return Ok(PmsBoardSelection::default());
    };
    if query.len() > QUERY_LIMIT {
        return Err(malformed());
    }
    let mut parsed = PmsBoardSelection::default();
    let mut seen = std::collections::BTreeSet::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = percent_decode(name)?;
        let value = percent_decode(value)?;
        if !seen.insert(name.clone()) {
            return Err(malformed());
        }
        match name.as_str() {
            "property" => parsed.property_id = Some(id(&value, "PMS_BOARD_REQUEST_INVALID")?),
            "section" => {
                parsed.section = PmsBoardSection::parse(&value).ok_or_else(malformed)?;
            }
            "status" => parsed.status = value,
            "q" => parsed.q = value,
            "building" => parsed.building = value,
            "floor" => parsed.floor = value,
            "typeId" => {
                parsed.type_id = if value.is_empty() { None } else { Some(value) };
            }
            "page" => {
                parsed.page = value.parse::<u32>().map_err(|_| malformed())?;
            }
            "selectedId" => {
                parsed.selected_id = Some(id(&value, "PMS_BOARD_REQUEST_INVALID")?);
            }
            "from" => {
                parsed.from = if value.is_empty() { None } else { Some(value) };
            }
            "to" => {
                parsed.to = if value.is_empty() { None } else { Some(value) };
            }
            _ => return Err(malformed()),
        }
    }
    parsed.normalize();
    parsed.validate()?;
    Ok(parsed)
}

fn front_desk_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_FRONT_DESK_REQUEST_INVALID",
        "Use one bounded front-desk selection.",
    )
}

fn refund_context_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_REFUND_CONTEXT_REQUEST_INVALID",
        "Use one bounded refund request selection.",
    )
}

fn refund_context_selection(request: &Request) -> Result<PmsRefundContextSelection, BusinessError> {
    let Some(query) = request.uri().query() else {
        return Err(refund_context_malformed());
    };
    if query.len() > QUERY_LIMIT {
        return Err(refund_context_malformed());
    }
    let mut parsed = PmsRefundContextSelection::default();
    let mut seen = std::collections::BTreeSet::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = percent_decode(name).map_err(|_| refund_context_malformed())?;
        let value = percent_decode(value).map_err(|_| refund_context_malformed())?;
        if !seen.insert(name.clone()) {
            return Err(refund_context_malformed());
        }
        match name.as_str() {
            "request" => {
                parsed.request_id = id(&value, "PMS_REFUND_CONTEXT_REQUEST_INVALID")?;
            }
            _ => return Err(refund_context_malformed()),
        }
    }
    parsed.validate().map_err(|_| refund_context_malformed())?;
    Ok(parsed)
}

const BODY_LIMIT: usize = 256 * 1024;
/// Actions accepted by the native refund command ingress. This is a transport
/// allow-list; the actor's permission and Company scope are composition-owned.
pub const REFUND_ACTIONS: &[&str] = &[
    "request",
    "approve",
    "settle",
    "retry",
    "recover-receipt",
    "finance",
];

fn refund_command_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_REFUND_COMMAND_INVALID",
        "Use one bounded booking refund command.",
    )
}

fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin.",
    )
}

fn cmd_id(value: &serde_json::Value, key: &str) -> Result<(), BusinessError> {
    let raw = value
        .get(key)
        .and_then(serde_json::Value::as_str)
        .ok_or_else(refund_command_malformed)?;
    id(raw, "PMS_REFUND_COMMAND_INVALID")?;
    Ok(())
}

fn cmd_reason(value: &serde_json::Value, recovery: bool) -> Result<(), BusinessError> {
    let raw = value
        .get("reason")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(refund_command_malformed)?;
    if !valid_reason(raw) || (recovery && cp_len(ecma_trim(raw)) < 3) {
        return Err(refund_command_malformed());
    }
    Ok(())
}

fn cmd_now(value: &serde_json::Value) -> Result<(), BusinessError> {
    if let Some(now) = value.get("now") {
        match now.as_i64() {
            Some(now) if now >= 0 => {}
            _ => return Err(refund_command_malformed()),
        }
    }
    Ok(())
}

/// Per-action transport bounds, mirroring the retained TS booking-refund
/// entry points (and the domain rules behind them) so a malformed command is
/// rejected at ingress instead of reaching the composition backend. Unknown
/// fields are forwarded untouched for the backend; authority, Company scope
/// and provider facts remain composition/domain-owned.
fn validate_refund_command(action: &str, value: &serde_json::Value) -> Result<(), BusinessError> {
    if value.as_object().is_none() {
        return Err(refund_command_malformed());
    }
    match action {
        "request" => {
            cmd_id(value, "paymentId")?;
            cmd_id(value, "propertyId")?;
            cmd_id(value, "requestedBy")?;
            if value.get("requestId").is_some() {
                cmd_id(value, "requestId")?;
            }
            cmd_reason(value, false)?;
            cmd_now(value)?;
            let wanted = value
                .get("wanted")
                .and_then(serde_json::Value::as_array)
                .ok_or_else(refund_command_malformed)?;
            if wanted.is_empty() || wanted.len() > MAX_REFUND_PARTS {
                return Err(refund_command_malformed());
            }
            for part in wanted {
                if part.as_object().is_none() {
                    return Err(refund_command_malformed());
                }
                cmd_id(part, "stayId")?;
                match part.get("amount").and_then(serde_json::Value::as_i64) {
                    Some(amount) if (1..=MAX_MONEY).contains(&amount) => {}
                    _ => return Err(refund_command_malformed()),
                }
            }
        }
        "approve" => {
            cmd_id(value, "id")?;
            cmd_now(value)?;
        }
        "settle" => {
            cmd_id(value, "id")?;
            cmd_now(value)?;
        }
        "retry" | "recover-receipt" => {
            cmd_id(value, "id")?;
            cmd_reason(value, true)?;
            cmd_now(value)?;
        }
        "finance" => cmd_now(value)?,
        _ => return Err(refund_command_malformed()),
    }
    Ok(())
}

/// Bounded transport parser for the native booking-refund command ingress.
/// Enforces the body limit, JSON shape, the six-action allow-list and the
/// per-action field bounds before a [`PmsHttpRefundRequest`] is handed to the
/// composition-owned backend. The action allow-list is a transport guard, not
/// an authority decision. A command without `action` but with a bounded `id`
/// is the retained approve request shape (the TS route and both approve
/// callers send `{id}`), so it defaults to `approve` exactly as before.
pub fn parse_refund_command(bytes: &[u8]) -> Result<(String, serde_json::Value), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(refund_command_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| refund_command_malformed())?;
    let action = match value.get("action") {
        Some(raw) => raw
            .as_str()
            .filter(|action| REFUND_ACTIONS.contains(action))
            .ok_or_else(refund_command_malformed)?,
        None => {
            cmd_id(&value, "id")?;
            "approve"
        }
    };
    validate_refund_command(action, &value)?;
    Ok((action.to_owned(), value))
}

fn public_quote_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_PUBLIC_QUOTE_REQUEST_INVALID",
        "Use one bounded public quote request.",
    )
}

/// Bounded transport parser for the public-booking quote ingress, mirroring
/// the retained `{propertyId, rooms}` shape: `propertyId` is capped at 128
/// scalars and `rooms` must be an array of 1..=10 entries (the owner pricing
/// rules still gate each entry). Authority and pricing stay backend-owned.
pub fn parse_public_quote_command(
    bytes: &[u8],
) -> Result<(String, serde_json::Value), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(public_quote_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| public_quote_malformed())?;
    let property_id = value
        .get("propertyId")
        .and_then(serde_json::Value::as_str)
        .filter(|property_id| !property_id.is_empty() && cp_len(property_id) <= 128)
        .ok_or_else(public_quote_malformed)?;
    let rooms = value
        .get("rooms")
        .cloned()
        .ok_or_else(public_quote_malformed)?;
    match rooms.as_array() {
        Some(rooms) if (1..=10).contains(&rooms.len()) => {}
        _ => return Err(public_quote_malformed()),
    }
    Ok((property_id.to_owned(), rooms))
}

fn public_offers_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_PUBLIC_OFFERS_REQUEST_INVALID",
        "Use one bounded public offers request.",
    )
}

/// Bounded transport parser for the public-booking offers ingress,
/// mirroring the retained `{search, propertyId?}` shape: `search` is
/// forwarded untouched for the backend search schema and `propertyId`
/// is capped at 128 scalars when present.
pub fn parse_public_offers_command(
    bytes: &[u8],
) -> Result<(serde_json::Value, Option<String>), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(public_offers_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| public_offers_malformed())?;
    let search = value
        .get("search")
        .cloned()
        .ok_or_else(public_offers_malformed)?;
    let property_id = match value.get("propertyId") {
        None => None,
        Some(raw) => Some(
            raw.as_str()
                .filter(|property_id| !property_id.is_empty() && cp_len(property_id) <= 128)
                .ok_or_else(public_offers_malformed)?
                .to_owned(),
        ),
    };
    Ok((search, property_id))
}

fn booking_payment_status_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_BOOKING_PAYMENT_STATUS_REQUEST_INVALID",
        "Use one bounded booking payment-status poll.",
    )
}

/// Bounded transport parser for the payment-status poll query: exactly
/// one non-empty `attempt` value, capped at the native 200-char token
/// limit with no whitespace or control characters (mirroring the
/// retained public route poll guard).
pub fn parse_booking_payment_status_attempt(
    query: Option<&str>,
) -> Result<String, BusinessError> {
    let query = query.ok_or_else(booking_payment_status_malformed)?;
    if query.len() > QUERY_LIMIT {
        return Err(booking_payment_status_malformed());
    }
    let mut attempt: Option<String> = None;
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = percent_decode(name).map_err(|_| booking_payment_status_malformed())?;
        if name != "attempt" || attempt.is_some() {
            return Err(booking_payment_status_malformed());
        }
        let value = percent_decode(value).map_err(|_| booking_payment_status_malformed())?;
        attempt = Some(value);
    }
    let attempt = attempt.ok_or_else(booking_payment_status_malformed)?;
    if attempt.is_empty()
        || attempt.len() > 200
        || attempt.chars().any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Err(booking_payment_status_malformed());
    }
    Ok(attempt)
}

fn booking_reconcile_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_BOOKING_RECONCILE_REQUEST_INVALID",
        "Use one bounded booking payment reconcile request.",
    )
}

/// Bounded transport parser for the booking-payment reconcile command:
/// one object with one bounded `paymentId` (the native 128-char cap,
/// no whitespace or control characters, mirroring the payment-status
/// poll guard) for the POS Stripe drain caller.
pub fn parse_booking_reconcile_command(bytes: &[u8]) -> Result<String, BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(booking_reconcile_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| booking_reconcile_malformed())?;
    let payment_id = value
        .get("paymentId")
        .and_then(serde_json::Value::as_str)
        .filter(|payment_id| {
            !payment_id.is_empty()
                && cp_len(payment_id) <= 128
                && !payment_id
                    .chars()
                    .any(|ch| ch.is_whitespace() || ch.is_control())
        })
        .ok_or_else(booking_reconcile_malformed)?;
    Ok(payment_id.to_owned())
}

fn booking_drain_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_BOOKING_DRAIN_REQUEST_INVALID",
        "Use one bounded booking payment drain request.",
    )
}

/// Bounded transport parser for the booking-payment drain command: one
/// empty JSON object and nothing else, mirroring the reconcile parser's
/// exact-shape rule for the Holding jobs caller.
pub fn parse_booking_drain_command(bytes: &[u8]) -> Result<(), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(booking_drain_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| booking_drain_malformed())?;
    match value.as_object() {
        Some(object) if object.is_empty() => Ok(()),
        _ => Err(booking_drain_malformed()),
    }
}

fn create_reservation_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_PUBLIC_RESERVATION_REQUEST_INVALID",
        "Use one bounded public reservation request.",
    )
}

/// Bounded transport parser for reservation creation: the JSON body
/// must be one object (the backend request schema gates its fields)
/// and the idempotency key must be present and bounded (the backend
/// UUID rule still gates its shape).
pub fn parse_create_reservation_command(
    bytes: &[u8],
    idempotency_key: Option<&str>,
) -> Result<(serde_json::Value, String), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(create_reservation_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| create_reservation_malformed())?;
    if value.as_object().is_none() {
        return Err(create_reservation_malformed());
    }
    let key = idempotency_key
        .filter(|key| !key.is_empty() && key.len() <= 200)
        .ok_or_else(create_reservation_malformed)?;
    Ok((value, key.to_owned()))
}

fn public_change_quote_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_PUBLIC_CHANGE_QUOTE_REQUEST_INVALID",
        "Use one bounded public booking change quote request.",
    )
}

/// Bounded transport parser for guest change/cancel quotes: the JSON
/// body must be one object (the backend item schema gates its fields).
pub fn parse_public_change_quote_command(
    bytes: &[u8],
) -> Result<serde_json::Value, BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(public_change_quote_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| public_change_quote_malformed())?;
    if value.as_object().is_none() {
        return Err(public_change_quote_malformed());
    }
    Ok(value)
}

fn public_change_confirm_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_PUBLIC_CHANGE_CONFIRM_REQUEST_INVALID",
        "Use one bounded public booking change confirm request.",
    )
}

/// Bounded transport parser for guest change/cancel confirms: one
/// object with one bounded signed `proposalToken` (the retained route
/// zod bound) and a present bounded idempotency key (the backend UUID
/// rule still gates its shape).
pub fn parse_public_change_confirm_command(
    bytes: &[u8],
    idempotency_key: Option<&str>,
) -> Result<(String, String), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(public_change_confirm_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| public_change_confirm_malformed())?;
    let proposal_token = value
        .get("proposalToken")
        .and_then(serde_json::Value::as_str)
        .filter(|token| !token.is_empty() && token.len() <= 100_000)
        .ok_or_else(public_change_confirm_malformed)?;
    let key = idempotency_key
        .filter(|key| !key.is_empty() && key.len() <= 200)
        .ok_or_else(public_change_confirm_malformed)?;
    Ok((proposal_token.to_owned(), key.to_owned()))
}

fn public_cancel_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_PUBLIC_CANCEL_REQUEST_INVALID",
        "Use one bounded public booking cancel request.",
    )
}

/// Bounded transport parser for the whole-booking cancel: the retained
/// route parses (and bounds) the JSON body but the action consumes no
/// field, so any one JSON value — or an empty body — passes untouched.
pub fn parse_public_cancel_command(bytes: &[u8]) -> Result<(), BusinessError> {
    if bytes.len() > BODY_LIMIT {
        return Err(public_cancel_malformed());
    }
    if bytes.is_empty() {
        return Ok(());
    }
    serde_json::from_slice::<serde_json::Value>(bytes)
        .map_err(|_| public_cancel_malformed())?;
    Ok(())
}

/// Presented management token from the `Authorization` header, mirroring
/// the public route exactly: the RFC 6750 scheme is case-insensitive,
/// anything else stays an empty token, and a value over the native
/// 200-char cap or bearing whitespace/control characters collapses to
/// that same empty token (the owner then refuses it as expired).
fn bearer_token(headers: &HeaderMap) -> Result<String, BusinessError> {
    let Some(raw) = unique_header(headers, header::AUTHORIZATION)? else {
        return Ok(String::new());
    };
    let presented = match raw.split_once([' ', '\t']) {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("bearer") => rest.trim(),
        _ => "",
    };
    if presented.len() > 200
        || presented
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control())
    {
        return Ok(String::new());
    }
    Ok(presented.to_owned())
}

fn front_desk_selection(request: &Request) -> Result<PmsFrontDeskSelection, BusinessError> {
    let Some(query) = request.uri().query() else {
        return Ok(PmsFrontDeskSelection::default());
    };
    if query.len() > QUERY_LIMIT {
        return Err(front_desk_malformed());
    }
    let mut parsed = PmsFrontDeskSelection::default();
    let mut seen = std::collections::BTreeSet::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = percent_decode(name)?;
        let value = percent_decode(value)?;
        if !seen.insert(name.clone()) {
            return Err(front_desk_malformed());
        }
        match name.as_str() {
            "property" => parsed.property_id = Some(id(&value, "PMS_FRONT_DESK_REQUEST_INVALID")?),
            "status" => parsed.status = value,
            "q" => parsed.q = value,
            "page" => {
                parsed.page = value.parse::<u32>().map_err(|_| front_desk_malformed())?;
            }
            "selectedId" => {
                parsed.selected_id = Some(id(&value, "PMS_FRONT_DESK_REQUEST_INVALID")?)
            }
            "from" => {
                parsed.from = if value.is_empty() { None } else { Some(value) };
            }
            "to" => {
                parsed.to = if value.is_empty() { None } else { Some(value) };
            }
            _ => return Err(front_desk_malformed()),
        }
    }
    parsed.normalize();
    parsed.validate()?;
    Ok(parsed)
}

fn workspace_command_malformed() -> BusinessError {
    BusinessError::invalid(
        "PMS_WORKSPACE_COMMAND_INVALID",
        "Use one bounded PMS workspace command.",
    )
}

/// Bounded transport parser for the bare workspace selection, mirroring the
/// retained route exactly: no `view` is the complete payload; `property`
/// and `dayControls=1` are route-level params; the view object follows
/// `pmsReadSelectionSchema` (via `pmsReadSelectionFromSearch`). Known keys
/// irrelevant to the chosen view are ignored (the retained schema strips
/// them); unknown or duplicate keys are refused. List views for `rooms`,
/// `housekeeping` and `front-desk` are refused here because the native
/// `/pms/rooms` and `/pms/front-desk` subpaths own them.
pub fn parse_workspace_query(
    query: Option<&str>,
) -> Result<PmsWorkspaceSelection, BusinessError> {
    let Some(query) = query else {
        return Ok(PmsWorkspaceSelection::default());
    };
    if query.len() > QUERY_LIMIT {
        return Err(workspace_invalid());
    }
    let mut property: Option<String> = None;
    let mut day_controls = false;
    let mut view_name: Option<String> = None;
    let mut section: Option<String> = None;
    let mut kind: Option<String> = None;
    let mut from: Option<String> = None;
    let mut to: Option<String> = None;
    let mut detail_id: Option<String> = None;
    let mut page_raw: Option<String> = None;
    let mut q = String::new();
    let mut status = String::new();
    let mut building = String::new();
    let mut floor = String::new();
    let mut type_id_raw: Option<String> = None;
    let mut selected_id: Option<String> = None;
    let mut seen = std::collections::BTreeSet::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = percent_decode(name).map_err(|_| workspace_invalid())?;
        let value = percent_decode(value).map_err(|_| workspace_invalid())?;
        if !seen.insert(name.clone()) {
            return Err(workspace_invalid());
        }
        match name.as_str() {
            "property" => {
                if cp_len(&value) > 200 {
                    return Err(workspace_invalid());
                }
                property = Some(value);
            }
            "dayControls" => day_controls = value == "1",
            "view" => view_name = Some(value),
            "section" => section = Some(value),
            "kind" => kind = Some(value),
            "from" => from = Some(value),
            "to" => to = Some(value),
            "id" => detail_id = Some(value),
            "page" => page_raw = Some(value),
            "q" => q = value,
            "status" => status = value,
            "building" => building = value,
            "floor" => floor = value,
            "typeId" => type_id_raw = Some(value),
            "selectedId" => selected_id = Some(value),
            _ => return Err(workspace_invalid()),
        }
    }
    let optional_id = |raw: Option<String>| -> Result<Option<String>, BusinessError> {
        match raw {
            None => Ok(None),
            Some(value) if valid_id_field(&value) => Ok(Some(value)),
            Some(_) => Err(workspace_invalid()),
        }
    };
    let view = match view_name.as_deref() {
        None => PmsWorkspaceView::Complete,
        Some("dashboard") => PmsWorkspaceView::Dashboard,
        Some("setup") => PmsWorkspaceView::Setup,
        Some("report") => PmsWorkspaceView::Report,
        Some("choices") => {
            let kind = kind
                .as_deref()
                .and_then(PmsWorkspaceChoicesKind::parse)
                .ok_or_else(workspace_invalid)?;
            PmsWorkspaceView::Choices {
                kind,
                q,
                selected_id: optional_id(selected_id)?,
            }
        }
        Some("calendar") => {
            let from = from.ok_or_else(workspace_invalid)?;
            let to = to.ok_or_else(workspace_invalid)?;
            PmsWorkspaceView::Calendar { from, to }
        }
        Some("detail") => {
            let id = detail_id
                .filter(|value| valid_id_field(value))
                .ok_or_else(workspace_invalid)?;
            PmsWorkspaceView::Detail { id }
        }
        Some("list") => {
            let section_name = section.ok_or_else(workspace_invalid)?;
            if PmsWorkspaceListSection::is_native_elsewhere(&section_name) {
                return Err(workspace_invalid());
            }
            let section = PmsWorkspaceListSection::parse(&section_name)
                .ok_or_else(workspace_invalid)?;
            let page = match page_raw.as_deref() {
                None | Some("") => 0,
                Some(raw) => raw.parse::<u32>().map_err(|_| workspace_invalid())?,
            };
            PmsWorkspaceView::List {
                section,
                from,
                to,
                page,
                q,
                status,
                building,
                floor,
                type_id: match type_id_raw {
                    None => None,
                    Some(value) if value.is_empty() => None,
                    Some(value) if valid_id_field(&value) => Some(value),
                    Some(_) => return Err(workspace_invalid()),
                },
                selected_id: optional_id(selected_id)?,
            }
        }
        Some(_) => return Err(workspace_invalid()),
    };
    let mut selection = PmsWorkspaceSelection {
        property_id: property,
        day_controls,
        view,
    };
    selection.normalize();
    selection.validate()?;
    Ok(selection)
}

fn workspace_selection(request: &Request) -> Result<PmsWorkspaceSelection, BusinessError> {
    parse_workspace_query(request.uri().query())
}

/// Bounded transport parser for a bare workspace command: one JSON object
/// with one bounded string `operation` and a present bounded idempotency
/// key. The remaining fields are forwarded untouched for the backend; the
/// operation allow-list and every effect stay composition-owned (see the
/// `workspace_command` backend contract for the retained blockers).
pub fn parse_workspace_command(
    bytes: &[u8],
    idempotency_key: Option<&str>,
) -> Result<(String, serde_json::Value), BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(workspace_command_malformed());
    }
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|_| workspace_command_malformed())?;
    if value.as_object().is_none() {
        return Err(workspace_command_malformed());
    }
    let operation = value
        .get("operation")
        .and_then(serde_json::Value::as_str)
        .filter(|operation| !operation.is_empty() && cp_len(operation) <= 120)
        .ok_or_else(workspace_command_malformed)?;
    let key = idempotency_key
        .filter(|key| !key.is_empty() && key.len() <= 200)
        .ok_or_else(workspace_command_malformed)?;
    Ok((operation.to_owned(), value))
}

/// Bounded transport parser for a caller-unit read plan request. The kind is
/// resolved against the owner read registry; no SQL is accepted from the wire.
/// Zero positional binds are allowed for fixed zero-argument reads; the
/// registry's `bind_count` still gates arity.
#[derive(serde::Deserialize)]
struct NativeReadCommand {
    kind: String,
    values: Vec<serde_json::Value>,
    #[serde(default)]
    operation: Option<String>,
}

fn plan_read_command(bytes: &[u8]) -> Result<NativeReadCommand, BusinessError> {
    if bytes.is_empty() || bytes.len() > BODY_LIMIT {
        return Err(malformed());
    }
    let command: NativeReadCommand = serde_json::from_slice(bytes).map_err(|_| malformed())?;
    if command.kind.is_empty() || command.kind.len() > 120 || command.values.len() > 64 {
        return Err(malformed());
    }
    Ok(command)
}

/// Browser-facing caller-unit read/guard plan. The kind is resolved against the
/// owner's native read and guard registries; the exact SQL (or assertion insert
/// built from a fixed guard condition) is returned for the caller to prepare and
/// run on its own already-open unit. No SQL is accepted from the wire, no write
/// ledger is touched and nothing is executed here.
async fn plan_read(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result = async {
        let _target = target(&state, &headers, &slug)?;
        if request.uri().query().is_some() {
            return Err(malformed());
        }
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| malformed())?;
        let command = plan_read_command(&bytes)?;
        if let Some(guard) = crate::adapters::native_read_sql::guard_statement(&command.kind) {
            let operation = command.operation.as_deref().ok_or_else(malformed)?;
            if operation.is_empty() || operation.len() > 120 {
                return Err(malformed());
            }
            if command.values.len() != guard.bind_count {
                return Err(malformed());
            }
            let key = unique_header(&headers, HeaderName::from_static("idempotency-key"))?
                .filter(|value| !value.is_empty() && value.len() <= 200)
                .ok_or_else(malformed)?;
            let mut values = vec![serde_json::json!(key), serde_json::json!(operation)];
            values.extend(command.values.iter().cloned());
            return Ok(serde_json::json!({
                "statements": [{ "sql": format!("INSERT INTO command_assertions(command_id,step,ok) VALUES(?,?,CASE WHEN ({}) THEN 1 ELSE 0 END)", guard.condition), "values": values }]
            }));
        }
        if let Some(statement) = crate::adapters::native_read_sql::read_statement(&command.kind) {
            if command.values.len() != statement.bind_count {
                return Err(malformed());
            }
            return Ok(serde_json::json!({
                "statements": [{ "sql": statement.sql, "values": command.values }]
            }));
        }
        if let Some(plan) = crate::adapters::native_read_dynamic::plan_dynamic_read(&command.kind, &command.values) {
            return Ok(serde_json::json!({
                "statements": [{ "sql": plan.sql, "values": plan.values }]
            }));
        }
        Err(malformed())
    }
    .await;
    match result {
        Ok(data) => bounded(serde_json::json!({ "data": data })),
        Err(error) => error_response(error),
    }
}

/// Fixed caller-unit lock plan. The kind resolves to one owner lock statement;
/// the caller prepares and runs it on its own already-open unit so the lock
/// order and transaction scope stay with the caller. No SQL is accepted.
async fn plan_lock(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let result = async {
        let _target = target(&state, &headers, &slug)?;
        if request.uri().query().is_some() {
            return Err(malformed());
        }
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| malformed())?;
        let command = plan_read_command(&bytes)?;
        if !command.kind.starts_with("pms_lock_") {
            return Err(malformed());
        }
        let lock = crate::adapters::native_read_sql::lock_statement(&command.kind)
            .ok_or_else(malformed)?;
        if command.values.len() != lock.bind_count {
            return Err(malformed());
        }
        Ok(serde_json::json!({
            "statements": [{ "sql": lock.sql, "values": command.values }]
        }))
    }
    .await;
    match result {
        Ok(data) => bounded(serde_json::json!({ "data": data })),
        Err(error) => error_response(error),
    }
}

pub fn pms_http_router(targets: Vec<PmsHttpTarget>) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || !valid_origin(&target.origin)
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(BusinessError::invalid(
                "PMS_BOARD_CONFIGURATION_INVALID",
                "Use exact distinct registered Holding targets.",
            ));
        }
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/pms",
            get(read_workspace).post(workspace_command),
        )
        .route("/api/v1/holdings/{holding_slug}/pms/rooms", get(read_rooms))
        .route(
            "/api/v1/holdings/{holding_slug}/pms/front-desk",
            get(read_front_desk),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/booking-refunds/context",
            get(read_refund_context),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/booking-refunds",
            post(refund_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/quote",
            post(public_quote_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/offers",
            post(public_offers_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/reservations",
            post(create_reservation_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/change-quote",
            post(change_quote_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/cancel-quote",
            post(cancel_quote_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/change-confirm",
            post(change_confirm_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/cancel-confirm",
            post(cancel_confirm_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/cancel",
            post(public_cancel_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/payment-status",
            get(booking_payment_status_read),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/reconcile",
            post(booking_reconcile_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/public-booking/drain",
            post(booking_drain_command),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/command-plan",
            post(plan_read),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/pms/lock-plan",
            post(plan_lock),
        )
        .with_state(Arc::new(PmsHttpState {
            targets: configured,
        })))
}

async fn read_workspace(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let selection = workspace_selection(&request)?;
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| workspace_invalid())?;
        target
            .backend
            .workspace(PmsHttpWorkspaceRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                selection,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn workspace_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        if unique_header(request.headers(), header::ORIGIN)? != Some(target.origin.as_str()) {
            return Err(origin_forbidden());
        }
        if !unique_header(request.headers(), header::CONTENT_TYPE)?.is_some_and(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
        }) {
            return Err(workspace_command_malformed());
        }
        if request.uri().query().is_some() {
            return Err(workspace_command_malformed());
        }
        let key = unique_header(request.headers(), HeaderName::from_static("idempotency-key"))?
            .filter(|value| !value.is_empty() && value.len() <= 200)
            .ok_or_else(workspace_command_malformed)?
            .to_owned();
        let headers = request.headers().clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| workspace_command_malformed())?;
        let (operation, command) = parse_workspace_command(&bytes, Some(&key))?;
        target
            .backend
            .workspace_command(PmsHttpWorkspaceCommandRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                operation: &operation,
                idempotency_key: key,
                command,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn read_rooms(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let selection = selection(&request)?;
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| malformed())?;
        target
            .backend
            .read(PmsHttpReadRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                selection,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn read_front_desk(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let selection = front_desk_selection(&request)?;
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| front_desk_malformed())?;
        target
            .backend
            .front_desk(PmsHttpFrontDeskRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                selection,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn read_refund_context(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let selection = refund_context_selection(&request)?;
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| refund_context_malformed())?;
        target
            .backend
            .refund_context(PmsHttpRefundContextRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                selection,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn refund_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        if unique_header(request.headers(), header::ORIGIN)? != Some(target.origin.as_str()) {
            return Err(origin_forbidden());
        }
        if !unique_header(request.headers(), header::CONTENT_TYPE)?.is_some_and(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
        }) {
            return Err(refund_command_malformed());
        }
        if request.uri().query().is_some() {
            return Err(refund_command_malformed());
        }
        let headers = request.headers().clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| refund_command_malformed())?;
        let (action, command) = parse_refund_command(&bytes)?;
        target
            .backend
            .refund(PmsHttpRefundRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                action: &action,
                command,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn public_quote_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        if unique_header(request.headers(), header::ORIGIN)? != Some(target.origin.as_str()) {
            return Err(origin_forbidden());
        }
        if !unique_header(request.headers(), header::CONTENT_TYPE)?.is_some_and(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
        }) {
            return Err(public_quote_malformed());
        }
        if request.uri().query().is_some() {
            return Err(public_quote_malformed());
        }
        let headers = request.headers().clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| public_quote_malformed())?;
        let (property_id, raw) = parse_public_quote_command(&bytes)?;
        target
            .backend
            .public_quote(PmsHttpPublicQuoteRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                property_id: &property_id,
                raw,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

fn public_booking_json_origin(
    headers: &HeaderMap,
    target: &PmsHttpTarget,
    malformed: fn() -> BusinessError,
) -> Result<(), BusinessError> {
    if unique_header(headers, header::ORIGIN)? != Some(target.origin.as_str()) {
        return Err(origin_forbidden());
    }
    if !unique_header(headers, header::CONTENT_TYPE)?.is_some_and(|value| {
        value
            .split(';')
            .next()
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("application/json"))
    }) {
        return Err(malformed());
    }
    Ok(())
}

async fn public_offers_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(request.headers(), target, public_offers_malformed)?;
        if request.uri().query().is_some() {
            return Err(public_offers_malformed());
        }
        let headers = request.headers().clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| public_offers_malformed())?;
        let (search, property_id) = parse_public_offers_command(&bytes)?;
        target
            .backend
            .public_offers(PmsHttpPublicOffersRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                search,
                property_id,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn create_reservation_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(
            request.headers(),
            target,
            create_reservation_malformed,
        )?;
        if request.uri().query().is_some() {
            return Err(create_reservation_malformed());
        }
        let headers = request.headers().clone();
        let idempotency_key =
            unique_header(&headers, HeaderName::from_static("idempotency-key"))?.map(str::to_owned);
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| create_reservation_malformed())?;
        let (raw, idempotency_key) =
            parse_create_reservation_command(&bytes, idempotency_key.as_deref())?;
        target
            .backend
            .create_reservation(PmsHttpCreateReservationRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                raw,
                idempotency_key,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn public_change_quote_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
    kind: &'static str,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(
            request.headers(),
            target,
            public_change_quote_malformed,
        )?;
        if request.uri().query().is_some() {
            return Err(public_change_quote_malformed());
        }
        let headers = request.headers().clone();
        let token = bearer_token(&headers)?;
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| public_change_quote_malformed())?;
        let raw = parse_public_change_quote_command(&bytes)?;
        target
            .backend
            .public_change_quote(PmsHttpPublicChangeQuoteRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                kind,
                token,
                raw,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn public_change_confirm_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
    kind: &'static str,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(
            request.headers(),
            target,
            public_change_confirm_malformed,
        )?;
        if request.uri().query().is_some() {
            return Err(public_change_confirm_malformed());
        }
        let headers = request.headers().clone();
        let token = bearer_token(&headers)?;
        let idempotency_key =
            unique_header(&headers, HeaderName::from_static("idempotency-key"))?.map(str::to_owned);
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| public_change_confirm_malformed())?;
        let (proposal_token, idempotency_key) =
            parse_public_change_confirm_command(&bytes, idempotency_key.as_deref())?;
        target
            .backend
            .public_change_confirm(PmsHttpPublicChangeConfirmRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                kind,
                token,
                proposal_token,
                idempotency_key,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn public_cancel_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(request.headers(), target, public_cancel_malformed)?;
        if request.uri().query().is_some() {
            return Err(public_cancel_malformed());
        }
        let headers = request.headers().clone();
        let token = bearer_token(&headers)?;
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| public_cancel_malformed())?;
        parse_public_cancel_command(&bytes)?;
        target
            .backend
            .public_cancel(PmsHttpPublicCancelRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                token,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn change_quote_command(
    state: State<Arc<PmsHttpState>>,
    slug: Path<String>,
    request: Request,
) -> Response {
    public_change_quote_command(state, slug, request, "change").await
}

async fn cancel_quote_command(
    state: State<Arc<PmsHttpState>>,
    slug: Path<String>,
    request: Request,
) -> Response {
    public_change_quote_command(state, slug, request, "cancel").await
}

async fn change_confirm_command(
    state: State<Arc<PmsHttpState>>,
    slug: Path<String>,
    request: Request,
) -> Response {
    public_change_confirm_command(state, slug, request, "change").await
}

async fn cancel_confirm_command(
    state: State<Arc<PmsHttpState>>,
    slug: Path<String>,
    request: Request,
) -> Response {
    public_change_confirm_command(state, slug, request, "cancel").await
}

async fn booking_payment_status_read(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        let attempt = parse_booking_payment_status_attempt(request.uri().query())?;
        let headers = request.headers().clone();
        let _ = to_bytes(request.into_body(), 0)
            .await
            .map_err(|_| booking_payment_status_malformed())?;
        target
            .backend
            .booking_payment_status(PmsHttpBookingPaymentStatusRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                attempt,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn booking_reconcile_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(request.headers(), target, booking_reconcile_malformed)?;
        if request.uri().query().is_some() {
            return Err(booking_reconcile_malformed());
        }
        let headers = request.headers().clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| booking_reconcile_malformed())?;
        let payment_id = parse_booking_reconcile_command(&bytes)?;
        target
            .backend
            .reconcile_booking_payment(PmsHttpBookingReconcileRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
                payment_id,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

async fn booking_drain_command(
    State(state): State<Arc<PmsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let result = async move {
        let target = target(&state, request.headers(), &slug)?;
        public_booking_json_origin(request.headers(), target, booking_drain_malformed)?;
        if request.uri().query().is_some() {
            return Err(booking_drain_malformed());
        }
        let headers = request.headers().clone();
        let bytes = to_bytes(request.into_body(), BODY_LIMIT)
            .await
            .map_err(|_| booking_drain_malformed())?;
        parse_booking_drain_command(&bytes)?;
        target
            .backend
            .drain_booking_payments(PmsHttpBookingDrainRequest {
                host: &target.host,
                holding_slug: &target.holding_slug,
                headers: &headers,
            })
            .await
    }
    .await;
    match result {
        Ok(reply) => bounded(reply.value()),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        parse_booking_drain_command, parse_booking_payment_status_attempt,
        parse_booking_reconcile_command, parse_create_reservation_command,
        parse_public_cancel_command, parse_public_change_confirm_command,
        parse_public_change_quote_command, parse_public_offers_command, parse_refund_command,
        parse_workspace_command, parse_workspace_query, plan_read_command,
    };
    use crate::domain::pms_workspace::{
        PmsWorkspaceListSection, PmsWorkspaceSelection, PmsWorkspaceView,
    };

    #[test]
    fn read_plan_accepts_zero_bind_kinds() {
        let command =
            plan_read_command(br#"{"kind":"pms_rd_booking_payment_refunds","values":[]}"#)
                .expect("zero-bind read plan");
        assert_eq!(command.kind, "pms_rd_booking_payment_refunds");
        assert!(command.values.is_empty());
    }

    #[test]
    fn read_plan_rejects_unbounded_values() {
        let values = (0..65).map(|_| "1").collect::<Vec<_>>().join(",");
        let body = format!(r#"{{"kind":"pms_rd_documents","values":[{values}]}}"#);
        assert!(plan_read_command(body.as_bytes()).is_err());
    }

    fn refund_err(body: &[u8]) -> String {
        parse_refund_command(body)
            .expect_err("malformed refund command must be rejected at ingress")
            .code
            .to_owned()
    }

    #[test]
    fn refund_request_command_requires_bounded_parts_and_amounts() {
        let head = r#"{"action":"request","paymentId":"pay-1","propertyId":"prop-1","requestedBy":"user-1","reason":"Guest asked","wanted":"#;
        for wanted in [
            "[]",
            r#"[{"stayId":"stay-1","amount":0}]"#,
            r#"[{"stayId":"stay-1","amount":-5}]"#,
            r#"[{"stayId":"stay-1","amount":100000000000}]"#,
            "[5]",
            r#"[{"amount":100}]"#,
        ] {
            let body = format!("{head}{wanted}}}");
            assert_eq!(
                refund_err(body.as_bytes()),
                "PMS_REFUND_COMMAND_INVALID",
                "{body}"
            );
        }
        let parts = (0..21)
            .map(|n| format!(r#"{{"stayId":"stay-{n}","amount":1}}"#))
            .collect::<Vec<_>>()
            .join(",");
        let body = format!("{head}[{parts}]}}");
        assert_eq!(refund_err(body.as_bytes()), "PMS_REFUND_COMMAND_INVALID");
        // The retained TS request entry point has no reason of its own; the
        // bounded ingress still refuses a blank reason before the backend.
        let body = r#"{"action":"request","paymentId":"pay-1","propertyId":"prop-1","requestedBy":"user-1","reason":"  ","wanted":[{"stayId":"stay-1","amount":100}]}"#;
        assert_eq!(refund_err(body.as_bytes()), "PMS_REFUND_COMMAND_INVALID");
        let body = r#"{"action":"request","propertyId":"prop-1","requestedBy":"user-1","reason":"Guest asked","wanted":[{"stayId":"stay-1","amount":100}]}"#;
        assert_eq!(refund_err(body.as_bytes()), "PMS_REFUND_COMMAND_INVALID");
        // The money ceiling itself is accepted.
        let body = r#"{"action":"request","paymentId":"pay-1","propertyId":"prop-1","requestedBy":"user-1","reason":"Guest asked","wanted":[{"stayId":"stay-1","amount":99999999999}]}"#;
        let (action, _) = parse_refund_command(body.as_bytes()).expect("bounded request");
        assert_eq!(action, "request");
    }

    #[test]
    fn refund_command_clock_and_recovery_reason_bounds() {
        for body in [
            r#"{"action":"settle","id":"req-1","now":-1}"#,
            r#"{"action":"settle","id":"req-1","now":1.5}"#,
            r#"{"action":"finance","now":"soon"}"#,
            r#"{"action":"recover-receipt","id":"req-1","reason":"ab"}"#,
            r#"{"action":"approve","id":""}"#,
        ] {
            assert_eq!(
                refund_err(body.as_bytes()),
                "PMS_REFUND_COMMAND_INVALID",
                "{body}"
            );
        }
        // Approve carries no reason in the retained TS route; an extra field
        // is forwarded untouched for the backend to ignore.
        let (action, _) =
            parse_refund_command(br#"{"action":"approve","id":"req-1","reason":"x"}"#)
                .expect("approve shape");
        assert_eq!(action, "approve");
        let (action, _) = parse_refund_command(br#"{"action":"finance"}"#).expect("finance shape");
        assert_eq!(action, "finance");
    }

    #[test]
    fn public_offers_parser_bounds_property_and_requires_search() {
        let (search, property_id) =
            parse_public_offers_command(br#"{"search":{"arrival":"2026-01-01"}}"#)
                .expect("search only");
        assert_eq!(search["arrival"], "2026-01-01");
        assert_eq!(property_id, None);
        let (_, property_id) = parse_public_offers_command(
            br#"{"search":{},"propertyId":"hotel-1"}"#,
        )
        .expect("with property");
        assert_eq!(property_id.as_deref(), Some("hotel-1"));
        for body in [
            br#"{"propertyId":"hotel-1"}"#.as_slice(),
            br#"{"search":{},"propertyId":""}"#.as_slice(),
            br#"{"search":{},"propertyId":7}"#.as_slice(),
            br#"[]"#.as_slice(),
        ] {
            assert_eq!(
                parse_public_offers_command(body)
                    .expect_err("malformed offers")
                    .code,
                "PMS_PUBLIC_OFFERS_REQUEST_INVALID"
            );
        }
        let long = format!(r#"{{"search":{{}},"propertyId":"{}"}}"#, "x".repeat(129));
        assert_eq!(
            parse_public_offers_command(long.as_bytes())
                .expect_err("oversized property")
                .code,
            "PMS_PUBLIC_OFFERS_REQUEST_INVALID"
        );
    }

    #[test]
    fn payment_status_attempt_parser_requires_one_bounded_token() {
        assert_eq!(
            parse_booking_payment_status_attempt(Some("attempt=abc.def")).expect("one attempt"),
            "abc.def"
        );
        for query in [
            None,
            Some(""),
            Some("attempt="),
            Some("attempt=a&attempt=b"),
            Some("other=a"),
            Some("attempt=a%20b"),
        ] {
            assert_eq!(
                parse_booking_payment_status_attempt(query)
                    .expect_err("malformed poll")
                    .code,
                "PMS_BOOKING_PAYMENT_STATUS_REQUEST_INVALID",
                "{query:?}"
            );
        }
        let long = format!("attempt={}", "x".repeat(201));
        assert_eq!(
            parse_booking_payment_status_attempt(Some(&long))
                .expect_err("oversized attempt")
                .code,
            "PMS_BOOKING_PAYMENT_STATUS_REQUEST_INVALID"
        );
    }

    #[test]
    fn booking_reconcile_parser_requires_one_bounded_payment_id() {
        assert_eq!(
            parse_booking_reconcile_command(br#"{"paymentId":"pay-1"}"#)
                .expect("one payment id"),
            "pay-1"
        );
        for body in [
            br#"{}"#.as_slice(),
            br#"{"paymentId":""}"#.as_slice(),
            br#"{"paymentId":7}"#.as_slice(),
            br#"{"paymentId":"has space"}"#.as_slice(),
            br#"[]"#.as_slice(),
            "".as_bytes(),
        ] {
            assert_eq!(
                parse_booking_reconcile_command(body)
                    .expect_err("malformed reconcile")
                    .code,
                "PMS_BOOKING_RECONCILE_REQUEST_INVALID",
                "{body:?}"
            );
        }
        let long = format!(r#"{{"paymentId":"{}"}}"#, "x".repeat(129));
        assert_eq!(
            parse_booking_reconcile_command(long.as_bytes())
                .expect_err("oversized payment id")
                .code,
            "PMS_BOOKING_RECONCILE_REQUEST_INVALID"
        );
    }

    #[test]
    fn booking_drain_parser_requires_one_empty_object() {
        parse_booking_drain_command(br#"{}"#).expect("empty drain object");
        for body in [
            br#"{"paymentId":"pay-1"}"#.as_slice(),
            br#"[]"#.as_slice(),
            br#"null"#.as_slice(),
            "".as_bytes(),
        ] {
            assert_eq!(
                parse_booking_drain_command(body)
                    .expect_err("malformed drain")
                    .code,
                "PMS_BOOKING_DRAIN_REQUEST_INVALID",
                "{body:?}"
            );
        }
    }

    #[test]
    fn create_reservation_parser_requires_object_and_key() {
        let (raw, key) = parse_create_reservation_command(br#"{"propertyId":"h1"}"#, Some("k1"))
            .expect("object and key");
        assert_eq!(raw["propertyId"], "h1");
        assert_eq!(key, "k1");
        for (body, key) in [
            (br#"[]"#.as_slice(), Some("k1")),
            (br#"{"propertyId":"h1"}"#.as_slice(), None),
            (br#"{"propertyId":"h1"}"#.as_slice(), Some("")),
        ] {
            assert_eq!(
                parse_create_reservation_command(body, key)
                    .expect_err("malformed create")
                    .code,
                "PMS_PUBLIC_RESERVATION_REQUEST_INVALID"
            );
        }
    }

    #[test]
    fn change_parsers_require_object_bounded_proposal_and_key() {
        let raw = parse_public_change_quote_command(br#"{"items":[{"stayId":"s1"}]}"#)
            .expect("object body");
        assert_eq!(raw["items"][0]["stayId"], "s1");
        for body in [br#"[]"#.as_slice(), br#""#.as_slice()] {
            assert_eq!(
                parse_public_change_quote_command(body)
                    .expect_err("malformed change quote")
                    .code,
                "PMS_PUBLIC_CHANGE_QUOTE_REQUEST_INVALID"
            );
        }
        let (proposal, key) =
            parse_public_change_confirm_command(br#"{"proposalToken":"tok"}"#, Some("k1"))
                .expect("object and key");
        assert_eq!(proposal, "tok");
        assert_eq!(key, "k1");
        for (body, key) in [
            (br#"{"proposalToken":""}"#.as_slice(), Some("k1")),
            (br#"{}"#.as_slice(), Some("k1")),
            (br#"{"proposalToken":"tok"}"#.as_slice(), None),
            (br#"{"proposalToken":"tok"}"#.as_slice(), Some("")),
        ] {
            assert_eq!(
                parse_public_change_confirm_command(body, key)
                    .expect_err("malformed change confirm")
                    .code,
                "PMS_PUBLIC_CHANGE_CONFIRM_REQUEST_INVALID"
            );
        }
        assert!(parse_public_cancel_command(b"").is_ok());
        assert!(parse_public_cancel_command(br#"{}"#).is_ok());
        assert_eq!(
            parse_public_cancel_command(b"not json").expect_err("malformed cancel").code,
            "PMS_PUBLIC_CANCEL_REQUEST_INVALID"
        );
    }

    fn workspace_err(query: Option<&str>) -> String {
        parse_workspace_query(query)
            .expect_err("malformed workspace selection must be rejected at ingress")
            .code
            .to_owned()
    }

    #[test]
    fn workspace_query_complete_and_route_params() {
        assert_eq!(
            parse_workspace_query(None).expect("no query is complete"),
            PmsWorkspaceSelection::default()
        );
        let selection =
            parse_workspace_query(Some("property=hotel-1&dayControls=1")).expect("route params");
        assert_eq!(selection.property_id.as_deref(), Some("hotel-1"));
        assert!(selection.day_controls);
        assert!(selection.day_controls_requested());
        // Only the exact retained value `1` opts in; anything else is off.
        let selection =
            parse_workspace_query(Some("property=hotel-1&dayControls=true")).expect("flag off");
        assert!(!selection.day_controls);
        // Bare views carry no selection fields.
        for (query, view) in [
            ("view=dashboard", PmsWorkspaceView::Dashboard),
            ("view=setup", PmsWorkspaceView::Setup),
            ("view=report", PmsWorkspaceView::Report),
        ] {
            let selection = parse_workspace_query(Some(query)).expect("bare view");
            assert_eq!(selection.view, view, "{query}");
        }
    }

    #[test]
    fn workspace_query_views_mirror_retained_schema() {
        let selection = parse_workspace_query(Some("view=choices&kind=guest&q=%20ann%20"))
            .expect("choices");
        assert_eq!(
            selection.view,
            PmsWorkspaceView::Choices {
                kind: crate::domain::pms_workspace::PmsWorkspaceChoicesKind::Guest,
                q: "ann".to_owned(),
                selected_id: None,
            }
        );
        let selection = parse_workspace_query(Some(
            "view=list&section=night-audit&status=running&page=2&from=2026-01-01&to=2026-01-31&selectedId=stay-1",
        ))
        .expect("night-audit list");
        match selection.view {
            PmsWorkspaceView::List {
                section,
                page,
                status,
                from,
                to,
                selected_id,
                ..
            } => {
                assert_eq!(section, PmsWorkspaceListSection::NightAudit);
                assert_eq!(page, 2);
                assert_eq!(status, "running");
                assert_eq!(from.as_deref(), Some("2026-01-01"));
                assert_eq!(to.as_deref(), Some("2026-01-31"));
                assert_eq!(selected_id.as_deref(), Some("stay-1"));
            }
            other => panic!("expected list view, got {other:?}"),
        }
        // Retained coercion: an empty page is 0; single-sided list ranges pass.
        let selection =
            parse_workspace_query(Some("view=list&section=guests&page=&from=2026-01-01"))
                .expect("coerced page and one-sided range");
        assert!(matches!(
            selection.view,
            PmsWorkspaceView::List { page: 0, .. }
        ));
    }

    #[test]
    fn workspace_query_refuses_native_sections_and_malformed_views() {
        for query in [
            "view=list&section=rooms",
            "view=list&section=housekeeping",
            "view=list&section=front-desk",
            "view=list&section=settings",
            "view=list",
            "view=unknown",
            "view=detail",
            "view=detail&id=",
            "view=calendar&from=2026-01-01",
            "view=choices",
            "view=choices&kind=room",
            "view=setup&bogus=1",
            "view=setup&view=report",
            "view=list&section=cashier&status=bogus",
            "view=list&section=cashier&page=10001",
            "view=list&section=cashier&page=-1",
            "view=list&section=cashier&selectedId=",
        ] {
            assert_eq!(
                workspace_err(Some(query)),
                "PMS_WORKSPACE_REQUEST_INVALID",
                "{query}"
            );
        }
        // Calendar order is the retained range error, not the generic invalid.
        assert_eq!(
            workspace_err(Some("view=calendar&from=2026-01-02&to=2026-01-01")),
            "PMS_WORKSPACE_RANGE_INVALID"
        );
        assert_eq!(
            workspace_err(Some("view=list&section=cashier&from=2026-02-30&to=2026-03-01")),
            "PMS_WORKSPACE_RANGE_INVALID"
        );
        // Known keys irrelevant to the view are stripped by the retained
        // schema, so they stay accepted here too.
        assert_eq!(
            parse_workspace_query(Some("view=setup&section=cashier&q=x"))
                .expect("irrelevant known keys stripped")
                .view,
            PmsWorkspaceView::Setup
        );
    }

    #[test]
    fn workspace_command_parser_requires_operation_and_key() {
        let (operation, value) =
            parse_workspace_command(br#"{"operation":"night.start","input":{}}"#, Some("k1"))
                .expect("bounded command");
        assert_eq!(operation, "night.start");
        assert_eq!(value["operation"], "night.start");
        for (body, key) in [
            (br#"{"input":{}}"#.as_slice(), Some("k1")),
            (br#"{"operation":""}"#.as_slice(), Some("k1")),
            (br#"{"operation":7}"#.as_slice(), Some("k1")),
            (br#"[]"#.as_slice(), Some("k1")),
            (br#"{"operation":"night.start"}"#.as_slice(), None),
            (br#"{"operation":"night.start"}"#.as_slice(), Some("")),
        ] {
            assert_eq!(
                parse_workspace_command(body, key)
                    .expect_err("malformed workspace command")
                    .code,
                "PMS_WORKSPACE_COMMAND_INVALID",
                "{body:?}"
            );
        }
        let long = format!(r#"{{"operation":"{}"}}"#, "x".repeat(121));
        assert_eq!(
            parse_workspace_command(long.as_bytes(), Some("k1"))
                .expect_err("oversized operation")
                .code,
            "PMS_WORKSPACE_COMMAND_INVALID"
        );
    }

    /// Backend that opts into nothing beyond the required room-board
    /// read. The workspace defaults must fail closed for every view
    /// until composition owns the authorizer-bound execution.
    struct ReadOnlyBackend;

    impl super::PmsHttpBackend for ReadOnlyBackend {
        fn read<'a>(
            &'a self,
            _request: super::PmsHttpReadRequest<'a>,
        ) -> super::PmsHttpFuture<'a, super::PmsHttpResponse> {
            Box::pin(async {
                Err(super::BusinessError::new(
                    super::FailureKind::Unavailable,
                    "TEST_READ_ONLY",
                    "read not used",
                ))
            })
        }
    }

    #[tokio::test]
    async fn workspace_default_fails_closed_for_every_view() {
        use super::PmsHttpBackend as _;
        use crate::domain::pms_workspace::PmsWorkspaceChoicesKind;
        let backend = ReadOnlyBackend;
        let headers = super::HeaderMap::new();
        let mut views = vec![
            PmsWorkspaceView::Complete,
            PmsWorkspaceView::Dashboard,
            PmsWorkspaceView::Setup,
            PmsWorkspaceView::Report,
            PmsWorkspaceView::Choices {
                kind: PmsWorkspaceChoicesKind::Guest,
                q: String::new(),
                selected_id: None,
            },
            PmsWorkspaceView::Choices {
                kind: PmsWorkspaceChoicesKind::Block,
                q: "ann".to_owned(),
                selected_id: Some("g-1".to_owned()),
            },
            PmsWorkspaceView::Calendar {
                from: "2026-01-01".to_owned(),
                to: "2026-01-31".to_owned(),
            },
            PmsWorkspaceView::Detail {
                id: "rec-1".to_owned(),
            },
        ];
        for section in [
            PmsWorkspaceListSection::Reservations,
            PmsWorkspaceListSection::GuestAccounts,
            PmsWorkspaceListSection::Cashier,
            PmsWorkspaceListSection::Inventory,
            PmsWorkspaceListSection::Guests,
            PmsWorkspaceListSection::NightAudit,
        ] {
            views.push(PmsWorkspaceView::List {
                section,
                from: None,
                to: None,
                page: 0,
                q: String::new(),
                status: String::new(),
                building: String::new(),
                floor: String::new(),
                type_id: None,
                selected_id: None,
            });
        }
        for view in views {
            let selection = PmsWorkspaceSelection {
                view,
                ..Default::default()
            };
            let error = backend
                .workspace(super::PmsHttpWorkspaceRequest {
                    host: "acme.example",
                    holding_slug: "acme",
                    headers: &headers,
                    selection,
                })
                .await
                .expect_err("unimplemented workspace must fail closed");
            assert_eq!(error.code, "PMS_WORKSPACE_UNAVAILABLE");
            assert_eq!(error.kind, super::FailureKind::Unavailable);
        }
        let error = backend
            .workspace_command(super::PmsHttpWorkspaceCommandRequest {
                host: "acme.example",
                holding_slug: "acme",
                headers: &headers,
                operation: "night.start",
                idempotency_key: "k1".to_owned(),
                command: serde_json::json!({}),
            })
            .await
            .expect_err("unimplemented workspace command must fail closed");
        assert_eq!(error.code, "PMS_WORKSPACE_COMMAND_UNAVAILABLE");
        assert_eq!(error.kind, super::FailureKind::Unavailable);
    }
}
