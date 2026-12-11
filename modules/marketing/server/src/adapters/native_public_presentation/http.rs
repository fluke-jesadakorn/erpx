//! Owner-local axum ingress for the native anonymous public-form presentation.
//!
//! Transport facts only: a registered Host/Holding target and a bounded
//! form id. No session, cookie or work-context header is read. The injected
//! backend owns the read transaction; the default backend fails closed.
//! Route: `GET /api/v1/holdings/{slug}/marketing/public-forms/{formId}/presentation`
//! answering `200 {data:{...}}` with `Cache-Control: no-store`, mirroring
//! the retired Forms GET route (ids validated before any target lookup).
use super::domain;
use crate::adapters::native_public_form::domain::valid_id;
use erpx_platform_runtime_server::public::http_support::{
    header, routing::get as routing_get, serde_json, HeaderMap, HeaderValue, IntoResponse, Json,
    Path, Request, Response, Router, State, StatusCode,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::collections::BTreeMap;
use std::{future::Future, pin::Pin, sync::Arc};

pub type PresentationFuture<'a> =
    Pin<Box<dyn Future<Output = Result<Value, BusinessError>> + Send + 'a>>;

/// Composition binds the transaction + purchase witness behind this trait.
pub trait Backend: Send + Sync {
    fn presentation<'a>(&'a self, form_id: &'a str) -> PresentationFuture<'a>;
}

pub struct UnmountedBackend;

impl Backend for UnmountedBackend {
    fn presentation<'a>(&'a self, _form_id: &'a str) -> PresentationFuture<'a> {
        Box::pin(async { Err(domain::unavailable()) })
    }
}

pub struct Target {
    pub host: String,
    pub holding_slug: String,
    pub backend: Arc<dyn Backend>,
}

struct StateInner {
    targets: BTreeMap<(String, String), Target>,
}

fn missing() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}
fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "MARKETING_PUBLIC_FORM_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
        })
}
fn unique_header<'a>(headers: &'a HeaderMap, name: &str) -> Result<Option<&'a str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(domain::invalid());
    }
    first
        .map(|value| value.to_str().map_err(|_| domain::invalid()))
        .transpose()
}
fn status(error: &BusinessError) -> StatusCode {
    match error.kind {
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
        status(&error),
        Json(serde_json::json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}
fn data_response(value: Value) -> Response {
    let mut response = (StatusCode::OK, Json(serde_json::json!({"data": value}))).into_response();
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

async fn presentation(
    State(state): State<Arc<StateInner>>,
    Path((slug, form_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    match presentation_inner(&state, &slug, &form_id, request).await {
        Ok(value) => data_response(value),
        Err(error) => error_response(error),
    }
}

async fn presentation_inner(
    state: &StateInner,
    slug: &str,
    form_id: &str,
    request: Request,
) -> Result<Value, BusinessError> {
    if !valid_slug(slug) || !valid_id(form_id) {
        return Err(domain::invalid());
    }
    let headers = request.headers().clone();
    let host = unique_header(&headers, header::HOST.as_str())?
        .filter(|value| !value.is_empty())
        .ok_or_else(missing)?;
    let target = state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(missing)?;
    target.backend.presentation(form_id).await
}

/// Router over one injected backend per registered Holding target.
pub fn router(targets: Vec<Target>) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || !valid_slug(&target.holding_slug)
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    if configured.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/marketing/public-forms/{form_id}/presentation",
            routing_get(presentation),
        )
        .with_state(Arc::new(StateInner {
            targets: configured,
        })))
}

/// Router whose backends all fail closed until composition binds the real
/// purchase-wrapped backend per Holding.
pub fn router_unmounted(targets: Vec<(String, String)>) -> Result<Router, BusinessError> {
    router(
        targets
            .into_iter()
            .map(|(host, holding_slug)| Target {
                host,
                holding_slug,
                backend: Arc::new(UnmountedBackend),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn router_rejects_empty_duplicate_and_bad_slug_targets() {
        let target = || Target {
            host: "acme.example.test".into(),
            holding_slug: "acme".into(),
            backend: Arc::new(UnmountedBackend),
        };
        assert!(router(vec![target()]).is_ok());
        assert!(router(vec![]).is_err());
        assert!(router(vec![target(), target()]).is_err());
        let mut bad = target();
        bad.holding_slug = "Acme".into();
        assert!(router(vec![bad]).is_err());
    }

    #[test]
    fn status_pins_changed_not_ready_and_invalid_codes() {
        assert_eq!(status(&domain::changed()), StatusCode::CONFLICT);
        assert_eq!(status(&domain::not_ready()), StatusCode::NOT_FOUND);
        assert_eq!(status(&domain::missing()), StatusCode::NOT_FOUND);
        assert_eq!(status(&domain::invalid()), StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            status(&domain::unavailable()),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }
}
