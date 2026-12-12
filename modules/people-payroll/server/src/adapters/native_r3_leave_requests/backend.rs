//! Composition-ready Pg [`LeaveRequestsBackend`] for the six
//! `leave-requests` templates behind `leave_r3`.
//!
//! Lead registration (exact):
//!
//! ```ignore
//! crate::leave_r3::register_leave_backend(slug.as_str(), move || {
//!     erpx_people_payroll_server::public::native_r3_leave_requests::pg_leave_requests_backend(
//!         pools.clone(), resolver.clone(),
//!     )
//! });
//! ```
//!
//! `pools` maps Company id -> Holding pool (the same map the summary
//! reader uses); `resolver` turns the header-derived [`LeaveActor`] into
//! the sealed `WorkforceCommandActor` (holding, role, permissions,
//! work-context hash, expiry) — the owner never mints that authority.
//! Composition's authoritative registration instead wraps
//! [`pg_leave_requests_backend_authorized`]: it resolves the sealed actor
//! from the Account authorizer inside the request and runs
//! [`PgLeaveRequestsBackend::detail_on`]/`command_on` on that authorizer
//! connection, so the fail-closed resolver there is never consulted.
//! Staff (`staff_people` predicate) and route blocked-reason
//! (`PgExpenseDepartmentPort::department_route`, the landed precedent in
//! `leave_approval.rs`) are real owner Pg ports below, as is the Files
//! evidence *read* port ([`PgLeaveEvidencePort`]: manifest / available /
//! pending counts over the Files-owned attachment rows on the caller's
//! transaction, the `leave-evidence-sources` precedent). Workflow
//! approval *writes* (`open`/`prepare_decision`/`apply_decision`/`close`)
//! and the Files evidence *bind* stay fail-closed: the
//! `application/leave.rs` port signatures carry neither the deciding
//! actor + company + timestamp the Workflow transitions require nor the
//! route steps/scope the retained `openApproval` stamps, and the Files
//! bind must reauthorize the current approver before freezing draft
//! sets. Binding those needs the trait redesign sketched on
//! [`PgLeaveApprovalViewAdapter`] / [`PgLeaveEvidencePort`]; until the
//! lead lands it (with the composition-side Workflow/Files ports), the
//! convenience constructors keep submit/approve paths that need a
//! Workflow instance fail-closed. Purchase gating
//! (`withWorkforcePurchasedCommand`) likewise stays composition-owned.

use super::application::{LeaveActor, LeaveFuture, LeaveRequestsBackend};
use super::domain::{LeaveCommandKind, invalid, valid_id};
use super::preview;
use crate::adapters::expense_ports::PgExpenseDepartmentPort;
use crate::adapters::expense_route::ExpenseDepartmentPort;
use crate::adapters::leave::PgLeaveCommand;
use crate::adapters::leave_approval::PgLeaveApprovalFull;
use crate::adapters::leave_attachment_read::{
    LeaveAttachmentApprovalPort as _, PgLeaveAttachmentApproval,
};
use crate::adapters::leave_work::{
    LeaveApprovalPort as LeaveWorkApprovalPort, LeaveWorkActor, LeaveWorkSourceRow,
};
use crate::adapters::native_r3_leave_summary::{
    LeaveSummaryQuery, PgLeaveSummaryRead, leave_summary,
};
use crate::application::leave::{
    LeaveApprovalPort as ApplicationApprovalPort, LeaveApprovalView, LeaveEvidencePort,
    LeaveRoute, LeaveRoutePort, LeaveStaffFacts, LeaveStaffPort,
    create_leave, decide_leave, decide_leave_cancellation, get_leave, save_or_submit_leave,
    transition_leave,
};
use crate::domain::leave::{
    LEAVE_EVIDENCE_PURPOSES, LeaveEvidenceFile, LeaveEvidenceManifest, LeaveEvidenceRequirement,
    LeaveWriteResult, leave_evidence_policy_port_unavailable, leave_route_port_unavailable,
    leave_staff_port_unavailable, purpose_allowed,
};
use crate::domain::workforce::WorkforceCommandActor;
use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderName};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, CommandKey, FailureKind, TimestampMillis};
use serde_json::{Value, json};
use sqlx::{PgConnection, Row};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_ASSIGNMENT: HeaderName = HeaderName::from_static("x-erpx-context-assignment");
const WORKSPACE_BRANCH: HeaderName = HeaderName::from_static("x-erpx-workspace-branch");
const WORKSPACE_DEPARTMENT: HeaderName = HeaderName::from_static("x-erpx-workspace-department");

/// Sealed-authority resolver supplied by composition.
pub type LeaveActorResolver =
    Arc<dyn Fn(&LeaveActor, i64) -> Result<WorkforceCommandActor, BusinessError> + Send + Sync>;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PEOPLE_PAYROLL_LEAVE_BACKEND_UNAVAILABLE",
        "The native leave backend is unavailable.",
    )
}

fn missing_context() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "LEAVE_CONTEXT_REQUIRED",
        "Choose the current authorized Company workspace.",
    )
}

fn now_ms() -> Result<i64, BusinessError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .map_err(|_| unavailable())
}

fn map_tx(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => unavailable(),
    }
}

fn unique_header(headers: &HeaderMap, name: HeaderName) -> Result<Option<&str>, BusinessError> {
    let mut values = headers.get_all(name).iter();
    let first = values.next();
    if values.next().is_some() {
        return Err(missing_context());
    }
    first
        .map(|v| v.to_str().map_err(|_| missing_context()))
        .transpose()
}

fn required_header(headers: &HeaderMap, name: HeaderName) -> Result<String, BusinessError> {
    unique_header(headers, name)?
        .filter(|v| valid_id(v))
        .map(str::to_owned)
        .ok_or_else(missing_context)
}

/// Owner Pg staff port: retained `activeStaff` (exactly one current
/// engagement for the user in the Company, else `STAFF_LINK_REQUIRED`).
#[derive(Clone, Copy, Debug, Default)]
pub struct PgLeaveStaffPort;

impl PgLeaveStaffPort {
    pub fn new() -> Self {
        Self
    }
}

impl LeaveStaffPort for PgLeaveStaffPort {
    fn active_staff<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        company_id: &'a str,
        user_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, Option<LeaveStaffFacts>, BusinessError> {
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(leave_staff_port_unavailable());
            };
            let people = crate::adapters::staff_facts::staff_people(connection, company_id)
                .await
                .map_err(|_| leave_staff_port_unavailable())?;
            let rows: Vec<_> = people.iter().filter(|p| p.user_id == user_id).collect();
            match rows.as_slice() {
                [] => Ok(None),
                [one] => {
                    let row = sqlx::query(
                        "SELECT start_date::text start_date,end_date::text end_date,worker_type FROM hr_engagements WHERE id=$1 AND company_id=$2",
                    )
                    .bind(&one.engagement_id)
                    .bind(company_id)
                    .fetch_optional(&mut *connection)
                    .await
                    .map_err(|_| leave_staff_port_unavailable())?
                    .ok_or_else(leave_staff_port_unavailable)?;
                    Ok(Some(LeaveStaffFacts {
                        person_id: one.person_id.clone(),
                        engagement_id: one.engagement_id.clone(),
                        engagement_version: one.engagement_version,
                        branch_id: one.branch_id.clone(),
                        department_id: one.department_id.clone(),
                        legal_name: one.legal_name.clone(),
                        worker_type: row.try_get("worker_type").map_err(|_| leave_staff_port_unavailable())?,
                        start_date: row.try_get("start_date").map_err(|_| leave_staff_port_unavailable())?,
                        end_date: row.try_get("end_date").map_err(|_| leave_staff_port_unavailable())?,
                    }))
                }
                _ => Err(BusinessError::new(
                    FailureKind::Conflict,
                    "STAFF_LINK_REQUIRED",
                    "Multiple active engagements need correction before this action.",
                )),
            }
        })
    }
}

/// Owner Pg route port: blocked reason from the landed department-route
/// port (same precedent as `leave_approval.rs` draft/rejected decorate).
#[derive(Clone, Copy, Debug, Default)]
pub struct PgLeaveRoutePort;

impl PgLeaveRoutePort {
    pub fn new() -> Self {
        Self
    }
}

impl LeaveRoutePort for PgLeaveRoutePort {
    fn route<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        company_id: &'a str,
        user_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, LeaveRoute, BusinessError> {
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(leave_route_port_unavailable());
            };
            let mut department = PgExpenseDepartmentPort;
            let route = department
                .department_route(connection, company_id, user_id, &[])
                .await
                .map_err(|e| match e {
                    PgTransactionError::Business(b) => b,
                    PgTransactionError::Persistence(_) => leave_route_port_unavailable(),
                })?;
            Ok(LeaveRoute {
                blocked_reason: route.blocked_reason,
            })
        })
    }
}

/// Owner-local approval *view* adapter over `PgLeaveApprovalFull` facts.
/// Writes (`open`/`prepare_decision`/`apply_decision`/`close`) stay
/// Workflow-owned and fail closed here: the `application/leave.rs`
/// signatures carry no deciding actor, company or timestamp and no
/// route steps/scope, all of which the retained Workflow transitions
/// (`openApproval` route guards/notifications, `prepareDecision`
/// eligibility + decision rows) consume. Binding them faithfully is a
/// lead trait redesign (pass the `WorkforceCommandActor` + `now` into
/// the port, carry route steps/scope on `LeaveRoute`) with a
/// composition-side Workflow port — see `leave_flow_facts` for the
/// people-payroll facts half of that contract. Narrowing: `can_view`
/// is inferred from non-empty facts, and the `leave_row` visibility
/// predicate remains the application layer's. `recorded_decision` is
/// the real owner-local fact from `leave_attachment_read` (the
/// Workflow `wf_native_leave_evidence_decision` statement).
#[derive(Clone, Copy, Debug, Default)]
pub struct PgLeaveApprovalViewAdapter;

impl PgLeaveApprovalViewAdapter {
    pub fn new() -> Self {
        Self
    }
}

fn work_actor(actor: &WorkforceCommandActor) -> LeaveWorkActor {
    LeaveWorkActor {
        user_id: actor.user_id.clone(),
        company_id: actor.company_id.as_str().to_owned(),
        branch_id: actor.branch_id.as_ref().map(|v| v.as_str().to_owned()),
        department_id: actor.department_id.as_ref().map(|v| v.as_str().to_owned()),
        assignment_id: actor.assignment_id.clone(),
        role: actor.role.clone(),
        permissions: actor.permissions.clone(),
    }
}

impl ApplicationApprovalPort for PgLeaveApprovalViewAdapter {
    fn open<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _requester: &'a str,
        _route: &'a LeaveRoute,
        _version: i64,
    ) -> crate::application::leave::LeaveCommandFuture<'a, crate::application::leave::LeaveApprovalInstance, BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    fn prepare_decision<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _approve: bool,
        _note: &'a str,
        _expected_version: i64,
        _override_decision: bool,
    ) -> crate::application::leave::LeaveCommandFuture<'a, crate::application::leave::LeaveDecisionFact, BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_decision<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _approve: bool,
        _note: &'a str,
        _expected_version: i64,
        _override_decision: bool,
    ) -> crate::application::leave::LeaveCommandFuture<'a, (), BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    fn close<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _key: &'a str,
        _record_type: &'a str,
        _record_id: &'a str,
        _reason: &'a str,
        _expected_version: i64,
    ) -> crate::application::leave::LeaveCommandFuture<'a, (), BusinessError> {
        Box::pin(async { Err(crate::domain::leave::leave_approval_port_unavailable()) })
    }

    fn view<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        _record_type: &'a str,
        record_id: &'a str,
        actor: &'a WorkforceCommandActor,
    ) -> crate::application::leave::LeaveCommandFuture<'a, Option<LeaveApprovalView>, BusinessError> {
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(crate::domain::leave::leave_approval_port_unavailable());
            };
            let row = sqlx::query(
                "SELECT id,number,state,start_date::text start_date,days,handover_note,created_by,updated_at,cancellation_state FROM leave_requests WHERE id=$1 AND company_id=$2",
            )
            .bind(record_id)
            .bind(actor.company_id.as_str())
            .fetch_optional(&mut *connection)
            .await
            .map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?;
            let Some(row) = row else { return Ok(None) };
            let source = LeaveWorkSourceRow {
                id: row.try_get("id").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                number: row.try_get("number").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                state: row.try_get("state").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                start_date: row.try_get("start_date").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                days: row.try_get::<i32, _>("days").map(i64::from).or_else(|_| row.try_get::<i64, _>("days")).map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                handover_note: row.try_get("handover_note").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                created_by: row.try_get("created_by").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                updated_at: row.try_get("updated_at").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
                cancellation_state: row.try_get("cancellation_state").map_err(|_| crate::domain::leave::leave_approval_port_unavailable())?,
            };
            let facts = PgLeaveApprovalFull
                .leave_view(Some(connection), &work_actor(actor), &source)
                .await
                .map_err(|e| match e {
                    PgTransactionError::Business(b) => b,
                    PgTransactionError::Persistence(_) => crate::domain::leave::leave_approval_port_unavailable(),
                })?;
            let has = |name: &str| facts.permitted_actions.iter().any(|a| a == name);
            Ok(Some(LeaveApprovalView {
                can_view: !facts.permitted_actions.is_empty() || facts.current_approver_name.is_some(),
                can_decide: has("approve") || has("reject") || has("approve_cancellation") || has("reject_cancellation"),
                can_override: has("override_approve") || has("override_reject"),
                blocked_reason: facts.blocked_reason.clone(),
            }))
        })
    }

    fn recorded_decision<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        company_id: &'a str,
        request_id: &'a str,
        user_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, bool, BusinessError> {
        Box::pin(async move {
            PgLeaveAttachmentApproval
                .recorded_decision(unit, company_id, request_id, user_id)
                .await
                .map_err(|error| match error {
                    PgTransactionError::Business(error) => error,
                    PgTransactionError::Persistence(_) => {
                        crate::domain::leave::leave_approval_port_unavailable()
                    }
                })
        })
    }
}

/// Owner-local Files evidence *read* port on the caller's transaction:
/// manifest / available / pending-count over the Files-owned
/// `attachment_sets`/`attachment_links`/`attachments` rows, executing
/// the registered Files read plans (`RD_FILES_LEAVE_CANONICAL_MANIFEST`,
/// `RD_FILES_LEAVE_LEGACY_MANIFEST`, `RD_FILES_LEAVE_AVAILABLE_CANONICAL`,
/// `RD_FILES_LEAVE_AVAILABLE_LEGACY`, `RD_FILES_LEAVE_PENDING` in
/// `modules/files/server/src/domain/files_wave1b.rs`) verbatim except
/// the manifest/pending/legacy reads also bind the actor Company
/// (proven through the `leave_requests` join, never a bare request id).
/// Legacy (unlinked) attachments are included only when canonical
/// attachments are disabled, exactly like the retained TS port:
/// `canonical_attachments` is the `ERPX_ATTACHMENTS_V2 === "true"`
/// verdict ([`PgLeaveEvidencePort::new`] reads the process env, the
/// files `attachment_features` precedent; composition may inject the
/// bool explicitly). `bind` stays fail-closed: the retained
/// `prepareAttachmentBinding` reauthorizes the *bind* operation
/// (current approver only) and stamps binding-contract contexts,
/// guards and events with actor/timestamp facts this port signature
/// does not carry; freezing draft sets without that proof would fake
/// evidence binding. Wiring it needs the same lead trait redesign as
/// the Workflow writes (actor + `now` into the port).
#[derive(Clone, Copy, Debug)]
pub struct PgLeaveEvidencePort {
    canonical_attachments: bool,
}

impl Default for PgLeaveEvidencePort {
    fn default() -> Self {
        Self::new()
    }
}

impl PgLeaveEvidencePort {
    /// Env-bound constructor: canonical attachments iff
    /// `ERPX_ATTACHMENTS_V2` is exactly `"true"` (retained
    /// `attachmentsV2Enabled`).
    pub fn new() -> Self {
        Self {
            canonical_attachments: std::env::var("ERPX_ATTACHMENTS_V2").as_deref() == Ok("true"),
        }
    }

    /// Composition-injected constructor (the `PgExpenseApprovalFull`
    /// `with_attachments_v2` precedent).
    pub fn with_canonical_attachments(canonical_attachments: bool) -> Self {
        Self {
            canonical_attachments,
        }
    }

    pub fn canonical_attachments(&self) -> bool {
        self.canonical_attachments
    }
}

fn evidence_file_bytes(row: &sqlx::postgres::PgRow) -> Result<i64, BusinessError> {
    row.try_get::<i64, _>("bytes")
        .or_else(|_| row.try_get::<i32, _>("bytes").map(i64::from))
        .map_err(|_| leave_evidence_policy_port_unavailable())
}

fn evidence_file(
    row: &sqlx::postgres::PgRow,
    link_id: String,
    source_id: String,
    purpose_key: String,
) -> Result<LeaveEvidenceFile, BusinessError> {
    let checksum_sha256: String = row
        .try_get("checksum_sha256")
        .map_err(|_| leave_evidence_policy_port_unavailable())?;
    let media_type: String = row
        .try_get::<Option<String>, _>("detected_media_type")
        .map_err(|_| leave_evidence_policy_port_unavailable())?
        .unwrap_or_else(|| {
            row.try_get::<String, _>("media_type")
                .unwrap_or_default()
        });
    Ok(LeaveEvidenceFile {
        link_id,
        source_id,
        purpose_key,
        checksum_sha256,
        media_type,
        bytes: evidence_file_bytes(row)?,
    })
}

/// Retained legacy purpose mapping: a registered purpose stands,
/// anything else reads as `leave_supporting_photo`.
fn legacy_purpose(purpose: &str) -> String {
    if purpose_allowed(purpose) {
        purpose.to_owned()
    } else {
        LEAVE_EVIDENCE_PURPOSES[1].to_owned()
    }
}

/// Distinct available sources/sets over canonical rows, plus legacy
/// source ids when canonical attachments are disabled (retained
/// `availableLeaveEvidence`: one physical source never counts twice,
/// however many links/revisions it has).
fn available_requirement(
    canonical: &[(String, String)],
    legacy_source_ids: &[String],
    canonical_enabled: bool,
) -> LeaveEvidenceRequirement {
    let mut sources: Vec<&str> = Vec::new();
    let mut set_ids: Vec<String> = Vec::new();
    for (set_id, source_id) in canonical {
        if !sources.contains(&source_id.as_str()) {
            sources.push(source_id.as_str());
        }
        if !set_ids.contains(set_id) {
            set_ids.push(set_id.clone());
        }
    }
    if !canonical_enabled {
        for source_id in legacy_source_ids {
            if !sources.contains(&source_id.as_str()) {
                sources.push(source_id.as_str());
            }
        }
    }
    LeaveEvidenceRequirement {
        count: sources.len() as i64,
        set_ids,
    }
}

/// Distinct draft set ids in first-seen order.
fn draft_set_ids(rows: &[(String, String)]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for (set_id, state) in rows {
        if state == "draft" && !ids.contains(set_id) {
            ids.push(set_id.clone());
        }
    }
    ids
}

const SQL_EVIDENCE_CANONICAL_MANIFEST: &str = "SELECT set_row.id set_id,set_row.state set_state,set_row.purpose_key,link.id link_id, \
     source.id source_id,source.checksum_sha256,source.detected_media_type,source.media_type,source.bytes \
     FROM attachment_sets set_row \
     JOIN leave_requests request ON request.id=set_row.target_id AND request.company_id=set_row.company_id \
     JOIN attachment_links link ON link.set_id=set_row.id \
     JOIN attachments source ON source.id=link.attachment_id AND source.company_id=set_row.company_id \
     WHERE set_row.target_type='leave_request' AND set_row.target_id=$1 AND request.company_id=$2 \
     AND set_row.state IN ('draft','bound') AND link.state IN ('draft','bound') AND source.source_state='available' \
     ORDER BY set_row.created_at,link.created_at,link.id";

const SQL_EVIDENCE_LEGACY_MANIFEST: &str = "SELECT source.id,source.checksum_sha256,source.detected_media_type,source.media_type,source.bytes,source.purpose \
     FROM attachments source \
     JOIN leave_requests request ON request.id=source.owner_id AND request.company_id=source.company_id \
     WHERE source.owner_type='leave_request' AND source.owner_id=$1 AND request.company_id=$2 \
     AND source.revoked_at IS NULL AND source.source_state='available' \
     AND NOT EXISTS(SELECT 1 FROM attachment_links link WHERE link.attachment_id=source.id) \
     ORDER BY source.created_at,source.id";

const SQL_EVIDENCE_PENDING: &str = "SELECT count(*)::int count FROM attachment_sets set_row \
     JOIN leave_requests request ON request.id=set_row.target_id AND request.company_id=set_row.company_id \
     JOIN attachment_links link ON link.set_id=set_row.id \
     LEFT JOIN attachments source ON source.id=link.attachment_id AND source.company_id=set_row.company_id \
     LEFT JOIN upload_intents intent ON intent.id=link.upload_intent_id AND intent.company_id=set_row.company_id \
     WHERE set_row.target_type='leave_request' AND set_row.target_id=$1 AND request.company_id=$2 \
     AND set_row.state='draft' AND link.state='draft' \
     AND ((link.attachment_id IS NULL AND intent.id IS NOT NULL) OR (source.id IS NOT NULL AND source.source_state<>'available'))";

const SQL_EVIDENCE_AVAILABLE_CANONICAL: &str = "SELECT DISTINCT set_row.id,source.id source_id \
     FROM attachment_sets set_row \
     JOIN leave_requests request ON request.id=set_row.target_id AND request.company_id=set_row.company_id \
     JOIN attachment_links link ON link.set_id=set_row.id AND link.state IN ('draft','bound') \
     JOIN attachments source ON source.id=link.attachment_id AND source.company_id=set_row.company_id AND source.source_state='available' \
     WHERE set_row.target_type='leave_request' AND set_row.target_id=$1 AND set_row.purpose_key=$2 \
     AND set_row.state IN ('draft','bound') ORDER BY set_row.id,source.id";

const SQL_EVIDENCE_AVAILABLE_LEGACY: &str = "SELECT source.id FROM attachments source \
     JOIN leave_requests request ON request.id=source.owner_id AND request.company_id=source.company_id \
     WHERE source.owner_type='leave_request' AND source.owner_id=$1 AND source.revoked_at IS NULL \
     AND source.purpose=$2 AND source.source_state='available' \
     AND NOT EXISTS(SELECT 1 FROM attachment_links link WHERE link.attachment_id=source.id)";

impl LeaveEvidencePort for PgLeaveEvidencePort {
    fn manifest<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        company_id: &'a str,
        request_id: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, LeaveEvidenceManifest, BusinessError> {
        let canonical_attachments = self.canonical_attachments;
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(leave_evidence_policy_port_unavailable());
            };
            let unavailable = leave_evidence_policy_port_unavailable();
            let rows = sqlx::query(SQL_EVIDENCE_CANONICAL_MANIFEST)
                .bind(request_id)
                .bind(company_id)
                .fetch_all(&mut *connection)
                .await
                .map_err(|_| unavailable.clone())?;
            let mut canonical = Vec::with_capacity(rows.len());
            let mut set_states: Vec<(String, String)> = Vec::with_capacity(rows.len());
            for row in &rows {
                let set_id: String = row.try_get("set_id").map_err(|_| unavailable.clone())?;
                let set_state: String =
                    row.try_get("set_state").map_err(|_| unavailable.clone())?;
                set_states.push((set_id, set_state));
                canonical.push(evidence_file(
                    row,
                    row.try_get("link_id").map_err(|_| unavailable.clone())?,
                    row.try_get("source_id").map_err(|_| unavailable.clone())?,
                    row.try_get("purpose_key")
                        .map_err(|_| unavailable.clone())?,
                )?);
            }
            let drafts = draft_set_ids(&set_states);
            let mut legacy = Vec::new();
            if !canonical_attachments {
                let rows = sqlx::query(SQL_EVIDENCE_LEGACY_MANIFEST)
                    .bind(request_id)
                    .bind(company_id)
                    .fetch_all(&mut *connection)
                    .await
                    .map_err(|_| unavailable.clone())?;
                for row in &rows {
                    let source_id: String =
                        row.try_get("id").map_err(|_| unavailable.clone())?;
                    let purpose: String =
                        row.try_get("purpose").map_err(|_| unavailable.clone())?;
                    legacy.push(evidence_file(
                        row,
                        source_id.clone(),
                        source_id,
                        legacy_purpose(&purpose),
                    )?);
                }
            }
            let pending: i32 = sqlx::query_scalar(SQL_EVIDENCE_PENDING)
                .bind(request_id)
                .bind(company_id)
                .fetch_one(&mut *connection)
                .await
                .map_err(|_| unavailable)?;
            Ok(LeaveEvidenceManifest {
                canonical,
                legacy,
                legacy_included: !canonical_attachments,
                draft_set_ids: drafts,
                pending: i64::from(pending),
            })
        })
    }

    fn available<'a>(
        &'a mut self,
        unit: Option<&'a mut PgConnection>,
        request_id: &'a str,
        purpose_key: &'a str,
    ) -> crate::application::leave::LeaveCommandFuture<'a, LeaveEvidenceRequirement, BusinessError> {
        let canonical_attachments = self.canonical_attachments;
        Box::pin(async move {
            let Some(connection) = unit else {
                return Err(leave_evidence_policy_port_unavailable());
            };
            let unavailable = leave_evidence_policy_port_unavailable();
            let rows: Vec<(String, String)> =
                sqlx::query_as(SQL_EVIDENCE_AVAILABLE_CANONICAL)
                    .bind(request_id)
                    .bind(purpose_key)
                    .fetch_all(&mut *connection)
                    .await
                    .map_err(|_| unavailable.clone())?;
            let legacy_source_ids = if canonical_attachments {
                Vec::new()
            } else {
                sqlx::query_scalar::<_, String>(SQL_EVIDENCE_AVAILABLE_LEGACY)
                    .bind(request_id)
                    .bind(purpose_key)
                    .fetch_all(&mut *connection)
                    .await
                    .map_err(|_| unavailable)?
            };
            Ok(available_requirement(
                &rows,
                &legacy_source_ids,
                canonical_attachments,
            ))
        })
    }

    fn bind<'a>(
        &'a mut self,
        _unit: Option<&'a mut PgConnection>,
        _request: &'a crate::domain::leave::LeaveEvidenceBindRequest<'a>,
    ) -> crate::application::leave::LeaveCommandFuture<'a, (), BusinessError> {
        // Fail closed: see the type docs. Never freeze draft sets
        // without the Files bind authorization (current approver) and
        // binding-contract validation the retained
        // `prepareAttachmentBinding` performs.
        Box::pin(async { Err(leave_evidence_policy_port_unavailable()) })
    }
}

/// Pg backend for the `leave_r3` templates. Generic over the four
/// application ports so composition can inject its Workflow/Files
/// implementations; staff/route default to the real Pg ports above.
pub struct PgLeaveRequestsBackend<S, R, A, E>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    pools: BTreeMap<String, DatabasePool>,
    resolve_actor: LeaveActorResolver,
    staff: Arc<dyn Fn() -> S + Send + Sync>,
    route: Arc<dyn Fn() -> R + Send + Sync>,
    approval: Arc<dyn Fn() -> A + Send + Sync>,
    evidence: Arc<dyn Fn() -> E + Send + Sync>,
}

impl<S, R, A, E> PgLeaveRequestsBackend<S, R, A, E>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    pub fn new(
        pools: BTreeMap<String, DatabasePool>,
        resolve_actor: LeaveActorResolver,
        staff: impl Fn() -> S + Send + Sync + 'static,
        route: impl Fn() -> R + Send + Sync + 'static,
        approval: impl Fn() -> A + Send + Sync + 'static,
        evidence: impl Fn() -> E + Send + Sync + 'static,
    ) -> Self {
        Self {
            pools,
            resolve_actor,
            staff: Arc::new(staff),
            route: Arc::new(route),
            approval: Arc::new(approval),
            evidence: Arc::new(evidence),
        }
    }

    fn pool_for(&self, company: &str) -> Result<DatabasePool, BusinessError> {
        self.pools.get(company).cloned().ok_or_else(missing_context)
    }

    /// Detail read on a caller-owned connection with a sealed actor already
    /// resolved by composition (the authorizer path). The caller owns the
    /// serializable transaction, exactly as the retained application layer
    /// expects; this performs no pool or authority work of its own.
    pub async fn detail_on(
        &self,
        connection: &mut PgConnection,
        workforce: &WorkforceCommandActor,
        id: &str,
        timestamp: TimestampMillis,
    ) -> Result<Value, BusinessError> {
        detail_with(&self.approval, connection, workforce, id, timestamp).await
    }

    /// Command/preview on a caller-owned connection with a sealed actor
    /// already resolved by composition (the authorizer path).
    pub async fn command_on(
        &self,
        connection: &mut PgConnection,
        workforce: &WorkforceCommandActor,
        kind: LeaveCommandKind,
        id: Option<&str>,
        body: &Value,
        key: Option<&str>,
        timestamp: TimestampMillis,
    ) -> Result<Value, BusinessError> {
        command_with(
            &self.staff,
            &self.route,
            &self.approval,
            &self.evidence,
            connection,
            workforce,
            kind,
            id,
            body,
            key,
            timestamp,
        )
        .await
    }
}

/// Exact constructor for `crate::leave_r3::register_leave_backend`:
/// real staff/route Pg ports, owner approval view, and the real Files
/// evidence *read* port; Workflow approval writes and the Files
/// evidence *bind* fail closed until the lead trait redesign lands.
pub fn pg_leave_requests_backend(
    pools: BTreeMap<String, DatabasePool>,
    resolve_actor: LeaveActorResolver,
) -> Arc<dyn LeaveRequestsBackend> {
    Arc::new(PgLeaveRequestsBackend::new(
        pools,
        resolve_actor,
        PgLeaveStaffPort::new,
        PgLeaveRoutePort::new,
        PgLeaveApprovalViewAdapter::new,
        PgLeaveEvidencePort::new,
    ))
}

/// Concrete backend with real staff/route Pg ports, the owner approval
/// *view* adapter and the Files evidence read port (bind fail-closed).
pub type PgLeaveRequestsBackendDefault = PgLeaveRequestsBackend<
    PgLeaveStaffPort,
    PgLeaveRoutePort,
    PgLeaveApprovalViewAdapter,
    PgLeaveEvidencePort,
>;

/// Constructor for composition authorizer wrappers. The resolver always
/// fails closed, so the trait `detail`/`command` paths can never mint
/// authority from headers; composition resolves the sealed actor itself
/// and calls `detail_on`/`command_on` on its authorizer connection.
pub fn pg_leave_requests_backend_authorized(
    pools: BTreeMap<String, DatabasePool>,
) -> Arc<PgLeaveRequestsBackendDefault> {
    Arc::new(PgLeaveRequestsBackend::new(
        pools,
        Arc::new(|_, _| Err(unavailable())),
        PgLeaveStaffPort::new,
        PgLeaveRoutePort::new,
        PgLeaveApprovalViewAdapter::new,
        PgLeaveEvidencePort::new,
    ))
}

async fn detail_with<A>(
    approval: &Arc<dyn Fn() -> A + Send + Sync>,
    connection: &mut PgConnection,
    workforce: &WorkforceCommandActor,
    id: &str,
    timestamp: TimestampMillis,
) -> Result<Value, BusinessError>
where
    A: ApplicationApprovalPort + 'static,
{
    let mut guard = approval();
    let mut repository = PgLeaveCommand::new(connection, workforce);
    let view = get_leave(workforce, id, &mut repository, &mut guard, timestamp)
        .await
        .map_err(map_tx)?;
    detail_json(&view)
}

#[allow(clippy::too_many_arguments)]
async fn command_with<S, R, A, E>(
    staff: &Arc<dyn Fn() -> S + Send + Sync>,
    route: &Arc<dyn Fn() -> R + Send + Sync>,
    approval: &Arc<dyn Fn() -> A + Send + Sync>,
    evidence: &Arc<dyn Fn() -> E + Send + Sync>,
    connection: &mut PgConnection,
    workforce: &WorkforceCommandActor,
    kind: LeaveCommandKind,
    id: Option<&str>,
    body: &Value,
    key: Option<&str>,
    timestamp: TimestampMillis,
) -> Result<Value, BusinessError>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    if kind == LeaveCommandKind::Preview {
        return preview::preview_leave(connection, workforce, body).await;
    }
    let code = kind.key_code().unwrap_or("COMMAND_KEY_REQUIRED");
    let raw_key = key.ok_or_else(|| invalid(code, "Idempotency-Key is required."))?;
    let command_key = CommandKey::new(raw_key)
        .map_err(|_| invalid("VALIDATION_FAILED", "Invalid idempotency key."))?;
    let required_id = match kind {
        LeaveCommandKind::Create | LeaveCommandKind::Preview => None,
        _ => Some(id.ok_or_else(|| invalid("VALIDATION_FAILED", "Leave id is required."))?),
    };
    let mut staff_g = staff();
    let mut route_g = route();
    let mut approval_g = approval();
    let mut evidence_g = evidence();
    let mut repository = PgLeaveCommand::new(connection, workforce);
    let result = match kind {
        LeaveCommandKind::Create => {
            create_leave(
                workforce,
                body,
                &command_key,
                &mut repository,
                &mut staff_g,
                &mut route_g,
                &mut approval_g,
                &mut evidence_g,
                timestamp,
            )
            .await
        }
        LeaveCommandKind::Edit => {
            save_or_submit_leave(
                workforce,
                required_id.unwrap(),
                body,
                &command_key,
                &mut repository,
                &mut staff_g,
                &mut route_g,
                &mut approval_g,
                &mut evidence_g,
                timestamp,
            )
            .await
        }
        LeaveCommandKind::Transition => {
            transition_leave(
                workforce,
                required_id.unwrap(),
                body,
                &command_key,
                &mut repository,
                &mut route_g,
                &mut approval_g,
                &mut evidence_g,
                timestamp,
            )
            .await
        }
        LeaveCommandKind::CancellationReview => {
            let approve = body.get("decision").and_then(Value::as_str) == Some("approve");
            decide_leave_cancellation(
                workforce,
                required_id.unwrap(),
                body,
                &command_key,
                approve,
                &mut repository,
                &mut approval_g,
                timestamp,
            )
            .await
        }
        LeaveCommandKind::Approve => {
            decide_leave(
                workforce,
                required_id.unwrap(),
                body,
                &command_key,
                true,
                &mut repository,
                &mut approval_g,
                &mut evidence_g,
                timestamp,
            )
            .await
        }
        LeaveCommandKind::Preview => unreachable!("preview handled above"),
    };
    result.map(write_result_json).map_err(map_tx)
}

fn write_result_json(result: LeaveWriteResult) -> Value {
    let mut value = json!({"id": result.id, "state": result.state, "version": result.version});
    if let Some(cancellation) = result.cancellation_state {
        value["cancellationState"] = json!(cancellation);
    }
    value
}

fn detail_json(view: &crate::application::leave::LeaveRequestView) -> Result<Value, BusinessError> {
    let mut value = serde_json::to_value(&view.request).map_err(|_| unavailable())?;
    let obj = value.as_object_mut().ok_or_else(unavailable)?;
    obj.insert(
        "approval".to_owned(),
        json!({
            "canView": view.approval.can_view,
            "canDecide": view.approval.can_decide,
            "canOverride": view.approval.can_override,
            "blockedReason": view.approval.blocked_reason,
        }),
    );
    obj.insert("permittedActions".to_owned(), json!(view.permitted_actions));
    Ok(value)
}


impl<S, R, A, E> LeaveRequestsBackend for PgLeaveRequestsBackend<S, R, A, E>
where
    S: LeaveStaffPort + 'static,
    R: LeaveRoutePort + 'static,
    A: ApplicationApprovalPort + 'static,
    E: LeaveEvidencePort + 'static,
{
    fn actor<'a>(
        &'a self,
        _host: &'a str,
        _holding_slug: &'a str,
        headers: &'a HeaderMap,
    ) -> LeaveFuture<'a, LeaveActor> {
        Box::pin(async move {
            let company = required_header(headers, CONTEXT_COMPANY)?;
            let user = required_header(headers, CONTEXT_USER)?;
            let assignment = required_header(headers, CONTEXT_ASSIGNMENT)?;
            let branch = unique_header(headers, WORKSPACE_BRANCH)?.map(str::to_owned);
            let department = unique_header(headers, WORKSPACE_DEPARTMENT)?.map(str::to_owned);
            if !self.pools.contains_key(&company) {
                return Err(missing_context());
            }
            Ok(LeaveActor {
                company,
                user,
                engagement: assignment,
                branch,
                department,
                evidence_reader: false,
            })
        })
    }

    fn detail<'a>(
        &'a self,
        _host: &'a str,
        _headers: &'a HeaderMap,
        actor: &'a LeaveActor,
        id: &'a str,
    ) -> LeaveFuture<'a, Option<Value>> {
        let pool = self.pool_for(&actor.company);
        let resolver = self.resolve_actor.clone();
        let approval = self.approval.clone();
        let actor = actor.clone();
        let id = id.to_owned();
        Box::pin(async move {
            let pool = pool?;
            let now = now_ms()?;
            let workforce = resolver(&actor, now)?;
            let timestamp = TimestampMillis::new(now);
            let unit = PgUnitOfWork::new(pool);
            let result = unit
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let approval = approval.clone();
                    let workforce = workforce.clone();
                    let id = id.clone();
                    Box::pin(async move {
                        detail_with(&approval, connection, &workforce, &id, timestamp)
                            .await
                            .map_err(PgTransactionError::Business)
                    })
                })
                .await
                .map_err(map_tx)?;
            Ok(Some(result))
        })
    }

    /// Unpaged `listOwnLeave` = summary history (same reader composition used).
    fn history<'a>(&'a self, actor: &'a LeaveActor) -> LeaveFuture<'a, Vec<Value>> {
        let pool = self.pool_for(&actor.company);
        let actor = actor.clone();
        Box::pin(async move {
            let pool = pool?;
            let query = LeaveSummaryQuery::try_new(&actor.company, &actor.user, now_ms()?)?;
            let reader = PgLeaveSummaryRead::new(pool);
            let summary = leave_summary(&reader, &query).await?;
            serde_json::to_value(summary.history)
                .map_err(|_| unavailable())?
                .as_array()
                .cloned()
                .ok_or_else(unavailable)
        })
    }

    fn command<'a>(
        &'a self,
        _host: &'a str,
        _headers: &'a HeaderMap,
        actor: &'a LeaveActor,
        kind: LeaveCommandKind,
        id: Option<&'a str>,
        body: &'a Value,
        key: Option<&'a str>,
    ) -> LeaveFuture<'a, Value> {
        let pool = self.pool_for(&actor.company);
        let resolver = self.resolve_actor.clone();
        let staff = self.staff.clone();
        let route = self.route.clone();
        let approval = self.approval.clone();
        let evidence = self.evidence.clone();
        let actor = actor.clone();
        let body = body.clone();
        let id = id.map(str::to_owned);
        let key = key.map(str::to_owned);
        Box::pin(async move {
            let pool = pool?;
            let now = now_ms()?;
            let workforce = resolver(&actor, now)?;
            let timestamp = TimestampMillis::new(now);
            let unit = PgUnitOfWork::new(pool);
            unit.run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                let staff = staff.clone();
                let route = route.clone();
                let approval = approval.clone();
                let evidence = evidence.clone();
                let workforce = workforce.clone();
                let body = body.clone();
                let id = id.clone();
                let key = key.clone();
                Box::pin(async move {
                    command_with(
                        &staff,
                        &route,
                        &approval,
                        &evidence,
                        connection,
                        &workforce,
                        kind,
                        id.as_deref(),
                        &body,
                        key.as_deref(),
                        timestamp,
                    )
                    .await
                    .map_err(PgTransactionError::Business)
                })
            })
            .await
            .map_err(map_tx)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::leave::NoLeaveEvidencePort;
    use erpx_platform_runtime_server::public::http_support::{HeaderValue, header};

    fn resolver(_actor: &LeaveActor, _now: i64) -> Result<WorkforceCommandActor, BusinessError> {
        Err(missing_context())
    }

    #[test]
    fn unknown_company_fails_closed_before_pool_use() {
        let backend = PgLeaveRequestsBackend::new(
            BTreeMap::new(),
            Arc::new(resolver),
            PgLeaveStaffPort::new,
            PgLeaveRoutePort::new,
            PgLeaveApprovalViewAdapter::new,
            || NoLeaveEvidencePort,
        );
        let actor = LeaveActor {
            company: "nope".into(),
            user: "u-1".into(),
            engagement: "e-1".into(),
            branch: None,
            department: None,
            evidence_reader: false,
        };
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(backend.history(&actor)).unwrap_err();
        assert_eq!(err.code, "LEAVE_CONTEXT_REQUIRED");
        let err = rt
            .block_on(backend.command(
                "acme.test",
                &HeaderMap::new(),
                &actor,
                LeaveCommandKind::Create,
                None,
                &json!({}),
                Some("k1"),
            ))
            .unwrap_err();
        assert_eq!(err.code, "LEAVE_CONTEXT_REQUIRED");
    }

    #[test]
    fn actor_headers_require_registered_company() {
        let backend = PgLeaveRequestsBackend::new(
            BTreeMap::new(),
            Arc::new(resolver),
            PgLeaveStaffPort::new,
            PgLeaveRoutePort::new,
            PgLeaveApprovalViewAdapter::new,
            || NoLeaveEvidencePort,
        );
        let mut headers = HeaderMap::new();
        headers.insert(CONTEXT_COMPANY, HeaderValue::from_static("acme-co"));
        headers.insert(CONTEXT_USER, HeaderValue::from_static("u-1"));
        headers.insert(CONTEXT_ASSIGNMENT, HeaderValue::from_static("e-1"));
        assert_eq!(headers.get(header::HOST).is_none(), true);
        let rt = tokio::runtime::Runtime::new().unwrap();
        let err = rt.block_on(backend.actor("acme.test", "acme", &headers)).unwrap_err();
        assert_eq!(err.code, "LEAVE_CONTEXT_REQUIRED");
    }

    #[test]
    fn write_result_uses_camel_cancellation_state() {
        let value = write_result_json(LeaveWriteResult {
            id: "l-1".into(),
            state: "cancelled".into(),
            cancellation_state: Some("approved".into()),
            version: 2,
        });
        assert_eq!(value["cancellationState"], "approved");
        assert!(value.get("cancellation_state").is_none());
    }

    #[test]
    fn available_requirement_dedupes_sources_and_sets() {
        let canonical = vec![
            ("set-1".to_owned(), "src-1".to_owned()),
            ("set-1".to_owned(), "src-2".to_owned()),
            ("set-2".to_owned(), "src-1".to_owned()),
        ];
        let requirement = available_requirement(&canonical, &[], true);
        assert_eq!(requirement.count, 2);
        assert_eq!(requirement.set_ids, vec!["set-1", "set-2"]);
        // Legacy sources count only when canonical attachments are off,
        // and never double-count a canonical source.
        let legacy = vec!["src-2".to_owned(), "src-3".to_owned()];
        let requirement = available_requirement(&canonical, &legacy, true);
        assert_eq!(requirement.count, 2);
        let requirement = available_requirement(&canonical, &legacy, false);
        assert_eq!(requirement.count, 3);
        assert_eq!(available_requirement(&[], &[], false).count, 0);
    }

    #[test]
    fn draft_set_ids_are_distinct_drafts_in_order() {
        let rows = vec![
            ("set-1".to_owned(), "draft".to_owned()),
            ("set-2".to_owned(), "bound".to_owned()),
            ("set-1".to_owned(), "draft".to_owned()),
            ("set-3".to_owned(), "draft".to_owned()),
        ];
        assert_eq!(draft_set_ids(&rows), vec!["set-1", "set-3"]);
        assert!(draft_set_ids(&[]).is_empty());
    }

    #[test]
    fn legacy_purpose_keeps_registered_and_defaults_others() {
        for purpose in LEAVE_EVIDENCE_PURPOSES {
            assert_eq!(legacy_purpose(purpose), purpose);
        }
        for purpose in ["evidence", "receipt", ""] {
            assert_eq!(legacy_purpose(purpose), "leave_supporting_photo");
        }
    }

    #[test]
    fn evidence_port_without_connection_fails_closed() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let mut port = PgLeaveEvidencePort::with_canonical_attachments(true);
        let error = rt
            .block_on(port.manifest(None, "company", "leave-1"))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_EVIDENCE_PORT_UNAVAILABLE");
        let mut port = PgLeaveEvidencePort::with_canonical_attachments(false);
        let error = rt
            .block_on(port.available(None, "leave-1", "medical_certificate"))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_EVIDENCE_PORT_UNAVAILABLE");
        // Bind is fail-closed even with a request shape: never freeze
        // draft sets without Files bind authorization.
        let sets = vec!["set-1".to_owned()];
        let request = crate::domain::leave::LeaveEvidenceBindRequest {
            company_id: "company",
            request_id: "leave-1",
            approval_instance_id: "approval-1",
            expected_version: 2,
            command_id: "key-1",
            draft_set_ids: &sets,
        };
        let mut port = PgLeaveEvidencePort::new();
        let error = rt.block_on(port.bind(None, &request)).unwrap_err();
        assert_eq!(error.code, "LEAVE_EVIDENCE_PORT_UNAVAILABLE");
    }

    #[test]
    fn approval_writes_and_recorded_decision_fail_closed_without_connection() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let mut adapter = PgLeaveApprovalViewAdapter::new();
        let route = LeaveRoute::default();
        let error = rt
            .block_on(adapter.open(
                None,
                "key-1",
                "leave",
                "leave-1",
                "owner",
                &route,
                1,
            ))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_APPROVAL_PORT_UNAVAILABLE");
        let error = rt
            .block_on(adapter.prepare_decision(
                None, "key-1", "leave", "leave-1", true, "ok", 2, false,
            ))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_APPROVAL_PORT_UNAVAILABLE");
        let error = rt
            .block_on(adapter.apply_decision(
                None, "key-1", "leave", "leave-1", true, "ok", 2, false,
            ))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_APPROVAL_PORT_UNAVAILABLE");
        let error = rt
            .block_on(adapter.close(None, "key-1", "leave", "leave-1", "cancel", 2))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_APPROVAL_PORT_UNAVAILABLE");
        // Recorded decision is a real read: no connection fails closed
        // instead of answering a fabricated `false`.
        let mut adapter = PgLeaveApprovalViewAdapter::new();
        let error = rt
            .block_on(ApplicationApprovalPort::recorded_decision(
                &mut adapter,
                None,
                "company",
                "leave-1",
                "owner",
            ))
            .unwrap_err();
        assert_eq!(error.code, "LEAVE_APPROVAL_PORT_UNAVAILABLE");
    }
}
