//! Native Talent lifecycle composition.
//!
//! Account session, current IAM authority and the serializable Holding unit are
//! resolved here; candidate/application/proposal/offer rules stay in the Talent
//! owner. Offers without a Finance money-snapshot producer fail closed.
use crate::business_http::BusinessScopeSlugs;
use erpx_commercial_server::public::{
    capability_decision::PgCapabilityDecisionReader,
    purchase_command_boundary::{
        PurchaseCommandBoundary, PurchaseCommandScope, lock_company_purchase_advisory_sources,
    },
    purchases::{
        CapabilityPurpose, PackageEnforcementMode, current_package_catalogue,
    },
};
use erpx_identity_access_server::public::{
    AccountPolicy, DeviceProof, RequestAudience,
    account_inbound_http::{CapturedHoldingMutation, parse_inbound_account_request},
    selected_command_authority::require_selected_actor_current,
    effective_authority::{
        AuthorizedWorkContext, HoldingWorkAuthorizer, HoldingWorkSourcePreparation,
        WorkAuthorizationRequest, WorkPermissionRequirement,
    },
    work_context::{HoldingWorkspaceRequest, WorkScopeKind},
};
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{PersistenceError, PgTransactionError, PgWorkFuture};
use erpx_platform_shared_server::public::{
    BusinessError, Clock, CommandKey, CompanyId, FailureKind, HoldingId,
};
use erpx_talent_server::public::candidate::{
    CandidateRequest, PgTalentCandidates, PrivacyAction, PrivacyRequest, TalentActor,
    candidate_not_found, candidate_privacy_workspace, change_candidate_privacy_with_legacy_session,
    create_candidate,
    require_privacy_permission, require_privacy_scope,
};
use erpx_talent_server::public::offer::{
    OfferChange, OfferRequest, PgTalentOffers, change_offer, create_offer, hire_handoff_queue,
    hire_handoff_source,
};
use erpx_talent_server::public::talent_application::{
    ApplicationChange, ApplicationRequest, PgTalentApplications, ProposalChange, ProposalRequest,
    change_application, change_proposal, create_application, create_proposal,
};
use erpx_talent_server::public::talent_http::{
    TalentLifecycleHttpBackend, TalentLifecycleHttpCommand, TalentLifecycleHttpFuture,
    TalentLifecycleHttpRequest, TalentLifecycleHttpResponse,
};
use serde_json::Value;
use sqlx::PgConnection;
use std::{io::Write, sync::Arc};

type Error = PgTransactionError<BusinessError>;

fn scope() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "TALENT_SCOPE_REQUIRED",
        "Choose the current authorized Company workspace.",
    )
}

fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "TALENT_UNAVAILABLE",
        "The Talent service is unavailable.",
    )
}

fn business(error: Error) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn parse<T: serde::de::DeserializeOwned>(body: &Value) -> Result<T, BusinessError> {
    serde_json::from_value(body.clone())
        .map_err(|_| BusinessError::invalid("TALENT_INPUT_INVALID", "Review the Talent input."))
}

#[derive(Clone, Copy)]
struct TalentSources;

impl HoldingWorkSourcePreparation for TalentSources {
    fn prepare<'c>(&'c self, _: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async { Ok(()) })
    }
}

#[derive(Clone, Copy)]
struct CandidatePrivacySources(bool);

impl HoldingWorkSourcePreparation for CandidatePrivacySources {
    fn prepare<'c>(&'c self, connection: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async move {
            if !self.0 {
                return Ok(());
            }
            sqlx::query("LOCK TABLE company_package_grants IN ROW EXCLUSIVE MODE NOWAIT")
                .execute(&mut *connection)
                .await
                .map_err(PersistenceError::pre_snapshot_lock_conflict)?;
            sqlx::query(
                "LOCK TABLE talent_requisitions,talent_candidates,talent_applications,talent_proposals,\
                 talent_offers,talent_hire_handoffs,talent_hire_consumption_receipts \
                 IN SHARE ROW EXCLUSIVE MODE NOWAIT",
            )
            .execute(connection)
            .await
            .map_err(PersistenceError::pre_snapshot_lock_conflict)?;
            Ok(())
        })
    }
}

fn privacy_package_mode() -> Result<PackageEnforcementMode, BusinessError> {
    let mode = match std::env::var("ERPX_TALENT_PACKAGE_ENFORCEMENT").as_deref() {
        Ok("disabled") | Err(std::env::VarError::NotPresent) => PackageEnforcementMode::Disabled,
        Ok("shadow") => PackageEnforcementMode::Shadow,
        Ok("enforced") => PackageEnforcementMode::Enforced,
        _ => return Err(BusinessError::new(
            FailureKind::Unavailable, "PACKAGE_ENFORCEMENT_CONFIGURATION",
            "Package enforcement is unavailable.",
        )),
    };
    if mode != PackageEnforcementMode::Disabled
        && !matches!(std::env::var("ERPX_ENVIRONMENT").as_deref(), Ok("development" | "local"))
    {
        return Err(BusinessError::new(
            FailureKind::Unavailable, "PACKAGE_ENFORCEMENT_ENVIRONMENT",
            "Package enforcement is unavailable in this environment.",
        ));
    }
    Ok(mode)
}

fn log_purchase_observation(event: &impl serde::Serialize) {
    let mut output = std::io::stdout().lock();
    if serde_json::to_writer(&mut output, event).is_ok() {
        let _ = output.write_all(b"\n");
    }
}

async fn privacy_source_image(
    connection: &mut PgConnection,
    company: &CompanyId,
    candidate_id: &str,
) -> Result<Option<String>, Error> {
    Ok(sqlx::query_scalar(
        "SELECT to_jsonb(c)::text FROM talent_candidates c WHERE c.id=$1 AND c.company_id=$2",
    )
    .bind(candidate_id)
    .bind(company.as_str())
    .fetch_optional(connection)
    .await?)
}

#[derive(Clone)]
pub struct TalentConfiguration {
    holding: HoldingId,
    company: CompanyId,
}

impl TalentConfiguration {
    pub fn new(holding: HoldingId, company: CompanyId) -> Self {
        Self { holding, company }
    }

    pub fn company(&self) -> &CompanyId {
        &self.company
    }
}

fn talent_actor(current: &AuthorizedWorkContext) -> Result<TalentActor, BusinessError> {
    let selected = current.selection();
    let workspace = selected.workspace();
    let assignment = selected.assignment();
    Ok(TalentActor {
        user_id: current.user_id().clone(),
        holding_id: current.holding_id().clone(),
        company_id: workspace.company_id.clone(),
        branch_id: workspace.branch_id.clone(),
        department_id: workspace.department_id.clone(),
        assignment_id: assignment.id.clone(),
        role: Some(assignment.role.clone()),
        authority_revision: Some(selected.revision()),
        assignment_version: Some(assignment.version),
        permissions: current.command_iam_metadata().permissions.clone(),
        expires_at: current.expires_at(),
    })
}

async fn today(connection: &mut PgConnection) -> Result<String, Error> {
    Ok(sqlx::query_scalar::<_, String>(
        "SELECT to_char(current_timestamp AT TIME ZONE 'UTC','YYYY-MM-DD')",
    )
    .fetch_one(&mut *connection)
    .await?)
}

pub struct TalentService<C> {
    authorizer: Arc<HoldingWorkAuthorizer>,
    configuration: TalentConfiguration,
    clock: Arc<C>,
}

impl<C: Clock + Send + Sync + 'static> TalentService<C> {
    pub fn new(
        authorizer: Arc<HoldingWorkAuthorizer>,
        configuration: TalentConfiguration,
        clock: Arc<C>,
    ) -> Self {
        Self {
            authorizer,
            configuration,
            clock,
        }
    }

    pub fn company(&self) -> &CompanyId {
        self.configuration.company()
    }

    async fn candidate_privacy_command(
        &self,
        host: &str,
        proof: DeviceProof,
        mut selection: HoldingWorkspaceRequest,
        candidate_id: String,
        body: Value,
        idempotency_key: String,
    ) -> Result<TalentLifecycleHttpResponse, Error> {
        let holding = self.configuration.holding.clone();
        let clock = self.clock.clone();
        selection.mutation = true;
        if selection.expected.is_none() {
            return Err(scope().into());
        }
        self.authorizer
            .execute_with_sources_deferred(
                host, proof, move || Ok(selection),
                WorkAuthorizationRequest {
                    permission: WorkPermissionRequirement::SelectedAssignment,
                    module: None,
                    destination: "talent".into(),
                    api: true,
                },
                CandidatePrivacySources(privacy_package_mode().is_ok_and(|mode| mode != PackageEnforcementMode::Disabled)),
                move |connection, current| {
                    let holding = holding.clone();
                    let clock = clock.clone();
                    let candidate_id = candidate_id.clone();
                    let body = body.clone();
                    let idempotency_key = idempotency_key.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding {
                            return Err(scope().into());
                        }
                        let actor = talent_actor(current)?;
                        let now = clock.now();
                        let input: PrivacyRequest = parse(&body)?;
                        let key = CommandKey::new(idempotency_key)?;
                        let mode = privacy_package_mode()?;
                        if mode == PackageEnforcementMode::Disabled {
                            let mut repository = PgTalentCandidates::new(connection);
                            let data = change_candidate_privacy_with_legacy_session(
                                &mut repository, &actor, &key, &candidate_id, &input, now.get(),
                                current.session_id(),
                            ).await?;
                            return Ok(TalentLifecycleHttpResponse { data, context: context(current) });
                        }

                        require_privacy_scope(&actor, now.get())?;
                        require_privacy_permission(&actor, input.action)?;
                        require_selected_actor_current(connection, current, now.get()).await?;
                        lock_company_purchase_advisory_sources(connection, &actor.company_id).await?;
                        let replay: bool = sqlx::query_scalar(
                            "SELECT EXISTS(SELECT 1 FROM command_receipts WHERE command_id=$1 AND operation=$2 \
                             AND actor_id=$3 AND authority_json::jsonb->>'companyId'=$4)",
                        )
                        .bind(key.as_str())
                        .bind(input.action.operation())
                        .bind(actor.user_id.as_str())
                        .bind(actor.company_id.as_str())
                        .fetch_one(&mut *connection)
                        .await?;
                        if privacy_source_image(connection, &actor.company_id, &candidate_id).await?.is_none() {
                            return Err(candidate_not_found().into());
                        }
                        let purpose = if replay || input.action != PrivacyAction::Withdraw {
                            CapabilityPurpose::History
                        } else {
                            CapabilityPurpose::SettleExisting
                        };
                        let catalogue = current_package_catalogue()?;
                        let admission = PgCapabilityDecisionReader::new(actor.company_id.clone(), connection, &catalogue)
                            .require("recruit.candidates", purpose, mode, now)
                            .await?;
                        if mode == PackageEnforcementMode::Shadow
                            && let (Some(decision), Some(revision)) = (admission.decision, admission.revision)
                        {
                            log_purchase_observation(&serde_json::json!({
                                "event": "commercial.purchase.shadow", "phase": "read",
                                "companyId": actor.company_id.as_str(), "capability": "recruit.candidates",
                                "purpose": purpose, "code": decision.code.as_code(), "purchaseRevision": revision,
                            }));
                        }
                        let mut purchase = PurchaseCommandBoundary::new(
                            mode, format!("talent-privacy:{}", key.as_str()),
                            PurchaseCommandScope {
                                company_id: actor.company_id.clone(),
                                capability: "recruit.candidates".to_owned(),
                                purpose,
                            },
                        )?.ok_or_else(unavailable)?;
                        purchase.begin(connection, &holding, &catalogue).await?;
                        let mut repository = PgTalentCandidates::new(connection);
                        let data = change_candidate_privacy_with_legacy_session(
                            &mut repository, &actor, &key, &candidate_id, &input, now.get(),
                            current.session_id(),
                        ).await?;
                        let image = privacy_source_image(connection, &actor.company_id, &candidate_id).await?;
                        sqlx::raw_sql(
                            "SET CONSTRAINTS finance_book_projection IMMEDIATE; \
                             SET CONSTRAINTS finance_book_projection DEFERRED; SET CONSTRAINTS ALL IMMEDIATE",
                        )
                        .execute(&mut *connection)
                        .await?;
                        let after = clock.now();
                        require_selected_actor_current(connection, current, after.get()).await?;
                        if image.is_none() || privacy_source_image(connection, &actor.company_id, &candidate_id).await? != image {
                            return Err(BusinessError::new(
                                FailureKind::Conflict, "TALENT_SOURCE_CHANGED",
                                "The Recruitment source changed before commit. Refresh before retrying.",
                            ).into());
                        }
                        let completed = purchase.complete(connection, &holding, &catalogue).await?;
                        if let Some(observation) = completed.observation {
                            log_purchase_observation(&observation);
                        }
                        Ok(TalentLifecycleHttpResponse { data, context: context(current) })
                    })
                },
            )
            .await
    }

    pub async fn command(
        &self,
        host: &str,
        proof: DeviceProof,
        selection: HoldingWorkspaceRequest,
        command: TalentLifecycleHttpCommand,
    ) -> Result<TalentLifecycleHttpResponse, Error> {
        if let TalentLifecycleHttpCommand::CandidatePrivacyChange {
            candidate_id, body, idempotency_key,
        } = command {
            return self.candidate_privacy_command(
                host, proof, selection, candidate_id, body, idempotency_key,
            ).await;
        }
        let holding = self.configuration.holding.clone();
        let company = self.configuration.company.clone();
        let clock = self.clock.clone();
        let expected = company.clone();
        let mutation = !matches!(
            command,
            TalentLifecycleHttpCommand::CandidatePrivacy { .. }
                | TalentLifecycleHttpCommand::HireHandoff { .. }
                | TalentLifecycleHttpCommand::HireHandoffQueue
        );
        self.authorizer
            .execute_with_sources_deferred(
                host,
                proof,
                move || {
                    let mut request = selection;
                    if request.company_id != expected {
                        return Err(scope());
                    }
                    request.mutation = mutation;
                    Ok(request)
                },
                WorkAuthorizationRequest {
                    permission: if mutation {
                        "records.write".into()
                    } else {
                        "records.read".into()
                    },
                    module: Some("talent".into()),
                    destination: "talent".into(),
                    api: true,
                },
                TalentSources,
                move |connection, current| {
                    let holding = holding.clone();
                    let company = company.clone();
                    let clock = clock.clone();
                    let command = command.clone();
                    Box::pin(async move {
                        if current.holding_id() != &holding
                            || current.selection().workspace().company_id != company
                        {
                            return Err(scope().into());
                        }
                        let actor = talent_actor(current)?;
                        let now = clock.now().get();
                        let data = match command {
                            TalentLifecycleHttpCommand::CandidateCreate {
                                body,
                                idempotency_key,
                            } => {
                                let input: CandidateRequest = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentCandidates::new(connection);
                                create_candidate(&mut repository, &actor, &key, &input, &date, now)
                                    .await?
                            }
                            TalentLifecycleHttpCommand::CandidatePrivacy { candidate_id } => {
                                let mut repository = PgTalentCandidates::new(connection);
                                candidate_privacy_workspace(
                                    &mut repository,
                                    &actor,
                                    &candidate_id,
                                    now,
                                )
                                .await?
                            }
                            TalentLifecycleHttpCommand::CandidatePrivacyChange { .. } => unreachable!(),
                            TalentLifecycleHttpCommand::ApplicationCreate {
                                body,
                                idempotency_key,
                            } => {
                                let input: ApplicationRequest = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentApplications::new(connection);
                                create_application(
                                    &mut repository,
                                    &actor,
                                    &key,
                                    &input,
                                    &date,
                                    now,
                                )
                                .await?
                            }
                            TalentLifecycleHttpCommand::ApplicationChange {
                                application_id,
                                body,
                                idempotency_key,
                            } => {
                                let input: ApplicationChange = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentApplications::new(connection);
                                change_application(
                                    &mut repository,
                                    &actor,
                                    &key,
                                    &application_id,
                                    &input,
                                    &date,
                                    now,
                                )
                                .await?
                            }
                            TalentLifecycleHttpCommand::ProposalCreate {
                                body,
                                idempotency_key,
                            } => {
                                let input: ProposalRequest = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentApplications::new(connection);
                                create_proposal(&mut repository, &actor, &key, &input, &date, now)
                                    .await?
                            }
                            TalentLifecycleHttpCommand::ProposalChange {
                                proposal_id,
                                body,
                                idempotency_key,
                            } => {
                                let input: ProposalChange = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentApplications::new(connection);
                                change_proposal(
                                    &mut repository,
                                    &actor,
                                    &key,
                                    &proposal_id,
                                    &input,
                                    &date,
                                    now,
                                )
                                .await?
                            }
                            TalentLifecycleHttpCommand::OfferCreate {
                                body,
                                idempotency_key,
                            } => {
                                let input: OfferRequest = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentOffers::new(connection);
                                create_offer(&mut repository, &actor, &key, &input, &date, now)
                                    .await?
                            }
                            TalentLifecycleHttpCommand::OfferChange {
                                offer_id,
                                body,
                                idempotency_key,
                            } => {
                                let input: OfferChange = parse(&body)?;
                                let key =
                                    erpx_platform_shared_server::public::CommandKey::new(idempotency_key)?;
                                let date = today(connection).await?;
                                let mut repository = PgTalentOffers::new(connection);
                                change_offer(
                                    &mut repository,
                                    &actor,
                                    &key,
                                    &offer_id,
                                    &input,
                                    &date,
                                    now,
                                )
                                .await?
                            }
                            TalentLifecycleHttpCommand::HireHandoff { handoff_id } => {
                                let mut repository = PgTalentOffers::new(connection);
                                hire_handoff_source(&mut repository, &actor, &handoff_id, now)
                                    .await?
                            }
                            TalentLifecycleHttpCommand::HireHandoffQueue => {
                                let mut repository = PgTalentOffers::new(connection);
                                hire_handoff_queue(&mut repository, &actor, now).await?
                            }
                        };
                        Ok(TalentLifecycleHttpResponse {
                            data,
                            context: context(current),
                        })
                    })
                },
            )
            .await
    }
}

fn context(current: &AuthorizedWorkContext) -> Value {
    let selected = current.selection();
    let workspace = selected.workspace();
    serde_json::json!({
        "userId": current.user_id().as_str(),
        "holdingId": current.holding_id().as_str(),
        "companyId": workspace.company_id.as_str(),
        "branchId": workspace.branch_id.as_ref().map(|v| v.as_str()),
        "departmentId": workspace.department_id.as_ref().map(|v| v.as_str()),
        "assignmentId": selected.assignment().id.as_str(),
        "role": selected.assignment().role,
        "revision": selected.revision(),
        "assignmentVersion": selected.assignment().version,
        "scopeKind": match selected.assignment().scope_kind {
            WorkScopeKind::Holding => "holding",
            WorkScopeKind::Branch => "branch",
            WorkScopeKind::Department => "department",
        },
    })
}

pub struct TalentBackend<C> {
    policy: Arc<AccountPolicy>,
    scopes: Arc<dyn BusinessScopeSlugs>,
    service: Arc<TalentService<C>>,
}

impl<C: Clock + Send + Sync + 'static> TalentBackend<C> {
    pub fn new(
        policy: Arc<AccountPolicy>,
        scopes: Arc<dyn BusinessScopeSlugs>,
        service: Arc<TalentService<C>>,
    ) -> Self {
        Self {
            policy,
            scopes,
            service,
        }
    }

    fn context(
        &self,
        headers: &HeaderMap,
    ) -> Result<(DeviceProof, HoldingWorkspaceRequest), BusinessError> {
        let inbound = parse_inbound_account_request(&self.policy, headers)?;
        let (branch, department) = self.scopes.slugs(headers)?;
        Ok((
            inbound.into_proof(),
            HoldingWorkspaceRequest {
                company_id: self.service.company().clone(),
                branch_slug: branch,
                department_slug: department,
                expected: None,
                mutation: false,
            },
        ))
    }
}

impl<C: Clock + Send + Sync + 'static> TalentLifecycleHttpBackend for TalentBackend<C> {
    fn execute<'a>(
        &'a self,
        request: TalentLifecycleHttpRequest<'a>,
    ) -> TalentLifecycleHttpFuture<'a, TalentLifecycleHttpResponse> {
        Box::pin(async move {
            let (proof, selection) = if matches!(&request.command, TalentLifecycleHttpCommand::CandidatePrivacyChange { .. }) {
                let inbound = parse_inbound_account_request(&self.policy, request.headers)?;
                if !matches!(inbound.audience(), RequestAudience::Holding { .. }) {
                    return Err(not_found());
                }
                let (branch, department) = self.scopes.slugs(request.headers)?;
                let selected = CapturedHoldingMutation::capture(request.headers, branch, department).resolve()?;
                (inbound.into_proof(), selected)
            } else {
                self.context(request.headers)?
            };
            self.service
                .command(request.host, proof, selection, request.command)
                .await
                .map_err(business)
        })
    }
}
