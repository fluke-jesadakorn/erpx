//! Owner-local HTTP ingress for the native Ecommerce cart/checkout commands.
//!
//! Transport facts only: a registered Host/Holding target, exact browser
//! origin, Idempotency-Key, the bounded retained cart/checkout wire bodies
//! and business-error mapping. This is the typed counterpart of the generic
//! wave2 positional transport: each route parses the retained TS wire shape
//! (`cartSchema`, `lineSchema`, `checkoutSchema`, checkout `actionSchema`
//! subset) into the validated domain facts in `domain::cart`, and the backend
//! binds them to the closed wave2 owner writes. Session, Company/branch
//! authority, package admission, Commerce sales-order orchestration and the
//! Finance quote remain composition responsibilities behind
//! [`EcommerceCartHttpBackend`]; composition mounts this router beside the
//! channel/review and listing routers against the same Holding targets.
use super::ecommerce_http::{
    EcommerceHttpFuture, EcommerceHttpResponse, bounded, error_response, unique_header,
    valid_command, valid_origin,
};
use crate::domain::cart::{
    AbandonCart, AddCartLine, CreateCart, CreateCheckout, ValidatedCartLine,
    ValidatedCheckoutAction, ValidatedFulfillmentLink, max_links, max_return_lines,
    quantity_milli, valid_checkout_action_common, valid_date, valid_link_id,
};
use crate::domain::command::{js_trim, request_invalid, valid_text};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, Path, Request, Response, Router, State, body::to_bytes, post, serde_json,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind, RecordId};
use serde_json::Value;
use std::{collections::BTreeMap, sync::Arc};

const BODY_LIMIT: usize = 8 * 1024;

pub struct EcommerceCartCreateHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub key: &'a str,
    pub channel_id: &'a str,
    pub party_id: &'a str,
    pub warehouse_id: &'a str,
    pub currency: &'a str,
    pub headers: &'a HeaderMap,
}

pub struct EcommerceCartLineHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub key: &'a str,
    pub cart_id: &'a str,
    pub listing_id: &'a str,
    pub listing_version: i64,
    pub expected_version: i64,
    pub quantity_milli: i64,
    pub headers: &'a HeaderMap,
}

pub struct EcommerceCartAbandonHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub key: &'a str,
    pub cart_id: &'a str,
    pub expected_version: i64,
    pub reason: &'a str,
    pub headers: &'a HeaderMap,
}

pub struct EcommerceCheckoutCreateHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub key: &'a str,
    pub cart_id: &'a str,
    pub expected_version: i64,
    pub sales_order_id: &'a str,
    pub headers: &'a HeaderMap,
}

pub struct EcommerceCheckoutActionHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub key: &'a str,
    pub action: &'a ValidatedCheckoutAction,
    pub headers: &'a HeaderMap,
}

/// Composition-owned session, authority, Commerce/Finance ports and owner
/// unit. The router never mints an actor, Company scope, sales order or
/// Money snapshot.
pub trait EcommerceCartHttpBackend: Send + Sync {
    fn create_cart<'a>(
        &'a self,
        request: EcommerceCartCreateHttpRequest<'a>,
    ) -> EcommerceHttpFuture<'a, EcommerceHttpResponse>;

    fn add_cart_line<'a>(
        &'a self,
        request: EcommerceCartLineHttpRequest<'a>,
    ) -> EcommerceHttpFuture<'a, EcommerceHttpResponse>;

    fn abandon_cart<'a>(
        &'a self,
        request: EcommerceCartAbandonHttpRequest<'a>,
    ) -> EcommerceHttpFuture<'a, EcommerceHttpResponse>;

    fn create_checkout<'a>(
        &'a self,
        request: EcommerceCheckoutCreateHttpRequest<'a>,
    ) -> EcommerceHttpFuture<'a, EcommerceHttpResponse>;

    fn checkout_action<'a>(
        &'a self,
        request: EcommerceCheckoutActionHttpRequest<'a>,
    ) -> EcommerceHttpFuture<'a, EcommerceHttpResponse>;
}

pub struct EcommerceCartHttpTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
    pub backend: Arc<dyn EcommerceCartHttpBackend>,
}

pub struct EcommerceCartHttpState {
    targets: BTreeMap<(String, String), EcommerceCartHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a EcommerceCartHttpTarget,
    host: &'a str,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin.",
    )
}

fn command_key_required() -> BusinessError {
    BusinessError::invalid(
        "COMMAND_KEY_REQUIRED",
        "Use a valid Idempotency-Key for this action.",
    )
}

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "ECOMMERCE_HTTP_CONFIGURATION_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

fn receipt_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "ECOMMERCE_SOURCE_INVALID",
        "The Ecommerce cart/checkout receipt could not be read back.",
    )
}

impl EcommerceCartHttpState {
    pub fn new(targets: Vec<EcommerceCartHttpTarget>) -> Result<Self, BusinessError> {
        let mut configured = BTreeMap::new();
        for target in targets {
            if target.host.is_empty()
                || target.holding_slug.is_empty()
                || target.holding_slug.len() > 128
                || !target.holding_slug.bytes().all(|byte| {
                    byte.is_ascii_lowercase()
                        || byte.is_ascii_digit()
                        || matches!(byte, b'_' | b'-')
                })
                || !valid_origin(&target.origin)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(configuration_invalid());
            }
        }
        Ok(Self {
            targets: configured,
        })
    }

    fn target<'a>(
        &'a self,
        headers: &'a HeaderMap,
        holding_slug: &str,
    ) -> Result<ParsedTarget<'a>, BusinessError> {
        let host = unique_header(headers, "host")?
            .filter(|value| !value.is_empty())
            .ok_or_else(missing)?;
        let target = self
            .targets
            .get(&(host.to_owned(), holding_slug.to_owned()))
            .ok_or_else(missing)?;
        let origin = unique_header(headers, "origin")?;
        if origin.is_some_and(|value| value != target.origin) {
            return Err(origin_forbidden());
        }
        Ok(ParsedTarget { target, host })
    }

    fn content_type(headers: &HeaderMap) -> Result<(), BusinessError> {
        let content_type = unique_header(headers, "content-type")?
            .ok_or_else(request_invalid)?
            .split(';')
            .next()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if content_type != "application/json" {
            return Err(request_invalid());
        }
        Ok(())
    }

    fn command_key(headers: &HeaderMap) -> Result<CommandKey, BusinessError> {
        let key = unique_header(headers, "idempotency-key")?
            .filter(|value| !value.is_empty())
            .ok_or_else(command_key_required)?;
        CommandKey::new(key)
    }

    fn prelude<'a>(
        &'a self,
        headers: &'a HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<(ParsedTarget<'a>, CommandKey), BusinessError> {
        if query.is_some_and(|value| !value.is_empty()) || body.len() > BODY_LIMIT {
            return Err(request_invalid());
        }
        let target = self.target(headers, holding_slug)?;
        Self::content_type(headers)?;
        let key = Self::command_key(headers)?;
        Ok((target, key))
    }

    fn finish(response: EcommerceHttpResponse) -> Result<Value, BusinessError> {
        if !valid_command(&response.data) || !response.context.is_object() {
            return Err(receipt_invalid());
        }
        Ok(response.value())
    }

    /// Exact POST handler for an open cart used by the Router and tests.
    pub async fn create_cart(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self.create_cart_inner(headers, holding_slug, query, body).await {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }

    async fn create_cart_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<Value, BusinessError> {
        let (target, key) = self.prelude(headers, holding_slug, query, body)?;
        let cart = parse_cart(body, key)?;
        let validated = cart.validate()?;
        let response = target
            .target
            .backend
            .create_cart(EcommerceCartCreateHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                key: cart.key.as_str(),
                channel_id: &validated.channel_id,
                party_id: &validated.party_id,
                warehouse_id: &validated.warehouse_id,
                currency: &validated.currency,
                headers,
            })
            .await?;
        Self::finish(response)
    }

    /// Exact POST handler for a cart line used by the Router and tests.
    pub async fn add_cart_line(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        cart_id: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self
            .add_cart_line_inner(headers, holding_slug, cart_id, query, body)
            .await
        {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }

    async fn add_cart_line_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        cart_id: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<Value, BusinessError> {
        let (target, key) = self.prelude(headers, holding_slug, query, body)?;
        let cart_id = RecordId::new(cart_id).map_err(|_| request_invalid())?;
        let command = parse_line(body, key, cart_id)?;
        let validated: ValidatedCartLine = command.validate()?;
        let response = target
            .target
            .backend
            .add_cart_line(EcommerceCartLineHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                key: command.key.as_str(),
                cart_id: &validated.cart_id,
                listing_id: &validated.listing_id,
                listing_version: validated.listing_version,
                expected_version: validated.expected_version,
                quantity_milli: validated.quantity_milli,
                headers,
            })
            .await?;
        Self::finish(response)
    }

    /// Exact POST handler for cart abandonment used by the Router and tests.
    pub async fn abandon_cart(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        cart_id: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self
            .abandon_cart_inner(headers, holding_slug, cart_id, query, body)
            .await
        {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }

    async fn abandon_cart_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        cart_id: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<Value, BusinessError> {
        let (target, key) = self.prelude(headers, holding_slug, query, body)?;
        let cart_id = RecordId::new(cart_id).map_err(|_| request_invalid())?;
        let command = parse_abandon(body, key, cart_id)?;
        let validated = command.validate()?;
        let response = target
            .target
            .backend
            .abandon_cart(EcommerceCartAbandonHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                key: command.key.as_str(),
                cart_id: &validated.cart_id,
                expected_version: validated.expected_version,
                reason: &validated.reason,
                headers,
            })
            .await?;
        Self::finish(response)
    }

    /// Exact POST handler for checkout creation used by the Router and tests.
    pub async fn create_checkout(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self
            .create_checkout_inner(headers, holding_slug, query, body)
            .await
        {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }

    async fn create_checkout_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<Value, BusinessError> {
        let (target, key) = self.prelude(headers, holding_slug, query, body)?;
        let checkout = parse_checkout(body, key)?;
        let validated = checkout.validate()?;
        let response = target
            .target
            .backend
            .create_checkout(EcommerceCheckoutCreateHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                key: checkout.key.as_str(),
                cart_id: &validated.cart_id,
                expected_version: validated.expected_version,
                sales_order_id: &validated.sales_order_id,
                headers,
            })
            .await?;
        Self::finish(response)
    }

    /// Exact POST handler for approve-order / sync-fulfillment /
    /// request-return used by the Router and tests.
    pub async fn checkout_action(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        checkout_id: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Response {
        match self
            .checkout_action_inner(headers, holding_slug, checkout_id, query, body)
            .await
        {
            Ok(value) => bounded(value),
            Err(error) => error_response(error),
        }
    }

    async fn checkout_action_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        checkout_id: &str,
        query: Option<&str>,
        body: &[u8],
    ) -> Result<Value, BusinessError> {
        let (target, key) = self.prelude(headers, holding_slug, query, body)?;
        let action = parse_checkout_action(body, checkout_id)?;
        let response = target
            .target
            .backend
            .checkout_action(EcommerceCheckoutActionHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                key: key.as_str(),
                action: &action,
                headers,
            })
            .await?;
        Self::finish(response)
    }
}

fn exact_object(body: &[u8]) -> Result<serde_json::Map<String, Value>, BusinessError> {
    let value: Value = serde_json::from_slice(body).map_err(|_| request_invalid())?;
    value.as_object().cloned().ok_or_else(request_invalid)
}

fn text<'a>(object: &'a serde_json::Map<String, Value>, name: &str) -> Result<&'a str, BusinessError> {
    object
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(request_invalid)
}

fn version(object: &serde_json::Map<String, Value>, name: &str) -> Result<i64, BusinessError> {
    object
        .get(name)
        .and_then(Value::as_i64)
        .ok_or_else(request_invalid)
}

fn record(object: &serde_json::Map<String, Value>, name: &str) -> Result<RecordId, BusinessError> {
    RecordId::new(text(object, name)?).map_err(|_| request_invalid())
}

fn parse_cart(body: &[u8], key: CommandKey) -> Result<CreateCart, BusinessError> {
    let object = exact_object(body)?;
    if object.len() != 4
        || !object.contains_key("channelId")
        || !object.contains_key("partyId")
        || !object.contains_key("warehouseId")
        || !object.contains_key("currency")
    {
        return Err(request_invalid());
    }
    Ok(CreateCart {
        key,
        channel_id: record(&object, "channelId")?,
        party_id: record(&object, "partyId")?,
        warehouse_id: record(&object, "warehouseId")?,
        currency: text(&object, "currency")?.to_owned(),
    })
}

fn parse_line(
    body: &[u8],
    key: CommandKey,
    cart_id: RecordId,
) -> Result<AddCartLine, BusinessError> {
    let object = exact_object(body)?;
    if object.len() != 4
        || !object.contains_key("expectedVersion")
        || !object.contains_key("listingId")
        || !object.contains_key("listingVersion")
        || !object.contains_key("quantity")
    {
        return Err(request_invalid());
    }
    Ok(AddCartLine {
        key,
        cart_id,
        listing_id: record(&object, "listingId")?,
        listing_version: version(&object, "listingVersion")?,
        expected_version: version(&object, "expectedVersion")?,
        quantity: text(&object, "quantity")?.to_owned(),
    })
}

fn parse_abandon(
    body: &[u8],
    key: CommandKey,
    cart_id: RecordId,
) -> Result<AbandonCart, BusinessError> {
    let object = exact_object(body)?;
    if object.len() != 2
        || !object.contains_key("expectedVersion")
        || !object.contains_key("reason")
    {
        return Err(request_invalid());
    }
    Ok(AbandonCart {
        key,
        cart_id,
        expected_version: version(&object, "expectedVersion")?,
        reason: text(&object, "reason")?.to_owned(),
    })
}

fn parse_checkout(body: &[u8], key: CommandKey) -> Result<CreateCheckout, BusinessError> {
    let object = exact_object(body)?;
    if object.len() != 5
        || !object.contains_key("cartId")
        || !object.contains_key("expectedVersion")
        || !object.contains_key("orderDate")
        || !object.contains_key("dueDate")
        || !object.contains_key("salesOrderId")
    {
        return Err(request_invalid());
    }
    Ok(CreateCheckout {
        key,
        cart_id: record(&object, "cartId")?,
        expected_version: version(&object, "expectedVersion")?,
        order_date: text(&object, "orderDate")?.to_owned(),
        due_date: text(&object, "dueDate")?.to_owned(),
        sales_order_id: record(&object, "salesOrderId")?,
    })
}

fn parse_links(value: &Value) -> Result<Vec<ValidatedFulfillmentLink>, BusinessError> {
    let items = value.as_array().ok_or_else(request_invalid)?;
    if items.len() > max_links() {
        return Err(request_invalid());
    }
    let mut links = Vec::with_capacity(items.len());
    for item in items {
        let object = item.as_object().ok_or_else(request_invalid)?;
        if object.len() != 5
            || !valid_link_id(text(object, "id")?)
            || !valid_link_id(text(object, "fulfillmentId")?)
            || !valid_text(text(object, "status")?, 40)
            || version(object, "orderVersion")? < 1
            || version(object, "createdAt")? < 0
        {
            return Err(request_invalid());
        }
        links.push(ValidatedFulfillmentLink {
            id: text(object, "id")?.to_owned(),
            fulfillment_id: text(object, "fulfillmentId")?.to_owned(),
            order_version: version(object, "orderVersion")?,
            status: text(object, "status")?.to_owned(),
            created_at: version(object, "createdAt")?,
        });
    }
    Ok(links)
}

fn validate_return_lines(value: &Value) -> Result<(), BusinessError> {
    let items = value.as_array().ok_or_else(request_invalid)?;
    if items.is_empty() || items.len() > max_return_lines() {
        return Err(request_invalid());
    }
    for item in items {
        let object = item.as_object().ok_or_else(request_invalid)?;
        if !object.contains_key("lineId") || !object.contains_key("quantity") {
            return Err(request_invalid());
        }
        if !valid_link_id(text(object, "lineId")?)
            || quantity_milli(text(object, "quantity")?).is_none()
        {
            return Err(request_invalid());
        }
        match object.get("condition") {
            Some(Value::String(condition))
                if matches!(condition.as_str(), "unopened" | "damaged" | "unknown") => {}
            Some(_) => return Err(request_invalid()),
            None => {}
        }
        match object.get("conditionNote") {
            Some(Value::String(note)) if js_trim(note).chars().count() <= 500 => {}
            Some(_) => return Err(request_invalid()),
            None => {}
        }
        match object.get("qualityDueDate") {
            Some(Value::String(due)) if due.is_empty() || valid_date(due) => {}
            Some(_) => return Err(request_invalid()),
            None => {}
        }
        if let Some(allocations) = object.get("allocations") {
            let entries = allocations.as_array().ok_or_else(request_invalid)?;
            if entries.len() > 200 {
                return Err(request_invalid());
            }
            for entry in entries {
                let entry = entry.as_object().ok_or_else(request_invalid)?;
                if !valid_link_id(text(entry, "lotId")?)
                    || quantity_milli(text(entry, "quantity")?).is_none()
                {
                    return Err(request_invalid());
                }
            }
        }
        if object
            .keys()
            .any(|name| !matches!(name.as_str(), "lineId" | "quantity" | "condition" | "conditionNote" | "qualityDueDate" | "allocations"))
        {
            return Err(request_invalid());
        }
    }
    Ok(())
}

fn parse_checkout_action(
    body: &[u8],
    checkout_id: &str,
) -> Result<ValidatedCheckoutAction, BusinessError> {
    let object = exact_object(body)?;
    let action = text(&object, "action")?;
    let expected_version = version(&object, "expectedVersion")?;
    let reason = valid_checkout_action_common(checkout_id, expected_version, text(&object, "reason")?)
        .ok_or_else(request_invalid)?;
    let checkout_id = checkout_id.to_owned();
    match action {
        "approve-order" => {
            if object.len() > 5
                || !object.contains_key("salesOrderVersion")
                || object.keys().any(|name| !matches!(name.as_str(), "action" | "expectedVersion" | "reason" | "salesOrderVersion" | "expiresAt"))
            {
                return Err(request_invalid());
            }
            let sales_order_version = version(&object, "salesOrderVersion")?;
            if sales_order_version < 1 {
                return Err(request_invalid());
            }
            let expires_at = match object.get("expiresAt") {
                Some(value) => {
                    let expires = value.as_i64().ok_or_else(request_invalid)?;
                    if expires < 1 {
                        return Err(request_invalid());
                    }
                    Some(expires)
                }
                None => None,
            };
            Ok(ValidatedCheckoutAction::ApproveOrder {
                checkout_id,
                expected_version,
                reason,
                sales_order_version,
                expires_at,
            })
        }
        "sync-fulfillment" => {
            if object.len() != 6
                || !object.contains_key("status")
                || !object.contains_key("salesOrderVersion")
                || !object.contains_key("links")
            {
                return Err(request_invalid());
            }
            let status = text(&object, "status")?;
            if !valid_text(status, 40) {
                return Err(request_invalid());
            }
            let sales_order_version = version(&object, "salesOrderVersion")?;
            if sales_order_version < 1 {
                return Err(request_invalid());
            }
            let links = parse_links(
                object.get("links").ok_or_else(request_invalid)?,
            )?;
            Ok(ValidatedCheckoutAction::SyncFulfillment {
                checkout_id,
                expected_version,
                reason,
                status: status.to_owned(),
                sales_order_version,
                links,
            })
        }
        "request-return" => {
            if object.len() != 9
                || !object.contains_key("fulfillmentId")
                || !object.contains_key("fulfillmentVersion")
                || !object.contains_key("date")
                || !object.contains_key("commerceReturnId")
                || !object.contains_key("returnStatus")
                || !object.contains_key("lines")
            {
                return Err(request_invalid());
            }
            let date = text(&object, "date")?;
            let return_status = text(&object, "returnStatus")?;
            let fulfillment_version = version(&object, "fulfillmentVersion")?;
            if !valid_date(date)
                || !valid_text(return_status, 40)
                || fulfillment_version < 1
                || !valid_link_id(text(&object, "fulfillmentId")?)
                || !valid_link_id(text(&object, "commerceReturnId")?)
            {
                return Err(request_invalid());
            }
            validate_return_lines(object.get("lines").ok_or_else(request_invalid)?)?;
            Ok(ValidatedCheckoutAction::RequestReturn {
                checkout_id,
                expected_version,
                reason,
                fulfillment_id: text(&object, "fulfillmentId")?.to_owned(),
                fulfillment_version,
                date: date.to_owned(),
                commerce_return_id: text(&object, "commerceReturnId")?.to_owned(),
                return_status: return_status.to_owned(),
            })
        }
        _ => Err(request_invalid()),
    }
}

pub fn ecommerce_cart_router(
    targets: Vec<EcommerceCartHttpTarget>,
) -> Result<Router, BusinessError> {
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/ecommerce/carts",
            post(create_cart_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/ecommerce/carts/{cart_id}/lines",
            post(add_cart_line_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/ecommerce/carts/{cart_id}/abandon",
            post(abandon_cart_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/ecommerce/checkouts",
            post(create_checkout_handler),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/ecommerce/checkouts/{checkout_id}/actions",
            post(checkout_action_handler),
        )
        .with_state(Arc::new(EcommerceCartHttpState::new(targets)?)))
}

async fn read_body(request: Request) -> Result<(HeaderMap, Option<String>, Vec<u8>), Response> {
    let (parts, body) = request.into_parts();
    let body = match to_bytes(body, BODY_LIMIT + 1).await {
        Ok(body) => body.to_vec(),
        Err(_) => return Err(error_response(request_invalid())),
    };
    Ok((parts.headers, parts.uri.query().map(str::to_owned), body))
}

async fn create_cart_handler(
    State(state): State<Arc<EcommerceCartHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    match read_body(request).await {
        Ok((headers, query, body)) => {
            state
                .create_cart(&headers, &slug, query.as_deref(), &body)
                .await
        }
        Err(response) => response,
    }
}

async fn add_cart_line_handler(
    State(state): State<Arc<EcommerceCartHttpState>>,
    Path((slug, cart_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    match read_body(request).await {
        Ok((headers, query, body)) => {
            state
                .add_cart_line(&headers, &slug, &cart_id, query.as_deref(), &body)
                .await
        }
        Err(response) => response,
    }
}

async fn abandon_cart_handler(
    State(state): State<Arc<EcommerceCartHttpState>>,
    Path((slug, cart_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    match read_body(request).await {
        Ok((headers, query, body)) => {
            state
                .abandon_cart(&headers, &slug, &cart_id, query.as_deref(), &body)
                .await
        }
        Err(response) => response,
    }
}

async fn create_checkout_handler(
    State(state): State<Arc<EcommerceCartHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    match read_body(request).await {
        Ok((headers, query, body)) => {
            state
                .create_checkout(&headers, &slug, query.as_deref(), &body)
                .await
        }
        Err(response) => response,
    }
}

async fn checkout_action_handler(
    State(state): State<Arc<EcommerceCartHttpState>>,
    Path((slug, checkout_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    match read_body(request).await {
        Ok((headers, query, body)) => {
            state
                .checkout_action(&headers, &slug, &checkout_id, query.as_deref(), &body)
                .await
        }
        Err(response) => response,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::{HeaderValue, StatusCode, header};
    use serde_json::json;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Probe {
        seen: Arc<Mutex<Vec<String>>>,
        bad: bool,
    }

    fn ok(seen: &Arc<Mutex<Vec<String>>>, label: String, bad: bool) -> EcommerceHttpFuture<'static, EcommerceHttpResponse> {
        let seen = seen.clone();
        Box::pin(async move {
            seen.lock().unwrap().push(label);
            Ok(EcommerceHttpResponse {
                data: if bad {
                    json!({"id":"x-1","status":"open"})
                } else {
                    json!({"id":"x-1","status":"open","version":2})
                },
                context: json!({"userId":"user"}),
            })
        })
    }

    impl EcommerceCartHttpBackend for Probe {
        fn create_cart<'a>(&'a self, r: EcommerceCartCreateHttpRequest<'a>) -> EcommerceHttpFuture<'a, EcommerceHttpResponse> {
            ok(&self.seen, format!("cart|{}|{}|{}", r.key, r.channel_id, r.currency), self.bad)
        }
        fn add_cart_line<'a>(&'a self, r: EcommerceCartLineHttpRequest<'a>) -> EcommerceHttpFuture<'a, EcommerceHttpResponse> {
            ok(&self.seen, format!("line|{}|{}|{}|{}|{}", r.cart_id, r.listing_id, r.listing_version, r.expected_version, r.quantity_milli), self.bad)
        }
        fn abandon_cart<'a>(&'a self, r: EcommerceCartAbandonHttpRequest<'a>) -> EcommerceHttpFuture<'a, EcommerceHttpResponse> {
            ok(&self.seen, format!("abandon|{}|{}", r.cart_id, r.expected_version), self.bad)
        }
        fn create_checkout<'a>(&'a self, r: EcommerceCheckoutCreateHttpRequest<'a>) -> EcommerceHttpFuture<'a, EcommerceHttpResponse> {
            ok(&self.seen, format!("checkout|{}|{}|{}", r.cart_id, r.expected_version, r.sales_order_id), self.bad)
        }
        fn checkout_action<'a>(&'a self, r: EcommerceCheckoutActionHttpRequest<'a>) -> EcommerceHttpFuture<'a, EcommerceHttpResponse> {
            let label = match r.action {
                ValidatedCheckoutAction::ApproveOrder { sales_order_version, .. } => format!("approve|{sales_order_version}"),
                ValidatedCheckoutAction::SyncFulfillment { status, links, .. } => format!("sync|{status}|{}", links.len()),
                ValidatedCheckoutAction::RequestReturn { fulfillment_id, .. } => format!("return|{fulfillment_id}"),
            };
            ok(&self.seen, label, self.bad)
        }
    }

    fn target(backend: Arc<dyn EcommerceCartHttpBackend>) -> EcommerceCartHttpTarget {
        EcommerceCartHttpTarget {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            origin: "https://acme.example.test".into(),
            backend,
        }
    }

    fn headers() -> HeaderMap {
        let mut headers = HeaderMap::new();
        for (name, value) in [
            ("host", "acme.example.test"),
            ("content-type", "application/json"),
            ("idempotency-key", "ecommerce-command-0001"),
            ("origin", "https://acme.example.test"),
        ] {
            headers.insert(name, HeaderValue::from_static(value));
        }
        headers
    }

    #[test]
    fn typed_cart_and_checkout_commands_forward_exact_input() {
        sqlx::test_block_on(async {
            let probe = Arc::new(Probe::default());
            let state = EcommerceCartHttpState::new(vec![target(probe.clone())]).unwrap();

            let response = state
                .create_cart(
                    &headers(),
                    "acme",
                    None,
                    br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"usd"}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::OK);

            let response = state
                .add_cart_line(
                    &headers(),
                    "acme",
                    "ecommerce-cart-ecommerce-command-0001",
                    None,
                    br#"{"expectedVersion":1,"listingId":"listing-1","listingVersion":2,"quantity":"2.5"}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::OK);

            let response = state
                .create_checkout(
                    &headers(),
                    "acme",
                    None,
                    br#"{"cartId":"cart-1","expectedVersion":2,"orderDate":"2026-01-02","dueDate":"2026-01-09","salesOrderId":"order-1"}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::OK);

            let response = state
                .checkout_action(
                    &headers(),
                    "acme",
                    "ecommerce-checkout-cart-1",
                    None,
                    br#"{"action":"approve-order","expectedVersion":1,"reason":"Independent approval","salesOrderVersion":5}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::OK);

            let response = state
                .checkout_action(
                    &headers(),
                    "acme",
                    "ecommerce-checkout-cart-1",
                    None,
                    br#"{"action":"sync-fulfillment","expectedVersion":2,"reason":"Carrier delivered","status":"fulfilled","salesOrderVersion":6,"links":[{"id":"link-1","fulfillmentId":"fulfillment-1","orderVersion":6,"status":"fulfilled","createdAt":42}]}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::OK);

            let response = state
                .checkout_action(
                    &headers(),
                    "acme",
                    "ecommerce-checkout-cart-1",
                    None,
                    br#"{"action":"request-return","expectedVersion":3,"reason":"Item damaged","fulfillmentId":"fulfillment-1","fulfillmentVersion":2,"date":"2026-01-10","commerceReturnId":"return-1","returnStatus":"requested","lines":[{"lineId":"line-1","quantity":"1.000","condition":"damaged"}]}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::OK);

            assert_eq!(
                probe.seen.lock().unwrap().as_slice(),
                [
                    "cart|ecommerce-command-0001|channel-1|USD",
                    "line|ecommerce-cart-ecommerce-command-0001|listing-1|2|1|2500",
                    "checkout|cart-1|2|order-1",
                    "approve|5",
                    "sync|fulfilled|1",
                    "return|fulfillment-1",
                ]
            );
        });
    }

    #[test]
    fn malformed_cart_and_checkout_variants_fail_closed() {
        sqlx::test_block_on(async {
            let state = EcommerceCartHttpState::new(vec![target(Arc::new(Probe::default()))]).unwrap();
            for body in [
                br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"US"}"#.to_vec(),
                br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"USD","extra":1}"#.to_vec(),
            ] {
                assert_eq!(
                    state.create_cart(&headers(), "acme", None, &body).await.status(),
                    StatusCode::UNPROCESSABLE_ENTITY
                );
            }
            for body in [
                br#"{"expectedVersion":1,"listingId":"listing-1","listingVersion":2,"quantity":"2.1234"}"#.to_vec(),
                br#"{"expectedVersion":0,"listingId":"listing-1","listingVersion":2,"quantity":"2"}"#.to_vec(),
            ] {
                assert_eq!(
                    state.add_cart_line(&headers(), "acme", "cart-1", None, &body).await.status(),
                    StatusCode::UNPROCESSABLE_ENTITY
                );
            }
            for body in [
                br#"{"cartId":"cart-1","expectedVersion":2,"orderDate":"2023-02-29","dueDate":"2026-01-09","salesOrderId":"order-1"}"#.to_vec(),
            ] {
                assert_eq!(
                    state.create_checkout(&headers(), "acme", None, &body).await.status(),
                    StatusCode::UNPROCESSABLE_ENTITY
                );
            }
            for body in [
                br#"{"action":"activate","expectedVersion":1,"reason":"Independent approval"}"#.to_vec(),
                br#"{"action":"approve-order","expectedVersion":1,"reason":"no","salesOrderVersion":5}"#.to_vec(),
                br#"{"action":"request-return","expectedVersion":3,"reason":"Item damaged","fulfillmentId":"fulfillment-1","fulfillmentVersion":2,"date":"2026-01-10","commerceReturnId":"return-1","returnStatus":"requested","lines":[]}"#.to_vec(),
            ] {
                assert_eq!(
                    state
                        .checkout_action(&headers(), "acme", "ecommerce-checkout-cart-1", None, &body)
                        .await
                        .status(),
                    StatusCode::UNPROCESSABLE_ENTITY
                );
            }
            let response = state
                .create_cart(
                    &headers(),
                    "acme",
                    Some("x=1"),
                    br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"USD"}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(
                response.headers().get(header::CACHE_CONTROL),
                None
            );

            let bad = Arc::new(Probe {
                bad: true,
                ..Probe::default()
            });
            let state = EcommerceCartHttpState::new(vec![target(bad)]).unwrap();
            let response = state
                .create_cart(
                    &headers(),
                    "acme",
                    None,
                    br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"USD"}"#,
                )
                .await;
            assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        });

        let backend = Arc::new(Probe::default());
        assert!(ecommerce_cart_router(vec![target(backend.clone())]).is_ok());
        assert!(ecommerce_cart_router(vec![target(backend.clone()), target(backend)]).is_err());
    }

    async fn body_text(response: Response) -> (StatusCode, String) {
        let status = response.status();
        let bytes = to_bytes(response.into_body(), BODY_LIMIT + 1).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[test]
    fn exact_success_and_error_bytes() {
        sqlx::test_block_on(async {
            let state = EcommerceCartHttpState::new(vec![target(Arc::new(Probe::default()))]).unwrap();
            let cart_body = br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"usd"}"#;

            let (status, body) = body_text(state.create_cart(&headers(), "acme", None, cart_body).await).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                body,
                r#"{"context":{"userId":"user"},"data":{"id":"x-1","status":"open","version":2}}"#
            );

            let (status, body) = body_text(state.abandon_cart(&headers(), "acme", "cart-1", None, br#"{"expectedVersion":2,"reason":"Customer left"}"#).await).await;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(
                body,
                r#"{"context":{"userId":"user"},"data":{"id":"x-1","status":"open","version":2}}"#
            );

            let (status, body) = body_text(state.create_cart(&headers(), "unknown", None, cart_body).await).await;
            assert_eq!(status, StatusCode::NOT_FOUND);
            assert_eq!(body, r#"{"error":{"code":"NOT_FOUND","message":"Not found."}}"#);

            let mut bad_origin = headers();
            bad_origin.insert("origin", HeaderValue::from_static("https://evil.example.test"));
            let (status, body) = body_text(state.create_cart(&bad_origin, "acme", None, cart_body).await).await;
            assert_eq!(status, StatusCode::FORBIDDEN);
            assert_eq!(
                body,
                r#"{"error":{"code":"ORIGIN_FORBIDDEN","message":"Use the application origin."}}"#
            );

            let mut no_key = headers();
            no_key.remove("idempotency-key");
            let (status, body) = body_text(state.create_cart(&no_key, "acme", None, cart_body).await).await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(
                body,
                r#"{"error":{"code":"COMMAND_KEY_REQUIRED","message":"Use a valid Idempotency-Key for this action."}}"#
            );

            let (status, body) = body_text(
                state
                    .create_cart(&headers(), "acme", None, br#"{"channelId":"channel-1","partyId":"party-1","warehouseId":"warehouse-1","currency":"US"}"#)
                    .await,
            )
            .await;
            assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
            assert_eq!(
                body,
                r#"{"error":{"code":"ECOMMERCE_REQUEST_INVALID","message":"Use one bounded Ecommerce request."}}"#
            );

            for body in [
                br#"{"action":"request-return","expectedVersion":3,"reason":"Item damaged","fulfillmentId":"fulfillment-1","fulfillmentVersion":2,"date":"2026-01-10","commerceReturnId":"return-1","returnStatus":"requested","lines":[{"lineId":"line-1","quantity":"1.000","condition":123}]}"#.to_vec(),
                br#"{"action":"request-return","expectedVersion":3,"reason":"Item damaged","fulfillmentId":"fulfillment-1","fulfillmentVersion":0,"date":"2026-01-10","commerceReturnId":"return-1","returnStatus":"requested","lines":[{"lineId":"line-1","quantity":"1.000"}]}"#.to_vec(),
                br#"{"action":"request-return","expectedVersion":3,"reason":"Item damaged","fulfillmentId":"","fulfillmentVersion":2,"date":"2026-01-10","commerceReturnId":"return-1","returnStatus":"requested","lines":[{"lineId":"line-1","quantity":"1.000"}]}"#.to_vec(),
            ] {
                let (status, body) = body_text(
                    state
                        .checkout_action(&headers(), "acme", "ecommerce-checkout-cart-1", None, &body)
                        .await,
                )
                .await;
                assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
                assert_eq!(
                    body,
                    r#"{"error":{"code":"ECOMMERCE_REQUEST_INVALID","message":"Use one bounded Ecommerce request."}}"#
                );
            }

            let bad = Arc::new(Probe {
                bad: true,
                ..Probe::default()
            });
            let state = EcommerceCartHttpState::new(vec![target(bad)]).unwrap();
            let (status, body) = body_text(state.create_cart(&headers(), "acme", None, cart_body).await).await;
            assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
            assert_eq!(
                body,
                r#"{"error":{"code":"ECOMMERCE_SOURCE_INVALID","message":"The Ecommerce cart/checkout receipt could not be read back."}}"#
            );
        });
    }
}
