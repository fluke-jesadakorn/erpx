//! Owner-local Branding HTTP router tests (in-crate pin).
//! Ingress facts only; Account authority and command dispatch stay in the
//! composition backend behind the trait, as with `brand_identity_http`.
use erpx_brand_server::public::branding_http::{
    branding_http_router, BrandingHttpBackend, BrandingHttpCommandRequest, BrandingHttpFuture,
    BrandingHttpReadRequest, BrandingHttpTarget, BrandingPresentationHttpRequest,
    BrandingPresentationReadKind,
};
use erpx_platform_runtime_server::public::http_support::serde_json;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::sync::Arc;

struct Noop;

fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

impl BrandingHttpBackend for Noop {
    fn read<'a>(
        &'a self,
        _request: BrandingHttpReadRequest<'a>,
    ) -> BrandingHttpFuture<'a, serde_json::Value> {
        Box::pin(async { Err(not_found()) })
    }
    fn presentation<'a>(
        &'a self,
        _request: BrandingPresentationHttpRequest<'a>,
    ) -> BrandingHttpFuture<'a, serde_json::Value> {
        Box::pin(async { Err(not_found()) })
    }
    fn command<'a>(
        &'a self,
        _request: BrandingHttpCommandRequest<'a>,
    ) -> BrandingHttpFuture<'a, serde_json::Value> {
        Box::pin(async { Err(not_found()) })
    }
}

fn target(backend: Arc<dyn BrandingHttpBackend>) -> BrandingHttpTarget {
    BrandingHttpTarget {
        host: "erpx-internal.example.test".into(),
        holding_slug: "erpx".into(),
        origin: "https://erpx-internal.example.test".into(),
        backend,
    }
}

#[test]
fn router_rejects_empty_targets_fail_closed() {
    assert!(branding_http_router(vec![]).is_err());
}

#[test]
fn router_requires_distinct_exact_holdings() {
    let backend: Arc<dyn BrandingHttpBackend> = Arc::new(Noop);
    assert!(branding_http_router(vec![target(backend.clone())]).is_ok());
    assert!(
        branding_http_router(vec![target(backend.clone()), target(backend.clone())]).is_err()
    );
    assert!(branding_http_router(vec![BrandingHttpTarget {
        holding_slug: "ERPX".into(),
        ..target(backend.clone())
    }])
    .is_err());
    assert!(branding_http_router(vec![BrandingHttpTarget {
        host: String::new(),
        ..target(backend)
    }])
    .is_err());
}

#[test]
fn presentation_kinds_round_trip_and_reject_unknown() {
    for (kind, literal) in [
        (BrandingPresentationReadKind::Workspace, "workspace"),
        (BrandingPresentationReadKind::Document, "document"),
        (BrandingPresentationReadKind::Profiles, "profiles"),
        (BrandingPresentationReadKind::Storefront, "storefront"),
        (BrandingPresentationReadKind::Evidence, "evidence"),
        (BrandingPresentationReadKind::RecordBranch, "record-branch"),
    ] {
        assert_eq!(kind.as_str(), literal);
        assert_eq!(BrandingPresentationReadKind::parse(literal), Some(kind));
    }
    assert_eq!(BrandingPresentationReadKind::parse("private"), None);
    assert_eq!(BrandingPresentationReadKind::parse(""), None);
}
