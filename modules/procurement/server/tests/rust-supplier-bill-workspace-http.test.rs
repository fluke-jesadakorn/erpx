//! Live-HTTP transport tests for the native R3 supplier-bill workspace router.
//! GET serves the retained `{data}` envelope only; the query string is
//! rejected and backend refusals map by kind. Mirrors rust-rfq-http.
use erpx_platform_runtime_server::public::http_support::{serde_json, serve};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use erpx_procurement_server::public::native_r3_supplier_bill_workspace::{
    supplier_bill_workspace_router, SupplierBillWorkspaceHttpBackend,
    SupplierBillWorkspaceHttpFuture, SupplierBillWorkspaceHttpRequest,
    SupplierBillWorkspaceHttpResponse, SupplierBillWorkspaceHttpTarget,
};
use std::sync::Arc;

struct Backend;

impl SupplierBillWorkspaceHttpBackend for Backend {
    fn read<'a>(
        &'a self,
        request: SupplierBillWorkspaceHttpRequest<'a>,
    ) -> SupplierBillWorkspaceHttpFuture<'a, SupplierBillWorkspaceHttpResponse> {
        let slug = request.holding_slug.to_owned();
        Box::pin(async move {
            if slug == "denied" {
                return Err(BusinessError::new(
                    FailureKind::Forbidden,
                    "PERMISSION_REQUIRED",
                    "denied",
                ));
            }
            Ok(SupplierBillWorkspaceHttpResponse {
                data: serde_json::json!([{
                    "id": "bill-1",
                    "reference": "SB-1",
                    "supplier_name": "Acme Supplies",
                    "order_number": "PO-1",
                    "receipt_ids_json": "[\"receipt-1\"]",
                    "receipt_count": 1,
                    "status": "review",
                    "due_date": "2026-01-31",
                    "holding": slug,
                }]),
            })
        })
    }
}

fn target(host: &str, slug: &str) -> SupplierBillWorkspaceHttpTarget {
    SupplierBillWorkspaceHttpTarget {
        host: host.into(),
        holding_slug: slug.into(),
        origin: format!("https://{host}"),
        backend: Arc::new(Backend),
    }
}

async fn http(addr: std::net::SocketAddr, raw: String) -> (u16, String, serde_json::Value) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
    stream.write_all(raw.as_bytes()).await.unwrap();
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes).await.unwrap();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let status = text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse().ok())
        .unwrap();
    let headers = text.split("\r\n\r\n").next().unwrap_or("").to_owned();
    let body = text.split("\r\n\r\n").nth(1).unwrap_or("");
    (
        status,
        headers,
        serde_json::from_str(body).unwrap_or(serde_json::Value::Null),
    )
}

#[test]
fn duplicate_registered_target_is_rejected() {
    let router = supplier_bill_workspace_router(vec![
        target("acme.example.test", "acme"),
        target("acme.example.test", "acme"),
    ]);
    assert!(router.is_err());
}

#[tokio::test]
async fn actual_router_serves_the_retained_workspace_envelope() {
    let router = supplier_bill_workspace_router(vec![
        target("acme.example.test", "acme"),
        target("acme.example.test", "denied"),
    ])
    .unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let _ = serve(listener, router).await;
    });

    // GET list: retained {data} envelope only, rows passed through verbatim.
    let (status, headers, body) = http(
        addr,
        "GET /api/v1/holdings/acme/supplier-bills HTTP/1.1\r\nHost: acme.example.test\r\nConnection: close\r\n\r\n".into(),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["data"][0]["id"], "bill-1");
    assert_eq!(body["data"][0]["supplier_name"], "Acme Supplies");
    assert_eq!(body["data"][0]["order_number"], "PO-1");
    assert_eq!(body["data"][0]["receipt_count"], 1);
    assert_eq!(body["data"][0]["status"], "review");
    assert!(body.get("context").is_none());
    assert!(headers
        .to_lowercase()
        .contains("cache-control: private, no-store"));

    // A query string is not part of the retained route.
    let (status, _, body) = http(
        addr,
        "GET /api/v1/holdings/acme/supplier-bills?status=review HTTP/1.1\r\nHost: acme.example.test\r\nConnection: close\r\n\r\n".into(),
    )
    .await;
    assert_eq!(status, 422);
    assert_eq!(body["error"]["code"], "PROCUREMENT_REQUEST_INVALID");

    // Backend permission refusal maps by kind.
    let (status, _, body) = http(
        addr,
        "GET /api/v1/holdings/denied/supplier-bills HTTP/1.1\r\nHost: acme.example.test\r\nConnection: close\r\n\r\n".into(),
    )
    .await;
    assert_eq!(status, 403);
    assert_eq!(body["error"]["code"], "PERMISSION_REQUIRED");

    // Unknown Host target and unknown Holding slug: not found.
    let (status, _, _) = http(
        addr,
        "GET /api/v1/holdings/acme/supplier-bills HTTP/1.1\r\nHost: unknown.example.test\r\nConnection: close\r\n\r\n".into(),
    )
    .await;
    assert_eq!(status, 404);
    let (status, _, _) = http(
        addr,
        "GET /api/v1/holdings/nope/supplier-bills HTTP/1.1\r\nHost: acme.example.test\r\nConnection: close\r\n\r\n".into(),
    )
    .await;
    assert_eq!(status, 404);

    // The route is a read: POST is not served here (capture owns writes).
    let (status, _, _) = http(
        addr,
        "POST /api/v1/holdings/acme/supplier-bills HTTP/1.1\r\nHost: acme.example.test\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into(),
    )
    .await;
    assert_eq!(status, 405);

    server.abort();
}
