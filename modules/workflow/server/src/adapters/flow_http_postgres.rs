//! PostgreSQL adapter for the owner-local flow HTTP ingress.
//!
//! Runs each resolve/assign on one caller-owned connection through the
//! composition-bound [`FlowHttpPort`]: the per-kind purchase guard, flow
//! read and command commit (replay, serializable verdict, receipt,
//! audit, outbox) stay with their owners behind that port, exactly as
//! the retained TS route composes `requireFlowAccess` + `resolveFlow` /
//! `assignFlowPrimary`. The actor is resolved from the request headers
//! by the composition-supplied closure; this adapter mints no session,
//! actor, Company or permission. Assign runs in a transaction so a
//! refused port verdict commits nothing.
use crate::adapters::flow_http::{
    FlowHttpBackend, FlowHttpCommand, FlowHttpFuture, FlowHttpRequest, FlowHttpResponse,
};
use crate::domain::flow_http::AssignFlowInput;
use crate::domain::flow_resolution::FlowResolutionActor;
use crate::domain::routing_attention::FlowKind;
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;
use sqlx::{Acquire, PgConnection, PgPool};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct FlowHttpContext {
    pub actor: FlowResolutionActor,
    pub cookie: Option<String>,
}

pub trait FlowHttpPort: Send + Sync {
    fn resolve<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        context: &'a FlowHttpContext,
        kind: FlowKind,
        id: &'a str,
    ) -> PgWorkFuture<'a, Value, BusinessError>;
    fn assign<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        context: &'a FlowHttpContext,
        kind: FlowKind,
        id: &'a str,
        input: &'a AssignFlowInput,
        key: &'a str,
    ) -> PgWorkFuture<'a, Value, BusinessError>;
}

pub type FlowHttpActorOf =
    Arc<dyn Fn(&HeaderMap) -> Result<FlowHttpContext, BusinessError> + Send + Sync>;

pub struct PgFlowHttpBackend<P> {
    pool: PgPool,
    port: P,
    actor_of: FlowHttpActorOf,
}

impl<P: FlowHttpPort> PgFlowHttpBackend<P> {
    pub fn new(pool: PgPool, port: P, actor_of: FlowHttpActorOf) -> Self {
        Self {
            pool,
            port,
            actor_of,
        }
    }
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "NATIVE_WORKFLOW_UNAVAILABLE",
        "The native workflow owner is unavailable.",
    )
}

impl<P: FlowHttpPort> FlowHttpBackend for PgFlowHttpBackend<P> {
    fn execute<'a>(&'a self, request: FlowHttpRequest<'a>) -> FlowHttpFuture<'a, FlowHttpResponse> {
        Box::pin(async move {
            let context = (self.actor_of)(request.headers)?;
            let mut connection = self.pool.acquire().await.map_err(|_| unavailable())?;
            let data = match &request.command {
                FlowHttpCommand::Resolve { kind, id } => self
                    .port
                    .resolve(&mut connection, &context, *kind, id)
                    .await
                    .map_err(business)?,
                FlowHttpCommand::Assign {
                    kind,
                    id,
                    input,
                    key,
                } => {
                    let mut tx = connection.begin().await.map_err(|_| unavailable())?;
                    let data = self
                        .port
                        .assign(&mut tx, &context, *kind, id, input, key)
                        .await
                        .map_err(business)?;
                    tx.commit().await.map_err(|_| unavailable())?;
                    data
                }
            };
            Ok(FlowHttpResponse { data })
        })
    }
}
