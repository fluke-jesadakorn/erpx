//! Composition backend for the native Projects exact-path reads
//! (list / detail / milestones). Session company/user arrive on the
//! request from the crate router's context headers; the owner SQL runs
//! through `PgProjectRead` on the Holding pool.
use erpx_platform_runtime_server::public::postgres::DatabasePool;
use erpx_platform_shared_server::public::{BusinessError, Clock};
use erpx_projects_server::public::project_read::{
    PgProjectRead, ProjectReadScope, ProjectRow, not_found, read_project_milestones,
    read_visible_project, read_visible_projects,
};
use erpx_projects_server::public::project_read_http::{
    ProjectReadHttpBackend, ProjectReadHttpFuture, ProjectReadHttpRequest,
};
use erpx_projects_server::public::project_wbs::MilestoneRow;
use std::sync::Arc;

pub struct ProjectReadBackend {
    pool: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
}

impl ProjectReadBackend {
    pub fn new(pool: DatabasePool, clock: Arc<dyn Clock + Send + Sync>) -> Self {
        Self { pool, clock }
    }

    fn scope(request: &ProjectReadHttpRequest<'_>) -> Result<ProjectReadScope, BusinessError> {
        ProjectReadScope::new(
            request.company,
            request.user,
            request.project_id.unwrap_or_default(),
        )
    }
}

impl ProjectReadHttpBackend for ProjectReadBackend {
    fn list_projects<'a>(
        &'a self,
        request: ProjectReadHttpRequest<'a>,
    ) -> ProjectReadHttpFuture<'a, Vec<ProjectRow>> {
        Box::pin(async move {
            let repository = PgProjectRead::new(self.pool.clone());
            read_visible_projects(request.company, request.user, &repository).await
        })
    }

    fn read_project<'a>(
        &'a self,
        request: ProjectReadHttpRequest<'a>,
    ) -> ProjectReadHttpFuture<'a, ProjectRow> {
        Box::pin(async move {
            let scope = Self::scope(&request)?;
            let repository = PgProjectRead::new(self.pool.clone());
            read_visible_project(&scope, &repository)
                .await?
                .ok_or_else(not_found)
        })
    }

    fn list_milestones<'a>(
        &'a self,
        request: ProjectReadHttpRequest<'a>,
    ) -> ProjectReadHttpFuture<'a, Vec<MilestoneRow>> {
        Box::pin(async move {
            let scope = Self::scope(&request)?;
            let repository = PgProjectRead::new(self.pool.clone());
            read_project_milestones(&scope, &repository, self.clock.now()).await
        })
    }
}
