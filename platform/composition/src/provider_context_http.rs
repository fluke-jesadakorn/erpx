//! Composition transaction boundary for the native Platform provider-context
//! read/select owner. This file owns no SQL and no business rule: it opens one
//! serializable Control unit per call and delegates to the identity owner.

use erpx_identity_access_server::public::provider_context::{
    ProviderContextActor, ProviderContextFuture, ProviderContextPort, ProviderContextSelection,
    ProviderContextTarget, read_provider_context, select_provider_context,
};
use erpx_platform_runtime_server::public::http_support::Router;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind};
use std::sync::Arc;

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => BusinessError::new(
            FailureKind::Unavailable,
            "PROVIDER_CONTEXT_PERSISTENCE",
            "The Platform role selection could not be completed.",
        ),
    }
}

pub struct ProviderContextBackend {
    control: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
}

impl ProviderContextBackend {
    pub fn new(control: DatabasePool, clock: Arc<dyn Clock + Send + Sync>) -> Self {
        Self { control, clock }
    }
}

impl ProviderContextPort for ProviderContextBackend {
    fn read<'a>(&'a self, actor: ProviderContextActor) -> ProviderContextFuture<'a> {
        let control = self.control.clone();
        let clock = self.clock.clone();
        Box::pin(async move {
            let now = clock.now().get();
            PgUnitOfWork::new(control)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor.clone();
                    Box::pin(async move {
                        read_provider_context(&mut *connection, &actor, now)
                            .await
                            .map_err(PgTransactionError::Business)
                    })
                })
                .await
                .map_err(business)
        })
    }

    fn select<'a>(
        &'a self,
        actor: ProviderContextActor,
        input: ProviderContextSelection,
        key: String,
    ) -> ProviderContextFuture<'a> {
        let control = self.control.clone();
        let clock = self.clock.clone();
        Box::pin(async move {
            let now = clock.now().get();
            PgUnitOfWork::new(control)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor.clone();
                    let input = input.clone();
                    let key = key.clone();
                    Box::pin(async move {
                        select_provider_context(&mut *connection, &actor, &input, &key, now)
                            .await
                            .map_err(PgTransactionError::Business)
                    })
                })
                .await
                .map_err(business)
        })
    }
}

pub fn provider_context_router(
    control: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
    targets: Vec<(String, String)>,
) -> Result<Router, BusinessError> {
    let backend: Arc<dyn ProviderContextPort> = Arc::new(ProviderContextBackend::new(control, clock));
    erpx_identity_access_server::public::provider_context::provider_context_router(
        targets
            .into_iter()
            .map(|(host, holding_slug)| ProviderContextTarget {
                host,
                holding_slug,
                port: backend.clone(),
            })
            .collect(),
    )
}
