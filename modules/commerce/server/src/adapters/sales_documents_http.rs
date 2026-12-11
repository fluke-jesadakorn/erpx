//! Owner-local HTTP ingress for the native Commerce quotation/sales-order
//! documents page read (`commerceSalesDocuments` successor).
//!
//! Transport facts only: registered Host/Holding target, exact origin and
//! bounded exact query parsing. The Account session, `commerce.read`
//! permission, purchased-history admission (`requireCommercePurchasedRead`
//! successor), Company/branch/department authority and the serializable
//! owner unit (including `lock_sales_documents_sources`) remain composition
//! responsibilities supplied through the backend trait; the router never
//! mints a session, actor, Company scope, permission or package admission.
use crate::adapters::order_http::{
    CommerceOriginPolicy, bounded, error_response, missing, origin_forbidden, unique_header,
    valid_origin,
};
use crate::adapters::sales_documents::{SalesDocumentsQuery, read_sales_documents};
use crate::domain::order::{request_invalid, source_invalid};
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, Path, Request, Response, Router, State, get, serde_json,
};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::{future::Future, pin::Pin, sync::Arc};

pub type CommerceSalesDocumentsHttpFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

pub struct CommerceSalesDocumentsHttpRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub query: SalesDocumentsQuery,
}

/// Composition-owned session, permission, purchase and owner-unit adapter.
/// The backend resolves the full selected WorkContext, enforces
/// `commerce.read` plus the purchased history read for the requested kind,
/// locks the document sources, and runs `read_sales_documents`.
pub trait CommerceSalesDocumentsHttpBackend: Send + Sync {
    fn sales_documents<'a>(
        &'a self,
        request: CommerceSalesDocumentsHttpRequest<'a>,
    ) -> CommerceSalesDocumentsHttpFuture<'a, Value>;
}

/// Convenience for composition backends: run the owner read on the supplied
/// connection and map persistence failures to business errors.
pub async fn read_sales_documents_page(
    c: &mut sqlx::PgConnection,
    company: &str,
    branch: Option<&str>,
    department: Option<&str>,
    query: &SalesDocumentsQuery,
) -> Result<Value, BusinessError> {
    read_sales_documents(c, company, branch, department, query)
        .await
        .map_err(|error| match error {
            PgTransactionError::Business(error) => error,
            PgTransactionError::Persistence(_) => BusinessError::new(
                FailureKind::Unavailable,
                "COMMERCE_SALES_DOCUMENTS_UNAVAILABLE",
                "The sales documents page is unavailable.",
            ),
        })
}

pub struct CommerceSalesDocumentsHttpTarget {
    pub host: String,
    pub holding_slug: String,
    /// Exact browser origin for this registered Holding.
    pub origin: String,
    pub backend: Arc<dyn CommerceSalesDocumentsHttpBackend>,
}

pub struct CommerceSalesDocumentsHttpState {
    targets: BTreeMap<(String, String), CommerceSalesDocumentsHttpTarget>,
}

struct ParsedTarget<'a> {
    target: &'a CommerceSalesDocumentsHttpTarget,
    host: &'a str,
}

fn parse_query(raw: Option<&str>) -> Result<SalesDocumentsQuery, BusinessError> {
    let mut query = SalesDocumentsQuery {
        view: String::new(),
        q: String::new(),
        status: String::new(),
        start_date: None,
        end_date: None,
        cursor: None,
    };
    let Some(raw) = raw.filter(|value| !value.is_empty()) else {
        return Err(request_invalid());
    };
    let mut seen = BTreeSet::new();
    for (key, value) in url::form_urlencoded::parse(raw.as_bytes()) {
        if value.len() > 2000
            || value.chars().any(char::is_control)
            || key.chars().any(char::is_control)
            || !seen.insert(key.to_string())
        {
            return Err(request_invalid());
        }
        match key.as_ref() {
            "view" => query.view = value.into_owned(),
            "q" => query.q = value.into_owned(),
            "status" => query.status = value.into_owned(),
            "startDate" if !value.is_empty() => query.start_date = Some(value.into_owned()),
            "endDate" if !value.is_empty() => query.end_date = Some(value.into_owned()),
            "cursor" if !value.is_empty() => query.cursor = Some(value.into_owned()),
            "startDate" | "endDate" | "cursor" => {}
            _ => return Err(request_invalid()),
        }
    }
    if query.view.is_empty() {
        return Err(request_invalid());
    }
    Ok(query)
}

impl CommerceSalesDocumentsHttpState {
    pub fn new(
        targets: Vec<CommerceSalesDocumentsHttpTarget>,
    ) -> Result<Self, BusinessError> {
        Self::new_with_origin_policy(targets, CommerceOriginPolicy::Production)
    }

    pub fn new_with_origin_policy(
        targets: Vec<CommerceSalesDocumentsHttpTarget>,
        policy: CommerceOriginPolicy,
    ) -> Result<Self, BusinessError> {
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
                || !valid_origin(&target.origin, &target.host, policy)
                || configured
                    .insert((target.host.clone(), target.holding_slug.clone()), target)
                    .is_some()
            {
                return Err(BusinessError::invalid(
                    "COMMERCE_SALES_DOCUMENTS_HTTP_CONFIGURATION_INVALID",
                    "Use exact distinct registered Holding targets.",
                ));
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

    /// Exact GET handler used by both the Router and owner tests.
    pub async fn sales_documents(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Response {
        match self.sales_documents_inner(headers, holding_slug, query_raw).await {
            Ok(page) => bounded(serde_json::json!({"data": page})),
            Err(error) => error_response(error),
        }
    }

    async fn sales_documents_inner(
        &self,
        headers: &HeaderMap,
        holding_slug: &str,
        query_raw: Option<&str>,
    ) -> Result<Value, BusinessError> {
        let target = self.target(headers, holding_slug)?;
        let query = parse_query(query_raw)?;
        let page = target
            .target
            .backend
            .sales_documents(CommerceSalesDocumentsHttpRequest {
                host: target.host,
                holding_slug: &target.target.holding_slug,
                headers,
                query,
            })
            .await?;
        let object = page.as_object().ok_or_else(source_invalid)?;
        if !object.contains_key("items")
            || !object.contains_key("nextCursor")
            || !object.contains_key("previousCursor")
            || !object.contains_key("hasMore")
        {
            return Err(source_invalid());
        }
        Ok(page)
    }
}

async fn sales_documents_handler(
    State(state): State<Arc<CommerceSalesDocumentsHttpState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let (parts, _) = request.into_parts();
    state
        .sales_documents(&parts.headers, &slug, parts.uri.query())
        .await
}

/// Owner-local router; composition mounts it on the private native API.
pub fn commerce_sales_documents_http_router(
    targets: Vec<CommerceSalesDocumentsHttpTarget>,
) -> Result<Router, BusinessError> {
    commerce_sales_documents_http_router_with_origin_policy(
        targets,
        CommerceOriginPolicy::Production,
    )
}

pub fn commerce_sales_documents_http_router_with_origin_policy(
    targets: Vec<CommerceSalesDocumentsHttpTarget>,
    policy: CommerceOriginPolicy,
) -> Result<Router, BusinessError> {
    let state = CommerceSalesDocumentsHttpState::new_with_origin_policy(targets, policy)?;
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/commerce/sales-documents",
            get(sales_documents_handler),
        )
        .with_state(Arc::new(state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_query_requires_view_and_exact_keys() {
        let query = parse_query(Some("view=quote&q=acme&status=draft")).unwrap();
        assert_eq!(query.view, "quote");
        assert_eq!(query.q, "acme");
        assert_eq!(query.status, "draft");
        assert!(parse_query(Some("q=acme")).is_err());
        assert!(parse_query(None).is_err());
        assert!(parse_query(Some("view=sales&view=quote")).is_err());
        assert!(parse_query(Some("view=sales&bogus=1")).is_err());
        assert!(parse_query(Some("view=sales&startDate=")).is_ok());
    }
}
