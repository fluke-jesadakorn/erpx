//! Composition-ready backend for the Planning package-obligations router.
//!
//! The router owns only transport facts; this backend owns the remaining
//! owner steps behind [`PlanningPackageObligationsBackend`]: resolve the
//! current account session through the session port, prove the resolved
//! actor belongs to the registered target Company, re-check the closed
//! package scope, then run one serializable Holding transaction that locks
//! the purchase sources and reads the obligation snapshot through
//! [`read_package_obligations`] and [`PgPlanningPackageObligations`].
//! Session resolution stays a composition port; the shipped default denies
//! every request until composition supplies a real session resolver.
use crate::adapters::package_obligations::PgPlanningPackageObligations;
use crate::adapters::package_obligations::lock_planning_package_obligation_sources;
use crate::adapters::package_obligations_http::{
    PlanningPackageObligationsBackend, PlanningPackageObligationsFuture,
    PlanningPackageObligationsRequest, PlanningPackageObligationsResponse,
};
use crate::application::package_obligations::read_package_obligations;
use crate::domain::package_obligations::{
    PackageObligationInput, PackageObligationReport, require_planning_package_scope,
    source_required,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::json;
use std::sync::Arc;

/// Fail-closed session failure when no current account session resolves.
pub const SESSION_CODE: &str = "PLANNING_PACKAGE_OBLIGATIONS_SESSION_REQUIRED";

pub fn session_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        SESSION_CODE,
        "Use a current Planning account session.",
    )
}

fn company_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PLANNING_PACKAGE_OBLIGATIONS_COMPANY_INVALID",
        "Use the registered Holding Company.",
    )
}

/// The already-resolved current actor for one target Company. Composition
/// builds this from the Account session; the backend never mints it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlanningPackageObligationsActor {
    pub user_id: String,
    pub company_id: String,
}

/// Session/actor port. Composition resolves the browser session behind the
/// router headers into the current actor for the registered Company.
pub trait PlanningPackageObligationsSession: Send + Sync {
    fn resolve<'a>(
        &'a self,
        request: PlanningPackageObligationsRequest<'a>,
    ) -> PlanningPackageObligationsFuture<'a, PlanningPackageObligationsActor>;
}

/// Fail-closed default session port: no composition resolver, no read.
#[derive(Clone, Copy, Debug, Default)]
pub struct DenyPlanningPackageObligationsSession;

impl PlanningPackageObligationsSession for DenyPlanningPackageObligationsSession {
    fn resolve<'a>(
        &'a self,
        _request: PlanningPackageObligationsRequest<'a>,
    ) -> PlanningPackageObligationsFuture<'a, PlanningPackageObligationsActor> {
        Box::pin(async move { Err(session_required()) })
    }
}

/// One serializable Holding transaction: source locks, then the snapshot.
pub trait PlanningPackageObligationsTx: Send + Sync {
    fn obligations<'a>(
        &'a self,
        input: PackageObligationInput,
    ) -> PlanningPackageObligationsFuture<'a, PackageObligationReport>;
}

/// PostgreSQL transaction runner. `PgUnitOfWork` always opens
/// `BEGIN ISOLATION LEVEL SERIALIZABLE`; the closure fences the sources
/// with `lock_planning_package_obligation_sources` before the registered
/// fact read, exactly as the retained TS settlement read assumes.
pub struct PgPlanningPackageObligationsTx {
    pool: DatabasePool,
}

impl PgPlanningPackageObligationsTx {
    pub fn new(pool: DatabasePool) -> Self {
        Self { pool }
    }
}

impl PlanningPackageObligationsTx for PgPlanningPackageObligationsTx {
    fn obligations<'a>(
        &'a self,
        input: PackageObligationInput,
    ) -> PlanningPackageObligationsFuture<'a, PackageObligationReport> {
        let unit = PgUnitOfWork::new(self.pool.clone());
        Box::pin(async move {
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let input = input.clone();
                Box::pin(async move {
                    let result: Result<PackageObligationReport, BusinessError> = async {
                        lock_planning_package_obligation_sources(&mut *connection).await?;
                        let mut repository =
                            PgPlanningPackageObligations::new(&mut *connection);
                        read_package_obligations(&input, &mut repository).await
                    }
                    .await;
                    result.map_err(PgTransactionError::from)
                })
            })
            .await
            .map_err(|error| match error {
                PgTransactionError::Business(error) => error,
                PgTransactionError::Persistence(_) => source_required(),
            })
        })
    }
}

/// Owner-local backend behind the package-obligations router trait.
/// Composition pairs one instance with each registered Holding target and
/// its Holding `DatabasePool`; the pool is never named on the wire.
pub struct PgPlanningPackageObligationsBackend {
    tx: Arc<dyn PlanningPackageObligationsTx>,
    session: Arc<dyn PlanningPackageObligationsSession>,
}

impl PgPlanningPackageObligationsBackend {
    /// Production wiring: the PostgreSQL serializable transaction runner
    /// plus the composition session resolver.
    pub fn new(
        pool: DatabasePool,
        session: Arc<dyn PlanningPackageObligationsSession>,
    ) -> Self {
        Self::with_tx(Arc::new(PgPlanningPackageObligationsTx::new(pool)), session)
    }

    /// Fail-closed wiring: the PostgreSQL runner plus the deny-by-default
    /// session port, safe to mount before a resolver exists.
    pub fn new_fail_closed(pool: DatabasePool) -> Self {
        Self::new(pool, Arc::new(DenyPlanningPackageObligationsSession))
    }

    /// Injected transaction runner (owner tests, single-pool mounts).
    pub fn with_tx(
        tx: Arc<dyn PlanningPackageObligationsTx>,
        session: Arc<dyn PlanningPackageObligationsSession>,
    ) -> Self {
        Self { tx, session }
    }
}

fn validate_actor(
    actor: &PlanningPackageObligationsActor,
    company_id: &str,
) -> Result<(), BusinessError> {
    if actor.user_id.is_empty() || actor.user_id.len() > 200 {
        return Err(session_required());
    }
    if actor.company_id != company_id {
        return Err(company_invalid());
    }
    Ok(())
}

impl PlanningPackageObligationsBackend for PgPlanningPackageObligationsBackend {
    fn obligations<'a>(
        &'a self,
        request: PlanningPackageObligationsRequest<'a>,
    ) -> PlanningPackageObligationsFuture<'a, PlanningPackageObligationsResponse> {
        Box::pin(async move {
            let company_id = request.company_id.to_owned();
            let package_id = request.package_id.to_owned();
            let package_version = request.package_version;
            let module_id = request.module_id.to_owned();
            let now = request.now;
            let actor = self.session.resolve(request).await?;
            validate_actor(&actor, &company_id)?;
            require_planning_package_scope(
                &company_id,
                &package_id,
                package_version,
                &module_id,
                now,
            )?;
            let input = PackageObligationInput {
                company_id: company_id.clone(),
                package_id,
                package_version,
                module_id,
                now,
            };
            let report = self.tx.obligations(input).await?;
            Ok(PlanningPackageObligationsResponse {
                data: json!({
                    "companyId": report.company_id,
                    "packageId": report.package_id,
                    "moduleId": report.module_id,
                    "observedAt": report.observed_at,
                    "revision": report.revision,
                    "outstanding": report.outstanding,
                }),
                context: json!({"userId": actor.user_id}),
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::HeaderMap;
    use crate::domain::package_obligations::{
        PackageObligationFact, SCOPE_CODE, SOURCE_CODE, build_report,
    };
    use std::sync::Mutex;

    const COMPANY: &str = "company";

    struct StubSession {
        actor: PlanningPackageObligationsActor,
    }

    impl PlanningPackageObligationsSession for StubSession {
        fn resolve<'a>(
            &'a self,
            _request: PlanningPackageObligationsRequest<'a>,
        ) -> PlanningPackageObligationsFuture<'a, PlanningPackageObligationsActor> {
            let actor = self.actor.clone();
            Box::pin(async move { Ok(actor) })
        }
    }

    struct FakeTx {
        calls: Arc<Mutex<Vec<PackageObligationInput>>>,
        result: Result<PackageObligationReport, BusinessError>,
    }

    impl PlanningPackageObligationsTx for FakeTx {
        fn obligations<'a>(
            &'a self,
            input: PackageObligationInput,
        ) -> PlanningPackageObligationsFuture<'a, PackageObligationReport> {
            self.calls.lock().unwrap().push(input);
            let result = self.result.clone();
            Box::pin(async move { result })
        }
    }

    fn backend(
        session: Arc<dyn PlanningPackageObligationsSession>,
        tx: Arc<FakeTx>,
    ) -> PgPlanningPackageObligationsBackend {
        PgPlanningPackageObligationsBackend::with_tx(tx, session)
    }

    fn ok_session() -> Arc<StubSession> {
        Arc::new(StubSession {
            actor: PlanningPackageObligationsActor {
                user_id: "planner".into(),
                company_id: COMPANY.into(),
            },
        })
    }

    fn report() -> PackageObligationReport {
        let input = PackageObligationInput {
            company_id: COMPANY.into(),
            package_id: "manufacturing".into(),
            package_version: 1,
            module_id: "planning".into(),
            now: 99,
        };
        let facts = vec![PackageObligationFact {
            kind: "scenario".into(),
            id: "s1".into(),
            fact: "{}".into(),
        }];
        build_report(&input, &facts).expect("report")
    }

    fn fake_tx() -> (Arc<FakeTx>, Arc<Mutex<Vec<PackageObligationInput>>>) {
        let calls = Arc::new(Mutex::new(Vec::new()));
        (
            Arc::new(FakeTx {
                calls: calls.clone(),
                result: Ok(report()),
            }),
            calls,
        )
    }

    async fn call(
        backend: &PgPlanningPackageObligationsBackend,
        package_id: &str,
        package_version: i64,
        module_id: &str,
    ) -> Result<PlanningPackageObligationsResponse, BusinessError> {
        let headers = HeaderMap::new();
        backend
            .obligations(PlanningPackageObligationsRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                company_id: COMPANY,
                package_id,
                package_version,
                module_id,
                now: 99,
            })
            .await
    }

    #[tokio::test]
    async fn deny_session_fails_closed_before_any_transaction() {
        let (tx, calls) = fake_tx();
        let backend = backend(Arc::new(DenyPlanningPackageObligationsSession), tx);
        let error = call(&backend, "manufacturing", 1, "planning")
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unauthenticated);
        assert_eq!(error.code, SESSION_CODE);
        assert!(calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn scope_required_fails_before_the_transaction() {
        let (tx, calls) = fake_tx();
        let backend = backend(ok_session(), tx);
        for (package, version, module) in [
            ("finance", 1, "planning"),
            ("manufacturing", 2, "planning"),
            ("manufacturing", 1, "finance"),
            ("manufacturing", 1, "planning"),
        ] {
            let result = call(&backend, package, version, module).await;
            if (package, version, module) == ("manufacturing", 1, "planning") {
                assert!(result.is_ok(), "the closed scope passes");
            } else {
                let error = result.unwrap_err();
                assert_eq!(error.code, SCOPE_CODE, "{package} {version} {module}");
                assert_eq!(error.kind, FailureKind::InvalidInput);
            }
        }
        assert_eq!(calls.lock().unwrap().len(), 1, "only the valid scope ran");
    }

    #[tokio::test]
    async fn source_required_propagates_from_the_transaction() {
        let calls = Arc::new(Mutex::new(Vec::new()));
        let tx = Arc::new(FakeTx {
            calls: calls.clone(),
            result: Err(source_required()),
        });
        let backend = backend(ok_session(), tx);
        let error = call(&backend, "manufacturing-mrp", 1, "planning")
            .await
            .unwrap_err();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, SOURCE_CODE);
        let seen = calls.lock().unwrap().clone();
        assert_eq!(seen.len(), 1);
        assert_eq!(
            seen[0],
            PackageObligationInput {
                company_id: COMPANY.into(),
                package_id: "manufacturing-mrp".into(),
                package_version: 1,
                module_id: "planning".into(),
                now: 99,
            }
        );
    }

    #[tokio::test]
    async fn foreign_or_blank_actor_never_reaches_the_transaction() {
        for (actor, code) in [
            (
                PlanningPackageObligationsActor {
                    user_id: "planner".into(),
                    company_id: "foreign".into(),
                },
                "PLANNING_PACKAGE_OBLIGATIONS_COMPANY_INVALID",
            ),
            (
                PlanningPackageObligationsActor {
                    user_id: String::new(),
                    company_id: COMPANY.into(),
                },
                SESSION_CODE,
            ),
        ] {
            let (tx, calls) = fake_tx();
            let backend = backend(
                Arc::new(StubSession { actor }),
                tx,
            );
            let error = call(&backend, "manufacturing", 1, "planning")
                .await
                .unwrap_err();
            assert_eq!(error.code, code);
            assert!(calls.lock().unwrap().is_empty());
        }
    }

    #[tokio::test]
    async fn valid_actor_and_scope_return_the_report_with_context() {
        let (tx, calls) = fake_tx();
        let backend = backend(ok_session(), tx);
        let response = call(&backend, "manufacturing", 1, "planning")
            .await
            .expect("response");
        let expected = report();
        assert_eq!(response.data["companyId"], COMPANY);
        assert_eq!(response.data["packageId"], "manufacturing");
        assert_eq!(response.data["moduleId"], "planning");
        assert_eq!(response.data["observedAt"], 99);
        assert_eq!(response.data["revision"], expected.revision);
        assert_eq!(response.data["outstanding"], 1);
        assert_eq!(response.context, json!({"userId": "planner"}));
        assert_eq!(calls.lock().unwrap().len(), 1);
    }
}
