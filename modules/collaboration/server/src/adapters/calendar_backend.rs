//! Owner-local `CalendarHttpBackend` for the calendar GET router and
//! `CalendarPostBackend` for the announcement (Slice 1) and
//! appointment-invitation (Slice 2) POST routers.
//!
//! Composition supplies the actor port and the Holding pool; this adapter
//! owns only the sequencing, mirroring the push-session backend
//! (`crate::adapters::push_session_backend`):
//! - actor resolution through [`CalendarActorPort`] (the router never mints
//!   an actor); an empty company/user actor is `UNAUTHENTICATED` (401) and
//!   a port that pins a Holding company rejects a foreign actor as
//!   `CALENDAR_COMPANY_FORBIDDEN` (403), both before any pool use;
//! - one Holding unit on the pool, where [`CalendarService`] executes the
//!   read on that connection. Until the layer list facts are ported as
//!   `wp_cal_read_*` kinds the service fails closed
//!   (`CALENDAR_DATA_UNAVAILABLE`), so an unwired backend never returns
//!   partial calendar data.
//!
//! Binding map for the lead mount (one per registered Holding target):
//! - `actors`: [`crate::adapters::calendar_actor::SessionCalendarActorPort`]
//!   over `HoldingCalendarIdentityPort` for real session resolution, or
//!   `HeaderCalendarActorPort` when the gateway forwards verified context
//!   headers. Default: [`UnavailableCalendarActorPort`] (fail closed).
//! - `pool`: the Holding `DatabasePool` composition already opens for the
//!   sibling collaboration routers (no new pool).
//! - `clock`: the composition clock port; [`Self::fail_closed`] carries a
//!   system clock because no read is served before actor + pool exist.
use crate::adapters::calendar_http::{
    CalendarHttpBackend, CalendarHttpFuture, CalendarHttpReadReply, CalendarHttpReadRequest,
};
use crate::adapters::calendar_post_http::{
    CalendarPostBackend, CalendarPostFuture, CalendarPostReply, CalendarPostRequest,
};
use crate::adapters::calendar_write_pg::{
    announcement_authority, announcement_image, announcement_version, appointment_authority,
    appointment_image, appointment_version, calendar_receipt_exists, invited_attendee_exists,
    lock_calendar_manual_sources, reminder_authorization_insert, reminder_recipient,
    require_actor_scope, require_manual_release, role_publish_allowed,
};
use crate::adapters::push_session_backend::SystemPushClock;
use crate::application::calendar::{CalendarActor, CalendarService, data_unavailable};
use crate::domain::calendar_command::{CalendarCommandKind, CalendarCommandReceipt};
use erpx_commercial_server::public::capability_decision::PgCapabilityDecisionReader;
use erpx_identity_access_server::public::control_read_plan::{
    QueuedAccountAuthority, QueuedWorkAuthority, queued_assignment_version,
    require_queued_account_authority_pre_version,
};
use erpx_identity_access_server::public::queued_iam_authority::{
    CapturedIamAuthority, CurrentIamAuthority, QueuedIamAuthority, require_queued_iam_authority,
};
use erpx_commercial_server::public::purchase_command_boundary::{
    PurchaseCommandBoundary, PurchaseCommandScope,
};
use erpx_commercial_server::public::purchases::{
    CapabilityPurpose, PackageEnforcementMode, current_package_catalogue,
};
use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{
    BusinessError, Clock, CompanyId, FailureKind, HoldingId, TimestampMillis,
};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use std::sync::Arc;

pub(crate) fn unavailable() -> BusinessError {
    data_unavailable()
}

pub(crate) fn unauthenticated() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "UNAUTHENTICATED",
        "Sign in to continue.",
    )
}

pub(crate) fn company_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "CALENDAR_COMPANY_FORBIDDEN",
        "This work company is not in this Holding.",
    )
}

pub(crate) fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "CALENDAR_ACTOR_CONFIGURATION_INVALID",
        "Use an exact registered Holding host, slug and company.",
    )
}

fn business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(business) => business,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

/// Actor/session resolution port (TS `requireWorkContext`). Every default
/// fails closed: no actor is ever invented.
pub trait CalendarActorPort: Send + Sync {
    fn work_actor<'a>(
        &'a self,
        _headers: &'a HeaderMap,
        _host: &'a str,
        _holding_slug: &'a str,
    ) -> CalendarHttpFuture<'a, CalendarActor> {
        Box::pin(async { Err(unavailable()) })
    }

    /// Holding company binding, when the port resolves one. `Some` enables
    /// the cross-company guard; `None` means the port already bound the
    /// actor to this Holding (the `requireWorkContext` contract).
    fn holding_company_id<'a>(
        &'a self,
        _holding_slug: &'a str,
    ) -> CalendarHttpFuture<'a, Option<String>> {
        Box::pin(async { Ok(None) })
    }
}

/// Fail-closed actor port: the trait defaults, verbatim.
pub struct UnavailableCalendarActorPort;

impl CalendarActorPort for UnavailableCalendarActorPort {}

fn transaction_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "CALENDAR_TRANSACTION_REQUIRED",
        "Calendar requires its complete owned Holding transaction.",
    )
}

/// Retained `appsPackageEnforcementMode` resolution
/// (`development-package-enforcement.ts`): an unset value defaults to
/// disabled, an unknown value fails closed with the configuration
/// code, and any non-disabled mode requires the local environment.
/// Environment-free core, kept separate so the table can be pinned
/// without mutating the process environment (the `inbox_finance`
/// sibling pattern).
fn apps_mode_for(
    raw_mode: Option<&str>,
    environment: Option<&str>,
) -> Result<PackageEnforcementMode, BusinessError> {
    let mode = match raw_mode.unwrap_or("disabled") {
        "disabled" => PackageEnforcementMode::Disabled,
        "shadow" => PackageEnforcementMode::Shadow,
        "enforced" => PackageEnforcementMode::Enforced,
        _ => {
            return Err(BusinessError::new(
                FailureKind::Unavailable,
                "PACKAGE_ENFORCEMENT_CONFIGURATION",
                "Package enforcement is unavailable.",
            ));
        }
    };
    if mode != PackageEnforcementMode::Disabled && environment != Some("local") {
        return Err(BusinessError::new(
            FailureKind::Unavailable,
            "PACKAGE_ENFORCEMENT_ENVIRONMENT",
            "Package enforcement is unavailable in this environment.",
        ));
    }
    Ok(mode)
}

fn apps_enforcement_mode() -> Result<PackageEnforcementMode, BusinessError> {
    apps_mode_for(
        std::env::var("ERPX_APPS_PACKAGE_ENFORCEMENT").ok().as_deref(),
        std::env::var("ERPX_ENVIRONMENT").ok().as_deref(),
    )
}

/// Owner-local calendar backend. Compose with [`Self::new`] and real ports,
/// or [`Self::fail_closed`] until the lead wires the Holding pool. The
/// service dispatch still fails closed per read kind (see
/// [`CalendarService::read`]) until the layer facts are ported.
///
/// For POST, compose additionally with [`Self::with_purchase_holding`]
/// (the registered Holding id, supplied by the lead mount) so the
/// manual purchase boundary can attach; without it, any non-disabled
/// enforcement mode fails closed `CALENDAR_TRANSACTION_REQUIRED`.
pub struct CalendarBackend {
    pool: Option<DatabasePool>,
    actors: Arc<dyn CalendarActorPort>,
    clock: Arc<dyn Clock + Send + Sync>,
    holding_id: Option<HoldingId>,
    enforcement: Option<PackageEnforcementMode>,
}

impl CalendarBackend {
    pub fn new(
        pool: DatabasePool,
        actors: Arc<dyn CalendarActorPort>,
        clock: Arc<dyn Clock + Send + Sync>,
    ) -> Self {
        Self {
            pool: Some(pool),
            actors,
            clock,
            holding_id: None,
            enforcement: None,
        }
    }

    /// No pool and no actor port: every read fails closed before any row.
    pub fn fail_closed() -> Self {
        Self {
            pool: None,
            actors: Arc::new(UnavailableCalendarActorPort),
            clock: Arc::new(SystemPushClock),
            holding_id: None,
            enforcement: None,
        }
    }

    /// Bind the registered Holding id the purchase boundary attaches
    /// to. Composition supplies it per Holding target at mount time.
    pub fn with_purchase_holding(mut self, holding_id: HoldingId) -> Self {
        self.holding_id = Some(holding_id);
        self
    }

    /// Pin the enforcement mode instead of resolving
    /// `ERPX_APPS_PACKAGE_ENFORCEMENT` per write.
    pub fn with_enforcement_mode(mut self, mode: PackageEnforcementMode) -> Self {
        self.enforcement = Some(mode);
        self
    }

    fn resolve_purchase_mode(&self) -> Result<PackageEnforcementMode, BusinessError> {
        // A pinned mode is the binder's explicit choice (the sibling
        // `inbox_*` target pattern); only the environment-resolved
        // path carries the local-environment requirement.
        match self.enforcement {
            Some(mode) => Ok(mode),
            None => apps_enforcement_mode(),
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
    ) -> Result<CalendarActor, BusinessError> {
        let actor = self.actors.work_actor(headers, host, holding_slug).await?;
        if !actor.valid() {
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

impl CalendarHttpBackend for CalendarBackend {
    fn read<'a>(
        &'a self,
        request: CalendarHttpReadRequest<'a>,
    ) -> CalendarHttpFuture<'a, CalendarHttpReadReply> {
        Box::pin(async move {
            let actor = self
                .resolve_actor(request.headers, request.host, request.holding_slug)
                .await?;
            let pool = self.require_pool()?;
            let kind = request.kind.clone();
            let clock = self.clock.clone();
            PgUnitOfWork::new(pool)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor.clone();
                    let clock = clock.clone();
                    let kind = kind.clone();
                    let mut service = CalendarService::new(connection, actor, clock);
                    Box::pin(
                        async move { service.read(kind).await.map_err(PgTransactionError::from) },
                    )
                })
                .await
                .map_err(business)
        })
    }
}

type TxError = PgTransactionError<BusinessError>;

fn source_changed() -> TxError {
    BusinessError::new(
        FailureKind::Conflict,
        "CALENDAR_SOURCE_CHANGED",
        "The original Calendar acknowledgement no longer matches its source.",
    )
    .into()
}

/// Retained announcement record-authority pre-check inside the manual
/// boundary: an existing record must be inside the actor's current
/// scope (else `CALENDAR_SOURCE_CHANGED`) and the actor must hold the
/// publish permission both in snapshot and in the current role plan
/// (else `PERMISSION_REQUIRED`). A create with no stored row skips
/// the check, exactly as retained.
async fn require_announcement_authority(
    connection: &mut PgConnection,
    actor: &CalendarActor,
    company: &CompanyId,
    id: &str,
    existing: bool,
) -> Result<(), TxError> {
    match announcement_authority(connection, id, company.as_str()).await? {
        None => {
            if existing {
                Err(BusinessError::new(
                    FailureKind::NotFound,
                    "NOT_FOUND",
                    "The original Calendar record is unavailable.",
                )
                .into())
            } else {
                Ok(())
            }
        }
        Some((row_company, row_branch, row_department)) => {
            require_actor_scope(
                connection,
                actor,
                &row_company,
                row_branch.as_deref(),
                row_department.as_deref(),
            )
            .await
            .map_err(|error| match error {
                PgTransactionError::Business(_) => BusinessError::new(
                    FailureKind::Forbidden,
                    "CALENDAR_SOURCE_CHANGED",
                    "The original Calendar workspace is outside the selected role.",
                )
                .into(),
                persistence => persistence,
            })?;
            let publishable = actor.has_permission("calendar.announcements.publish")
                && role_publish_allowed(
                    connection,
                    actor.role.as_deref(),
                    company.as_str(),
                )
                .await?;
            if publishable {
                Ok(())
            } else {
                Err(BusinessError::new(
                    FailureKind::Forbidden,
                    "PERMISSION_REQUIRED",
                    "The current role cannot publish or manage Calendar announcements.",
                )
                .into())
            }
        }
    }
}

/// Retained appointment invited-authority pre-check inside the manual
/// boundary (Slice 2 arms): the appointment must exist in the
/// actor's Company, its placement must be inside the actor's current
/// scope (else `CALENDAR_SOURCE_CHANGED`), and the actor must be an
/// invited attendee (else the boundary-text `INVITATION_UNAVAILABLE`).
/// No role-manage/organizer check: the retained boundary returns
/// after the invited check for these two actions.
async fn require_appointment_invited_authority(
    connection: &mut PgConnection,
    actor: &CalendarActor,
    company: &CompanyId,
    id: &str,
) -> Result<(), TxError> {
    let Some((row_company, row_branch, row_department, _created_by, _organizer)) =
        appointment_authority(connection, id, company.as_str()).await?
    else {
        return Err(BusinessError::new(
            FailureKind::NotFound,
            "NOT_FOUND",
            "The original Calendar record is unavailable.",
        )
        .into());
    };
    require_actor_scope(
        connection,
        actor,
        &row_company,
        row_branch.as_deref(),
        row_department.as_deref(),
    )
    .await
    .map_err(|error| match error {
        PgTransactionError::Business(_) => BusinessError::new(
            FailureKind::Forbidden,
            "CALENDAR_SOURCE_CHANGED",
            "The original Calendar workspace is outside the selected role.",
        )
        .into(),
        persistence => persistence,
    })?;
    if invited_attendee_exists(connection, id, company.as_str(), &actor.user_id).await? {
        Ok(())
    } else {
        Err(BusinessError::new(
            FailureKind::Forbidden,
            "INVITATION_UNAVAILABLE",
            "The original Calendar invitation is unavailable.",
        )
        .into())
    }
}

fn queued_changed() -> TxError {
    BusinessError::new(
        FailureKind::Forbidden,
        "QUEUED_AUTHORITY_CHANGED",
        "The original queued assignment or principal is no longer current.",
    )
    .into()
}

/// The bound current IAM authority plus its assignment-version stamp
/// (`{...actor, iam: {...current, queuedAssignmentVersion}}`).
struct BoundCalendarIam {
    current: CurrentIamAuthority,
    queued_assignment_version: i64,
}

/// The actor's captured IAM fields for queued step 6. `emergencyUntil`
/// is tri-state: an actor carrying IAM facts captures null-or-number,
/// an actor without any captures `undefined` (skip).
fn captured_from_actor(actor: &CalendarActor) -> CapturedIamAuthority {
    let emergency_until =
        if actor.identity_version.is_some() || actor.role_revision.is_some() || actor.authority {
            Some(actor.emergency_until)
        } else {
            None
        };
    CapturedIamAuthority {
        identity_version: actor.identity_version,
        role_revision: actor.role_revision,
        hr_appointment_version: actor.hr_appointment_version,
        emergency_until,
    }
}

/// The bound snapshot's fields, for the post-dispatch queued recheck.
fn captured_from_current(current: &CurrentIamAuthority) -> CapturedIamAuthority {
    CapturedIamAuthority {
        identity_version: Some(current.identity_version),
        role_revision: Some(current.role_revision),
        hr_appointment_version: current.hr_appointment_version,
        emergency_until: Some(current.emergency_until),
    }
}

/// Phased `requireQueuedAccountAuthority` for one calendar actor:
/// account plan + active context (`require_queued_account_authority_
/// pre_version`), then steps 6–7 (`require_queued_iam_authority`,
/// permission-free), then the assignment-version stamp. Missing
/// assignment/role facts fail closed; a header actor cannot reach
/// here in an enforced boundary because the plain scope plan has
/// already rejected it.
async fn require_queued_account(
    connection: &mut PgConnection,
    actor: &CalendarActor,
    captured: CapturedIamAuthority,
    queued_stamp: Option<i64>,
    now: i64,
) -> Result<BoundCalendarIam, TxError> {
    let assignment_id = actor
        .assignment_id
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or_else(queued_changed)?;
    let role = actor
        .role
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or_else(queued_changed)?;
    let authority = if actor.authority {
        let (Some(session_id), Some(revision), Some(assignment_version)) = (
            actor.session_id.as_deref(),
            actor.revision,
            actor.assignment_version,
        ) else {
            return Err(unavailable().into());
        };
        Some(QueuedWorkAuthority {
            session_id,
            revision,
            assignment_version,
        })
    } else {
        None
    };
    let input = QueuedAccountAuthority {
        assignment_id,
        user_id: &actor.user_id,
        role,
        company_id: &actor.company_id,
        branch_id: actor.branch_id.as_deref(),
        department_id: actor.department_id.as_deref(),
        authority,
        identity_version: captured.identity_version,
        role_revision: captured.role_revision,
        emergency_until: captured.emergency_until.flatten(),
        hr_appointment_version: captured.hr_appointment_version,
        queued_assignment_version: queued_stamp,
    };
    require_queued_account_authority_pre_version(connection, &input, now).await?;
    let current = require_queued_iam_authority(
        connection,
        &QueuedIamAuthority {
            company_id: &actor.company_id,
            user_id: &actor.user_id,
            role,
            session_id: authority.map(|authority| authority.session_id),
            captured,
            permission: None,
            scope: None,
        },
        now,
    )
    .await?;
    let queued = queued_assignment_version(
        connection,
        assignment_id,
        &actor.company_id,
        &actor.user_id,
        role,
    )
    .await?;
    Ok(BoundCalendarIam {
        current,
        queued_assignment_version: queued,
    })
}

fn snapshot_text(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

fn snapshot_string_list(values: &[String]) -> String {
    let items = values.iter().map(|value| snapshot_text(value)).collect::<Vec<_>>();
    format!("[{}]", items.join(","))
}

fn snapshot_opt_text(fields: &mut Vec<String>, name: &str, value: &Option<String>) {
    if let Some(value) = value {
        fields.push(format!("\"{name}\":{}", snapshot_text(value)));
    }
}

/// The TS `snapshot(bound)` object (`reminder-authority.ts`) in
/// `JSON.stringify` semantics: `undefined` members omitted, `null`
/// members kept (`branchId`/`departmentId`, `emergencyUntil`,
/// `personId`, `freshUntil`). `hrAppointmentVersion` is `undefined`
/// when the current authority has no HR appointment row. Members
/// with no proven actor source are omitted until a port proves them
/// (Slice 2 risk R5: cross-runtime acceptance is still unproven).
fn reminder_snapshot_json(
    actor: &CalendarActor,
    bound: &CurrentIamAuthority,
    queued_assignment_version: i64,
) -> String {
    let mut fields: Vec<String> = Vec::new();
    snapshot_opt_text(&mut fields, "holdingId", &actor.holding_id);
    snapshot_opt_text(&mut fields, "holdingSlug", &actor.holding_slug);
    snapshot_opt_text(&mut fields, "holdingName", &actor.holding_name);
    fields.push(format!("\"companyId\":{}", snapshot_text(&actor.company_id)));
    match &actor.branch_id {
        Some(branch) => fields.push(format!("\"branchId\":{}", snapshot_text(branch))),
        None => fields.push("\"branchId\":null".to_owned()),
    }
    match &actor.department_id {
        Some(department) => {
            fields.push(format!("\"departmentId\":{}", snapshot_text(department)))
        }
        None => fields.push("\"departmentId\":null".to_owned()),
    }
    fields.push(format!("\"userId\":{}", snapshot_text(&actor.user_id)));
    snapshot_opt_text(&mut fields, "assignmentId", &actor.assignment_id);
    snapshot_opt_text(&mut fields, "role", &actor.role);
    if actor.authority {
        let mut authority: Vec<String> = Vec::new();
        if let Some(session) = &actor.session_id {
            authority.push(format!("\"sessionId\":{}", snapshot_text(session)));
        }
        if let Some(revision) = actor.revision {
            authority.push(format!("\"revision\":{revision}"));
        }
        if let Some(version) = actor.assignment_version {
            authority.push(format!("\"assignmentVersion\":{version}"));
        }
        fields.push(format!("\"authority\":{{{}}}", authority.join(",")));
    }
    // `createIamAuthority` key order, with the queued stamp last.
    let mut iam: Vec<String> = Vec::new();
    iam.push(format!(
        "\"personUserIds\":{}",
        snapshot_string_list(&bound.person_user_ids)
    ));
    match bound.emergency_until {
        Some(emergency) => iam.push(format!("\"emergencyUntil\":{emergency}")),
        None => iam.push("\"emergencyUntil\":null".to_owned()),
    }
    iam.push(format!("\"roleRevision\":{}", bound.role_revision));
    iam.push(format!("\"identityVersion\":{}", bound.identity_version));
    iam.push(format!(
        "\"permissions\":{}",
        snapshot_string_list(&bound.permissions)
    ));
    if let Some(hr_version) = bound.hr_appointment_version {
        iam.push(format!("\"hrAppointmentVersion\":{hr_version}"));
    }
    iam.push(format!(
        "\"grantablePermissions\":{}",
        snapshot_string_list(&bound.grantable_permissions)
    ));
    iam.push(format!(
        "\"principalId\":{}",
        snapshot_text(&bound.principal_id)
    ));
    match &bound.person_id {
        Some(person) => iam.push(format!("\"personId\":{}", snapshot_text(person))),
        None => iam.push("\"personId\":null".to_owned()),
    }
    match bound.fresh_until {
        Some(fresh) => iam.push(format!("\"freshUntil\":{fresh}")),
        None => iam.push("\"freshUntil\":null".to_owned()),
    }
    iam.push(format!("\"queuedAssignmentVersion\":{queued_assignment_version}"));
    fields.push(format!("\"iam\":{{{}}}", iam.join(",")));
    snapshot_opt_text(&mut fields, "name", &actor.snapshot_name);
    snapshot_opt_text(&mut fields, "email", &actor.snapshot_email);
    if let Some(scope) = &actor.snapshot_scope_json {
        fields.push(format!("\"scope\":{scope}"));
    }
    snapshot_opt_text(&mut fields, "assignmentScope", &actor.assignment_scope);
    if let Some(inherited) = actor.snapshot_inherited {
        fields.push(format!("\"inherited\":{inherited}"));
    }
    fields.push(format!(
        "\"modules\":{}",
        snapshot_string_list(&actor.modules)
    ));
    fields.push("\"assignments\":[]".to_owned());
    fields.push("\"workspaces\":[]".to_owned());
    format!("{{{}}}", fields.join(","))
}

/// Slice 2 reminder capture (`captureCalendarReminderAuthority`,
/// single-recipient arm): only a non-null `appointment.reminder.set`
/// binds the queued account and inserts one authorization row for
/// the actor's own recipient row. Disabled mode and receipt replay
/// never reach here.
#[allow(clippy::too_many_arguments)]
async fn capture_reminder_authority(
    connection: &mut PgConnection,
    actor: &CalendarActor,
    kind: &CalendarCommandKind,
    key: &str,
    id: &str,
    now: i64,
    clock: Arc<dyn Clock + Send + Sync>,
) -> Result<Option<BoundCalendarIam>, TxError> {
    let CalendarCommandKind::AppointmentReminderSet {
        minutes: Some(_), ..
    } = kind
    else {
        return Ok(None);
    };
    let bound = require_queued_account(connection, actor, captured_from_actor(actor), None, now)
        .await?;
    if let Some((recipient_id, version)) =
        reminder_recipient(connection, id, &actor.company_id, &actor.user_id).await?
    {
        let image = {
            let mut service = CalendarService::new(connection, actor.clone(), clock);
            service
                .reminder_configuration(id, &recipient_id)
                .await?
        };
        let Some(image) = image else {
            return Err(BusinessError::new(
                FailureKind::Conflict,
                "CALENDAR_REMINDER_SOURCE_CHANGED",
                "The exact reminder configuration is unavailable.",
            )
            .into());
        };
        let assignment_id = actor
            .assignment_id
            .as_deref()
            .ok_or_else(queued_changed)?;
        let snapshot =
            reminder_snapshot_json(actor, &bound.current, bound.queued_assignment_version);
        let source_hash = Sha256::digest(image.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        reminder_authorization_insert(
            connection,
            key,
            id,
            &recipient_id,
            &actor.company_id,
            &actor.user_id,
            assignment_id,
            "appointment.reminder.set",
            &snapshot,
            &source_hash,
            version,
            now,
        )
        .await?;
    }
    Ok(Some(bound))
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ManualFamily {
    Announcement,
    Appointment,
}

fn manual_family(kind: &CalendarCommandKind) -> ManualFamily {
    match kind {
        CalendarCommandKind::AppointmentRespond { .. }
        | CalendarCommandKind::AppointmentReminderSet { .. } => ManualFamily::Appointment,
        _ => ManualFamily::Announcement,
    }
}

async fn family_image(
    connection: &mut PgConnection,
    family: ManualFamily,
    id: &str,
    company: &CompanyId,
) -> Result<Option<String>, TxError> {
    match family {
        ManualFamily::Announcement => {
            announcement_image(connection, id, company.as_str()).await
        }
        ManualFamily::Appointment => {
            appointment_image(connection, id, company.as_str()).await
        }
    }
}

async fn family_version(
    connection: &mut PgConnection,
    family: ManualFamily,
    id: &str,
    company: &CompanyId,
) -> Result<Option<i64>, TxError> {
    match family {
        ManualFamily::Announcement => {
            announcement_version(connection, id, company.as_str()).await
        }
        ManualFamily::Appointment => {
            appointment_version(connection, id, company.as_str()).await
        }
    }
}

/// The manual purchase boundary (`withCalendarPurchasedTransaction`,
/// announcement and Slice 2 appointment-invitation arms, one shared
/// skeleton): source locks, receipt probe for the `history` purpose,
/// current-actor and release plans, record authority, the
/// purchased-capability check through the Commercial capability
/// reader (the sibling `inbox_*` purchase-history pattern) and the
/// Company purchase-command boundary (the sibling Messaging
/// manual-purchase pattern in composition), then the dispatch, then
/// the image/version revalidation. Slice 2 inserts the reminder
/// capture between the completed image and the version recheck, and
/// the queued recheck after the post-dispatch authority, only when
/// capture bound an actor. The finance deferred-effects flush is a
/// no-op by construction here: these dispatches register no finance
/// deferred statements, and the retained flush only toggles finance
/// book-projection constraint timing.
#[allow(clippy::too_many_arguments)]
async fn run_manual_boundary(
    connection: &mut PgConnection,
    actor: &CalendarActor,
    kind: &CalendarCommandKind,
    key: &str,
    holding: &HoldingId,
    mode: PackageEnforcementMode,
    clock: Arc<dyn Clock + Send + Sync>,
) -> Result<CalendarCommandReceipt, TxError> {
    let company = CompanyId::new(actor.company_id.clone())
        .map_err(|_| PgTransactionError::Business(unavailable()))?;
    lock_calendar_manual_sources(connection, &company).await?;
    let operation = kind.operation();
    let record_id = kind.record_id(key);
    let receipt = calendar_receipt_exists(
        connection,
        key,
        &actor.user_id,
        &operation,
        &record_id,
        company.as_str(),
    )
    .await?;
    let purpose = if receipt {
        CapabilityPurpose::History
    } else if kind.is_new_work() {
        CapabilityPurpose::NewWork
    } else {
        CapabilityPurpose::SettleExisting
    };
    // Retained `current(..., guards=false)` read half plus the release
    // plan. The retained guard assertion batch (work-context and IAM
    // mutation guards) has no native writer; the scope plan executes
    // the read-equivalent currentness predicates those guards encode.
    require_actor_scope(
        connection,
        actor,
        company.as_str(),
        actor.branch_id.as_deref(),
        actor.department_id.as_deref(),
    )
    .await?;
    require_manual_release(connection, company.as_str()).await?;
    let family = manual_family(kind);
    match family {
        ManualFamily::Announcement => {
            require_announcement_authority(
                connection,
                actor,
                &company,
                &record_id,
                kind.supplied_id().is_some() || receipt,
            )
            .await?
        }
        ManualFamily::Appointment => {
            require_appointment_invited_authority(connection, actor, &company, &record_id).await?
        }
    }
    let catalogue = current_package_catalogue().map_err(TxError::from)?;
    {
        let mut reader =
            PgCapabilityDecisionReader::new(company.clone(), &mut *connection, &catalogue);
        reader
            .require(
                "work.calendar",
                purpose,
                mode,
                TimestampMillis::new(clock.now().get()),
            )
            .await?;
    }
    let mut boundary = PurchaseCommandBoundary::new(
        mode,
        format!("calendar-purchase:{key}"),
        PurchaseCommandScope {
            company_id: company.clone(),
            capability: "work.calendar".into(),
            purpose,
        },
    )
    .map_err(TxError::from)?
    .ok_or_else(|| PgTransactionError::Business(unavailable()))?;
    boundary.begin(connection, holding, &catalogue).await?;
    let result = {
        let mut service = CalendarService::new(connection, actor.clone(), clock.clone());
        match family {
            ManualFamily::Announcement => service.write_announcement(kind, key).await?,
            ManualFamily::Appointment => {
                service.write_appointment_invitation(kind, key).await?
            }
        }
    };
    let completed = family_image(connection, family, &result.id, &company).await?;
    // Slice 2 reminder capture, between the completed image and the
    // version recheck exactly as retained; skipped on receipt replay
    // and for every non-reminder command.
    let bound = match family {
        ManualFamily::Appointment if !receipt => {
            capture_reminder_authority(
                connection,
                actor,
                kind,
                key,
                &record_id,
                clock.now().get(),
                clock.clone(),
            )
            .await?
        }
        _ => None,
    };
    if !receipt && family_version(connection, family, &result.id, &company).await? != Some(result.version) {
        return Err(source_changed());
    }
    // Finance deferred-effects flush: no-op by construction (see the
    // fn doc); the image below is re-read at the same point the
    // retained boundary re-reads it after flushing.
    if completed.is_none() || family_image(connection, family, &result.id, &company).await? != completed
    {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "CALENDAR_SOURCE_CHANGED",
            "The completed Calendar source changed during deferred effects.",
        )
        .into());
    }
    require_actor_scope(
        connection,
        actor,
        company.as_str(),
        actor.branch_id.as_deref(),
        actor.department_id.as_deref(),
    )
    .await?;
    require_manual_release(connection, company.as_str()).await?;
    match family {
        ManualFamily::Announcement => {
            require_announcement_authority(connection, actor, &company, &result.id, true).await?
        }
        ManualFamily::Appointment => {
            require_appointment_invited_authority(connection, actor, &company, &result.id).await?
        }
    }
    if let Some(bound) = &bound {
        require_queued_account(
            connection,
            actor,
            captured_from_current(&bound.current),
            Some(bound.queued_assignment_version),
            clock.now().get(),
        )
        .await?;
    }
    boundary.complete(connection, holding, &catalogue).await?;
    Ok(result)
}

impl CalendarPostBackend for CalendarBackend {
    fn write<'a>(
        &'a self,
        request: CalendarPostRequest<'a>,
    ) -> CalendarPostFuture<'a, CalendarPostReply> {
        Box::pin(async move {
            let actor = self
                .resolve_actor(request.headers, request.host, request.holding_slug)
                .await?;
            let mode = self.resolve_purchase_mode()?;
            let holding = self.holding_id.clone();
            if mode != PackageEnforcementMode::Disabled && holding.is_none() {
                return Err(transaction_required());
            }
            let pool = self.require_pool()?;
            let clock = self.clock.clone();
            let kind = request.kind.clone();
            let key = request.key.clone();
            PgUnitOfWork::new(pool)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let actor = actor.clone();
                    let clock = clock.clone();
                    let kind = kind.clone();
                    let key = key.clone();
                    let holding = holding.clone();
                    Box::pin(async move {
                        match mode {
                            // Retained disabled mode: the whole
                            // boundary short-circuits to a plain
                            // transaction over the dispatch.
                            PackageEnforcementMode::Disabled => {
                                let mut service =
                                    CalendarService::new(connection, actor, clock);
                                // Disabled mode skips the reminder
                                // capture entirely, exactly as retained.
                                match manual_family(&kind) {
                                    ManualFamily::Announcement => service
                                        .write_announcement(&kind, &key)
                                        .await
                                        .map_err(TxError::from),
                                    ManualFamily::Appointment => service
                                        .write_appointment_invitation(&kind, &key)
                                        .await
                                        .map_err(TxError::from),
                                }
                            }
                            _ => match holding {
                                Some(holding) => {
                                    run_manual_boundary(
                                        connection, &actor, &kind, &key, &holding, mode, clock,
                                    )
                                    .await
                                }
                                None => Err(transaction_required().into()),
                            },
                        }
                    })
                })
                .await
                .map_err(business)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::calendar_http::CalendarReadKind;
    use erpx_platform_shared_server::public::TimestampMillis;

    struct FixedActors {
        actor: Result<CalendarActor, BusinessError>,
        holding_company: Option<String>,
    }

    impl CalendarActorPort for FixedActors {
        fn work_actor<'a>(
            &'a self,
            _headers: &'a HeaderMap,
            _host: &'a str,
            _holding_slug: &'a str,
        ) -> CalendarHttpFuture<'a, CalendarActor> {
            let actor = self.actor.clone();
            Box::pin(async move { actor })
        }

        fn holding_company_id<'a>(
            &'a self,
            _holding_slug: &'a str,
        ) -> CalendarHttpFuture<'a, Option<String>> {
            let company = self.holding_company.clone();
            Box::pin(async move { Ok(company) })
        }
    }

    struct FixedClock(i64);

    impl Clock for FixedClock {
        fn now(&self) -> TimestampMillis {
            TimestampMillis::new(self.0)
        }
    }

    fn actor(company: &str) -> CalendarActor {
        CalendarActor {
            company_id: company.into(),
            user_id: "user-1".into(),
            branch_id: None,
            department_id: None,
            ..Default::default()
        }
    }

    fn backend(actors: Arc<dyn CalendarActorPort>) -> CalendarBackend {
        CalendarBackend {
            pool: None,
            actors,
            clock: Arc::new(FixedClock(10)),
            holding_id: None,
            enforcement: None,
        }
    }

    fn request<'a>(headers: &'a HeaderMap) -> CalendarHttpReadRequest<'a> {
        CalendarHttpReadRequest {
            host: "acme.example.test",
            holding_slug: "acme",
            headers,
            kind: CalendarReadKind::PublishedAnnouncements,
        }
    }

    #[tokio::test]
    async fn fail_closed_actor_default_blocks_before_pool() {
        let backend = CalendarBackend::fail_closed();
        let headers = HeaderMap::default();
        let error = backend
            .read(request(&headers))
            .await
            .err()
            .expect("read must fail");
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
        assert_eq!(error.kind, FailureKind::Unavailable);
    }

    #[tokio::test]
    async fn empty_actor_is_unauthenticated_before_pool() {
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Ok(CalendarActor {
                company_id: String::new(),
                user_id: "user-1".into(),
                branch_id: None,
                department_id: None,
                ..Default::default()
            }),
            holding_company: None,
        });
        let headers = HeaderMap::default();
        let error = backend(actors)
            .read(request(&headers))
            .await
            .err()
            .expect("read must fail");
        assert_eq!(error.code, "UNAUTHENTICATED");
        assert_eq!(error.kind, FailureKind::Unauthenticated);
    }

    #[tokio::test]
    async fn cross_company_actor_is_forbidden_before_pool() {
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Ok(actor("company-2")),
            holding_company: Some("company-1".into()),
        });
        let headers = HeaderMap::default();
        let error = backend(actors)
            .read(request(&headers))
            .await
            .err()
            .expect("read must fail");
        assert_eq!(error.code, "CALENDAR_COMPANY_FORBIDDEN");
        assert_eq!(error.kind, FailureKind::Forbidden);
    }

    #[tokio::test]
    async fn resolved_actor_without_pool_fails_closed_unavailable() {
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Ok(actor("company-1")),
            holding_company: Some("company-1".into()),
        });
        let headers = HeaderMap::default();
        let error = backend(actors)
            .read(request(&headers))
            .await
            .err()
            .expect("read must fail");
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
    }

    #[tokio::test]
    async fn actor_port_errors_pass_through_verbatim() {
        let denied = BusinessError::new(
            FailureKind::Forbidden,
            "CALENDAR_FORBIDDEN",
            "Calendar is unavailable in this workspace.",
        );
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Err(denied),
            holding_company: None,
        });
        let headers = HeaderMap::default();
        let error = backend(actors)
            .read(request(&headers))
            .await
            .err()
            .expect("read must fail");
        assert_eq!(error.code, "CALENDAR_FORBIDDEN");
        assert_eq!(error.kind, FailureKind::Forbidden);
    }

    #[test]
    fn apps_mode_table_matches_the_retained_enforcement_resolution() {
        assert_eq!(
            apps_mode_for(None, None).unwrap(),
            PackageEnforcementMode::Disabled
        );
        assert_eq!(
            apps_mode_for(Some("disabled"), None).unwrap(),
            PackageEnforcementMode::Disabled
        );
        assert_eq!(
            apps_mode_for(Some("shadow"), Some("local")).unwrap(),
            PackageEnforcementMode::Shadow
        );
        assert_eq!(
            apps_mode_for(Some("enforced"), Some("local")).unwrap(),
            PackageEnforcementMode::Enforced
        );
        assert_eq!(
            apps_mode_for(Some("bogus"), Some("local")).unwrap_err().code,
            "PACKAGE_ENFORCEMENT_CONFIGURATION"
        );
        assert_eq!(
            apps_mode_for(Some("enforced"), None).unwrap_err().code,
            "PACKAGE_ENFORCEMENT_ENVIRONMENT"
        );
        assert_eq!(
            apps_mode_for(Some("shadow"), Some("production"))
                .unwrap_err()
                .code,
            "PACKAGE_ENFORCEMENT_ENVIRONMENT"
        );
    }

    fn write_request<'a>(
        headers: &'a HeaderMap,
        kind: crate::domain::calendar_command::CalendarCommandKind,
    ) -> CalendarPostRequest<'a> {
        CalendarPostRequest {
            host: "acme.example.test",
            holding_slug: "acme",
            headers,
            key: "key-0001".into(),
            kind,
        }
    }

    #[tokio::test]
    async fn write_fails_closed_without_pool_or_holding_before_any_row() {
        use crate::domain::calendar_command::parse_calendar_command;
        use serde_json::json;
        let kind = parse_calendar_command(&json!({
            "action":"announcement.status","id":"ann-1","expectedVersion":1,"status":"published"
        }))
        .unwrap();
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Ok(actor("company-1")),
            holding_company: Some("company-1".into()),
        });
        let headers = HeaderMap::default();
        // Fail-closed backend: unavailable before pool use.
        let error = CalendarBackend::fail_closed()
            .write(write_request(&headers, kind.clone()))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
        // Pinned enforced mode without a bound Holding fails closed
        // with the retained transaction-required code, before pool use.
        let error = backend(actors.clone())
            .with_enforcement_mode(PackageEnforcementMode::Enforced)
            .write(write_request(&headers, kind.clone()))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "CALENDAR_TRANSACTION_REQUIRED");
        assert_eq!(error.kind, FailureKind::Unavailable);
        // Disabled mode with a resolved actor but no pool still fails
        // closed at the pool gate, never dispatching.
        let error = backend(actors)
            .with_enforcement_mode(PackageEnforcementMode::Disabled)
            .write(write_request(&headers, kind))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
    }

    #[tokio::test]
    async fn write_requires_the_same_actor_guards_as_reads() {
        use crate::domain::calendar_command::parse_calendar_command;
        use serde_json::json;
        let kind = parse_calendar_command(&json!({
            "action":"announcement.save","audienceId":"company-1","title":"T",
            "content":"C","startDate":"2026-12-01","endDate":"2026-12-02"
        }))
        .unwrap();
        let headers = HeaderMap::default();
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Ok(CalendarActor {
                company_id: String::new(),
                ..actor("company-1")
            }),
            holding_company: None,
        });
        let error = backend(actors)
            .write(write_request(&headers, kind))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "UNAUTHENTICATED");
        assert_eq!(error.kind, FailureKind::Unauthenticated);
    }

    #[tokio::test]
    async fn appointment_invitation_write_fails_closed_without_pool_or_holding_before_any_row() {
        use crate::domain::calendar_command::parse_calendar_command;
        use serde_json::json;
        let kind = parse_calendar_command(&json!({
            "action":"appointment.respond","id":"appt-1","response":"accepted"
        }))
        .unwrap();
        let actors: Arc<dyn CalendarActorPort> = Arc::new(FixedActors {
            actor: Ok(actor("company-1")),
            holding_company: Some("company-1".into()),
        });
        let headers = HeaderMap::default();
        let error = CalendarBackend::fail_closed()
            .write(write_request(&headers, kind.clone()))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
        let error = backend(actors.clone())
            .with_enforcement_mode(PackageEnforcementMode::Shadow)
            .write(write_request(&headers, kind.clone()))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "CALENDAR_TRANSACTION_REQUIRED");
        let error = backend(actors)
            .with_enforcement_mode(PackageEnforcementMode::Disabled)
            .write(write_request(&headers, kind))
            .await
            .err()
            .expect("write must fail");
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
    }

    fn bound_iam() -> CurrentIamAuthority {
        CurrentIamAuthority {
            identity_version: 5,
            role_revision: 4,
            hr_appointment_version: Some(7),
            emergency_until: None,
            permissions: vec!["work.calendar".into()],
            grantable_permissions: vec!["work.calendar".into()],
            principal_id: "local:user-1".into(),
            person_id: None,
            person_user_ids: vec!["user-1".into(), "user-2".into()],
            fresh_until: None,
        }
    }

    #[test]
    fn reminder_snapshot_matches_ts_key_order_and_null_matrix() {
        let mut actor = actor("company-1");
        actor.holding_id = Some("holding-1".into());
        actor.holding_slug = Some("acme".into());
        actor.department_id = Some("dept-1".into());
        actor.assignment_id = Some("assignment-1".into());
        actor.role = Some("hr_admin".into());
        actor.session_id = Some("session-1".into());
        actor.revision = Some(3);
        actor.assignment_version = Some(2);
        actor.authority = true;
        actor.assignment_scope = Some("department".into());
        actor.modules = vec!["work".into()];
        assert_eq!(
            reminder_snapshot_json(&actor, &bound_iam(), 9),
            r#"{"holdingId":"holding-1","holdingSlug":"acme","companyId":"company-1","branchId":null,"departmentId":"dept-1","userId":"user-1","assignmentId":"assignment-1","role":"hr_admin","authority":{"sessionId":"session-1","revision":3,"assignmentVersion":2},"iam":{"personUserIds":["user-1","user-2"],"emergencyUntil":null,"roleRevision":4,"identityVersion":5,"permissions":["work.calendar"],"hrAppointmentVersion":7,"grantablePermissions":["work.calendar"],"principalId":"local:user-1","personId":null,"freshUntil":null,"queuedAssignmentVersion":9},"assignmentScope":"department","modules":["work"],"assignments":[],"workspaces":[]}"#
        );
    }

    #[test]
    fn reminder_snapshot_omits_unproven_members_and_undefined_hr_version() {
        let mut actor = actor("company-1");
        actor.snapshot_name = Some("Ada".into());
        actor.snapshot_email = Some("ada@example.test".into());
        actor.snapshot_scope_json = Some(r#"{"kind":"holding"}"#.into());
        actor.snapshot_inherited = Some(false);
        let mut bound = bound_iam();
        bound.hr_appointment_version = None;
        bound.emergency_until = Some(123);
        bound.person_id = Some("person-1".into());
        bound.fresh_until = Some(456);
        assert_eq!(
            reminder_snapshot_json(&actor, &bound, 2),
            r#"{"companyId":"company-1","branchId":null,"departmentId":null,"userId":"user-1","iam":{"personUserIds":["user-1","user-2"],"emergencyUntil":123,"roleRevision":4,"identityVersion":5,"permissions":["work.calendar"],"grantablePermissions":["work.calendar"],"principalId":"local:user-1","personId":"person-1","freshUntil":456,"queuedAssignmentVersion":2},"name":"Ada","email":"ada@example.test","scope":{"kind":"holding"},"inherited":false,"modules":[],"assignments":[],"workspaces":[]}"#
        );
        // Captured fields: header actors capture nothing (undefined
        // skips); the bound snapshot captures null-or-number emergency.
        let captured = captured_from_actor(&CalendarActor::default());
        assert_eq!(captured.identity_version, None);
        assert_eq!(captured.emergency_until, None);
        assert_eq!(captured_from_current(&bound).emergency_until, Some(Some(123)));
        assert_eq!(
            captured_from_current(&bound).hr_appointment_version,
            None
        );
    }
}
