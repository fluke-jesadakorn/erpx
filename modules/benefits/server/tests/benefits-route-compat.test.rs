//! Pin/parity tests for the Benefits route families against the retired
//! Next handler and the retained TS clients.
//!
//! The retired Next `GET .../benefits` dispatched on the query only:
//! `?id=<election>` read the detail and a bare request read the workspace.
//! The dev proxy still routes that query form to the native owner, so the
//! workspace router now owns the same dispatch at the exact path. These
//! tests drive the real owner router over HTTP and pin the dispatch, the
//! `{data,context}` envelope, the `private, no-store` cache header and
//! fail-closed errors. Backends are recording probes; session, scope,
//! purchase and PostgreSQL remain composition responsibilities (SQL:
//! `PgBenefitsWorkspaceRead`).
use erpx_benefits_server::public::workspace_http::{
    BenefitsDetailHttpRequest, BenefitsWorkspaceHttpBackend, BenefitsWorkspaceHttpFuture,
    BenefitsWorkspaceHttpReadRequest, BenefitsWorkspaceHttpResponse, BenefitsWorkspaceHttpTarget,
    benefits_workspace_http_router,
};
use erpx_platform_runtime_server::public::http_support::serve;
use erpx_platform_shared_server::public::BusinessError;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Eq, PartialEq)]
struct Seen {
    kind: &'static str,
    id: Option<String>,
    personal: bool,
}

struct Probe {
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl BenefitsWorkspaceHttpBackend for Probe {
    fn read<'a>(
        &'a self,
        request: BenefitsWorkspaceHttpReadRequest<'a>,
    ) -> BenefitsWorkspaceHttpFuture<'a, BenefitsWorkspaceHttpResponse> {
        Box::pin(async move {
            self.seen.lock().unwrap().push(Seen {
                kind: "workspace",
                id: None,
                personal: request.personal,
            });
            Ok(BenefitsWorkspaceHttpResponse {
                data: serde_json::json!({"plans": [], "elections": []}),
                context: serde_json::json!({"companyId": "company"}),
            })
        })
    }

    fn detail<'a>(
        &'a self,
        request: BenefitsDetailHttpRequest<'a>,
    ) -> BenefitsWorkspaceHttpFuture<'a, BenefitsWorkspaceHttpResponse> {
        Box::pin(async move {
            self.seen.lock().unwrap().push(Seen {
                kind: "detail",
                id: Some(request.id.to_owned()),
                personal: false,
            });
            Ok(BenefitsWorkspaceHttpResponse {
                data: serde_json::json!({"election": {"id": request.id}}),
                context: serde_json::json!({"companyId": "company"}),
            })
        })
    }
}

async fn http(addr: std::net::SocketAddr, raw: String) -> (u16, serde_json::Value, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream.write_all(raw.as_bytes()).await.unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await.unwrap();
    let text = String::from_utf8_lossy(&bytes).to_string();
    let status = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .unwrap();
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
    (
        status,
        serde_json::from_str(body).unwrap_or(serde_json::Value::Null),
        text,
    )
}

fn get(path: &str, host: &str) -> String {
    format!("GET {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n")
}

const HOST: &str = "acme.example.test";
const PATH: &str = "/api/v1/holdings/acme/benefits";

#[tokio::test]
async fn bare_get_dispatches_workspace_and_query_id_dispatches_detail() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let probe = Arc::new(Probe {
        seen: seen.clone(),
    });
    let router = benefits_workspace_http_router(vec![BenefitsWorkspaceHttpTarget {
        host: HOST.into(),
        holding_slug: "acme".into(),
        origin: "https://acme.example.test".into(),
        backend: probe,
    }])
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let _ = serve(listener, router).await;
    });

    let (status, body, raw) = http(addr, get(PATH, HOST)).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"], serde_json::json!({"plans": [], "elections": []}));
    assert_eq!(body["context"], serde_json::json!({"companyId": "company"}));
    assert!(raw.contains("cache-control: private, no-store"));
    assert_eq!(
        seen.lock().unwrap().last().cloned(),
        Some(Seen {
            kind: "workspace",
            id: None,
            personal: false
        })
    );

    // Retired Next query form: `?id=<election>` reads the same detail as
    // the path form and must reach the native owner (dev proxy routes it).
    let (status, body, _) = http(addr, get(&format!("{PATH}?id=election-owner"), HOST)).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["election"]["id"], "election-owner");
    assert_eq!(
        seen.lock().unwrap().last().cloned(),
        Some(Seen {
            kind: "detail",
            id: Some("election-owner".into()),
            personal: false
        })
    );

    // Path form stays the canonical detail route.
    let (status, body, _) = http(addr, get(&format!("{PATH}/election-owner"), HOST)).await;
    assert_eq!(status, 200);
    assert_eq!(body["data"]["election"]["id"], "election-owner");

    for path in [
        format!("{PATH}?view=mine"),
        format!("{PATH}?"),
        format!("{PATH}?cursor=opaque"),
        format!("{PATH}?id="),
        format!("{PATH}?id=a&id=b"),
        format!("{PATH}?id=a%2Fb"),
        format!("{PATH}?id=%C3%A9"),
        format!("{PATH}?id=a&x=1"),
        format!("{PATH}/election-owner?x=1"),
    ] {
        let (status, body, _) = http(addr, get(&path, HOST)).await;
        assert_eq!(status, 422, "path: {path}");
        assert_eq!(body["error"]["code"], "BENEFITS_WORKSPACE_REQUEST_INVALID");
    }

    // Personal-view flag belongs to the workspace read only.
    let personal_detail = format!(
        "GET {PATH}?id=election-owner HTTP/1.1\r\nHost: {HOST}\r\nx-erpx-benefits-personal: 1\r\nConnection: close\r\n\r\n"
    );
    let (status, body, _) = http(addr, personal_detail).await;
    assert_eq!(status, 422);
    assert_eq!(body["error"]["code"], "BENEFITS_WORKSPACE_REQUEST_INVALID");

    let (status, body, _) = http(addr, get(PATH, "unknown.example.test")).await;
    assert_eq!(status, 404);
    assert_eq!(body["error"]["code"], "NOT_FOUND");

    assert_eq!(
        seen.lock().unwrap().len(),
        3,
        "only the three valid reads may reach the backend"
    );
    server.abort();
}

#[test]
fn router_requires_exact_distinct_registered_targets() {
    struct Never;
    impl BenefitsWorkspaceHttpBackend for Never {
        fn read<'a>(
            &'a self,
            _: BenefitsWorkspaceHttpReadRequest<'a>,
        ) -> BenefitsWorkspaceHttpFuture<'a, BenefitsWorkspaceHttpResponse> {
            Box::pin(async { Err(BusinessError::invalid("X", "x")) })
        }
        fn detail<'a>(
            &'a self,
            _: BenefitsDetailHttpRequest<'a>,
        ) -> BenefitsWorkspaceHttpFuture<'a, BenefitsWorkspaceHttpResponse> {
            Box::pin(async { Err(BusinessError::invalid("X", "x")) })
        }
    }
    let backend = Arc::new(Never);
    let target = || BenefitsWorkspaceHttpTarget {
        host: HOST.into(),
        holding_slug: "acme".into(),
        origin: "https://acme.example.test".into(),
        backend: backend.clone(),
    };
    assert!(benefits_workspace_http_router(vec![target()]).is_ok());
    assert!(benefits_workspace_http_router(vec![target(), target()]).is_err());
    assert!(benefits_workspace_http_router(vec![]).is_ok());
}
