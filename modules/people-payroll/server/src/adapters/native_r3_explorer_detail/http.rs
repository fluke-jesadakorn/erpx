//! Owner-local axum ingress for `GET .../people/explorer-detail`. Route
//! zod bounds, tab gating and the `{data: ...}` envelope mirror the retired
//! Next route and `peopleExplorerDetail`; selection SQL lives in
//! `postgres` and the detail aggregate is a composition port.

use super::application::{ExplorerDetailPort, ExplorerSelectionRead};
use super::domain::{
    ExplorerActor, ExplorerTarget, SelectionKind, configuration_invalid, invalid_selection,
    item_not_found, not_found, people_explorer_tabs, tab_forbidden, unavailable, valid_change,
    valid_id, valid_slug,
};
use super::postgres::PgExplorerSelectionRead;
use erpx_platform_runtime_server::public::http_support::{
    HeaderMap, HeaderName, HeaderValue, IntoResponse, Json, Path, Request, Response, Router, State,
    StatusCode, header, routing::get, serde_json,
};
use erpx_platform_runtime_server::public::postgres::DatabasePool;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const CONTEXT_PERMISSIONS: HeaderName = HeaderName::from_static("x-erpx-context-permissions");
const WORKSPACE_BRANCH: HeaderName = HeaderName::from_static("x-erpx-workspace-branch");
const WORKSPACE_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-workspace-department");

/// Everything the owner needs to serve explorer-detail. Composition injects
/// the selection reader (Pg) and the detail aggregate port.
pub struct ExplorerPorts {
    pub selection: Arc<dyn ExplorerSelectionRead>,
    pub detail: Arc<dyn ExplorerDetailPort>,
}

impl ExplorerPorts {
    pub fn with_pg(pool: DatabasePool, detail: Arc<dyn ExplorerDetailPort>) -> Arc<Self> {
        Arc::new(Self {
            selection: Arc::new(PgExplorerSelectionRead::new(pool)),
            detail,
        })
    }
}

struct AppState {
    targets: BTreeMap<(String, String), Arc<ExplorerPorts>>,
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
        Json(json!({"error":{"code":error.code,"message":error.message}})),
    )
        .into_response()
}

fn unique(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(invalid_selection());
    }
    first
        .map(|value| value.to_str().map_err(|_| invalid_selection()))
        .transpose()
}

fn required(headers: &HeaderMap, name: HeaderName) -> Result<String, BusinessError> {
    let value = unique(headers, name)?
        .filter(|v| valid_id(v))
        .ok_or_else(invalid_selection)?;
    Ok(value.to_owned())
}

fn actor(headers: &HeaderMap) -> Result<ExplorerActor, BusinessError> {
    let permissions = unique(headers, CONTEXT_PERMISSIONS)?
        .map(|raw| {
            raw.split(',')
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty())
                .collect()
        })
        .unwrap_or_default();
    Ok(ExplorerActor {
        company_id: required(headers, CONTEXT_COMPANY)?,
        user_id: required(headers, CONTEXT_USER)?,
        assignment_id: required(headers, CONTEXT_ASSIGNMENT)?,
        permissions,
        branch_id: unique(headers, WORKSPACE_BRANCH)?
            .filter(|value| valid_id(value))
            .map(str::to_owned),
        department_id: unique(headers, WORKSPACE_DEPARTMENT)?
            .filter(|value| valid_id(value))
            .map(str::to_owned),
    })
}

fn configure(
    entries: impl IntoIterator<Item = (ExplorerTarget, Arc<ExplorerPorts>)>,
) -> Result<BTreeMap<(String, String), Arc<ExplorerPorts>>, BusinessError> {
    let mut configured = BTreeMap::new();
    for (target, ports) in entries {
        if target.host.is_empty()
            || target.host.len() > 253
            || !valid_slug(&target.holding_slug)
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), ports)
                .is_some()
        {
            return Err(configuration_invalid());
        }
    }
    if configured.is_empty() {
        return Err(configuration_invalid());
    }
    Ok(configured)
}

fn finish(targets: BTreeMap<(String, String), Arc<ExplorerPorts>>) -> Router {
    Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/people/explorer-detail",
            get(detail),
        )
        .with_state(Arc::new(AppState { targets }))
}

/// Router for the lead to mount on the private native People Payroll axum
/// service. Each target carries its selection reader and detail port.
pub fn router(targets: Vec<(ExplorerTarget, Arc<ExplorerPorts>)>) -> Result<Router, BusinessError> {
    Ok(finish(configure(targets)?))
}

/// Reader-injection path used by owner-local contract tests.
pub fn router_with_ports(
    targets: Vec<(ExplorerTarget, Arc<ExplorerPorts>)>,
) -> Result<Router, BusinessError> {
    router(targets)
}

fn ports_for<'a>(
    state: &'a AppState,
    headers: &HeaderMap,
    slug: &str,
) -> Result<&'a Arc<ExplorerPorts>, BusinessError> {
    let host = unique(headers, header::HOST)?
        .filter(|host| !host.is_empty() && host.len() <= 253)
        .ok_or_else(not_found)?;
    state
        .targets
        .get(&(host.to_owned(), slug.to_owned()))
        .ok_or_else(not_found)
}

fn ok(data: Value) -> Response {
    let mut response = (StatusCode::OK, Json(json!({"data": data}))).into_response();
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

fn params(query: Option<&str>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(query) = query {
        for pair in query.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                out.entry(key.to_owned())
                    .or_insert_with(|| value.replace('+', " ").replace("%20", " "));
            }
        }
    }
    out
}

async fn detail(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
    request: Request,
) -> Response {
    let headers = request.headers().clone();
    let query = request.uri().query().map(str::to_owned);
    let result = async {
        let ports = ports_for(&state, &headers, &slug)?;
        let who = actor(&headers)?;
        let query = params(query.as_deref());
        let get = |name: &str| query.get(name).map(String::as_str);
        let kind = get("kind")
            .and_then(SelectionKind::parse)
            .ok_or_else(invalid_selection)?;
        let id = get("id")
            .filter(|v| !v.is_empty() && v.len() <= 180)
            .ok_or_else(invalid_selection)?;
        let tab_raw = get("tab")
            .filter(|v| !v.is_empty() && v.len() <= 40)
            .ok_or_else(invalid_selection)?;
        let archived = match get("archived") {
            None | Some("false") => false,
            Some("true") => true,
            _ => return Err(invalid_selection()),
        };
        if !valid_change(get("changeId"), 200, 1)
            || !valid_change(get("changeState"), 20, 0)
            || !valid_change(get("changeQuery"), 120, 0)
            || !valid_change(get("changePage"), 12, 0)
        {
            return Err(invalid_selection());
        }
        let facts = ports
            .selection
            .resolve(&who, kind, id, archived)
            .await?
            .ok_or_else(item_not_found)?;
        let local = facts.company_id == who.company_id;
        let tabs =
            people_explorer_tabs(kind, local && who.can_manage(), local && who.can_read_pay());
        let tab = tabs
            .iter()
            .find(|candidate| candidate.eq_ignore_ascii_case(tab_raw))
            .ok_or_else(tab_forbidden)?;
        let changes: Vec<(String, String)> =
            ["changeId", "changeState", "changeQuery", "changePage"]
                .iter()
                .filter_map(|name| get(name).map(|value| ((*name).to_owned(), value.to_owned())))
                .collect();
        let rest = ports
            .detail
            .detail(&who, kind, id, &facts, tab, archived, &changes)
            .await?;
        let mut value = match rest {
            Value::Object(map) => Value::Object(map),
            other => {
                let mut map = serde_json::Map::new();
                map.insert("detail".to_owned(), other);
                Value::Object(map)
            }
        };
        let object = value.as_object_mut().ok_or_else(invalid_selection)?;
        object.insert(
            "selection".to_owned(),
            json!({"kind": kind.as_str(), "id": id}),
        );
        object.insert("tab".to_owned(), json!(tab));
        object.insert("tabs".to_owned(), json!(tabs));
        // Retained: pay and private contact fields are sent only for the
        // authorized Compensation section.
        if !tab.eq_ignore_ascii_case("compensation") {
            if let Some(private_person) = object
                .get_mut("privatePerson")
                .and_then(Value::as_object_mut)
            {
                if let Some(person) = private_person
                    .get_mut("person")
                    .and_then(Value::as_object_mut)
                {
                    for key in [
                        "base_amount_minor",
                        "hourly_rate_minor",
                        "compensation_effective_from",
                        "pay_frequency",
                    ] {
                        person.remove(key);
                    }
                }
                private_person.insert("revisions".to_owned(), json!([]));
                private_person.insert("recommendedPay".to_owned(), Value::Null);
            }
        }
        Ok::<Value, BusinessError>(value)
    }
    .await;
    match result {
        Ok(value) => ok(value),
        Err(error) => error_response(error),
    }
}

#[cfg(test)]
mod tests {
    use super::super::application::{ExplorerFuture, SelectionFacts};
    use super::*;

    struct FakeSelection {
        facts: Option<SelectionFacts>,
    }
    impl ExplorerSelectionRead for FakeSelection {
        fn resolve<'a>(
            &'a self,
            _: &'a ExplorerActor,
            _: SelectionKind,
            _: &'a str,
            _: bool,
        ) -> ExplorerFuture<'a, Option<SelectionFacts>> {
            let facts = self.facts.clone();
            Box::pin(async move { Ok(facts) })
        }
    }

    struct PayDetail;
    impl ExplorerDetailPort for PayDetail {
        fn detail<'a>(
            &'a self,
            _: &'a ExplorerActor,
            _: SelectionKind,
            _: &'a str,
            _: &'a SelectionFacts,
            _: &'a str,
            _: bool,
            _: &'a [(String, String)],
        ) -> ExplorerFuture<'a, Value> {
            Box::pin(async move {
                Ok(json!({
                    "organization": null,
                    "privatePerson": {
                        "person": {"id": "p-1", "base_amount_minor": 100, "hourly_rate_minor": 5, "compensation_effective_from": "2026-01-01", "pay_frequency": "monthly"},
                        "revisions": [{"id": "r-1"}],
                        "recommendedPay": {"amount": 100}
                    }
                }))
            })
        }
    }

    struct FakeDetail;
    impl ExplorerDetailPort for FakeDetail {
        fn detail<'a>(
            &'a self,
            _: &'a ExplorerActor,
            _: SelectionKind,
            _: &'a str,
            _: &'a SelectionFacts,
            _: &'a str,
            _: bool,
            _: &'a [(String, String)],
        ) -> ExplorerFuture<'a, Value> {
            Box::pin(async move { Ok(json!({"organization": null, "privatePerson": null})) })
        }
    }

    struct DownDetail;
    impl ExplorerDetailPort for DownDetail {
        fn detail<'a>(
            &'a self,
            _: &'a ExplorerActor,
            _: SelectionKind,
            _: &'a str,
            _: &'a SelectionFacts,
            _: &'a str,
            _: bool,
            _: &'a [(String, String)],
        ) -> ExplorerFuture<'a, Value> {
            Box::pin(async move { Err(unavailable()) })
        }
    }

    fn ports(facts: Option<SelectionFacts>, down: bool) -> Arc<ExplorerPorts> {
        Arc::new(ExplorerPorts {
            selection: Arc::new(FakeSelection { facts }),
            detail: if down {
                Arc::new(DownDetail)
            } else {
                Arc::new(FakeDetail)
            },
        })
    }

    fn target() -> ExplorerTarget {
        ExplorerTarget {
            host: "acme.test".into(),
            holding_slug: "acme".into(),
        }
    }

    fn facts() -> SelectionFacts {
        SelectionFacts {
            company_id: "acme-co".into(),
            person_id: Some("p-1".into()),
            engagement_id: Some("e-1".into()),
        }
    }

    async fn http(addr: std::net::SocketAddr, raw: String) -> (u16, Value) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        stream.write_all(raw.as_bytes()).await.unwrap();
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes).await.unwrap();
        let text = String::from_utf8_lossy(&bytes).to_string();
        let code = text
            .lines()
            .next()
            .and_then(|line| line.split_whitespace().nth(1))
            .and_then(|v| v.parse().ok())
            .unwrap();
        let body = text.split("\r\n\r\n").nth(1).unwrap_or("").to_owned();
        (code, serde_json::from_str(&body).unwrap_or(Value::Null))
    }

    async fn serve(ports: Arc<ExplorerPorts>, raw: String) -> (u16, Value) {
        let router = router_with_ports(vec![(target(), ports)]).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ =
                erpx_platform_runtime_server::public::http_support::serve(listener, router).await;
        });
        let result = http(addr, raw).await;
        server.abort();
        result
    }

    fn request(query: &str, permissions: &str) -> String {
        format!(
            "GET /api/v1/holdings/acme/people/explorer-detail?{query} HTTP/1.1\r\nHost: acme.test\r\nx-erpx-context-company: acme-co\r\nx-erpx-context-user: u-1\r\nx-erpx-context-assignment: a-1\r\nx-erpx-context-permissions: {permissions}\r\nConnection: close\r\n\r\n"
        )
    }

    #[test]
    fn targets_must_be_exact_and_distinct() {
        assert!(router_with_ports(vec![(target(), ports(Some(facts()), false))]).is_ok());
        assert!(
            router_with_ports(vec![
                (target(), ports(Some(facts()), false)),
                (target(), ports(Some(facts()), false)),
            ])
            .is_err()
        );
    }

    #[tokio::test]
    async fn selection_tab_and_scope_gates_are_stable() {
        let (code, body) = serve(
            ports(Some(facts()), false),
            request("kind=person&id=p-1&tab=history", "people.manage"),
        )
        .await;
        assert_eq!(code, 200);
        assert_eq!(body["data"]["tab"], json!("History"));
        assert_eq!(body["data"]["selection"]["kind"], json!("person"));
        assert_eq!(
            body["data"]["tabs"],
            json!(["Profile", "Employment", "History"])
        );

        // Tab outside the role's tabs is forbidden, case-insensitively gated.
        let (code, body) = serve(
            ports(Some(facts()), false),
            request("kind=person&id=p-1&tab=compensation", "people.manage"),
        )
        .await;
        assert_eq!(code, 403);
        assert_eq!(body["error"]["code"], json!("EXPLORER_TAB_FORBIDDEN"));

        // Unknown selection is the retained 404.
        let (code, body) = serve(
            ports(None, false),
            request("kind=person&id=p-9&tab=profile", "people.manage"),
        )
        .await;
        assert_eq!(code, 404);
        assert_eq!(body["error"]["code"], json!("EXPLORER_ITEM_NOT_FOUND"));

        // Bad route input is the retained 422.
        let (code, body) = serve(
            ports(Some(facts()), false),
            request("kind=robot&id=p-1&tab=profile", "people.manage"),
        )
        .await;
        assert_eq!(code, 422);
        assert_eq!(body["error"]["code"], json!("INVALID_EXPLORER_SELECTION"));
    }

    #[tokio::test]
    async fn pay_fields_are_sent_only_for_compensation() {
        let pay_ports = Arc::new(ExplorerPorts {
            selection: Arc::new(FakeSelection {
                facts: Some(facts()),
            }),
            detail: Arc::new(PayDetail),
        });
        let (code, body) = serve(
            pay_ports.clone(),
            request("kind=person&id=e-1&tab=profile", "people.manage"),
        )
        .await;
        assert_eq!(code, 200);
        let person = &body["data"]["privatePerson"]["person"];
        assert!(person.get("base_amount_minor").is_none());
        assert!(person.get("pay_frequency").is_none());
        assert_eq!(body["data"]["privatePerson"]["revisions"], json!([]));
        assert_eq!(body["data"]["privatePerson"]["recommendedPay"], Value::Null);

        let (code, body) = serve(
            pay_ports,
            request(
                "kind=person&id=e-1&tab=compensation",
                "people.compensation.read",
            ),
        )
        .await;
        assert_eq!(code, 200);
        assert_eq!(
            body["data"]["privatePerson"]["person"]["base_amount_minor"],
            json!(100)
        );
    }
}
