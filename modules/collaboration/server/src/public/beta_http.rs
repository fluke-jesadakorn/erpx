//! Native beta read ingress (`home`/`task`/`task-source`). Composition
//! mounts [`beta_router`] with [`PgBetaBackend`] targets; `ai-drafts`
//! stays in TypeScript (provider-adjacent).
pub const CONTRACT_VERSION: &str = "collaboration.beta.http.v1";

pub use crate::adapters::beta_http::{
    BetaActor, BetaBackend, BetaFuture, BetaHomeRequest, BetaHttpState, BetaHttpTarget,
    BetaTaskRequest, BetaTaskSourceRequest, beta_router,
};
pub use crate::adapters::beta_pg::{BetaTaskCreator, BetaTaskCreatorFuture, PgBetaBackend};
pub use crate::domain::beta_reads::{
    BetaHomeFilter, BetaHomeQuery, assemble_snapshot, existing_task_response, normalize_comment_ids,
    parse_home_query, parse_task_source_query,
};
