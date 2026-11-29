//! Self-contained L04 Files composition slice for the R3 sanitization attestation.
//!
//! The owner (`erpx_files_server::public::native_r3_attestation`) owns every SQL
//! statement, the exact `{ data: AttachmentSetDto }` envelope and the Host/origin
//! allow-list. This module only binds exact registered Holding targets, one real
//! Holding pool per Company, the gateway-verified work context and the Files
//! owning-record authority pattern. No TypeScript fallback, no second session
//! implementation and no composition SQL are introduced here.
//!
//! Lead integration lines:
//! `lib.rs`: `#[cfg(feature = "private-field-api")] pub mod attestation_r3;`
//! `native_lane_mounts.rs`: `router = crate::attestation_r3::mount(router, config, pools)?;`

use crate::private_development_api::DevelopmentApiConfiguration;
use axum::Router;
use erpx_files_server::public::native_r3_attestation::{
    AttestationAuthority, AttestationCommand, AttestationContext, AttestationExecutor,
    AttestationFuture, AttestationTarget, AttestationTargetConfig, PgAttestationExecutor, WorkActor,
    router as attestation_router, valid_slug,
};
use erpx_identity_access_server::public::{
    account_inbound_http::unique_request_header,
    account_profile_read::valid_user_id,
};
use erpx_platform_runtime_server::public::{
    http_support::HeaderMap,
    postgres::{DatabasePool, PgWorkFuture},
};
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use serde_json::Value;
use sqlx::PgConnection;
use std::{collections::BTreeMap, sync::Arc};

const CONTEXT_COMPANY: &str = "x-erpx-context-company";
const CONTEXT_USER: &str = "x-erpx-context-user";
const TARGET_ERROR: &str = "PRIVATE_API_ATTESTATION_R3_TARGET_INVALID";
const POOL_ERROR: &str = "PRIVATE_API_ATTESTATION_R3_POOL_MISMATCH";
const ROUTER_ERROR: &str = "PRIVATE_API_ATTESTATION_R3_ROUTER_INVALID";

fn scope() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "FILES_ATTESTATION_SCOPE_REQUIRED",
        "Choose the current authorized Company workspace.",
    )
}

fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "FILES_ATTESTATION_BACKEND_UNAVAILABLE",
        "The sanitization attestation is unavailable.",
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct AttestationSpec {
    host: String,
    holding_slug: String,
    origin: String,
    company: String,
}

fn specs(config: &DevelopmentApiConfiguration) -> Vec<AttestationSpec> {
    config
        .holdings
        .iter()
        .filter_map(|holding| {
            config
                .holding_company(&holding.registration.holding_id)
                .map(|company| AttestationSpec {
                    host: holding.host.clone(),
                    holding_slug: holding.registration.slug.clone(),
                    origin: format!("https://{}", holding.host),
                    company,
                })
        })
        .collect()
}

/// Transport-only validation; the owner router repeats it on every request.
/// A Holding without an explicit Company or a repeated Company never reaches a
/// pool, so no cross-Holding write can be dispatched.
fn validate_specs(specs: &[AttestationSpec]) -> Result<(), &'static str> {
    let mut targets = BTreeMap::new();
    let mut companies = BTreeMap::new();
    for spec in specs {
        if spec.host.is_empty()
            || !valid_slug(&spec.holding_slug)
            || spec.origin != format!("https://{}", spec.host)
            || CompanyId::new(&spec.company).is_err()
            || targets
                .insert(
                    (spec.host.clone(), spec.holding_slug.clone()),
                    spec.company.as_str(),
                )
                .is_some()
            || companies.insert(spec.company.clone(), spec.host.as_str()).is_some()
        {
            return Err(TARGET_ERROR);
        }
    }
    if specs.is_empty() {
        return Err(TARGET_ERROR);
    }
    Ok(())
}

/// The private gateway verifies the Account session once through
/// `/internal/session-context` and injects one bounded company/user context
/// header pair. This resolves only those verified facts; it never reads a
/// cookie, mints an identity or repeats owner SQL, exactly like the existing
/// Files wave-1b and Account R3 context ports.
struct GatewayAttestationContext {
    companies: BTreeMap<(String, String), String>,
}

impl GatewayAttestationContext {
    fn new(specs: &[AttestationSpec]) -> Self {
        Self {
            companies: specs
                .iter()
                .map(|spec| {
                    (
                        (spec.host.clone(), spec.holding_slug.clone()),
                        spec.company.clone(),
                    )
                })
                .collect(),
        }
    }
}

impl AttestationContext for GatewayAttestationContext {
    fn work_actor<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> AttestationFuture<'a, WorkActor> {
        Box::pin(async move {
            let company = unique_request_header(headers, CONTEXT_COMPANY)?
                .filter(|value| CompanyId::new(*value).is_ok())
                .ok_or_else(scope)?;
            let user = unique_request_header(headers, CONTEXT_USER)?
                .filter(|value| valid_user_id(value))
                .ok_or_else(scope)?;
            let expected = self
                .companies
                .get(&(host.to_owned(), holding_slug.to_owned()))
                .ok_or_else(not_found)?;
            if expected != company {
                return Err(scope());
            }
            Ok(WorkActor {
                company_id: company.to_owned(),
                user_id: user.to_owned(),
            })
        })
    }
}

fn authorize_facts(
    company: &str,
    actor_id: &str,
    target: &AttestationTarget<'_>,
) -> Result<(), BusinessError> {
    if target.company_id != company
        || !valid_user_id(actor_id)
        || target.set_id.is_empty()
        || target.target_type.is_empty()
        || target.target_id.is_empty()
        || target.purpose_key.is_empty()
    {
        return Err(scope());
    }
    Ok(())
}

/// Files owning-record write authority projected from the exact registered
/// Company: the same facts/connection shape used by the Files read and withdraw
/// authorities, with no extra statement. The executor calls this before the set
/// row lock, so a stale or out-of-scope actor never reaches the attestation
/// write.
struct HoldingAttestationAuthority {
    company: String,
}

impl AttestationAuthority for HoldingAttestationAuthority {
    fn authorize_attestation<'a>(
        &'a self,
        _: &'a mut PgConnection,
        actor_id: &'a str,
        target: &'a AttestationTarget<'a>,
    ) -> PgWorkFuture<'a, (), BusinessError> {
        let result = authorize_facts(self.company.as_str(), actor_id, target);
        Box::pin(async move { result.map_err(Into::into) })
    }
}

/// The owner router has one executor for all exact targets. Dispatch by the
/// validated Company id from the resolved context; an unregistered Company
/// fails closed rather than borrowing another Holding's pool.
struct HoldingPoolExecutor {
    executors: BTreeMap<String, Arc<dyn AttestationExecutor>>,
}

impl AttestationExecutor for HoldingPoolExecutor {
    fn attest<'a>(&'a self, command: AttestationCommand<'a>) -> AttestationFuture<'a, Value> {
        let executor = self.executors.get(command.company_id).cloned();
        Box::pin(async move {
            let executor = executor.ok_or_else(unavailable)?;
            executor.attest(command).await
        })
    }
}

fn owner_router(
    context: Arc<dyn AttestationContext>,
    executor: Arc<dyn AttestationExecutor>,
    specs: &[AttestationSpec],
) -> Result<Router, &'static str> {
    attestation_router(
        executor,
        context,
        specs
            .iter()
            .map(|spec| AttestationTargetConfig {
                host: spec.host.clone(),
                holding_slug: spec.holding_slug.clone(),
                public_origin: spec.origin.clone(),
            })
            .collect(),
    )
    .map_err(|_| ROUTER_ERROR)
}

/// Merge the native Files L04 command into the private API router. `pools[0]`
/// is the Control pool; `pools[i + 1]` owns `config.holdings[i]`. Both the
/// authority and the context are built here from exact registered facts; no
/// part of this slice falls back to the retired TypeScript handler.
pub fn mount(
    router: Router,
    config: &DevelopmentApiConfiguration,
    pools: &[DatabasePool],
) -> Result<Router, &'static str> {
    if pools.len() != config.holdings.len() + 1 {
        return Err(POOL_ERROR);
    }
    let specs = specs(config);
    validate_specs(&specs)?;
    let context: Arc<dyn AttestationContext> = Arc::new(GatewayAttestationContext::new(&specs));
    let mut executors = BTreeMap::new();
    for (spec, pool) in specs.iter().zip(&pools[1..]) {
        let authority: Arc<dyn AttestationAuthority> = Arc::new(HoldingAttestationAuthority {
            company: spec.company.clone(),
        });
        executors.insert(
            spec.company.clone(),
            Arc::new(PgAttestationExecutor::new(pool.clone(), authority))
                as Arc<dyn AttestationExecutor>,
        );
    }
    let executor: Arc<dyn AttestationExecutor> = Arc::new(HoldingPoolExecutor { executors });
    Ok(router.merge(owner_router(context, executor, &specs)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_files_server::public::native_r3_attestation::AttestationFuture;
    use erpx_platform_runtime_server::public::http_support::{
        Body, Request, StatusCode, body::to_bytes,
    };
    use std::sync::Mutex;
    use tower::ServiceExt;

    fn spec(host: &str, slug: &str, company: &str) -> AttestationSpec {
        AttestationSpec {
            host: host.to_owned(),
            holding_slug: slug.to_owned(),
            origin: format!("https://{host}"),
            company: company.to_owned(),
        }
    }

    fn block_on<F: std::future::Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new()
            .expect("runtime")
            .block_on(future)
    }

    #[test]
    fn targets_are_exact_distinct_and_company_bound() {
        let specs = [
            spec("acme.jesadakorn.com", "acme", "acme-co"),
            spec("northstar.jesadakorn.com", "northstar", "northstar-co"),
        ];
        assert_eq!(validate_specs(&specs), Ok(()));
        let invalid = [
            vec![],
            vec![spec("acme.jesadakorn.com", "acme", "acme-co"); 2],
            vec![spec("", "acme", "acme-co")],
            vec![spec("acme.jesadakorn.com", "ACME", "acme-co")],
            vec![spec("acme.jesadakorn.com", "acme", "")],
            vec![spec("acme.jesadakorn.com", "acme", "bad\nco")],
            vec![AttestationSpec {
                origin: "https://evil.test".to_owned(),
                ..spec("acme.jesadakorn.com", "acme", "acme-co")
            }],
            vec![
                spec("acme.jesadakorn.com", "acme", "shared-co"),
                spec("northstar.jesadakorn.com", "northstar", "shared-co"),
            ],
        ];
        for case in invalid {
            assert_eq!(validate_specs(&case), Err(TARGET_ERROR));
        }
    }

    #[test]
    fn gateway_context_accepts_only_the_registered_company_and_user() {
        let context = GatewayAttestationContext::new(&[spec(
            "acme.jesadakorn.com",
            "acme",
            "acme-co",
        )]);
        let mut headers = HeaderMap::new();
        assert_eq!(
            block_on(context.work_actor("acme.jesadakorn.com", "acme", &headers))
                .unwrap_err()
                .code,
            "FILES_ATTESTATION_SCOPE_REQUIRED"
        );
        headers.insert("x-erpx-context-company", "acme-co".parse().unwrap());
        headers.insert("x-erpx-context-user", "user-1".parse().unwrap());
        let actor = block_on(context.work_actor("acme.jesadakorn.com", "acme", &headers)).unwrap();
        assert_eq!(actor.company_id, "acme-co");
        assert_eq!(actor.user_id, "user-1");
        headers.append("x-erpx-context-user", "user-2".parse().unwrap());
        assert_eq!(
            block_on(context.work_actor("acme.jesadakorn.com", "acme", &headers))
                .unwrap_err()
                .code,
            "AMBIGUOUS_REQUEST_AUTHORITY"
        );
        headers.insert("x-erpx-context-user", "user-1".parse().unwrap());
        assert_eq!(
            block_on(context.work_actor("other.jesadakorn.com", "acme", &headers))
                .unwrap_err()
                .code,
            "NOT_FOUND"
        );
    }

    #[test]
    fn authority_rejects_foreign_company_and_empty_actor() {
        let target = AttestationTarget {
            company_id: "acme-co",
            branch_id: None,
            department_id: None,
            set_id: "set-1",
            target_type: "iam_review",
            target_id: "record-1",
            purpose_key: "iam_review",
            component_kind: "attachment_set",
            expected_target_version: 1,
            created_by: "user-1",
        };
        assert!(authorize_facts("acme-co", "user-1", &target).is_ok());
        let foreign = AttestationTarget {
            company_id: "other-co",
            ..target.clone()
        };
        assert_eq!(
            authorize_facts("acme-co", "user-1", &foreign)
                .unwrap_err()
                .code,
            "FILES_ATTESTATION_SCOPE_REQUIRED"
        );
        assert!(authorize_facts("acme-co", "", &target).is_err());
    }

    #[derive(Default)]
    struct Probe {
        companies: Mutex<Vec<String>>,
    }

    impl AttestationContext for Probe {
        fn work_actor<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
            _: &'a HeaderMap,
        ) -> AttestationFuture<'a, WorkActor> {
            Box::pin(async {
                Ok(WorkActor {
                    company_id: "acme-co".to_owned(),
                    user_id: "user-1".to_owned(),
                })
            })
        }
    }

    impl AttestationExecutor for Probe {
        fn attest<'a>(
            &'a self,
            command: AttestationCommand<'a>,
        ) -> AttestationFuture<'a, Value> {
            let company = command.company_id.to_owned();
            Box::pin(async move {
                self.companies.lock().unwrap().push(company.clone());
                Ok(serde_json::json!({"id": command.set_id, "state": "draft"}))
            })
        }
    }

    #[tokio::test]
    async fn composed_router_serves_only_the_registered_holding_path() {
        let specs = [spec("acme.jesadakorn.com", "acme", "acme-co")];
        let probe = Arc::new(Probe::default());
        let context: Arc<dyn AttestationContext> = probe.clone();
        let executor: Arc<dyn AttestationExecutor> = probe.clone();
        let router = owner_router(context, executor, &specs).expect("router");
        let response = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/holdings/acme/attachment-sets/set-1/sanitization-attestation")
                    .header("host", "acme.jesadakorn.com")
                    .header("origin", "https://acme.jesadakorn.com")
                    .header("idempotency-key", "key_2026-11-28:01")
                    .header("x-erpx-context-company", "acme-co")
                    .header("x-erpx-context-user", "user-1")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"confirmed":true,"note":"reviewed all artifacts"}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 8192).await.unwrap();
        assert_eq!(
            &body[..],
            br#"{"data":{"id":"set-1","state":"draft"}}"#
        );
        assert_eq!(*probe.companies.lock().unwrap(), vec!["acme-co".to_owned()]);

        let unregistered = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/holdings/acme/attachment-sets/set-1/sanitization-attestation")
                    .header("host", "other.jesadakorn.com")
                    .header("idempotency-key", "key_2026-11-28:01")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(unregistered.status(), StatusCode::NOT_FOUND);
    }
}
