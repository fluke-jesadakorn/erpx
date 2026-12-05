//! Provider requests are typed owner intentions. The adapter supplies the real
//! Stripe transport; worker state and captured owner effects are persisted by
//! the caller's serializable Holding unit.
use crate::domain::stripe::{StripeMode, StripePaymentSnapshot, provider_mismatch, stripe_id};
use erpx_platform_shared_server::public::BusinessError;
use serde_json::Value;
use std::{future::Future, pin::Pin};
pub type StripeFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StripeHttpMethod {
    Get,
    Post,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StripeProviderRequest {
    pub mode: StripeMode,
    pub method: StripeHttpMethod,
    pub path: String,
    pub account_id: Option<String>,
    pub idempotency_key: Option<String>,
    pub form: Vec<(String, String)>,
}
pub trait StripeProviderPort: Send + Sync {
    fn execute<'a>(&'a self, request: &'a StripeProviderRequest) -> StripeFuture<'a, Value>;
}
impl StripeProviderRequest {
    pub fn create_account(
        job_id: &str,
        company: &str,
        holding: &str,
        country: &str,
        settlement_currency: &str,
    ) -> Result<Self, BusinessError> {
        if [job_id, company, holding].iter().any(|v| {
            v.is_empty()
                || v.len() > 200
                || !v
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':'))
        }) || country.len() != 2
            || !country.bytes().all(|b| b.is_ascii_uppercase())
            || settlement_currency.len() != 3
            || !settlement_currency.bytes().all(|b| b.is_ascii_uppercase())
        {
            return Err(provider_mismatch());
        }
        let mut form = vec![
            ("country".into(), country.into()),
            (
                "default_currency".into(),
                settlement_currency.to_ascii_lowercase(),
            ),
            ("controller[fees][payer]".into(), "account".into()),
            ("controller[losses][payments]".into(), "stripe".into()),
            ("controller[requirement_collection]".into(), "stripe".into()),
            ("controller[stripe_dashboard][type]".into(), "full".into()),
            (
                "capabilities[card_payments][requested]".into(),
                "true".into(),
            ),
            ("capabilities[transfers][requested]".into(), "true".into()),
            ("metadata[erpx_company_id]".into(), company.into()),
            ("metadata[erpx_holding_id]".into(), holding.into()),
            ("metadata[erpx_pos_connection_id]".into(), job_id.into()),
        ];
        if country == "TH" && settlement_currency == "THB" {
            form.push((
                "capabilities[promptpay_payments][requested]".into(),
                "true".into(),
            ));
        }
        Ok(Self {
            mode: StripeMode::Test,
            method: StripeHttpMethod::Post,
            path: "accounts".into(),
            account_id: None,
            idempotency_key: Some(format!("pos-native-connect-{job_id}")),
            form,
        })
    }
    pub fn onboarding_link(
        account: &str,
        job_id: &str,
        return_url: &str,
    ) -> Result<Self, BusinessError> {
        if !stripe_id(account, "acct_")
            || job_id.is_empty()
            || job_id.len() > 200
            || !job_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !return_url.starts_with("https://")
            || return_url.len() > 2048
            || return_url
                .bytes()
                .any(|b| b <= 0x20 || b >= 0x7f || b == b'\\' || b == b'#')
        {
            return Err(provider_mismatch());
        }
        Ok(Self {
            mode: StripeMode::Test,
            method: StripeHttpMethod::Post,
            path: "account_links".into(),
            account_id: None,
            idempotency_key: Some(format!("pos-native-link-{job_id}")),
            form: vec![
                ("account".into(), account.into()),
                ("type".into(), "account_onboarding".into()),
                ("return_url".into(), return_url.into()),
                ("refresh_url".into(), return_url.into()),
            ],
        })
    }

    pub fn account(account: &str, mode: StripeMode) -> Result<Self, BusinessError> {
        if !stripe_id(account, "acct_") {
            return Err(provider_mismatch());
        }
        Ok(Self {
            mode,
            method: StripeHttpMethod::Get,
            path: format!("accounts/{account}"),
            account_id: None,
            idempotency_key: None,
            form: vec![],
        })
    }
    pub fn country(country: &str, mode: StripeMode) -> Result<Self, BusinessError> {
        if country.len() != 2 || !country.bytes().all(|b| b.is_ascii_uppercase()) {
            return Err(provider_mismatch());
        }
        Ok(Self {
            mode,
            method: StripeHttpMethod::Get,
            path: format!("country_specs/{country}"),
            account_id: None,
            idempotency_key: None,
            form: vec![],
        })
    }
    pub fn checkout(
        snapshot: &StripePaymentSnapshot,
        return_url: &str,
        now: i64,
    ) -> Result<Self, BusinessError> {
        snapshot.validate()?;
        if snapshot.provider_id.is_some()
            || now < snapshot.created_at
            || now - snapshot.created_at >= crate::domain::stripe::MAX_PROVIDER_AGE_MS
        {
            return Err(crate::domain::stripe::stripe_invalid(
                "POS_PROVIDER_LOOKUP_REQUIRED",
                "Review the existing provider attempt before creating another payment.",
            ));
        }
        // The exact registered Holding origin is checked by composition. A
        // path/query supplied by a browser is never accepted by this builder.
        if !return_url.starts_with("https://")
            || return_url.len() > 2048
            || return_url
                .bytes()
                .any(|b| b <= 0x20 || b >= 0x7f || b == b'\\' || b == b'#')
        {
            return Err(provider_mismatch());
        }
        let mut form = vec![
            ("mode".into(), "payment".into()),
            ("payment_method_types[0]".into(), "card".into()),
            (
                "line_items[0][price_data][currency]".into(),
                snapshot.currency.to_ascii_lowercase(),
            ),
            (
                "line_items[0][price_data][unit_amount]".into(),
                snapshot.amount_minor.to_string(),
            ),
            (
                "line_items[0][price_data][product_data][name]".into(),
                snapshot.sale_number.clone(),
            ),
            ("line_items[0][quantity]".into(), "1".into()),
            ("success_url".into(), return_url.into()),
            ("cancel_url".into(), return_url.into()),
            (
                "expires_at".into(),
                (snapshot.created_at / 1000 + 86_400).to_string(),
            ),
        ];
        for (key, value) in [
            ("pos_payment_id", &snapshot.payment_id),
            ("erpx_company_id", &snapshot.company_id),
            ("erpx_holding_id", &snapshot.holding_id),
        ] {
            form.push((format!("metadata[{key}]"), value.clone()));
            form.push((
                format!("payment_intent_data[metadata][{key}]"),
                value.clone(),
            ));
        }
        Ok(Self {
            mode: snapshot.mode,
            method: StripeHttpMethod::Post,
            path: "checkout/sessions".into(),
            account_id: Some(snapshot.account_id.clone()),
            idempotency_key: Some(format!("pos-checkout-{}", snapshot.payment_id)),
            form,
        })
    }
    pub fn lookup_checkout(snapshot: &StripePaymentSnapshot) -> Result<Self, BusinessError> {
        snapshot.validate()?;
        let id = snapshot
            .provider_id
            .as_deref()
            .filter(|id| stripe_id(id, "cs_"))
            .ok_or_else(provider_mismatch)?;
        Ok(Self {
            mode: snapshot.mode,
            method: StripeHttpMethod::Get,
            path: format!("checkout/sessions/{id}"),
            account_id: Some(snapshot.account_id.clone()),
            idempotency_key: None,
            form: vec![],
        })
    }
    pub fn expire_checkout(snapshot: &StripePaymentSnapshot) -> Result<Self, BusinessError> {
        let mut request = Self::lookup_checkout(snapshot)?;
        request.method = StripeHttpMethod::Post;
        request.path.push_str("/expire");
        request.idempotency_key = Some(format!("pos-cancel-{}", snapshot.payment_id));
        Ok(request)
    }
    pub fn refund(
        snapshot: &StripePaymentSnapshot,
        refund_payment_id: &str,
        payment_intent: &str,
        amount: i64,
    ) -> Result<Self, BusinessError> {
        snapshot.validate()?;
        if refund_payment_id.is_empty()
            || refund_payment_id.len() > 200
            || !refund_payment_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            || !stripe_id(payment_intent, "pi_")
            || amount <= 0
            || amount > snapshot.amount_minor
        {
            return Err(provider_mismatch());
        }
        let form = vec![
            ("payment_intent".into(), payment_intent.into()),
            ("amount".into(), amount.to_string()),
            (
                "metadata[pos_refund_payment_id]".into(),
                refund_payment_id.into(),
            ),
            (
                "metadata[pos_payment_id]".into(),
                snapshot.payment_id.clone(),
            ),
            (
                "metadata[erpx_company_id]".into(),
                snapshot.company_id.clone(),
            ),
            (
                "metadata[erpx_holding_id]".into(),
                snapshot.holding_id.clone(),
            ),
        ];
        Ok(Self {
            mode: snapshot.mode,
            method: StripeHttpMethod::Post,
            path: "refunds".into(),
            account_id: Some(snapshot.account_id.clone()),
            idempotency_key: Some(format!("pos-refund-{refund_payment_id}")),
            form,
        })
    }
}

/// An authority reference, not a stored grant. The worker re-reads current IAM
/// before initiating provider side effects. Verified money is settled even if
/// the original cashier's role subsequently changes.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StripeJobActor {
    pub binding_json: String,
    pub user_id: String,
    pub assignment_id: String,
    pub holding_id: String,
    pub company_id: String,
    pub branch_id: Option<String>,
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum StripeWork {
    Connect {
        country: String,
        settlement_currency: String,
        holding_slug: String,
        return_url: String,
    },
    Refresh {
        account_id: String,
        holding_slug: String,
        return_url: String,
    },
    Checkout {
        payment: StripePaymentSnapshot,
        return_url: String,
    },
    CheckPayment {
        payment: StripePaymentSnapshot,
    },
    CancelPayment {
        payment: StripePaymentSnapshot,
    },
    Refund {
        payment: StripePaymentSnapshot,
        refund_payment_id: String,
        payment_intent_id: String,
        amount_minor: i64,
    },
    CheckRefund {
        payment: StripePaymentSnapshot,
        refund_payment_id: String,
        payment_intent_id: String,
        amount_minor: i64,
        provider_id: String,
    },
}
impl StripeWork {
    pub fn job_kind(&self) -> &'static str {
        match self {
            Self::Connect { .. } => "stripe_native_connect",
            Self::Refresh { .. } => "stripe_native_refresh",
            Self::Checkout { .. } => "stripe_native_checkout",
            Self::CheckPayment { .. } => "stripe_native_check_payment",
            Self::CancelPayment { .. } => "stripe_native_cancel",
            Self::Refund { .. } => "stripe_native_refund",
            Self::CheckRefund { .. } => "stripe_native_check_refund",
        }
    }
    pub fn payment(&self) -> Option<&StripePaymentSnapshot> {
        match self {
            Self::Checkout { payment, .. }
            | Self::CheckPayment { payment }
            | Self::CancelPayment { payment }
            | Self::Refund { payment, .. }
            | Self::CheckRefund { payment, .. } => Some(payment),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StripeWorkPayload {
    pub version: u8,
    pub actor: StripeJobActor,
    pub work: StripeWork,
}
impl StripeWorkPayload {
    pub fn validate(&self) -> Result<(), BusinessError> {
        if self.version != 1 {
            return Err(provider_mismatch());
        }
        for id in [
            &self.actor.user_id,
            &self.actor.assignment_id,
            &self.actor.holding_id,
            &self.actor.company_id,
        ] {
            if id.is_empty()
                || id.len() > 200
                || !id
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':'))
            {
                return Err(provider_mismatch());
            }
        }
        if self.actor.binding_json.len() > 16_384 {
            return Err(provider_mismatch());
        }
        let binding: Value =
            serde_json::from_str(&self.actor.binding_json).map_err(|_| provider_mismatch())?;
        for (key, expected) in [
            ("userId", &self.actor.user_id),
            ("assignmentId", &self.actor.assignment_id),
            ("holdingId", &self.actor.holding_id),
            ("companyId", &self.actor.company_id),
        ] {
            if binding.get(key).and_then(Value::as_str) != Some(expected.as_str()) {
                return Err(provider_mismatch());
            }
        }
        if binding.get("branchId").and_then(Value::as_str) != self.actor.branch_id.as_deref() {
            return Err(provider_mismatch());
        }
        match &self.work {
            StripeWork::Connect {
                country,
                settlement_currency,
                holding_slug,
                return_url,
            } => {
                if self.actor.branch_id.is_some()
                    || country.len() != 2
                    || !country.bytes().all(|b| b.is_ascii_uppercase())
                    || settlement_currency.len() != 3
                    || !settlement_currency.bytes().all(|b| b.is_ascii_uppercase())
                    || holding_slug.is_empty()
                    || holding_slug.len() > 128
                    || !holding_slug.bytes().all(|b| {
                        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-'
                    })
                    || !return_url.starts_with("https://")
                {
                    return Err(provider_mismatch());
                }
            }
            StripeWork::Refresh {
                account_id,
                holding_slug,
                return_url,
            } => {
                if self.actor.branch_id.is_some()
                    || !stripe_id(account_id, "acct_")
                    || holding_slug.is_empty()
                    || !return_url.starts_with("https://")
                {
                    return Err(provider_mismatch());
                }
            }
            _ => {}
        }
        if let Some(p) = self.work.payment() {
            p.validate()?;
            if p.company_id != self.actor.company_id
                || p.holding_id != self.actor.holding_id
                || self
                    .actor
                    .branch_id
                    .as_ref()
                    .is_some_and(|b| b != &p.branch_id)
            {
                return Err(provider_mismatch());
            }
        }
        Ok(())
    }
}
#[derive(Clone, Debug)]
pub struct LeasedStripeWork {
    pub id: String,
    pub record_id: String,
    pub payload: StripeWorkPayload,
    pub token: String,
    pub lease_until: i64,
    pub attempts: i64,
    pub created_at: i64,
}
pub trait StripeWorkAuthority: Send + Sync {
    /// Revalidate the actual assignment, module and permission in its owner.
    fn require_current<'a>(&'a self, payload: &'a StripeWorkPayload) -> StripeFuture<'a, ()>;
    fn require_owned<'a>(&'a self, payload: &'a StripeWorkPayload) -> StripeFuture<'a, ()>;
    fn retain_request<'a>(
        &'a self,
        payload: &'a StripeWorkPayload,
        request: &'a StripeProviderRequest,
    ) -> StripeFuture<'a, StripeProviderRequest>;
    fn renew<'a>(&'a self, payload: &'a StripeWorkPayload) -> StripeFuture<'a, ()>;
}

#[derive(Clone, Debug)]
pub enum StripeWorkOutcome {
    Connection {
        profile: crate::domain::stripe::StripeAccountProfile,
        onboarding_url: String,
        expires_at: i64,
    },
    Checkout(crate::domain::stripe::StripePaymentEvidence),
    Refund {
        provider_id: String,
        state: crate::domain::stripe::StripeRefundEvidence,
    },
}
async fn call<P: StripeProviderPort, A: StripeWorkAuthority>(
    provider: &P,
    authority: &A,
    payload: &StripeWorkPayload,
    request: StripeProviderRequest,
) -> Result<Value, BusinessError> {
    let request = if request.method == StripeHttpMethod::Post {
        authority.retain_request(payload, &request).await?
    } else {
        request
    };
    authority.renew(payload).await?;
    let value = provider.execute(&request).await?;
    authority.renew(payload).await?;
    Ok(value)
}
fn provider_text<'a>(value: &'a Value, key: &str) -> Result<&'a str, BusinessError> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|v| !v.is_empty() && v.len() <= 4096)
        .ok_or_else(provider_mismatch)
}
fn connected_get(
    payment: &StripePaymentSnapshot,
    resource: &str,
    id: &str,
) -> Result<StripeProviderRequest, BusinessError> {
    let prefix = match resource {
        "payment_intents" => "pi_",
        "charges" => "ch_",
        "refunds" => "re_",
        _ => return Err(provider_mismatch()),
    };
    if !stripe_id(id, prefix) {
        return Err(provider_mismatch());
    }
    Ok(StripeProviderRequest {
        mode: payment.mode,
        method: StripeHttpMethod::Get,
        path: format!("{resource}/{id}"),
        account_id: Some(payment.account_id.clone()),
        idempotency_key: None,
        form: vec![],
    })
}
async fn checkout_evidence<P: StripeProviderPort, A: StripeWorkAuthority>(
    provider: &P,
    authority: &A,
    payload: &StripeWorkPayload,
    payment: &StripePaymentSnapshot,
    session: Value,
) -> Result<crate::domain::stripe::StripePaymentEvidence, BusinessError> {
    // Polling recovery requires actual automatic-capture provider evidence.
    if session.get("status").and_then(Value::as_str) == Some("complete")
        && session.get("payment_status").and_then(Value::as_str) == Some("paid")
    {
        let pi = provider_text(&session, "payment_intent")?;
        let intent = call(
            provider,
            authority,
            payload,
            connected_get(payment, "payment_intents", pi)?,
        )
        .await?;
        let charge_id = provider_text(&intent, "latest_charge")?;
        let charge = call(
            provider,
            authority,
            payload,
            connected_get(payment, "charges", charge_id)?,
        )
        .await?;
        crate::domain::stripe::verify_checkout_charge(payment, &session, &intent, &charge)
    } else {
        crate::domain::stripe::verify_checkout(payment, &session, None)
    }
}
/// Perform only typed provider work. The caller persists the outcome and real
/// Finance effects with the same POS lease in a fresh serializable unit.
pub async fn perform_stripe_work<P: StripeProviderPort, A: StripeWorkAuthority>(
    provider: &P,
    authority: &A,
    job: &LeasedStripeWork,
    now: i64,
) -> Result<StripeWorkOutcome, BusinessError> {
    job.payload.validate()?;
    match &job.payload.work {
        StripeWork::CheckPayment { .. } | StripeWork::CheckRefund { .. } => {
            authority.require_owned(&job.payload).await?
        }
        _ => authority.require_current(&job.payload).await?,
    }
    use crate::domain::stripe::{
        StripeAccountProfile, StripePaymentEvidence, stripe_hosted_url, verify_refund,
    };
    match &job.payload.work {
        StripeWork::Connect {
            country,
            settlement_currency,
            return_url,
            ..
        } => {
            let spec = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::country(country, StripeMode::Test)?,
            )
            .await?;
            if provider_text(&spec, "id")? != country
                || provider_text(&spec, "object")? != "country_spec"
                || spec
                    .get("supported_bank_account_currencies")
                    .and_then(Value::as_object)
                    .is_none_or(|currencies| {
                        !currencies.contains_key(&settlement_currency.to_ascii_lowercase())
                    })
            {
                return Err(crate::domain::stripe::stripe_invalid(
                    "POS_STRIPE_SETTLEMENT_CURRENCY_UNAVAILABLE",
                    "The provider country does not support the requested settlement currency.",
                ));
            }
            let account = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::create_account(
                    &job.id,
                    &job.payload.actor.company_id,
                    &job.payload.actor.holding_id,
                    country,
                    settlement_currency,
                )?,
            )
            .await?;
            let id = provider_text(&account, "id")?;
            verify_account_metadata(&account, &job.payload)?;
            let profile = StripeAccountProfile::from_provider(&account, &spec, id)?;
            if &profile.country != country || &profile.settlement_currency != settlement_currency {
                return Err(provider_mismatch());
            }
            let link = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::onboarding_link(id, &job.id, return_url)?,
            )
            .await?;
            let url = provider_text(&link, "url")?;
            let expires = link
                .get("expires_at")
                .and_then(Value::as_i64)
                .and_then(|t| t.checked_mul(1000))
                .filter(|t| *t > now)
                .ok_or_else(provider_mismatch)?;
            if !stripe_hosted_url(url, "connect.stripe.com") {
                return Err(provider_mismatch());
            }
            Ok(StripeWorkOutcome::Connection {
                profile,
                onboarding_url: url.into(),
                expires_at: expires,
            })
        }
        StripeWork::Refresh {
            account_id,
            return_url,
            ..
        } => {
            let account = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::account(account_id, StripeMode::Test)?,
            )
            .await?;
            verify_account_metadata(&account, &job.payload)?;
            let spec = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::country(
                    provider_text(&account, "country")?,
                    StripeMode::Test,
                )?,
            )
            .await?;
            let profile = StripeAccountProfile::from_provider(&account, &spec, account_id)?;
            let link = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::onboarding_link(account_id, &job.id, return_url)?,
            )
            .await?;
            let url = provider_text(&link, "url")?;
            let expires = link
                .get("expires_at")
                .and_then(Value::as_i64)
                .and_then(|t| t.checked_mul(1000))
                .filter(|t| *t > now)
                .ok_or_else(provider_mismatch)?;
            if !stripe_hosted_url(url, "connect.stripe.com") {
                return Err(provider_mismatch());
            }
            Ok(StripeWorkOutcome::Connection {
                profile,
                onboarding_url: url.into(),
                expires_at: expires,
            })
        }
        StripeWork::Checkout {
            payment,
            return_url,
        } => {
            let created = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::checkout(payment, return_url, now)?,
            )
            .await?;
            let id = provider_text(&created, "id")?;
            let mut captured = payment.clone();
            captured.provider_id = Some(id.into());
            // Retrieve after an idempotent create: its cached response might
            // precede a customer payment completed while a worker restarted.
            let session = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::lookup_checkout(&captured)?,
            )
            .await?;
            Ok(StripeWorkOutcome::Checkout(
                checkout_evidence(provider, authority, &job.payload, &captured, session).await?,
            ))
        }
        StripeWork::CheckPayment { payment } => {
            let session = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::lookup_checkout(payment)?,
            )
            .await?;
            Ok(StripeWorkOutcome::Checkout(
                checkout_evidence(provider, authority, &job.payload, payment, session).await?,
            ))
        }
        StripeWork::CancelPayment { payment } => {
            let session = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::lookup_checkout(payment)?,
            )
            .await?;
            let evidence =
                checkout_evidence(provider, authority, &job.payload, payment, session).await?;
            match evidence {
                StripePaymentEvidence::Open { .. } => {
                    let expired = call(
                        provider,
                        authority,
                        &job.payload,
                        StripeProviderRequest::expire_checkout(payment)?,
                    )
                    .await?;
                    Ok(StripeWorkOutcome::Checkout(
                        checkout_evidence(provider, authority, &job.payload, payment, expired)
                            .await?,
                    ))
                }
                other => Ok(StripeWorkOutcome::Checkout(other)),
            }
        }
        StripeWork::Refund {
            payment,
            refund_payment_id,
            payment_intent_id,
            amount_minor,
        } => {
            let refund = call(
                provider,
                authority,
                &job.payload,
                StripeProviderRequest::refund(
                    payment,
                    refund_payment_id,
                    payment_intent_id,
                    *amount_minor,
                )?,
            )
            .await?;
            let id = provider_text(&refund, "id")?.to_owned();
            let state = verify_refund(
                &refund,
                payment,
                refund_payment_id,
                payment_intent_id,
                *amount_minor,
                None,
            )?;
            Ok(StripeWorkOutcome::Refund {
                provider_id: id,
                state,
            })
        }
        StripeWork::CheckRefund {
            payment,
            refund_payment_id,
            payment_intent_id,
            amount_minor,
            provider_id,
        } => {
            let refund = call(
                provider,
                authority,
                &job.payload,
                connected_get(payment, "refunds", provider_id)?,
            )
            .await?;
            let state = verify_refund(
                &refund,
                payment,
                refund_payment_id,
                payment_intent_id,
                *amount_minor,
                Some(provider_id),
            )?;
            Ok(StripeWorkOutcome::Refund {
                provider_id: provider_id.clone(),
                state,
            })
        }
    }
}
fn verify_account_metadata(
    account: &Value,
    payload: &StripeWorkPayload,
) -> Result<(), BusinessError> {
    let metadata = account.get("metadata").ok_or_else(provider_mismatch)?;
    if provider_text(metadata, "erpx_company_id")? != payload.actor.company_id
        || provider_text(metadata, "erpx_holding_id")? != payload.actor.holding_id
    {
        return Err(provider_mismatch());
    }
    Ok(())
}
