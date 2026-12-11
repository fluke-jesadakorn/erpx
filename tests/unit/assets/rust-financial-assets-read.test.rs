//! Pin/parity checks for the native financial-assets read family against the
//! retained Next GET shapes:
//!   GET /api/v1/holdings/{slug}/assets/financial-assets
//!   GET /api/v1/holdings/{slug}/assets/financial-assets/prerequisites
//!   GET /api/v1/holdings/{slug}/assets/financial-assets/{assetId}
//! No database and no server socket: a fake backend records the exact
//! Company it was bound to, and the router runs through tower oneshot.
use erpx_assets_server::public::financial_assets_http::{
    ASSET_LIST_SQL, DISPOSALS_SQL, FinancialAssetsBackend, FinancialAssetsFuture,
    FinancialAssetsReadRequest, FinancialAssetsTarget, SOURCE_INVALID_SQL, Subpath,
    financial_assets_router, parse_subpath,
};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tower::ServiceExt;

struct FakeBackend {
    calls: Arc<Mutex<Vec<(String, Option<String>)>>>,
}

impl FinancialAssetsBackend for FakeBackend {
    fn workspace<'a>(
        &'a self,
        request: FinancialAssetsReadRequest<'a>,
        asset_id: Option<&'a str>,
    ) -> FinancialAssetsFuture<'a, Value> {
        self.calls
            .lock()
            .unwrap()
            .push((request.company.to_owned(), asset_id.map(str::to_owned)));
        Box::pin(async move {
            Ok(json!({
                "companyId": request.company,
                "available": true,
                "assetId": asset_id,
                "assets": [],
            }))
        })
    }

    fn prerequisites<'a>(
        &'a self,
        request: FinancialAssetsReadRequest<'a>,
    ) -> FinancialAssetsFuture<'a, Value> {
        Box::pin(async move {
            Ok(json!({"companyId": request.company, "available": true, "charts": []}))
        })
    }
}

fn target(host: &str, slug: &str, backend: Arc<FakeBackend>) -> FinancialAssetsTarget {
    FinancialAssetsTarget {
        host: host.to_owned(),
        holding_slug: slug.to_owned(),
        company_id: "acme:co".to_owned(),
        backend,
    }
}

fn router() -> axum::Router {
    let backend = Arc::new(FakeBackend {
        calls: Arc::new(Mutex::new(Vec::new())),
    });
    financial_assets_router(vec![target("acme.example.test", "acme", backend)]).unwrap()
}

async fn get(app: &axum::Router, uri: &str, host: &str) -> (axum::http::StatusCode, Value) {
    let request = axum::http::Request::builder()
        .method("GET")
        .uri(uri)
        .header("host", host)
        .body(axum::body::Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or_else(|_| json!({"raw": String::from_utf8_lossy(&bytes)}))
    };
    (status, value)
}

#[test]
fn retained_get_subpaths_are_the_only_accepted_shapes() {
    assert!(matches!(parse_subpath(""), Some(Subpath::Root)));
    assert!(matches!(
        parse_subpath("prerequisites"),
        Some(Subpath::Prerequisites)
    ));
    assert!(matches!(
        parse_subpath("asset-42"),
        Some(Subpath::Asset(ref id)) if id == "asset-42"
    ));
    for rejected in ["charts", "accounts", "periods", "rates", "disposals", "asset-1/edit", "a/b"] {
        assert!(parse_subpath(rejected).is_none(), "path: {rejected}");
    }
}

#[test]
fn owner_sql_is_company_scoped() {
    assert!(ASSET_LIST_SQL.contains("FROM finance_assets WHERE company_id=$1"));
    assert!(DISPOSALS_SQL.contains("finance_asset_disposals"));
    assert!(SOURCE_INVALID_SQL.contains("finance_asset_policy_runs"));
    assert!(SOURCE_INVALID_SQL.contains("d.company_id<>a.company_id"));
}

#[test]
fn router_requires_distinct_registered_targets() {
    let backend = Arc::new(FakeBackend {
        calls: Arc::new(Mutex::new(Vec::new())),
    });
    assert!(financial_assets_router(vec![target("acme.example.test", "acme", backend.clone())]).is_ok());
    assert!(financial_assets_router(Vec::new()).is_err());
    assert!(financial_assets_router(vec![
        target("acme.example.test", "acme", backend.clone()),
        target("acme.example.test", "acme", backend),
    ])
    .is_err());
}

#[tokio::test]
async fn get_shapes_match_the_retained_next_contract() {
    let app = router();
    let base = "/api/v1/holdings/acme/assets/financial-assets";

    let (status, body) = get(&app, base, "acme.example.test").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body["data"]["workspace"]["companyId"], "acme:co");
    assert_eq!(body["data"]["workspace"]["assetId"], Value::Null);
    assert_eq!(body["data"]["prerequisites"]["companyId"], "acme:co");

    let (status, body) = get(&app, &format!("{base}/asset-42"), "acme.example.test").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body["data"]["workspace"]["assetId"], "asset-42");

    let (status, body) = get(&app, &format!("{base}/prerequisites"), "acme.example.test").await;
    assert_eq!(status, axum::http::StatusCode::OK);
    assert_eq!(body["data"]["companyId"], "acme:co");
    assert!(body.get("workspace").is_none());

    for uri in [
        format!("{base}/charts"),
        format!("{base}/asset-1/edit"),
    ] {
        let (status, _) = get(&app, &uri, "acme.example.test").await;
        assert_eq!(status, axum::http::StatusCode::NOT_FOUND, "uri: {uri}");
    }

    let (status, _) = get(&app, base, "other.example.test").await;
    assert_eq!(status, axum::http::StatusCode::NOT_FOUND);
}
