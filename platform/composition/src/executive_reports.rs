//! Native HTTP writes for executive reports
//! (`POST /api/v1/holdings/{slug}/executive…`), mirroring the retained
//! TypeScript route dispatch in
//! `products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/executive/[[...path]]/route.ts`.
//! Account proof, Holding audience and origin pinning follow
//! `executive_generation`; each write resolves the sealed actor, runs the
//! TypeScript pre-replay gates on the authorizer connection, then commits
//! through `PgCommandLedger` with the effects in
//! [`crate::executive_report_commands`]. The keyless-in-application
//! `preview` action is read-only and runs the shared candidate validation
//! plus per-widget metric reads on the same connection.

use crate::business_http::BusinessScopeSlugs;
use crate::executive_report_commands::{
    CREATE_OPERATION, CreateFingerprint, CreateReportEffects, REVOKE_OPERATION, ReportCommandAuthority,
    RestoreCommandInput, RestoreReportEffects, RevokeFingerprint, RevokeShareEffects,
    SAVE_OPERATION, SHARE_OPERATION, ShareCommandInput, ShareFingerprint, SharePreviewInput,
    ShareReportEffects, TRANSFER_OPERATION, TransferFingerprint, TransferReportEffects,
    SaveCommandInput, SaveFingerprint, SaveReportEffects, active_share_recipient,
    build_preview_context, current_authority_target, load_restore_input,
    metric_supports_comparison, metric_unavailable_value, parse_create_input, parse_restore_input,
    parse_revoke_input, parse_save_input, parse_share_input, parse_share_preview_input,
    parse_transfer_input, query_metric_read, report_access_on_conn, require_author_current,
    validate_share_candidate,
};
use erpx_collaboration_server::public::executive_report_http::{metric_key, missing, previous_period};
use erpx_identity_access_server::public::{
    AccountPolicy, RequestAudience,
    account_inbound_http::{
        CapturedHoldingMutation, parse_inbound_account_request, unique_request_header,
    },
    effective_authority::{
        HoldingWorkAuthorizer, HoldingWorkSourcePreparation, WorkAuthorizationRequest,
    },
    selected_command_authority::require_selected_actor_current,
};
use erpx_platform_runtime_server::public::{
    http_support::{
        HeaderMap, IntoResponse, Json, Path, Request, Response, Router, State, StatusCode, header,
        post, to_bytes,
    },
    postgres::PgTransactionError,
};
use erpx_platform_shared_server::public::{
    BusinessError, Clock, CompanyId, FailureKind, HoldingId, IdentifierSource, RecordId,
};
use erpx_workflow_server::public::commands::{CommandJson, PgCommandLedger, WorkflowRequest};
use serde_json::{Value, json};
use sqlx::PgConnection;
use std::{collections::BTreeMap, sync::Arc};

type Error = PgTransactionError<BusinessError>;
const MAX_BODY: usize = 256_000;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "EXECUTIVE_REPORT_UNAVAILABLE",
        "The executive report could not be read.",
    )
}

fn missing_target() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn action_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "NOT_FOUND",
        "This Executive action does not exist.",
    )
}

fn business(error: Error) -> BusinessError {
    match error {
        Error::Business(error) => error,
        Error::Persistence(_) => unavailable(),
    }
}

#[derive(Clone, Copy)]
struct ReportSources;

impl HoldingWorkSourcePreparation for ReportSources {
    fn prepare<'c>(&'c self, _: &'c mut PgConnection) -> erpx_platform_runtime_server::public::postgres::PgWorkFuture<'c, (), BusinessError> {
        Box::pin(async { Ok(()) })
    }
}

struct Ids;

impl IdentifierSource for Ids {
    fn next(&mut self) -> RecordId {
        RecordId::new(uuid::Uuid::new_v4().to_string()).expect("UUID record id")
    }
}

pub struct ExecutiveReportsTarget<C> {
    pub host: String,
    pub holding_slug: String,
    pub holding: HoldingId,
    pub company: CompanyId,
    pub policy: Arc<AccountPolicy>,
    pub scopes: Arc<dyn BusinessScopeSlugs>,
    pub authorizer: Arc<HoldingWorkAuthorizer>,
    pub clock: Arc<C>,
}

type Targets<C> = Arc<BTreeMap<(String, String, String), ExecutiveReportsTarget<C>>>;

pub fn executive_reports_router<C: Clock + Send + Sync + 'static>(
    targets: Vec<ExecutiveReportsTarget<C>>,
) -> Result<Router, BusinessError> {
    let mut configured = BTreeMap::new();
    for target in targets {
        if target.host.is_empty()
            || target.holding_slug.is_empty()
            || configured
                .insert(
                    (
                        target.host.clone(),
                        target.holding_slug.clone(),
                        target.company.as_str().to_owned(),
                    ),
                    target,
                )
                .is_some()
        {
            return Err(unavailable());
        }
    }
    Ok(Router::new()
        .route(
            "/api/v1/holdings/{holding_slug}/executive",
            post(handle_create::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}",
            post(handle_report_root::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/save",
            post(handle_save::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/share",
            post(handle_share::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/preview",
            post(handle_preview::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/transfer",
            post(handle_transfer::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/revoke",
            post(handle_revoke::<C>),
        )
        .route(
            "/api/v1/holdings/{holding_slug}/executive/{report_id}/restore",
            post(handle_restore::<C>),
        )
        .with_state(Arc::new(configured)))
}

fn resolve_target<'a, C>(
    targets: &'a Targets<C>,
    headers: &HeaderMap,
    holding_slug: &str,
) -> Result<&'a ExecutiveReportsTarget<C>, BusinessError> {
    let host = unique_request_header(headers, "host")?.ok_or_else(missing_target)?;
    let requested = unique_request_header(headers, "x-erpx-context-company")?;
    if let Some(company) = requested {
        targets
            .get(&(host.to_owned(), holding_slug.to_owned(), company.to_owned()))
            .ok_or_else(missing_target)
    } else {
        let mut candidates = targets
            .iter()
            .filter(|((h, s, _), _)| h == &host && s == holding_slug);
        let (_, target) = candidates.next().ok_or_else(missing_target)?;
        if candidates.next().is_some() {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "WORK_COMPANY_REQUIRED",
                "Select the Company before reading this Holding workspace.",
            ));
        }
        Ok(target)
    }
}

fn respond(result: Result<Value, BusinessError>) -> Response {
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

fn command_key(headers: &HeaderMap) -> Result<String, BusinessError> {
    unique_request_header(headers, "idempotency-key")?
        .filter(|key| {
            (8..=100).contains(&key.len())
                && key
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
        })
        .map(str::to_owned)
        .ok_or_else(|| {
            BusinessError::invalid("COMMAND_KEY_REQUIRED", "Use a valid Idempotency-Key.")
        })
}

async fn read_body(request: Request) -> Result<Value, BusinessError> {
    let body = to_bytes(request.into_body(), MAX_BODY).await.map_err(|_| {
        BusinessError::invalid("BODY_TOO_LARGE", "This report request is too large.")
    })?;
    if body.is_empty() {
        return Err(BusinessError::invalid(
            "INVALID_JSON",
            "A request body is required.",
        ));
    }
    serde_json::from_slice(&body).map_err(|_| {
        BusinessError::invalid("INVALID_JSON", "Use valid JSON.")
    })
}

fn inbound_check(
    target: &ExecutiveReportsTarget<impl Clock>,
    headers: &HeaderMap,
) -> Result<(), BusinessError> {
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    if !matches!(inbound.audience(), RequestAudience::Holding { .. }) {
        return Err(missing_target());
    }
    if unique_request_header(headers, "origin")? != Some(inbound.expected_origin()) {
        return Err(BusinessError::new(
            FailureKind::Forbidden,
            "ORIGIN_FORBIDDEN",
            "Use the application origin.",
        ));
    }
    Ok(())
}

async fn execute_create<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    key: String,
    input: crate::executive_report_commands::CreateCommandInput,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    let request = WorkflowRequest {
        record_id: format!("report-{key}"),
        key: key.clone(),
        operation: CREATE_OPERATION.into(),
        input: CommandJson::from_serializable(&CreateFingerprint {
            title: &input.title,
        })?,
    };
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.create".into(),
                module: None,
                destination: "executive/create".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let company = company.clone();
                let clock = clock.clone();
                let key = key.clone();
                let request = request.clone();
                let input = input.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    require_author_current(
                        connection,
                        current,
                        "executive.report.create",
                        clock.now().get(),
                    )
                    .await?;
                    let mut authority = ReportCommandAuthority {
                        current,
                        clock: clock.as_ref(),
                        permission: "executive.report.create",
                    };
                    let mut effects = CreateReportEffects {
                        current,
                        clock: clock.as_ref(),
                        key: &key,
                        input: &input,
                        prepared: None,
                    };
                    let mut ids = Ids;
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str())
                        .map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

async fn execute_save<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    key: String,
    input: SaveCommandInput,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    let request = WorkflowRequest {
        record_id: report_id.clone(),
        key,
        operation: SAVE_OPERATION.into(),
        input: CommandJson::from_serializable(&SaveFingerprint {
            expected_version: input.expected_version,
            definition: &input.definition,
            filters: &input.filters,
        })?,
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
                destination: "executive/save".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let company = company.clone();
                let clock = clock.clone();
                let request = request.clone();
                let input = input.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    let access = report_access_on_conn(
                        connection,
                        current,
                        &request.record_id,
                        clock.now().get(),
                    )
                    .await?;
                    if !access.can_edit {
                        return Err(BusinessError::new(
                            FailureKind::Forbidden,
                            "REPORT_READ_ONLY",
                            "This report is shared as view only.",
                        )
                        .into());
                    }
                    let mut authority = ReportCommandAuthority {
                        current,
                        clock: clock.as_ref(),
                        permission: "executive.report.edit",
                    };
                    let mut effects = SaveReportEffects {
                        current,
                        clock: clock.as_ref(),
                        input: &input,
                        prepared: None,
                    };
                    let mut ids = Ids;
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str())
                        .map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

async fn execute_restore<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    key: String,
    restore: RestoreCommandInput,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.create".into(),
                module: None,
                destination: "executive/restore".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let company = company.clone();
                let clock = clock.clone();
                let restore = restore.clone();
                let report_id = report_id.clone();
                let key = key.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    let now = clock.now().get();
                    let access =
                        report_access_on_conn(connection, current, &report_id, now).await?;
                    if !access.owner {
                        return Err(missing().into());
                    }
                    let loaded = load_restore_input(
                        connection,
                        &report_id,
                        restore.version,
                        restore.expected_version,
                    )
                    .await?;
                    if !access.can_edit {
                        return Err(BusinessError::new(
                            FailureKind::Forbidden,
                            "REPORT_READ_ONLY",
                            "This report is shared as view only.",
                        )
                        .into());
                    }
                    let request = WorkflowRequest {
                        record_id: report_id,
                        key,
                        operation: SAVE_OPERATION.into(),
                        input: CommandJson::from_serializable(&SaveFingerprint {
                            expected_version: loaded.expected_version,
                            definition: &loaded.definition,
                            filters: &loaded.filters,
                        })?,
                    };
                    let mut authority = ReportCommandAuthority {
                        current,
                        clock: clock.as_ref(),
                        permission: "executive.report.create",
                    };
                    let mut effects = RestoreReportEffects {
                        current,
                        clock: clock.as_ref(),
                        restore: &restore,
                        prepared: None,
                    };
                    let mut ids = Ids;
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str())
                        .map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

async fn execute_share<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    key: String,
    input: ShareCommandInput,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let holding_slug = target.holding_slug.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    let request = WorkflowRequest {
        record_id: report_id,
        key,
        operation: SHARE_OPERATION.into(),
        input: CommandJson::from_serializable(&ShareFingerprint {
            recipient_id: &input.recipient_id,
            mode: &input.mode,
            role: &input.role,
            widget_ids: &input.widget_ids,
            expires_at: input.expires_at,
            filters: &input.filters,
        })?,
    };
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.share".into(),
                module: None,
                destination: "executive/share".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let holding_slug = holding_slug.clone();
                let company = company.clone();
                let clock = clock.clone();
                let request = request.clone();
                let input = input.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    validate_share_candidate(
                        connection,
                        current,
                        &request.record_id,
                        &input,
                        true,
                        clock.now().get(),
                    )
                    .await?;
                    let mut authority = ReportCommandAuthority {
                        current,
                        clock: clock.as_ref(),
                        permission: "executive.report.share",
                    };
                    let mut effects = ShareReportEffects {
                        current,
                        clock: clock.as_ref(),
                        holding_slug: &holding_slug,
                        input: &input,
                        prepared: None,
                    };
                    let mut ids = Ids;
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str())
                        .map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

async fn execute_transfer<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    key: String,
    input: crate::executive_report_commands::TransferCommandInput,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    let request = WorkflowRequest {
        record_id: report_id,
        key,
        operation: TRANSFER_OPERATION.into(),
        input: CommandJson::from_serializable(&TransferFingerprint {
            owner_id: &input.owner_id,
            assignment_id: &input.assignment_id,
            expected_version: input.expected_version,
            expected_shares: &input.expected_shares,
        })?,
    };
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.share".into(),
                module: None,
                destination: "executive/transfer".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let company = company.clone();
                let clock = clock.clone();
                let request = request.clone();
                let input = input.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    require_author_current(
                        connection,
                        current,
                        "executive.report.share",
                        clock.now().get(),
                    )
                    .await?;
                    let mut authority = ReportCommandAuthority {
                        current,
                        clock: clock.as_ref(),
                        permission: "executive.report.share",
                    };
                    let mut effects = TransferReportEffects {
                        current,
                        clock: clock.as_ref(),
                        input: &input,
                        prepared: None,
                    };
                    let mut ids = Ids;
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str())
                        .map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

async fn execute_revoke<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    key: String,
    share_id: String,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    let request = WorkflowRequest {
        record_id: report_id,
        key,
        operation: REVOKE_OPERATION.into(),
        input: CommandJson::from_serializable(&RevokeFingerprint {
            share_id: &share_id,
        })?,
    };
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.share".into(),
                module: None,
                destination: "executive/revoke".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let company = company.clone();
                let clock = clock.clone();
                let request = request.clone();
                let share_id = share_id.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    let now = clock.now().get();
                    require_author_current(connection, current, "executive.report.share", now)
                        .await?;
                    let access = report_access_on_conn(
                        connection,
                        current,
                        &request.record_id,
                        now,
                    )
                    .await?;
                    if !access.owner {
                        return Err(missing().into());
                    }
                    let mut authority = ReportCommandAuthority {
                        current,
                        clock: clock.as_ref(),
                        permission: "executive.report.share",
                    };
                    let mut effects = RevokeShareEffects {
                        current,
                        clock: clock.as_ref(),
                        share_id: &share_id,
                        prepared: None,
                    };
                    let mut ids = Ids;
                    let result = PgCommandLedger::new(
                        company,
                        connection,
                        &mut authority,
                        clock.as_ref(),
                        &mut ids,
                    )
                    .execute(&request, &mut effects)
                    .await?;
                    serde_json::from_str(result.result.as_str())
                        .map_err(|_| unavailable().into())
                })
            },
        )
        .await
        .map_err(business)
}

fn unavailable_widget(
    metric: &str,
    error: &Error,
    fallback_reason: &str,
    currency: &str,
    now: i64,
) -> Value {
    let (reason, status): (String, &'static str) = match error {
        Error::Business(found) => (found.message.to_owned(), "unavailable"),
        Error::Persistence(_) => (fallback_reason.to_owned(), "failed"),
    };
    metric_unavailable_value(metric, &reason, status, currency, now)
}

/// Read-only share preview (TS `previewShare`): candidate validation
/// without distribution reads, reader-context metric readings with
/// per-widget unavailable fallbacks, then freshness rechecks.
async fn execute_preview<C: Clock + Send + Sync + 'static>(
    target: &ExecutiveReportsTarget<C>,
    headers: &HeaderMap,
    report_id: String,
    input: SharePreviewInput,
) -> Result<Value, BusinessError> {
    inbound_check(target, headers)?;
    let inbound = parse_inbound_account_request(&target.policy, headers)?;
    let (branch, department) = target.scopes.slugs(headers)?;
    let scope = CapturedHoldingMutation::capture(headers, branch, department);
    let holding = target.holding.clone();
    let company = target.company.clone();
    let clock = target.clock.clone();
    target
        .authorizer
        .execute_with_sources_deferred(
            &target.host,
            inbound.into_proof(),
            move || scope.resolve(),
            WorkAuthorizationRequest {
                permission: "executive.report.share".into(),
                module: None,
                destination: "executive/preview".into(),
                api: true,
            },
            ReportSources,
            move |connection, current| {
                let holding = holding.clone();
                let company = company.clone();
                let clock = clock.clone();
                let report_id = report_id.clone();
                let input = input.clone();
                Box::pin(async move {
                    if current.holding_id() != &holding
                        || current.selection().workspace().company_id != company
                    {
                        return Err(missing_target().into());
                    }
                    let now = clock.now().get();
                    let candidate_input = ShareCommandInput {
                        recipient_id: input.recipient_id.clone(),
                        mode: input.mode.clone(),
                        role: "viewer".to_owned(),
                        widget_ids: input.widget_ids.clone(),
                        expires_at: None,
                        filters: input.filters.clone(),
                    };
                    let candidate = validate_share_candidate(
                        connection,
                        current,
                        &report_id,
                        &candidate_input,
                        false,
                        now,
                    )
                    .await?;
                    let reader = if input.mode == "distribution" {
                        None
                    } else {
                        Some(
                            build_preview_context(
                                connection,
                                company.as_str(),
                                &input.recipient_id,
                                input.assignment_id.as_deref().unwrap_or(""),
                                now,
                            )
                            .await?,
                        )
                    };
                    let view = crate::executive_report_commands::view_from(current);
                    let mut metrics: std::collections::HashMap<String, Value> =
                        std::collections::HashMap::new();
                    let mut comparisons: std::collections::HashMap<String, Value> =
                        std::collections::HashMap::new();
                    for widget in &candidate.widgets {
                        let key = metric_key(&widget.metric, widget.breakdown.as_deref());
                        if !metrics.contains_key(&key) {
                            let breakdown = widget.breakdown.as_deref().unwrap_or("default");
                            let value = match query_metric_read(
                                connection,
                                &view,
                                &widget.metric,
                                &input.filters,
                                breakdown,
                            )
                            .await
                            {
                                Ok(data) => data,
                                Err(error) => unavailable_widget(
                                    &widget.metric,
                                    &error,
                                    "This metric could not be previewed.",
                                    &input.filters.currency,
                                    now,
                                ),
                            };
                            metrics.insert(key, value);
                        }
                        if widget.compare_period.is_some() {
                            let value = if !metric_supports_comparison(&widget.metric) {
                                metric_unavailable_value(
                                    &widget.metric,
                                    "This metric does not support period comparison.",
                                    "unavailable",
                                    &input.filters.currency,
                                    now,
                                )
                            } else {
                                match previous_period(&input.filters) {
                                    Ok(previous) => {
                                        let breakdown =
                                            widget.breakdown.as_deref().unwrap_or("default");
                                        match query_metric_read(
                                            connection,
                                            &view,
                                            &widget.metric,
                                            &previous,
                                            breakdown,
                                        )
                                        .await
                                        {
                                            Ok(data) => data,
                                            Err(error) => unavailable_widget(
                                                &widget.metric,
                                                &error,
                                                "The comparison period could not be previewed.",
                                                &input.filters.currency,
                                                now,
                                            ),
                                        }
                                    }
                                    Err(error) => metric_unavailable_value(
                                        &widget.metric,
                                        &error.message,
                                        "unavailable",
                                        &input.filters.currency,
                                        now,
                                    ),
                                }
                            };
                            comparisons.insert(widget.id.clone(), value);
                        }
                    }
                    require_selected_actor_current(connection, current, clock.now().get())
                        .await?;
                    if let Some(found) = &reader {
                        current_authority_target(
                            connection,
                            company.as_str(),
                            &input.recipient_id,
                            found,
                            now,
                        )
                        .await?;
                    } else if active_share_recipient(
                        connection,
                        company.as_str(),
                        &input.recipient_id,
                        now,
                    )
                    .await?
                    .is_none()
                    {
                        return Err(BusinessError::new(
                            FailureKind::Forbidden,
                            "RECIPIENT_ACCESS_CHANGED",
                            "The recipient's active membership or work role changed. Refresh the share preview.",
                        )
                        .into());
                    }
                    let fresh =
                        report_access_on_conn(connection, current, &report_id, now).await?;
                    if fresh.report.version != candidate.access.report.version {
                        return Err(BusinessError::new(
                            FailureKind::Conflict,
                            "REPORT_CHANGED",
                            "The report changed while its share preview was loading.",
                        )
                        .into());
                    }
                    let widgets: Vec<Value> = candidate
                        .widgets
                        .iter()
                        .map(|widget| {
                            let mut entry = json!({
                                "id": widget.id,
                                "title": widget.title,
                                "metric": widget.metric,
                                "data": metrics.get(&metric_key(&widget.metric, widget.breakdown.as_deref())).cloned().unwrap_or(Value::Null),
                            });
                            if widget.compare_period.is_some() {
                                entry["comparison"] = comparisons
                                    .get(&widget.id)
                                    .cloned()
                                    .unwrap_or(Value::Null);
                            }
                            entry
                        })
                        .collect();
                    Ok(json!({
                        "mode": input.mode,
                        "recipientContext": match &reader {
                            None => Value::Null,
                            Some(found) => json!({
                                "assignmentId": found.row.id,
                                "role": found.row.role,
                                "scope": found.scope,
                            }),
                        },
                        "widgets": widgets,
                        "updatedAt": clock.now().get(),
                    }))
                })
            },
        )
        .await
        .map_err(business)
}

async fn handle_create<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path(holding_slug): Path<String>,
    request: Request,
) -> Response {
    let result = async {
        let headers = request.headers().clone();
        let target = resolve_target(&targets, &headers, &holding_slug)?;
        let key = command_key(&headers)?;
        let body = read_body(request).await?;
        let input = parse_create_input(&body)?;
        execute_create(target, &headers, key, input).await
    }
    .await;
    respond(result)
}

async fn action_request<C: Clock + Send + Sync + 'static>(
    targets: &Targets<C>,
    holding_slug: &str,
    report_id: &str,
    action: &str,
    request: Request,
) -> Result<Value, BusinessError> {
    let headers = request.headers().clone();
    let target = resolve_target(targets, &headers, holding_slug)?;
    let key = command_key(&headers)?;
    let body = read_body(request).await?;
    RecordId::new(report_id.to_owned()).map_err(|_| missing())?;
    let id = report_id.to_owned();
    match action {
        "save" => {
            let input = parse_save_input(&body)?;
            execute_save(target, &headers, id, key, input).await
        }
        "restore" => {
            let input = parse_restore_input(&body)?;
            execute_restore(target, &headers, id, key, input).await
        }
        "share" => {
            let input = parse_share_input(&body)?;
            execute_share(target, &headers, id, key, input).await
        }
        "preview" => {
            let input = parse_share_preview_input(&body)?;
            execute_preview(target, &headers, id, input).await
        }
        "transfer" => {
            let input = parse_transfer_input(&body)?;
            execute_transfer(target, &headers, id, key, input).await
        }
        "revoke" => {
            let share_id = parse_revoke_input(&body)?;
            execute_revoke(target, &headers, id, key, share_id).await
        }
        _ => Err(action_not_found()),
    }
}

async fn handle_report_root<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "", request).await)
}

async fn handle_save<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "save", request).await)
}

async fn handle_share<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "share", request).await)
}

async fn handle_preview<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "preview", request).await)
}

async fn handle_transfer<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "transfer", request).await)
}

async fn handle_revoke<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "revoke", request).await)
}

async fn handle_restore<C: Clock + Send + Sync + 'static>(
    State(targets): State<Targets<C>>,
    Path((holding_slug, report_id)): Path<(String, String)>,
    request: Request,
) -> Response {
    respond(action_request(&targets, &holding_slug, &report_id, "restore", request).await)
}

