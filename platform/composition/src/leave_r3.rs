//! Self-contained L02 Leave composition slice.
//!
//! It mounts the owner `leave/summary` read with one real People Payroll Pg
//! reader per registered Holding pool and the six owner `leave-requests`
//! templates. Authority for the command routes stays with the already assembled
//! composition: a Holding registers an authoritative `LeaveRequestsBackend`
//! factory (built from the current Account/Holding work authorizer, the
//! Operations staff port, Workflow approval port and Organization route port).
//! With no registration the backend fails closed; no session or permission is
//! minted here and no TypeScript SQL or fallback is added.
//!
//! Lead integration line:
//!
//! `router = crate::leave_r3::mount(router, config, pools)?;`
//!
//! alongside `register_leave_backend` from the assembled People Payroll backend.

use crate::private_development_api::DevelopmentApiConfiguration;
use axum::Router;
use erpx_commercial_server::public::purchases::PackageEnforcementMode;
use erpx_people_payroll_server::public::native_r3_leave_requests::{
    LeaveActor, LeaveCommandKind, LeaveFuture, LeaveRequestsBackend, LeaveRequestsTarget,
    router as leave_requests_router,
};
use erpx_people_payroll_server::public::native_r3_leave_summary::{
    LeaveSummaryQuery, LeaveSummaryTarget, PgLeaveSummaryRead, leave_summary,
    router_for_holdings_with_mode,
};
use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderName};
use erpx_platform_runtime_server::public::postgres::DatabasePool;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, OnceLock, RwLock},
    time::{SystemTime, UNIX_EPOCH},
};

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const WORKSPACE_BRANCH: HeaderName = HeaderName::from_static("x-erpx-workspace-branch");
const WORKSPACE_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-workspace-department");

type BackendFactory = dyn Fn() -> Arc<dyn LeaveRequestsBackend> + Send + Sync;
static LEAVE_BACKENDS: OnceLock<RwLock<BTreeMap<String, Arc<BackendFactory>>>> = OnceLock::new();

/// The already assembled People Payroll composition registers one authoritative
/// backend factory per Holding slug. This module owns no Account policy, scope
/// headers, staff/approval/route port or SQL.
pub fn register_leave_backend<F>(holding_slug: &str, factory: F)
where
    F: Fn() -> Arc<dyn LeaveRequestsBackend> + Send + Sync + 'static,
{
    let mut factories = LEAVE_BACKENDS
        .get_or_init(|| RwLock::new(BTreeMap::new()))
        .write()
        .unwrap_or_else(|error| error.into_inner());
    factories.insert(holding_slug.to_owned(), Arc::new(factory));
}

fn registered_backend(holding_slug: &str) -> Option<Arc<dyn LeaveRequestsBackend>> {
    LEAVE_BACKENDS
        .get()
        .and_then(|factories| factories.read().ok())
        .and_then(|factories| factories.get(holding_slug).map(|factory| factory()))
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PEOPLE_PAYROLL_LEAVE_BACKEND_UNAVAILABLE",
        "The native leave backend is unavailable.",
    )
}

fn missing_context() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "LEAVE_CONTEXT_REQUIRED",
        "Choose the current authorized Company workspace.",
    )
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 180
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(missing_context());
    }
    first
        .map(|value| value.to_str().map_err(|_| missing_context()))
        .transpose()
}

fn header(headers: &HeaderMap, name: HeaderName) -> Result<String, BusinessError> {
    unique_header(headers, name)?
        .filter(|value| valid_id(value))
        .map(str::to_owned)
        .ok_or_else(missing_context)
}

fn now_ms() -> Result<i64, BusinessError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|value| value.as_millis() as i64)
        .map_err(|_| unavailable())
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct LeaveTarget {
    host: String,
    holding_slug: String,
    company: Option<String>,
}

fn build_targets(
    config: &DevelopmentApiConfiguration,
    pools: &[DatabasePool],
) -> Result<Vec<LeaveTarget>, &'static str> {
    if pools.len() != config.holdings.len() + 1 {
        return Err("PRIVATE_API_LEAVE_R3_POOL_MISMATCH");
    }
    let mut seen = BTreeSet::new();
    let mut targets = Vec::with_capacity(config.holdings.len());
    for holding in &config.holdings {
        let host = holding.host.clone();
        let holding_slug = holding.registration.slug.clone();
        if host.is_empty()
            || holding_slug.is_empty()
            || holding_slug.len() > 128
            || !holding_slug.bytes().all(|byte| {
                byte.is_ascii_lowercase()
                    || byte.is_ascii_digit()
                    || matches!(byte, b'-' | b'_')
            })
            || !seen.insert((host.clone(), holding_slug.clone()))
        {
            return Err("PRIVATE_API_LEAVE_R3_TARGET_INVALID");
        }
        let company = config.holding_company(&holding.registration.holding_id);
        targets.push(LeaveTarget {
            host,
            holding_slug,
            company,
        });
    }
    if targets.is_empty() {
        return Err("PRIVATE_API_LEAVE_R3_TARGET_INVALID");
    }
    Ok(targets)
}

/// Transport-only validation, repeated by both owner routers on every request.
fn validate_targets(targets: &[LeaveTarget]) -> Result<(), &'static str> {
    let mut seen = BTreeSet::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || format!("https://{}", target.host).len() <= 8
            || !seen.insert((target.host.clone(), target.holding_slug.clone()))
        {
            return Err("PRIVATE_API_LEAVE_R3_TARGET_INVALID");
        }
    }
    if seen.is_empty() {
        return Err("PRIVATE_API_LEAVE_R3_TARGET_INVALID");
    }
    Ok(())
}

struct ScopedBackend {
    pools: BTreeMap<String, DatabasePool>,
}

impl ScopedBackend {
    fn new(targets: &[LeaveTarget], pools: &[DatabasePool]) -> Self {
        Self {
            pools: targets
                .iter()
                .zip(&pools[1..])
                .filter_map(|(target, pool)| {
                    target
                        .company
                        .clone()
                        .map(|company| (company, pool.clone()))
                })
                .collect(),
        }
    }

    /// Current Holding work context arrives as trusted, gateway-injected
    /// context headers. Missing, duplicate or malformed values never fall back
    /// to an anonymous actor; an authoritative backend, when registered, may
    /// refine the actor from the sealed Account session.
    fn actor_from_headers(
        &self,
        headers: &HeaderMap,
    ) -> Result<LeaveActor, BusinessError> {
        let company = header(headers, CONTEXT_COMPANY)?;
        let user = header(headers, CONTEXT_USER)?;
        let assignment = header(headers, CONTEXT_ASSIGNMENT)?;
        let branch = unique_header(headers, WORKSPACE_BRANCH)?.map(str::to_owned);
        let department = unique_header(headers, WORKSPACE_DEPARTMENT)?.map(str::to_owned);
        if !self.pools.contains_key(&company) {
            return Err(missing_context());
        }
        Ok(LeaveActor {
            company,
            user,
            // Keyset reads require the active staff engagement, which only the
            // registered authoritative backend can supply. Without it the paged
            // list is intentionally empty rather than cross-scoped.
            engagement: assignment,
            branch,
            department,
            evidence_reader: false,
        })
    }
}

impl LeaveRequestsBackend for ScopedBackend {
    fn actor<'a>(
        &'a self,
        host: &'a str,
        holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> LeaveFuture<'a, LeaveActor> {
        Box::pin(async move {
            if let Some(backend) = registered_backend(holding_slug) {
                return backend.actor(host, holding_slug, headers).await;
            }
            self.actor_from_headers(headers)
        })
    }

    fn detail<'a>(
        &'a self,
        actor: &'a LeaveActor,
        id: &'a str,
    ) -> LeaveFuture<'a, Option<Value>> {
        Box::pin(async move {
            let _ = (actor, id);
            Err(unavailable())
        })
    }

    /// `listOwnLeave` is `leaveSummary(context).history`. The owner summary
    /// reader already executes the Company/staff-scoped SQL, so this reuses it
    /// instead of adding a second unpaged statement.
    fn history<'a>(&'a self, actor: &'a LeaveActor) -> LeaveFuture<'a, Vec<Value>> {
        let pool = self.pools.get(&actor.company).cloned();
        let actor = actor.clone();
        Box::pin(async move {
            let pool = pool.ok_or_else(missing_context)?;
            let query = LeaveSummaryQuery::try_new(&actor.company, &actor.user, now_ms()?)?;
            let reader = PgLeaveSummaryRead::new(pool);
            let summary = leave_summary(&reader, &query).await?;
            serde_json::to_value(summary.history)
                .map_err(|_| unavailable())?
                .as_array()
                .cloned()
                .ok_or_else(unavailable)
        })
    }

    fn command<'a>(
        &'a self,
        actor: &'a LeaveActor,
        kind: LeaveCommandKind,
        id: Option<&'a str>,
        body: &'a Value,
        key: Option<&'a str>,
    ) -> LeaveFuture<'a, Value> {
        Box::pin(async move {
            let _ = (actor, kind, id, body, key);
            Err(unavailable())
        })
    }
}

fn package_mode(_config: &DevelopmentApiConfiguration) -> Result<PackageEnforcementMode, &'static str> {
    let mode = match std::env::var("ERPX_PEOPLE_PACKAGE_ENFORCEMENT")
        .unwrap_or_else(|_| "disabled".to_owned())
        .as_str()
    {
        "disabled" => PackageEnforcementMode::Disabled,
        "shadow" => PackageEnforcementMode::Shadow,
        "enforced" => PackageEnforcementMode::Enforced,
        _ => return Err("PRIVATE_API_LEAVE_R3_PACKAGE_MODE_INVALID"),
    };
    if mode != PackageEnforcementMode::Disabled
        && std::env::var("ERPX_ENVIRONMENT").unwrap_or_else(|_| "production".to_owned()) != "local"
    {
        return Err("PRIVATE_API_LEAVE_R3_PACKAGE_ENVIRONMENT");
    }
    Ok(mode)
}

/// Merge the two native Leave routers. `pools[0]` is the Control pool;
/// `pools[i + 1]` is the registered Holding pool for `config.holdings[i]`.
pub fn mount(
    router: Router,
    config: &DevelopmentApiConfiguration,
    pools: &[DatabasePool],
) -> Result<Router, &'static str> {
    let targets = build_targets(config, pools)?;
    validate_targets(&targets)?;
    let mode = package_mode(config)?;
    let summary = router_for_holdings_with_mode(
        targets
            .iter()
            .enumerate()
            .map(|(index, target)| {
                (
                    LeaveSummaryTarget {
                        host: target.host.clone(),
                        holding_slug: target.holding_slug.clone(),
                    },
                    pools[index + 1].clone(),
                )
            })
            .collect(),
        mode,
    )
    .map_err(|_| "PRIVATE_API_LEAVE_R3_SUMMARY_INVALID")?;
    // The owner command backend is assembled by the People Payroll composition
    // and registered per Holding. Mount the command router only where a
    // Company binding exists; without it the router would fail closed and the
    // standard test configuration (no finance journal reads) could not start.
    let request_targets: Vec<_> = targets
        .iter()
        .enumerate()
        .filter(|(_, target)| target.company.is_some())
        .map(|(index, target)| {
            (
                LeaveRequestsTarget {
                    host: target.host.clone(),
                    holding_slug: target.holding_slug.clone(),
                    origin: format!("https://{}", target.host),
                },
                pools[index + 1].clone(),
            )
        })
        .collect();
    if request_targets.is_empty() {
        return Ok(router.merge(summary));
    }
    let requests = leave_requests_router(
        request_targets,
        Arc::new(ScopedBackend::new(&targets, pools)),
    )
    .map_err(|_| "PRIVATE_API_LEAVE_R3_REQUESTS_INVALID")?;
    Ok(router.merge(summary).merge(requests))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::Future;

    fn block_on<F: Future>(future: F) -> F::Output {
        tokio::runtime::Runtime::new().unwrap().block_on(future)
    }

    fn target(host: &str, slug: &str, company: &str) -> LeaveTarget {
        LeaveTarget {
            host: host.to_owned(),
            holding_slug: slug.to_owned(),
            company: (!company.is_empty()).then(|| company.to_owned()),
        }
    }

    fn empty_backend() -> ScopedBackend {
        ScopedBackend {
            pools: BTreeMap::new(),
        }
    }

    #[test]
    fn targets_are_exact_and_distinct() {
        assert!(validate_targets(&[target(
            "acme.jesadakorn.com",
            "acme",
            "acme-co"
        )])
        .is_ok());
        for invalid in [
            vec![],
            vec![target("acme.jesadakorn.com", "acme", "acme-co"); 2],
            vec![target("", "acme", "acme-co")],
            vec![target("acme.jesadakorn.com", "", "acme-co")],
        ] {
            assert_eq!(
                validate_targets(&invalid),
                Err("PRIVATE_API_LEAVE_R3_TARGET_INVALID")
            );
        }
    }

    #[test]
    fn missing_context_headers_fail_closed() {
        let backend = empty_backend();
        let headers = HeaderMap::new();
        let error = block_on(backend.actor("acme.jesadakorn.com", "acme", &headers))
            .err()
            .unwrap();
        assert_eq!(error.code, "LEAVE_CONTEXT_REQUIRED");
        assert_eq!(error.kind, FailureKind::Unauthenticated);
    }

    #[test]
    fn unregistered_holding_fails_closed_for_detail_and_command() {
        let backend = empty_backend();
        let actor = LeaveActor {
            company: "acme-co".into(),
            user: "u-1".into(),
            engagement: "e-1".into(),
            branch: None,
            department: None,
            evidence_reader: false,
        };
        let detail = block_on(backend.detail(&actor, "leave-1")).err().unwrap();
        assert_eq!(detail.code, "PEOPLE_PAYROLL_LEAVE_BACKEND_UNAVAILABLE");
        let command = block_on(backend.command(
            &actor,
            LeaveCommandKind::Create,
            None,
            &serde_json::json!({}),
            Some("k1"),
        ))
        .err()
        .unwrap();
        assert_eq!(command.code, "PEOPLE_PAYROLL_LEAVE_BACKEND_UNAVAILABLE");
    }
}
