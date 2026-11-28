//! Native POS workspace/day read use case.
//!
//! Repository SQL stays on the caller's retained serializable Holding
//! transaction. The application checks the current POS read policy, the exact
//! bounded query and the composition-supplied package decision before any owner
//! read, then validates and narrows the source into the exact owner payload.
use crate::domain::read::{
    PosReadActor, PosWorkspace, PosWorkspaceEntitlements, PosWorkspaceQuery, PosWorkspaceSource,
    assemble,
};
use erpx_platform_shared_server::public::{BusinessError, CompanyId, TimestampMillis};
use std::future::Future;

pub type PosReadFuture<'a, T, E> =
    std::pin::Pin<Box<dyn Future<Output = Result<T, E>> + Send + 'a>>;

pub trait PosWorkspaceRepository: Send {
    type Error: From<BusinessError> + Send;

    fn business_date<'a>(
        &'a mut self,
        company: &'a CompanyId,
        now: TimestampMillis,
    ) -> PosReadFuture<'a, String, Self::Error>;

    fn workspace<'a>(
        &'a mut self,
        actor: &'a PosReadActor,
        query: &'a PosWorkspaceQuery,
        business_date: &'a str,
    ) -> PosReadFuture<'a, PosWorkspaceSource, Self::Error>;
}

pub async fn pos_workspace<R: PosWorkspaceRepository>(
    actor: &PosReadActor,
    query: &PosWorkspaceQuery,
    entitlements: &PosWorkspaceEntitlements,
    repository: &mut R,
    now: TimestampMillis,
) -> Result<PosWorkspace, R::Error> {
    actor.require_read(now)?;
    query.validate()?;
    entitlements.require_capability(query.tab)?;
    let business_date = repository.business_date(actor.company_id(), now).await?;
    let source = repository.workspace(actor, query, &business_date).await?;
    assemble(actor, query, entitlements, &business_date, source).map_err(Into::into)
}

/// Assemble the complete standalone front response from a validated native
/// workspace and owner snapshots gathered by composition on the same unit.
pub fn pos_front_workspace(
    core: PosWorkspace,
    owned: crate::domain::read::PosFrontOwnedSource,
    sources: crate::domain::read::PosFrontExternalSources,
) -> Result<crate::domain::read::PosFrontWorkspace, BusinessError> {
    crate::domain::read::assemble_front(core, owned, sources)
}
