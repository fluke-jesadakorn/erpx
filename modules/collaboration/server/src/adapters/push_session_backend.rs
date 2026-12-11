//! Owner-local `PushSessionHttpBackend` for the push-session router.
//!
//! Composition supplies the actor/session port, the landing-path port, the
//! seal port, the preferences-witness port and the Holding pool; this
//! adapter owns only the sequencing, mirroring the retired TS route
//! (`platform/workplace/.../holdings/[holdingSlug]/push/route.ts`) and
//! `createWebPushApplication`:
//! - register: unconfigured seal -> `PUSH_DISABLED` (503) before actor, DB
//!   or validation; then actor + cross-company guard, landing path, and
//!   `register_push` on `PgPushSessionUnit` in one serializable unit.
//! - remove device: unconfigured -> `{removed:true}` without actor or DB,
//!   exactly like `removePushDevice`.
//! - current session: origin (403) before unauthenticated (401), before any
//!   pool use; a missing subscription table inside the unit is a no-op
//!   success handled by `remove_current_push_session`.
//! - preferences (`action:"preferences"`): parse, actor + cross-company
//!   guard, then `save_push_preferences` behind the preference lock on the
//!   same serializable unit. Saving retains the stored `enabled` flag and
//!   only replaces the category/quiet fields, as the TS
//!   `push_preferences_save` statement did.
//!
//! Binding map for the lead mount:
//! - `actors.work_actor`: `requireWorkContext(holdingSlug)` facts
//!   (company/user/selected work-role session). Default: fail closed.
//! - `actors.current_session`: `sessionFromRequest` facts; the Holding
//!   binding stays composition-side, as in `removeCurrentPushSession`.
//! - `actors.holding_company_id`: optional Holding->company binding; when
//!   the port supplies it, an actor from another company is rejected.
//! - `landing.inbox_path`: the TS route landing computation
//!   (`workspaceBase/inbox?tab=updates`, front-company and Holding-host
//!   variants). [`StaticPushLandingPort`] covers the plain workspace form.
//! - `seal`: env VAPID/data-key configuration. `None` (or unconfigured)
//!   is the TS `pushConfig() == null` state. [`ProviderPushSealPort`]
//!   (feature `push-provider`) seals through `web_push_provider`.
//! - `witness`: current Account/Holding witness for the preferences lock
//!   (`CurrentPushPreferenceAuthority` remains composition-supplied).
use crate::adapters::http_ingress::unique_header;
use crate::adapters::push_session_http::{
    PushSessionCurrentRequest, PushSessionHttpBackend, PushSessionHttpFuture,
    PushSessionPreferencesRequest, PushSessionRegisterRequest, PushSessionRemoveDeviceRequest,
};
use crate::adapters::push_session_pg::PgPushSessionUnit;
use crate::adapters::web_push_preferences::{
    CurrentPushPreferenceAuthority, lock_push_preference_sources, save_push_preferences,
};
use crate::application::push_session::{
    PushActor, PushSessionPorts, RegisterPushReceipt, RemovePushReceipt,
    SavePushPreferencesReceipt, register_push, remove_current_push_session, remove_push_device,
};
use crate::domain::push_session::{PushSubscriptionInput, origin_forbidden, push_disabled, unauthenticated};
use crate::domain::web_push::parse_push_preferences;
use erpx_platform_runtime_server::public::http_support::{HeaderMap, header};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, PgWorkFuture, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind, TimestampMillis};
use sqlx::PgConnection;
use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "NATIVE_PUSH_SESSION_UNAVAILABLE",
        "A native push session operation is not available.",
    )
}

fn company_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PUSH_COMPANY_FORBIDDEN",
        "This work company is not in this Holding.",
    )
}

fn landing_invalid() -> BusinessError {
    BusinessError::invalid(
        "PUSH_LANDING_INVALID",
        "Choose a valid push landing path.",
    )
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(business) => business,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn valid_landing(path: &str) -> bool {
    path.starts_with('/')
        && !path.contains("://")
        && !path.contains('#')
        && path.chars().all(|c| !c.is_control() && c != ' ')
}

/// Wall clock for composition that has no clock port of its own.
pub struct SystemPushClock;

impl Clock for SystemPushClock {
    fn now(&self) -> TimestampMillis {
        TimestampMillis::new(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|elapsed| elapsed.as_millis() as i64)
                .unwrap_or(0),
        )
    }
}

/// Subscription id port. Composition should supply UUIDs (the TS
/// `identifiers.next()`); the atomic default below is owner-local only.
pub trait PushIdPort: Send + Sync {
    fn next_id(&self) -> String;
}

/// Process-local fallback ids: `<millis>-<counter>`. Unique per process;
/// a multi-process composition must supply its own [`PushIdPort`].
#[derive(Default)]
pub struct AtomicPushIdPort {
    counter: AtomicU64,
}

impl PushIdPort for AtomicPushIdPort {
    fn next_id(&self) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis())
            .unwrap_or(0);
        let n = self.counter.fetch_add(1, Ordering::Relaxed);
        format!("push-sub-{now}-{n}")
    }
}

/// Actor/session resolution port (TS `requireWorkContext` /
/// `sessionFromRequest`). Every default fails closed: no actor is ever
/// invented, and a missing current session stays unauthenticated.
pub trait PushActorPort: Send + Sync {
    fn work_actor<'a>(
        &'a self,
        _headers: &'a HeaderMap,
        _host: &'a str,
        _holding_slug: &'a str,
    ) -> PushSessionHttpFuture<'a, PushActor> {
        Box::pin(async { Err(unavailable()) })
    }
    fn current_session<'a>(
        &'a self,
        _headers: &'a HeaderMap,
        _host: &'a str,
        _holding_slug: &'a str,
    ) -> PushSessionHttpFuture<'a, Option<(String, String)>> {
        Box::pin(async { Ok(None) })
    }
    /// Holding company binding, when the port resolves one. `Some` enables
    /// the cross-company guard; `None` means the port already bound the
    /// actor to this Holding (the `requireWorkContext` contract).
    fn holding_company_id<'a>(
        &'a self,
        _holding_slug: &'a str,
    ) -> PushSessionHttpFuture<'a, Option<String>> {
        Box::pin(async { Ok(None) })
    }
}

/// Fail-closed actor port: the trait defaults, verbatim.
pub struct UnavailablePushActorPort;

impl PushActorPort for UnavailablePushActorPort {}

/// Landing-path port (TS route `landingPath`). The returned path is stored
/// as `push_subscriptions.inbox_path` and must be a local absolute path.
pub trait PushLandingPort: Send + Sync {
    fn inbox_path<'a>(
        &'a self,
        headers: &'a HeaderMap,
        host: &'a str,
        holding_slug: &'a str,
        actor: &'a PushActor,
    ) -> PushSessionHttpFuture<'a, String>;
}

/// Fail-closed landing port.
pub struct UnavailablePushLandingPort;

impl PushLandingPort for UnavailablePushLandingPort {
    fn inbox_path<'a>(
        &'a self,
        _headers: &'a HeaderMap,
        _host: &'a str,
        _holding_slug: &'a str,
        _actor: &'a PushActor,
    ) -> PushSessionHttpFuture<'a, String> {
        Box::pin(async { Err(unavailable()) })
    }
}

/// Fixed landing path, e.g. the plain workspace form
/// `/holdings/<slug>/inbox?tab=updates`. Front-app and Holding-host
/// variants stay with the composition landing port.
pub struct StaticPushLandingPort {
    path: String,
}

impl StaticPushLandingPort {
    pub fn new(path: impl Into<String>) -> Result<Self, BusinessError> {
        let path = path.into();
        if valid_landing(&path) {
            Ok(Self { path })
        } else {
            Err(landing_invalid())
        }
    }
}

impl PushLandingPort for StaticPushLandingPort {
    fn inbox_path<'a>(
        &'a self,
        _headers: &'a HeaderMap,
        _host: &'a str,
        _holding_slug: &'a str,
        _actor: &'a PushActor,
    ) -> PushSessionHttpFuture<'a, String> {
        Box::pin(async move { Ok(self.path.clone()) })
    }
}

/// Sealing port (TS `pushConfig` + `seal`). `configured()==false` is the
/// unconfigured state: registration is `PUSH_DISABLED`, device removal is
/// a no-op success.
pub trait PushSealPort: Send + Sync {
    fn configured(&self) -> bool;
    fn seal(&self, subscription: &PushSubscriptionInput) -> Result<String, BusinessError>;
}

/// `web_push_provider` seal wiring (feature `push-provider`): decodes the
/// configured 32-byte data key with `push_data_key` and seals each validated
/// subscription with `seal_subscription`, the exact Node AES-256-GCM
/// envelope `NativePushProvider::prepare` opens.
#[cfg(feature = "push-provider")]
pub struct ProviderPushSealPort {
    data_key: [u8; 32],
}

#[cfg(feature = "push-provider")]
impl ProviderPushSealPort {
    pub fn new(data_key_b64url: &str) -> Result<Self, BusinessError> {
        Ok(Self {
            data_key: crate::adapters::web_push_provider::push_data_key(data_key_b64url)?,
        })
    }
}

#[cfg(feature = "push-provider")]
impl PushSealPort for ProviderPushSealPort {
    fn configured(&self) -> bool {
        true
    }
    fn seal(&self, subscription: &PushSubscriptionInput) -> Result<String, BusinessError> {
        crate::adapters::web_push_provider::seal_subscription(
            &self.data_key,
            &crate::adapters::web_push_provider::PushSubscription {
                endpoint: subscription.endpoint.clone(),
                keys: crate::adapters::web_push_provider::PushSubscriptionKeys {
                    p256dh: subscription.p256dh.clone(),
                    auth: subscription.auth.clone(),
                },
            },
        )
    }
}

/// Application seal/origin port over the composition seal port. The HTTP
/// layer already pinned the exact target origin; the allowed origin here
/// is that same `https://<host>` form, matching the TS Holding-host list.
#[derive(Clone)]
pub struct LocalPushSessionPorts {
    pub seal: Option<Arc<dyn PushSealPort>>,
    pub host: String,
}

impl PushSessionPorts for LocalPushSessionPorts {
    async fn configured(&self) -> bool {
        self.seal.as_ref().is_some_and(|seal| seal.configured())
    }
    async fn allowed_origin(&self, origin: &str) -> bool {
        origin == format!("https://{}", self.host)
    }
    async fn seal(
        &self,
        subscription: &PushSubscriptionInput,
    ) -> Result<String, BusinessError> {
        match &self.seal {
            Some(seal) if seal.configured() => seal.seal(subscription),
            _ => Err(push_disabled()),
        }
    }
}

/// Current-witness port for the preferences save (composition proves the
/// Account/Holding session is still current on the unit connection).
pub trait PushPreferenceAuthorityPort: Send + Sync {
    fn require_current<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        actor: &'a PushActor,
    ) -> PgWorkFuture<'a, (), BusinessError>;
}

/// Fail-closed preferences witness.
pub struct UnavailablePushPreferenceAuthority;

impl PushPreferenceAuthorityPort for UnavailablePushPreferenceAuthority {
    fn require_current<'a>(
        &'a self,
        _connection: &'a mut PgConnection,
        _actor: &'a PushActor,
    ) -> PgWorkFuture<'a, (), BusinessError> {
        Box::pin(async { Err(unavailable().into()) })
    }
}

/// Adapts the resolved actor + witness port to the retained preferences
/// authority the preferences adapter consumes.
struct ActorPreferenceAuthority {
    actor: PushActor,
    witness: Arc<dyn PushPreferenceAuthorityPort>,
}

impl CurrentPushPreferenceAuthority for ActorPreferenceAuthority {
    fn company_id(&self) -> &str {
        &self.actor.company_id
    }
    fn user_id(&self) -> &str {
        &self.actor.user_id
    }
    fn require_current(
        &self,
        connection: &mut PgConnection,
    ) -> impl Future<Output = Result<(), PgTransactionError<BusinessError>>> + Send {
        async move { self.witness.require_current(connection, &self.actor).await }
    }
}

/// Owner-local push-session backend. Compose with [`Self::new`] and real
/// ports, or [`Self::fail_closed`] until the lead wires the Holding pool.
pub struct LocalPushSessionBackend {
    pool: Option<DatabasePool>,
    actors: Arc<dyn PushActorPort>,
    landing: Arc<dyn PushLandingPort>,
    seal: Option<Arc<dyn PushSealPort>>,
    witness: Arc<dyn PushPreferenceAuthorityPort>,
    clock: Arc<dyn Clock + Send + Sync>,
    ids: Arc<dyn PushIdPort>,
}

impl LocalPushSessionBackend {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        pool: DatabasePool,
        actors: Arc<dyn PushActorPort>,
        landing: Arc<dyn PushLandingPort>,
        seal: Option<Arc<dyn PushSealPort>>,
        witness: Arc<dyn PushPreferenceAuthorityPort>,
        clock: Arc<dyn Clock + Send + Sync>,
        ids: Arc<dyn PushIdPort>,
    ) -> Self {
        Self {
            pool: Some(pool),
            actors,
            landing,
            seal,
            witness,
            clock,
            ids,
        }
    }

    /// No pool, no seal, fail-closed ports: register is `PUSH_DISABLED`,
    /// device removal is the TS unconfigured no-op, and every stateful
    /// path fails closed before touching any row.
    pub fn fail_closed() -> Self {
        Self {
            pool: None,
            actors: Arc::new(UnavailablePushActorPort),
            landing: Arc::new(UnavailablePushLandingPort),
            seal: None,
            witness: Arc::new(UnavailablePushPreferenceAuthority),
            clock: Arc::new(SystemPushClock),
            ids: Arc::new(AtomicPushIdPort::default()),
        }
    }

    fn seal_configured(&self) -> bool {
        self.seal.as_ref().is_some_and(|seal| seal.configured())
    }

    fn ports(&self, host: &str) -> LocalPushSessionPorts {
        LocalPushSessionPorts {
            seal: self.seal.clone(),
            host: host.to_owned(),
        }
    }

    fn require_pool(&self) -> Result<DatabasePool, BusinessError> {
        self.pool.clone().ok_or_else(unavailable)
    }

    async fn resolve_actor(
        &self,
        headers: &HeaderMap,
        host: &str,
        holding_slug: &str,
    ) -> Result<PushActor, BusinessError> {
        let actor = self.actors.work_actor(headers, host, holding_slug).await?;
        if actor.company_id.is_empty() || actor.user_id.is_empty() {
            return Err(unauthenticated());
        }
        if let Some(holding_company) = self.actors.holding_company_id(holding_slug).await?
            && holding_company != actor.company_id
        {
            return Err(company_forbidden());
        }
        Ok(actor)
    }
}

impl PushSessionHttpBackend for LocalPushSessionBackend {
    fn register<'a>(
        &'a self,
        request: PushSessionRegisterRequest<'a>,
    ) -> PushSessionHttpFuture<'a, RegisterPushReceipt> {
        Box::pin(async move {
            if !self.seal_configured() {
                return Err(push_disabled());
            }
            let actor = self
                .resolve_actor(request.headers, request.host, request.holding_slug)
                .await?;
            let landing = self
                .landing
                .inbox_path(
                    request.headers,
                    request.host,
                    request.holding_slug,
                    &actor,
                )
                .await?;
            if !valid_landing(&landing) {
                return Err(landing_invalid());
            }
            let pool = self.require_pool()?;
            let origin = unique_header(request.headers, header::ORIGIN)?
                .unwrap_or_default()
                .to_owned();
            let ports = self.ports(request.host);
            let raw = request.subscription.clone();
            let now = self.clock.now().get();
            let id = self.ids.next_id();
            PgUnitOfWork::new(pool)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let raw = raw.clone();
                    let actor = actor.clone();
                    let ports = ports.clone();
                    let origin = origin.clone();
                    let landing = landing.clone();
                    let id = id.clone();
                    Box::pin(async move {
                        let mut unit = PgPushSessionUnit::new(connection);
                        register_push(&mut unit, &ports, &actor, &origin, &landing, &raw, now, &id)
                            .await
                    })
                })
                .await
                .map_err(business)
        })
    }

    fn remove_device<'a>(
        &'a self,
        request: PushSessionRemoveDeviceRequest<'a>,
    ) -> PushSessionHttpFuture<'a, RemovePushReceipt> {
        Box::pin(async move {
            if !self.seal_configured() {
                return Ok(RemovePushReceipt { removed: true });
            }
            let actor = self
                .resolve_actor(request.headers, request.host, request.holding_slug)
                .await?;
            let pool = self.require_pool()?;
            let ports = self.ports(request.host);
            let endpoint = request.endpoint.map(str::to_owned);
            let now = self.clock.now().get();
            PgUnitOfWork::new(pool)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor.clone();
                    let ports = ports.clone();
                    let endpoint = endpoint.clone();
                    Box::pin(async move {
                        let mut unit = PgPushSessionUnit::new(connection);
                        remove_push_device(
                            &mut unit,
                            &ports,
                            &actor,
                            endpoint.as_deref(),
                            now,
                        )
                        .await
                    })
                })
                .await
                .map_err(business)
        })
    }

    fn remove_current_session<'a>(
        &'a self,
        request: PushSessionCurrentRequest<'a>,
    ) -> PushSessionHttpFuture<'a, RemovePushReceipt> {
        Box::pin(async move {
            // Origin then auth precedence is owned by the application
            // cleanup; keep the same order before any pool use so an
            // unwired pool cannot mask 403/401 (or the missing-table
            // no-op decision the unit makes).
            if request.origin != Some(request.expected_origin) {
                return Err(origin_forbidden());
            }
            let session = self
                .actors
                .current_session(
                    request.headers,
                    request.host,
                    request.holding_slug,
                )
                .await?;
            if session
                .as_ref()
                .is_none_or(|(user, sid)| user.is_empty() || sid.is_empty())
            {
                return Err(unauthenticated());
            }
            let pool = self.require_pool()?;
            let origin = request.origin.map(str::to_owned);
            let expected = request.expected_origin.to_owned();
            let now = self.clock.now().get();
            PgUnitOfWork::new(pool)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let origin = origin.clone();
                    let expected = expected.clone();
                    let session = session.clone();
                    Box::pin(async move {
                        let mut unit = PgPushSessionUnit::new(connection);
                        remove_current_push_session(
                            &mut unit,
                            origin.as_deref(),
                            &expected,
                            session
                                .as_ref()
                                .map(|(user, sid)| (user.as_str(), sid.as_str())),
                            now,
                        )
                        .await
                    })
                })
                .await
                .map_err(business)
        })
    }

    fn preferences<'a>(
        &'a self,
        request: PushSessionPreferencesRequest<'a>,
    ) -> PushSessionHttpFuture<'a, SavePushPreferencesReceipt> {
        Box::pin(async move {
            let actor = self
                .resolve_actor(request.headers, request.host, request.holding_slug)
                .await?;
            let input = parse_push_preferences(request.preferences)?;
            let pool = self.require_pool()?;
            let authority = ActorPreferenceAuthority {
                actor,
                witness: self.witness.clone(),
            };
            let now = self.clock.now().get();
            PgUnitOfWork::new(pool)
                .run::<_, BusinessError, _>(
                    TransactionOptions::default(),
                    move |connection| {
                        let authority = ActorPreferenceAuthority {
                            actor: authority.actor.clone(),
                            witness: authority.witness.clone(),
                        };
                        let input = input.clone();
                        Box::pin(async move {
                            lock_push_preference_sources(connection).await?;
                            let retained =
                                save_push_preferences(connection, &authority, &input, now).await?;
                            retained.require_current(connection, &authority).await?;
                            Ok(SavePushPreferencesReceipt { saved: true })
                        })
                    },
                )
                .await
                .map_err(business)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::push_session::{
        EndpointOwner, PushSessionUnit, StoredSubscription, remove_current_push_session,
    };
    use serde_json::{Value, json};
    use std::cell::RefCell;

    struct FakeActors {
        actor: PushActor,
        holding_company: Option<String>,
        session: Option<(String, String)>,
    }

    impl PushActorPort for FakeActors {
        fn work_actor<'a>(
            &'a self,
            _headers: &'a HeaderMap,
            _host: &'a str,
            _holding_slug: &'a str,
        ) -> PushSessionHttpFuture<'a, PushActor> {
            Box::pin(async move { Ok(self.actor.clone()) })
        }
        fn current_session<'a>(
            &'a self,
            _headers: &'a HeaderMap,
            _host: &'a str,
            _holding_slug: &'a str,
        ) -> PushSessionHttpFuture<'a, Option<(String, String)>> {
            Box::pin(async move { Ok(self.session.clone()) })
        }
        fn holding_company_id<'a>(
            &'a self,
            _holding_slug: &'a str,
        ) -> PushSessionHttpFuture<'a, Option<String>> {
            Box::pin(async move { Ok(self.holding_company.clone()) })
        }
    }

    struct FakeSeal {
        configured: bool,
    }

    impl PushSealPort for FakeSeal {
        fn configured(&self) -> bool {
            self.configured
        }
        fn seal(&self, subscription: &PushSubscriptionInput) -> Result<String, BusinessError> {
            Ok(format!("sealed:{}", subscription.endpoint))
        }
    }

    struct FixedClock(i64);

    impl Clock for FixedClock {
        fn now(&self) -> TimestampMillis {
            TimestampMillis::new(self.0)
        }
    }

    struct FixedIds;
    impl PushIdPort for FixedIds {
        fn next_id(&self) -> String {
            "sub-1".into()
        }
    }

    fn actor(company: &str) -> PushActor {
        PushActor {
            company_id: company.into(),
            user_id: "user-1".into(),
            session_id: Some("session-1".into()),
        }
    }

    fn fake_backend(
        actors: Arc<dyn PushActorPort>,
        seal: Option<Arc<dyn PushSealPort>>,
    ) -> LocalPushSessionBackend {
        LocalPushSessionBackend {
            pool: None,
            actors,
            landing: Arc::new(
                StaticPushLandingPort::new("/holdings/acme/inbox?tab=updates").unwrap(),
            ),
            seal,
            witness: Arc::new(UnavailablePushPreferenceAuthority),
            clock: Arc::new(FixedClock(10)),
            ids: Arc::new(FixedIds),
        }
    }

    fn ok_actors() -> Arc<FakeActors> {
        Arc::new(FakeActors {
            actor: actor("company-1"),
            holding_company: Some("company-1".into()),
            session: Some(("user-1".into(), "session-1".into())),
        })
    }

    fn valid_subscription() -> Value {
        json!({
            "endpoint": "https://fcm.googleapis.com/fcm/send/test-token",
            "keys": {
                "p256dh": format!("{}AQE", "AQEB".repeat(21)),
                "auth": format!("{}Ag", "AgIC".repeat(5))
            }
        })
    }

    #[tokio::test]
    async fn disabled_seal_fails_register_and_noops_remove_device() {
        let backend = LocalPushSessionBackend::fail_closed();
        let headers = HeaderMap::default();
        let subscription = valid_subscription();
        let error = backend
            .register(PushSessionRegisterRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                subscription: &subscription,
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "PUSH_DISABLED");
        assert_eq!(error.kind, FailureKind::Unavailable);

        let receipt = backend
            .remove_device(PushSessionRemoveDeviceRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                endpoint: None,
            })
            .await
            .unwrap();
        assert!(receipt.removed);
    }

    #[tokio::test]
    async fn fail_closed_actor_default_blocks_register_before_pool() {
        let backend = fake_backend(
            Arc::new(UnavailablePushActorPort),
            Some(Arc::new(FakeSeal { configured: true })),
        );
        let headers = HeaderMap::default();
        let subscription = valid_subscription();
        let error = backend
            .register(PushSessionRegisterRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                subscription: &subscription,
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "NATIVE_PUSH_SESSION_UNAVAILABLE");
    }

    #[tokio::test]
    async fn cross_company_actor_is_rejected_before_pool() {
        let actors: Arc<dyn PushActorPort> = Arc::new(FakeActors {
            actor: actor("company-2"),
            holding_company: Some("company-1".into()),
            session: None,
        });
        let backend = fake_backend(actors, Some(Arc::new(FakeSeal { configured: true })));
        let headers = HeaderMap::default();
        let subscription = valid_subscription();
        let error = backend
            .register(PushSessionRegisterRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                subscription: &subscription,
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "PUSH_COMPANY_FORBIDDEN");
        assert_eq!(error.kind, FailureKind::Forbidden);
    }

    #[tokio::test]
    async fn preferences_parse_error_and_unwired_pool_fail_before_db() {
        let backend = fake_backend(
            ok_actors(),
            Some(Arc::new(FakeSeal { configured: true })),
        );
        let headers = HeaderMap::default();
        let invalid = json!({"work": true});
        let error = backend
            .preferences(PushSessionPreferencesRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                preferences: &invalid,
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "INVALID_PUSH_PREFERENCES");

        let valid = json!({
            "work": true, "mention": false, "system": true, "calendar": false,
            "notice": true, "quietStartMinute": null, "quietEndMinute": null
        });
        let error = backend
            .preferences(PushSessionPreferencesRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                preferences: &valid,
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "NATIVE_PUSH_SESSION_UNAVAILABLE");
    }

    #[tokio::test]
    async fn current_session_origin_then_auth_precede_pool() {
        let backend = fake_backend(ok_actors(), Some(Arc::new(FakeSeal { configured: true })));
        let headers = HeaderMap::default();
        let error = backend
            .remove_current_session(PushSessionCurrentRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                origin: Some("https://evil.test"),
                expected_origin: "https://acme.example.test",
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "ORIGIN_FORBIDDEN");

        let no_session: Arc<dyn PushActorPort> = Arc::new(FakeActors {
            actor: actor("company-1"),
            holding_company: None,
            session: None,
        });
        let backend = fake_backend(no_session, Some(Arc::new(FakeSeal { configured: true })));
        let error = backend
            .remove_current_session(PushSessionCurrentRequest {
                host: "acme.example.test",
                holding_slug: "acme",
                headers: &headers,
                origin: Some("https://acme.example.test"),
                expected_origin: "https://acme.example.test",
            })
            .await
            .unwrap_err();
        assert_eq!(error.code, "UNAUTHENTICATED");
    }

    #[derive(Default)]
    struct FakeUnit {
        calls: RefCell<Vec<String>>,
        table: bool,
        stored_sealed: RefCell<Option<String>>,
    }

    impl FakeUnit {
        fn record(&self, call: String) {
            self.calls.borrow_mut().push(call);
        }
    }

    impl PushSessionUnit for FakeUnit {
        type Error = BusinessError;
        async fn endpoint_owner(
            &mut self,
            _company: &str,
            _hash: &str,
        ) -> Result<Option<EndpointOwner>, BusinessError> {
            Ok(None)
        }
        async fn remove_previous_jobs(&mut self, _id: &str) -> Result<(), BusinessError> {
            Ok(())
        }
        async fn remove_previous_subscription(&mut self, _id: &str) -> Result<(), BusinessError> {
            Ok(())
        }
        async fn disable_owner(
            &mut self,
            _now: i64,
            _company: &str,
            _user: &str,
        ) -> Result<(), BusinessError> {
            Ok(())
        }
        async fn enable_preferences(
            &mut self,
            _company: &str,
            _user: &str,
            _now: i64,
        ) -> Result<(), BusinessError> {
            Ok(())
        }
        async fn store_subscription(
            &mut self,
            stored: &StoredSubscription,
        ) -> Result<(), BusinessError> {
            *self.stored_sealed.borrow_mut() = Some(stored.sealed_subscription.clone());
            self.record(format!("store:{}", stored.inbox_path));
            Ok(())
        }
        async fn remove_endpoint(
            &mut self,
            _company: &str,
            _user: &str,
            _session: &str,
            _hash: &str,
        ) -> Result<(), BusinessError> {
            Ok(())
        }
        async fn remove_session_devices(
            &mut self,
            _company: &str,
            _user: &str,
            _session: &str,
        ) -> Result<(), BusinessError> {
            Ok(())
        }
        async fn subscription_table_exists(&mut self) -> Result<bool, BusinessError> {
            self.record("table".into());
            Ok(self.table)
        }
        async fn revoke_session_devices(
            &mut self,
            _user: &str,
            _session: &str,
        ) -> Result<Vec<String>, BusinessError> {
            self.record("revoke".into());
            Ok(vec![])
        }
    }

    #[tokio::test]
    async fn seal_wiring_stores_sealed_subscription_on_unit() {
        let ports = LocalPushSessionPorts {
            seal: Some(Arc::new(FakeSeal { configured: true })),
            host: "acme.example.test".into(),
        };
        assert!(ports.configured().await);
        assert!(ports.allowed_origin("https://acme.example.test").await);
        assert!(!ports.allowed_origin("https://evil.test").await);

        let mut unit = FakeUnit::default();
        let receipt = register_push(
            &mut unit,
            &ports,
            &actor("company-1"),
            "https://acme.example.test",
            "/holdings/acme/inbox?tab=updates",
            &valid_subscription(),
            10,
            "sub-1",
        )
        .await
        .unwrap();
        assert!(receipt.enabled);
        assert_eq!(
            unit.stored_sealed.borrow().as_deref(),
            Some("sealed:https://fcm.googleapis.com/fcm/send/test-token")
        );
        assert_eq!(
            unit.calls.borrow().as_slice(),
            ["store:/holdings/acme/inbox?tab=updates"]
        );
    }

    #[tokio::test]
    async fn missing_subscription_table_is_noop_through_cleanup() {
        // The unit (PgPushSessionUnit.subscription_table_exists) makes the
        // missing-table decision; the backend delegates to this cleanup.
        let mut unit = FakeUnit::default();
        let receipt = remove_current_push_session(
            &mut unit,
            Some("https://acme.example.test"),
            "https://acme.example.test",
            Some(("user-1", "session-1")),
            10,
        )
        .await
        .unwrap();
        assert!(receipt.removed);
        assert_eq!(unit.calls.borrow().as_slice(), ["table"]);
    }

    #[test]
    fn static_landing_requires_local_absolute_path() {
        assert!(StaticPushLandingPort::new("/holdings/acme/inbox?tab=updates").is_ok());
        assert!(StaticPushLandingPort::new("https://evil.test/inbox").is_err());
        assert!(StaticPushLandingPort::new("inbox").is_err());
        assert!(StaticPushLandingPort::new("").is_err());
    }

    #[cfg(feature = "push-provider")]
    #[test]
    fn provider_seal_wiring_uses_data_key_helpers() {
        let data_key = format!("{}CQk", "CQkJ".repeat(10));
        let seal = ProviderPushSealPort::new(&data_key).unwrap();
        assert!(seal.configured());
        let sealed = seal
            .seal(&PushSubscriptionInput {
                endpoint: "https://fcm.googleapis.com/fcm/send/test-token".into(),
                p256dh: format!("{}AQE", "AQEB".repeat(21)),
                auth: format!("{}Ag", "AgIC".repeat(5)),
            })
            .unwrap();
        assert!(!sealed.contains("fcm.googleapis.com"));
        assert!(ProviderPushSealPort::new("short").is_err());
    }
}
