//! Compose a signed Holding request, the Executive queue, and Workflow receipt.

use crate::business_http::BusinessScopeSlugs;
use erpx_agent_server::public::guided_intake_ports::{
    AiProviderEnv, AiProviderKind, AiProviderSnapshot, executive_generation_budget_available,
    lock_ai_request_budget, resolve_ai_provider,
};
use erpx_identity_access_server::public::{
    AccountPolicy, RequestAudience,
    account_inbound_http::{
        CapturedHoldingMutation, parse_inbound_account_request, unique_request_header,
    },
    command_metadata::project_command_iam,
    effective_authority::{
        AuthorizedWorkContext, HoldingWorkAuthorizer, HoldingWorkSourcePreparation,
        PgQueuedWorkAuthorizer, PgQueuedWorkSourcePort, QueuedWorkBinding,
        WorkAuthorizationRequest,
    },
    selected_command_authority::require_selected_actor_current,
    work_context::WorkScopeKind,
};
use erpx_people_payroll_server::public::workforce_reference::inspect_workforce_reference;
use erpx_platform_runtime_server::public::{
    executive_connections::active_executive_engagement,
    executive_generation::{
        CurrentExecutiveGenerationSource, ExecutiveGenerationInput, ExecutiveGenerationLease,
        ExecutiveGenerationReport, PgExecutiveGeneration, QueuedExecutiveGeneration,
        load_current_executive_generation_source,
    },
    http_support::{
        HeaderMap, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode, header,
        post, to_bytes,
    },
    postgres::{PgTransactionError, PgWorkFuture},
};
use erpx_platform_shared_server::public::{
    BusinessError, Clock, CompanyId, FailureKind, HoldingId, IdentifierSource, RecordId,
};
use erpx_workflow_server::public::commands::{
    CommandActor, CommandDisposition, CommandField, CommandJson, PgCommandAuthority,
    PgCommandLedger, PgOwnerCommandEffects, WorkAuthority, WorkflowOutput, WorkflowRequest,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::{collections::BTreeMap, sync::Arc};
use time::{Date, OffsetDateTime};

type Error = PgTransactionError<BusinessError>;

const OPERATION: &str = "executive.generation.queue";
const MAX_BODY: usize = 256_000;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "EXECUTIVE_UNAVAILABLE",
        "The Executive generation queue is unavailable.",
    )
}

fn missing() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "NOT_FOUND",
        "This report is unavailable.",
    )
}

fn author_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "EXECUTIVE_AUTHOR_REQUIRED",
        "Executive authoring requires an active Level 1 or Level 2 engagement and a reviewed Executive access grant. Holding owners are also eligible.",
    )
}

fn conflict() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "IDEMPOTENCY_CONFLICT",
        "This request key belongs to another generation.",
    )
}

fn business(error: Error) -> BusinessError {
    match error {
        Error::Business(error) => error,
        Error::Persistence(_) => unavailable(),
    }
}

#[derive(Clone, Copy)]
struct ExecutiveSources;

impl HoldingWorkSourcePreparation for ExecutiveSources {
    fn prepare<'c>(&'c self, _: &'c mut PgConnection) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async { Ok(()) })
    }
}

fn scope_key(binding: &QueuedWorkBinding) -> String {
    json!([
        binding.company_id,
        binding.assignment_id,
        binding.branch_id,
        binding.department_id,
        binding.role_revision,
        binding.identity_version,
    ])
    .to_string()
}

#[derive(Clone)]
struct ExecutiveQueuedSource {
    holding: HoldingId,
    lease: ExecutiveGenerationLease,
}

fn queued_source_changed() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "EXECUTIVE_GENERATION_SOURCE_CHANGED",
        "The original Executive generation source changed.",
    )
}

impl PgQueuedWorkSourcePort for ExecutiveQueuedSource {
    type Source = CurrentExecutiveGenerationSource;

    fn load_source<'c>(
        &'c self,
        connection: &'c mut PgConnection,
        now: i64,
    ) -> PgWorkFuture<'c, Self::Source, BusinessError> {
        Box::pin(load_current_executive_generation_source(
            connection,
            self.lease.clone(),
            now,
        ))
    }

    fn binding(&self, source: &Self::Source) -> Result<QueuedWorkBinding, BusinessError> {
        let job = source.job();
        let binding = QueuedWorkBinding::parse(&job.actor_json)?;
        if binding.holding_id != self.holding
            || binding.company_id != self.lease.company_id
            || binding.company_id.as_str() != job.company_id
            || binding.user_id.as_str() != job.user_id
            || binding.assignment_id.as_str() != job.assignment_id
            || scope_key(&binding) != job.scope_key
        {
            return Err(queued_source_changed());
        }
        Ok(binding)
    }

    fn require_current<'c>(
        &'c self,
        connection: &'c mut PgConnection,
        source: &'c Self::Source,
        now: i64,
    ) -> PgWorkFuture<'c, (), BusinessError> {
        Box::pin(source.require_current(connection, now))
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ExecutiveGenerationSnapshot {
    pub question: String,
    pub selected_widget: Option<String>,
    pub definition: Value,
    pub filters: Value,
    pub version: i64,
}

pub struct ExecutiveGenerationDispatch {
    pub job_id: RecordId,
    pub report_id: RecordId,
    pub snapshot: ExecutiveGenerationSnapshot,
    pub provider: AiProviderSnapshot,
}

impl ExecutiveGenerationDispatch {
    fn from_job(job_id: RecordId, job: &QueuedExecutiveGeneration) -> Result<Self, BusinessError> {
        let snapshot: ExecutiveGenerationSnapshot =
            serde_json::from_str(&job.input_json).map_err(|_| queued_source_changed())?;
        let provider: AiProviderSnapshot =
            serde_json::from_str(&job.provider_json).map_err(|_| queued_source_changed())?;
        if snapshot.question != job.question
            || provider.company_id != job.company_id
            || provider.kind != AiProviderKind::Text
        {
            return Err(queued_source_changed());
        }
        Ok(Self {
            job_id,
            report_id: RecordId::new(job.report_id.clone())?,
            snapshot,
            provider,
        })
    }

    async fn require_current_report(
        &self,
        connection: &mut PgConnection,
        current: &AuthorizedWorkContext,
        clock: &impl Clock,
    ) -> Result<(), Error> {
        let report = editable_report(connection, current, clock, self.report_id.as_str()).await?;
        if report.version != self.snapshot.version
            || report.definition != self.snapshot.definition
            || report.filters != self.snapshot.filters
        {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "REPORT_CHANGED",
                "The report changed. Retry with its current design.",
            )
            .into());
        }
        Ok(())
    }
}

/// Read and revalidate owned generation context in its current Holding unit.
/// The callback may read native owner facts. Provider I/O takes place after
/// the unit returns, and completion requires a fresh lease/authority check.
pub async fn with_current_executive_generation<C, F, T>(
    authorizer: &PgQueuedWorkAuthorizer,
    holding: HoldingId,
    lease: ExecutiveGenerationLease,
    clock: Arc<C>,
    read: F,
) -> Result<T, Error>
where
    C: Clock + Send + Sync + 'static,
    F: for<'c> Fn(
            &'c mut PgConnection,
            &'c AuthorizedWorkContext,
            &'c ExecutiveGenerationDispatch,
        ) -> PgWorkFuture<'c, T, BusinessError>
        + Clone
        + Send
        + Sync
        + 'static,
    T: Send + 'static,
{
    let job_id = lease.job_id.clone();
    authorizer
        .execute(
            ExecutiveQueuedSource { holding, lease },
            WorkAuthorizationRequest {
                permission: "executive.report.edit".into(),
                module: None,
                destination: "executive/generate".into(),
                api: true,
            },
            move |connection, current, source| {
                let read = read.clone();
                let job_id = job_id.clone();
                let clock = clock.clone();
                Box::pin(async move {
                    let dispatch = ExecutiveGenerationDispatch::from_job(job_id, source.job())?;
                    dispatch
                        .require_current_report(connection, current, clock.as_ref())
                        .await?;
                    let result = read(connection, current, &dispatch).await?;
                    dispatch
                        .require_current_report(connection, current, clock.as_ref())
                        .await?;
                    Ok(result)
                })
            },
        )
        .await
}

fn actor(current: &AuthorizedWorkContext) -> Result<CommandActor, BusinessError> {
    let selected = current.selection();
    let workspace = selected.workspace();
    let assignment = selected.assignment();
    let field = |id: Option<&RecordId>| match id {
        Some(id) => CommandField::Value(id.as_str().to_owned()),
        None => CommandField::Null,
    };
    Ok(CommandActor {
        user_id: current.user_id().clone(),
        assignment_id: assignment.id.clone(),
        role: assignment.role.clone(),
        company_id: workspace.company_id.clone(),
        branch_id: field(workspace.branch_id.as_ref()),
        department_id: field(workspace.department_id.as_ref()),
        authority: CommandField::Value(WorkAuthority {
            session_id: current.session_id().as_str().into(),
            revision: selected.revision(),
            assignment_version: assignment.version,
        }),
        iam: CommandField::Value(CommandJson::from_serializable(&project_command_iam(
            current,
        )?)?),
        assignment_scope_kind: match assignment.scope_kind {
            WorkScopeKind::Holding => "holding",
            WorkScopeKind::Branch => "branch",
            WorkScopeKind::Department => "department",
        }
        .into(),
        assignment_scope_node_id: assignment
            .scope_node_id
            .as_ref()
            .map(|id| id.as_str().into()),
    })
}

async fn editable_report(
    connection: &mut PgConnection,
    current: &AuthorizedWorkContext,
    clock: &impl Clock,
    report_id: &str,
) -> Result<ExecutiveGenerationReport, Error> {
    for permission in [
        "executive.access",
        "executive.report.create",
        "executive.report.edit",
    ] {
        if !current.has_permission(permission) {
            return Err(author_required().into());
        }
    }
    let company = &current.selection().workspace().company_id;
    let user = current.user_id();
    let now = clock.now();
    let holding_owner = current.selection().assignment().role == "holding_owner"
        && current.has_permission("company.owner");
    let active_engagement = if holding_owner {
        inspect_workforce_reference(connection, company, user, now)
            .await?
            .is_eligible()
    } else {
        active_executive_engagement(connection, company.as_str(), user.as_str()).await?
    };
    if !holding_owner && !active_engagement {
        return Err(author_required().into());
    }
    PgExecutiveGeneration::new(connection)
        .report(
            company.as_str(),
            user.as_str(),
            report_id,
            now.get(),
            active_engagement,
        )
        .await
}

async fn require_ai_budget(
    connection: &mut PgConnection,
    company: &str,
    now: i64,
) -> Result<(), Error> {
    let date = OffsetDateTime::from_unix_timestamp(now.div_euclid(1000))
        .map_err(|_| unavailable())?
        .date();
    let month = format!("{:04}-{:02}", date.year(), u8::from(date.month()));
    let start = Date::from_calendar_date(date.year(), date.month(), 1)
        .map_err(|_| unavailable())?
        .midnight()
        .assume_utc()
        .unix_timestamp()
        * 1000;
    let available =
        executive_generation_budget_available(connection, company, start, &month).await?;
    if !available {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "AI_QUOTA_EXHAUSTED",
            "The Company's AI request quota has been reached.",
        )
        .into());
    }
    Ok(())
}

struct QueueAuthority<'a, C> {
    current: &'a AuthorizedWorkContext,
    clock: &'a C,
}

impl<C: Clock + Sync> PgCommandAuthority for QueueAuthority<'_, C> {
    async fn lock_sources(
        &mut self,
        _: &mut PgConnection,
        _: &WorkflowRequest,
    ) -> Result<(), Error> {
        Ok(())
    }

    async fn authorize(
        &mut self,
        connection: &mut PgConnection,
        _: &WorkflowRequest,
    ) -> Result<CommandActor, Error> {
        require_selected_actor_current(connection, self.current, self.clock.now().get()).await?;
        Ok(actor(self.current)?)
    }

    async fn verify_command(
        &mut self,
        connection: &mut PgConnection,
        _: &CommandActor,
        request: &WorkflowRequest,
        _: CommandDisposition,
    ) -> Result<(), Error> {
        editable_report(connection, self.current, self.clock, &request.record_id).await?;
        Ok(())
    }
}

struct QueueEffects<'a, C> {
    current: &'a AuthorizedWorkContext,
    clock: &'a C,
    holding_slug: &'a str,
    provider: &'a AiProviderEnv,
    key: &'a str,
    input: &'a ExecutiveGenerationInput,
    prepared: Option<(QueuedExecutiveGeneration, i64)>,
}

impl<C: Clock + Sync> PgOwnerCommandEffects for QueueEffects<'_, C> {
    async fn lock_sources(
        &mut self,
        connection: &mut PgConnection,
        _: &WorkflowRequest,
    ) -> Result<(), Error> {
        let company = &self.current.selection().workspace().company_id;
        lock_ai_request_budget(connection, company.as_str()).await
    }

    async fn prepare(
        &mut self,
        connection: &mut PgConnection,
        actor: &CommandActor,
        request: &WorkflowRequest,
    ) -> Result<WorkflowOutput, Error> {
        let company = actor.company_id.as_str();
        let report =
            editable_report(connection, self.current, self.clock, &request.record_id).await?;
        let input_json = report.generation_snapshot(self.input)?;
        let now = self.clock.now().get();
        PgExecutiveGeneration::new(connection)
            .require_available(company, now)
            .await?;
        require_ai_budget(connection, company, now).await?;
        let provider = resolve_ai_provider(
            connection,
            company,
            self.provider,
            AiProviderKind::Text,
            Some(self.holding_slug),
        )
        .await?;
        let native_authority = QueuedWorkBinding::from_current(self.current);
        self.prepared = Some((
            QueuedExecutiveGeneration {
                report_id: request.record_id.clone(),
                company_id: company.to_owned(),
                user_id: actor.user_id.as_str().into(),
                assignment_id: actor.assignment_id.as_str().into(),
                scope_key: scope_key(&native_authority),
                question: self.input.question.clone(),
                input_json,
                actor_json: native_authority.to_json()?,
                provider_json: serde_json::to_string(&provider).map_err(|_| unavailable())?,
            },
            now,
        ));
        Ok(WorkflowOutput {
            version: report.version,
            result: CommandJson::from_serializable(&json!({"id": self.key}))?,
            event_scope: None,
        })
    }

    async fn apply(
        &mut self,
        connection: &mut PgConnection,
        _: &CommandActor,
        _: &WorkflowRequest,
    ) -> Result<(), Error> {
        let (job, now) = self.prepared.as_ref().ok_or_else(unavailable)?;
        PgExecutiveGeneration::new(connection)
            .enqueue(self.key, job, *now)
            .await
    }

    async fn retain(
        &mut self,
        connection: &mut PgConnection,
        _: &CommandActor,
        _: &WorkflowRequest,
    ) -> Result<(), Error> {
        let (job, _) = self.prepared.as_ref().ok_or_else(unavailable)?;
        if PgExecutiveGeneration::new(connection)
            .job(self.key)
            .await?
            .as_ref()
            != Some(job)
        {
            return Err(conflict().into());
        }
        Ok(())
    }
}

struct Ids;

impl IdentifierSource for Ids {
    fn next(&mut self) -> RecordId {
        RecordId::new(uuid::Uuid::new_v4().to_string()).expect("UUID record id")
    }
}

pub struct ExecutiveGenerationTarget<C> {
    pub host: String,
    pub holding_slug: String,
    pub holding: HoldingId,
    pub company: CompanyId,
    pub policy: Arc<AccountPolicy>,
    pub scopes: Arc<dyn BusinessScopeSlugs>,
    pub authorizer: Arc<HoldingWorkAuthorizer>,
    pub clock: Arc<C>,
    pub provider: Arc<AiProviderEnv>,
}

async fn enqueue<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveGenerationTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    key: String,
    input: ExecutiveGenerationInput,
) -> Result<Value, BusinessError> {
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    if !matches!(inbound.audience(), RequestAudience::Holding { .. }) {
        return Err(missing());
    }
    if unique_request_header(headers, "origin")? != Some(inbound.expected_origin()) {
        return Err(BusinessError::new(
            FailureKind::Forbidden,
            "ORIGIN_FORBIDDEN",
            "Use the application origin.",
        ));
    }
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let holding_slug = target.holding_slug.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    let provider = target.provider.clone();
    let request = WorkflowRequest {
        key: format!("{key}:queue"),
        operation: OPERATION.into(),
        record_id: report_id,
        input: CommandJson::from_serializable(&input)?,
    };
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.edit".into(),
                module: None,
                destination: "executive/generate".into(),
                api: true,
            },
            ExecutiveSources,
            move |connection, current| {
                let holding = holding.clone();
                let holding_slug = holding_slug.clone();
                let company = company.clone();
                let key = key.clone();
                let clock = clock.clone();
                let provider = provider.clone();
                let request = request.clone();
                let input = input.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing().into());
                    }
                    // Older jobs already own their queue key. Preserve exact
                    // replay in the current scope without treating their saved
                    // WorkContext projection as a native authority witness.
                    if let Some(prior) = PgExecutiveGeneration::new(connection).job(&key).await? {
                        if QueuedWorkBinding::parse(&prior.actor_json).is_err() {
                            editable_report(
                                connection,
                                current,
                                clock.as_ref(),
                                &request.record_id,
                            )
                            .await?;
                            let selected = current.selection();
                            let prior_input: Value =
                                serde_json::from_str(&prior.input_json).map_err(|_| conflict())?;
                            if prior.report_id != request.record_id
                                || prior.company_id != company.as_str()
                                || prior.user_id != current.user_id().as_str()
                                || prior.assignment_id != selected.assignment().id.as_str()
                                || prior.scope_key
                                    != scope_key(&QueuedWorkBinding::from_current(current))
                                || prior.question != input.question
                                || prior_input.get("selectedWidget").unwrap_or(&Value::Null)
                                    != &json!(input.selected_widget)
                            {
                                return Err(conflict().into());
                            }
                            return Ok(json!({"id": key}));
                        }
                    }
                    let mut authority = QueueAuthority {
                        current,
                        clock: clock.as_ref(),
                    };
                    let mut effects = QueueEffects {
                        current,
                        clock: clock.as_ref(),
                        holding_slug: &holding_slug,
                        provider: provider.as_ref(),
                        key: &key,
                        input: &input,
                        prepared: None,
                    };
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut Ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str()).map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

type Targets<C> = Arc<BTreeMap<(String, String), ExecutiveGenerationTarget<C>>>;

pub fn executive_generation_router<C: Clock + Send + Sync + 'static>(
    targets: Vec<ExecutiveGenerationTarget<C>>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || configured
                .insert((target.host.clone(), target.holding_slug.clone()), target)
                .is_some()
        {
            return Err(unavailable());
        }
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/generate",
            post(handle::<C>),
        )
        .with_state(Arc::new(configured)))
}

async fn handle<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    let result = async {
        let headers = request.headers().clone();
        let host = unique_request_header(&headers, "host")?.ok_or_else(missing)?;
        let target = targets
            .get(&(host.to_owned(), holding_slug))
            .ok_or_else(missing)?;
        RecordId::new(report_id.clone()).map_err(|_| missing())?;
        let invalid = || {
            BusinessError::invalid(
                "EXECUTIVE_GENERATION_INVALID",
                "Provide one Executive generation request.",
            )
        };
        if request.uri().query().is_some()
            || unique_request_header(&headers, "content-type")?.is_none_or(|value| {
                !value
                    .split(';')
                    .next()
                    .is_some_and(|media| media.trim().eq_ignore_ascii_case("application/json"))
            })
        {
            return Err(invalid());
        }
        let key = unique_request_header(&headers, "idempotency-key")?
            .filter(|key| {
                (8..=100).contains(&key.len())
                    && key
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            })
            .ok_or_else(|| {
                BusinessError::invalid("COMMAND_KEY_REQUIRED", "Use a valid Idempotency-Key.")
            })?;
        let body = to_bytes(request.into_body(), MAX_BODY).await.map_err(|_| {
            BusinessError::invalid("BODY_TOO_LARGE", "This report request is too large.")
        })?;
        let input = ExecutiveGenerationInput::parse(&body)?;
        enqueue(target, &headers, report_id, key.to_owned(), input).await
    }
    .await;
    let mut response = match result {
        Ok(result) => Json(json!({"data": result})).into_response(),
        Err(error) => {
            let status = match error.kind {
                FailureKind::InvalidInput if error.code == "BODY_TOO_LARGE" => {
                    StatusCode::PAYLOAD_TOO_LARGE
                }
                FailureKind::InvalidInput => StatusCode::UNPROCESSABLE_ENTITY,
                FailureKind::Unauthenticated => StatusCode::UNAUTHORIZED,
                FailureKind::Forbidden => StatusCode::FORBIDDEN,
                FailureKind::NotFound => StatusCode::NOT_FOUND,
                FailureKind::Conflict => StatusCode::CONFLICT,
                FailureKind::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            };
            (
                status,
                Json(json!({"error": {"code": error.code, "message": error.message}})),
            )
                .into_response()
        }
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        "private, no-store".parse().expect("fixed cache policy"),
    );
    response
}
