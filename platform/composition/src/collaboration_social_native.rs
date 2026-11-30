//! Composition binding for the native Social HTTP public aliases.
//!
//! The owner router in `social_http.rs` only checks transport facts. This
//! module supplies what it cannot: the Account session and current Company
//! role (AccountPolicy + HoldingWorkAuthorizer), the selected scope and editor
//! authority (BusinessScopeSlugs + the authorizer's current work context), and
//! one serializable Holding unit per request. That unit is opened by
//! `SocialService` inside the authorizer's transaction and drives
//! `PgSocialUnit` with the collaboration owner's native social statements.
//! No SQL, session minting or permission table lives here.
//!
//! `router_for_holdings` builds one exact `(Host, holding_slug, origin)` target
//! for every registered Holding; the owner router rejects any other target.

use crate::{
    collaboration::{SocialBackend, SocialConfiguration, SocialService},
    finance_journal_detail_http::FinanceJournalReadScopeHeaders,
};
use axum::Router;
use erpx_collaboration_server::public::{
    social::RevisionRow,
    social_http::{
        SocialCommentsData, SocialHttpBackend, SocialHttpCommandRequest, SocialHttpCommentsRequest,
        SocialHttpFuture, SocialHttpPageRequest, SocialHttpReadReply, SocialHttpReadRequest,
        SocialHttpRevisionsRequest, SocialHttpSourceEntryRequest, SocialHttpTarget,
        SocialPageData, SocialSourceEntryData, social_router,
    },
};
use erpx_identity_access_server::public::{
    AccountPolicy, SystemAccountClock,
    effective_authority::HoldingWorkAuthorizer,
    work_context::HoldingWorkContextInspector,
};
use erpx_platform_shared_server::public::{BusinessError, CompanyId, HoldingId};
use std::sync::Arc;

/// One registered Holding's already-resolved authority pieces. The caller
/// mints them from the control plane and that Holding's pool; this module
/// never accepts a pool, a session header or a Company id from the browser.
pub struct SocialNativeTarget {
    pub host: String,
    pub holding_slug: String,
    pub holding_id: HoldingId,
    pub company_id: CompanyId,
    pub authorizer: Arc<HoldingWorkAuthorizer>,
    pub policy: Arc<AccountPolicy>,
    pub entry_inspector: Option<Arc<HoldingWorkContextInspector>>,
}

/// Composition-owned adapter. It binds the session/Company/editor authority
/// and the owner's serializable Holding unit behind the router's backend port.
pub struct SocialNativeBackend {
    inner: SocialBackend<SystemAccountClock>,
}

impl SocialNativeBackend {
    /// Bind one Holding: current Account authority, its selected Company and
    /// the owner's native social service (which opens `PgSocialUnit` inside
    /// the authorizer's serializable transaction).
    pub fn new(
        holding_id: HoldingId,
        company_id: CompanyId,
        authorizer: Arc<HoldingWorkAuthorizer>,
        policy: Arc<AccountPolicy>,
        entry_inspector: Option<Arc<HoldingWorkContextInspector>>,
    ) -> Self {
        let mut inner = SocialBackend::new(
            policy,
            Arc::new(FinanceJournalReadScopeHeaders),
            Arc::new(SocialService::new(
                authorizer,
                SocialConfiguration::new(holding_id, company_id),
                Arc::new(SystemAccountClock),
            )),
        );
        if let Some(inspector) = entry_inspector {
            inner = inner.with_entry_inspector(inspector);
        }
        Self { inner }
    }
}

impl SocialHttpBackend for SocialNativeBackend {
    fn read<'a>(
        &'a self,
        request: SocialHttpReadRequest<'a>,
    ) -> SocialHttpFuture<'a, SocialHttpReadReply> {
        self.inner.read(request)
    }

    fn command<'a>(
        &'a self,
        request: SocialHttpCommandRequest<'a>,
    ) -> SocialHttpFuture<'a, erpx_collaboration_server::public::social::Receipt> {
        self.inner.command(request)
    }

    fn comments_page<'a>(
        &'a self,
        request: SocialHttpCommentsRequest<'a>,
    ) -> SocialHttpFuture<'a, SocialCommentsData> {
        self.inner.comments_page(request)
    }

    fn revisions<'a>(
        &'a self,
        request: SocialHttpRevisionsRequest<'a>,
    ) -> SocialHttpFuture<'a, Vec<RevisionRow>> {
        self.inner.revisions(request)
    }

    fn source_entry<'a>(
        &'a self,
        request: SocialHttpSourceEntryRequest<'a>,
    ) -> SocialHttpFuture<'a, SocialSourceEntryData> {
        self.inner.source_entry(request)
    }

    fn page<'a>(
        &'a self,
        request: SocialHttpPageRequest<'a>,
    ) -> SocialHttpFuture<'a, SocialPageData> {
        self.inner.page(request)
    }
}

/// Mount the native Social router for every registered Holding. Each target
/// carries the exact registered host/slug and a distinct Holding backend, so
/// one Holding can never read or write another Holding's data.
pub fn router_for_holdings(targets: Vec<SocialNativeTarget>) -> Result<Router, BusinessError> {
    let targets = targets
        .into_iter()
        .map(|target| SocialHttpTarget {
            host: target.host.clone(),
            holding_slug: target.holding_slug.clone(),
            origin: format!("https://{}", target.host),
            backend: Arc::new(SocialNativeBackend::new(
                target.holding_id,
                target.company_id,
                target.authorizer,
                target.policy,
                target.entry_inspector,
            )),
        })
        .collect();
    social_router(targets)
}
