//! Calendar read service over the allow-listed `wp_cal_read_*` PostgreSQL
//! facts.
//!
//! The service is bound to one Holding connection and one verified actor,
//! mirroring the Work Projection read-tail port
//! (`modules/work-projection/server/src/application/calendar_read_tail.rs`):
//! every method executes exactly one allow-listed kind through
//! [`crate::adapters::calendar_read_pg::execute_calendar_read`] and returns
//! the row shape the retained TypeScript facts already consume. No SQL, no
//! pool and no session resolution live here.
//!
//! [`CalendarService::read`] is the dispatch the calendar HTTP backend
//! consumes. Transport validation (query schema, availability bounds,
//! hierarchy page bounds) already happened in
//! `crate::adapters::calendar_http`; access computation, the 17 layer list
//! reads, purchase-controls filtering and `canonicalDestinationLinks`
//! rewriting still belong to the retained TypeScript `calendarData`, whose
//! layer SELECT sets have no `wp_cal_read_*` kind
//! (`docs` census: "building blocks, not a `calendarData` implementation").
//! Until those list facts are ported as kinds, every read kind fails closed
//! with `CALENDAR_DATA_UNAVAILABLE` instead of returning partial data; the
//! typed helpers below are the proven building blocks those layer ports
//! compose. Slice 1 announcement writes dispatch in this service
//! (`write_announcement`), as do the Slice 2 invitation responses
//! (`write_appointment_invitation`); every other write stays with the
//! retained TypeScript `calendarCommand` handler.
use crate::adapters::calendar_http::{CalendarHttpReadReply, CalendarReadKind};
use crate::adapters::calendar_read_pg::{
    CalendarReadCommand, READ_01, READ_03, READ_12, READ_23, READ_37, READ_38, READ_42, READ_53,
    READ_60, READ_61, READ_62, READ_63, READ_64, READ_66, READ_68, READ_69, execute_calendar_read,
};
use crate::adapters::calendar_write_pg::{
    CalendarNode, WriteError, announcement_dates, announcement_status, announcement_upsert,
    appointment_version_bump, attendee_reminder_update, attendee_response_update, history_insert,
    occurrence_response_upsert, publish_calendar_notice, reminder_delivery_delete, replay_receipt,
    role_allows, write_command_receipt,
};
use crate::domain::calendar_command::{
    AnnouncementStatus, AppointmentScope, CalendarCommandKind, CalendarCommandReceipt,
};
use crate::domain::calendar_recurrence::{RecurrenceRule, occurrence_key_matches};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use std::sync::Arc;

/// Verified work actor the calendar reads and Slice 1/2 writes are
/// scoped to. `branch_id` / `department_id` are the selected
/// workspace lineage (the access root is department, else branch, else
/// company); the HTTP header actor port cannot supply them and leaves
/// both `None`, and likewise leaves the IAM authority facts `None` /
/// empty, so a header-resolved actor cannot pass the manual purchase
/// boundary's currentness plans. The session-backed port supplies the
/// full fact set from the verified `AuthorizedWorkContext`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CalendarActor {
    pub company_id: String,
    pub user_id: String,
    pub branch_id: Option<String>,
    pub department_id: Option<String>,
    /// Selected assignment identity (`WorkContext.assignmentId`).
    pub assignment_id: Option<String>,
    /// Selected role (`WorkContext.role`).
    pub role: Option<String>,
    /// `authority.assignmentVersion` when the actor carries verified
    /// authority facts.
    pub assignment_version: Option<i64>,
    /// `iam.roleRevision` snapshot.
    pub role_revision: Option<i64>,
    /// `iam.identityVersion` snapshot.
    pub identity_version: Option<i64>,
    /// `iam.emergencyUntil` snapshot.
    pub emergency_until: Option<i64>,
    /// `authority.sessionId` when authority facts are present.
    pub session_id: Option<String>,
    /// `authority.revision` when authority facts are present.
    pub revision: Option<i64>,
    /// Effective permission snapshot (`iam.permissions`).
    pub permissions: Vec<String>,
    /// Retained beta-workspace gate fact.
    pub beta: bool,
    /// Whether the actor carries verified authority facts, selecting
    /// the `WP_RD_CALENDAR_ACTOR_SCOPE_CONTEXT` plan over the plain
    /// scope plan in the purchase boundary.
    pub authority: bool,
    /// `iam.hrAppointmentVersion` snapshot (Slice 2 reminder capture).
    pub hr_appointment_version: Option<i64>,
    /// Registered Holding id, when the actor port proves one.
    pub holding_id: Option<String>,
    /// Holding slug stamped by the session port (its own registered
    /// slug); omitted by ports that cannot prove one.
    pub holding_slug: Option<String>,
    /// Holding name snapshot member; no current port proves one.
    pub holding_name: Option<String>,
    /// Reminder-snapshot `name` member; no current port proves one.
    pub snapshot_name: Option<String>,
    /// Reminder-snapshot `email` member; no current port proves one.
    pub snapshot_email: Option<String>,
    /// Reminder-snapshot `scope` object as serialized JSON text; no
    /// current port proves one.
    pub snapshot_scope_json: Option<String>,
    /// Selected assignment scope kind (`holding`/`branch`/`department`).
    pub assignment_scope: Option<String>,
    /// Reminder-snapshot `inherited` member; no current port proves one.
    pub snapshot_inherited: Option<bool>,
    /// Enabled module ids (`WorkContext.modules`).
    pub modules: Vec<String>,
}

impl CalendarActor {
    pub fn valid(&self) -> bool {
        !self.company_id.is_empty() && !self.user_id.is_empty()
    }

    /// Retained `hasPermission` for the Slice 1 permission: the
    /// snapshot list when present, else the catalogued built-in roles
    /// for `calendar.announcements.publish` (`holding_owner`,
    /// `hr_admin`, `people_manager`, `operations_manager`). The
    /// database `iam_role_allows` half still gates every command.
    pub fn has_permission(&self, permission: &str) -> bool {
        if self.permissions.contains(&permission.to_owned()) {
            return true;
        }
        if !self.permissions.is_empty() {
            return false;
        }
        permission == "calendar.announcements.publish"
            && matches!(
                self.role.as_deref(),
                Some("holding_owner" | "hr_admin" | "people_manager" | "operations_manager")
            )
    }
}

/// Fail-closed code for a write whose owner facts are not bound.
/// Mirrors the read service's `CALENDAR_DATA_UNAVAILABLE` discipline.
pub fn command_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "CALENDAR_COMMAND_UNAVAILABLE",
        "The native calendar command is not available.",
    )
}

fn write_err(error: WriteError) -> BusinessError {
    match error {
        PgTransactionError::Business(business) => business,
        PgTransactionError::Persistence(_) => command_unavailable(),
    }
}

/// Retained `fail()` default: 403 `CALENDAR_FORBIDDEN`.
fn forbidden(message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::Forbidden, "CALENDAR_FORBIDDEN", message)
}

fn conflict(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::Conflict, code, message)
}

fn not_found(message: &'static str) -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", message)
}

fn invalid_action() -> BusinessError {
    BusinessError::invalid(
        "INVALID_CALENDAR_ACTION",
        "Use an action for this calendar resource.",
    )
}

/// Retained dispatch invitation gate (`INVITATION_UNAVAILABLE`, 403).
fn invitation_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "INVITATION_UNAVAILABLE",
        "This invitation is unavailable.",
    )
}

fn occurrence_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "OCCURRENCE_NOT_FOUND",
        "This occurrence is unavailable.",
    )
}

/// Retained `expected(actual, supplied)`: an absent supplied version
/// never equals the stored version.
fn expected(actual: i64, supplied: Option<i64>) -> Result<(), BusinessError> {
    if Some(actual) == supplied {
        Ok(())
    } else {
        Err(conflict(
            "VERSION_CONFLICT",
            "This record changed. Refresh before trying again.",
        ))
    }
}

/// Organization scope for one actor: the retained node list plus the
/// descendant scope ids of the selected workspace root. Staff facts
/// are not computed: the retained access shape carries them only for
/// appointment lifecycle arms (Slice 3+); the Slice 2 invitation arms
/// run `access()` for its beta/node-limit gates and use nothing else.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarAccess {
    pub nodes: Vec<CalendarNode>,
    pub scope_ids: Vec<String>,
}

/// Retained `descendants(nodes, root)` from
/// `domain/calendar/access.ts`, insertion order preserved.
pub fn descendants(nodes: &[CalendarNode], root: &str) -> Vec<String> {
    let mut found: Vec<String> = vec![root.to_owned()];
    loop {
        let before = found.len();
        for node in nodes {
            if let Some(parent) = &node.parent_id
                && found.contains(parent)
                && !found.contains(&node.id)
            {
                found.push(node.id.clone());
            }
        }
        if found.len() == before {
            break;
        }
    }
    found
}

/// Retained `withinScope`: the record placement resolves to a node in
/// the actor's scope ids (department, else branch, else company).
pub fn within_scope(access: &CalendarAccess, company_id: &str, branch: Option<&str>, department: Option<&str>) -> bool {
    let target = department.or(branch).unwrap_or(company_id);
    access.scope_ids.iter().any(|id| id == target)
}

fn json_text(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".to_owned())
}

/// The retained receipt fingerprint: SHA-256 over the
/// `JSON.stringify` of `{actor, assignment, role, authority, company,
/// branch, department, operation, recordId, input}`, with absent
/// members omitted exactly as `JSON.stringify` drops `undefined`.
fn command_fingerprint(actor: &CalendarActor, operation: &str, record_id: &str, kind: &CalendarCommandKind) -> String {
    let mut fields = vec![format!("\"actor\":{}", json_text(&actor.user_id))];
    if let Some(assignment) = &actor.assignment_id {
        fields.push(format!("\"assignment\":{}", json_text(assignment)));
    }
    if let Some(role) = &actor.role {
        fields.push(format!("\"role\":{}", json_text(role)));
    }
    if actor.authority {
        let mut authority = Vec::new();
        if let Some(session) = &actor.session_id {
            authority.push(format!("\"sessionId\":{}", json_text(session)));
        }
        if let Some(revision) = actor.revision {
            authority.push(format!("\"revision\":{revision}"));
        }
        if let Some(version) = actor.assignment_version {
            authority.push(format!("\"assignmentVersion\":{version}"));
        }
        fields.push(format!("\"authority\":{{{}}}", authority.join(",")));
    }
    fields.push(format!("\"company\":{}", json_text(&actor.company_id)));
    if let Some(branch) = &actor.branch_id {
        fields.push(format!("\"branch\":{}", json_text(branch)));
    }
    if let Some(department) = &actor.department_id {
        fields.push(format!("\"department\":{}", json_text(department)));
    }
    fields.push(format!("\"operation\":{}", json_text(operation)));
    fields.push(format!("\"recordId\":{}", json_text(record_id)));
    fields.push(format!("\"input\":{}", kind.fingerprint_input_json()));
    let source = format!("{{{}}}", fields.join(","));
    Sha256::digest(source.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The retained `authority_json` receipt member:
/// `{role, assignmentId, iam, ...authority, companyId, branchId,
/// departmentId}` with absent members omitted.
fn authority_json(actor: &CalendarActor) -> String {
    let mut fields = Vec::new();
    if let Some(role) = &actor.role {
        fields.push(format!("\"role\":{}", json_text(role)));
    }
    if let Some(assignment) = &actor.assignment_id {
        fields.push(format!("\"assignmentId\":{}", json_text(assignment)));
    }
    let mut iam = Vec::new();
    if let Some(identity) = actor.identity_version {
        iam.push(format!("\"identityVersion\":{identity}"));
    }
    if let Some(revision) = actor.role_revision {
        iam.push(format!("\"roleRevision\":{revision}"));
    }
    if let Some(emergency) = actor.emergency_until {
        iam.push(format!("\"emergencyUntil\":{emergency}"));
    }
    if !iam.is_empty() {
        fields.push(format!("\"iam\":{{{}}}", iam.join(",")));
    }
    if actor.authority {
        if let Some(session) = &actor.session_id {
            fields.push(format!("\"sessionId\":{}", json_text(session)));
        }
        if let Some(revision) = actor.revision {
            fields.push(format!("\"revision\":{revision}"));
        }
        if let Some(version) = actor.assignment_version {
            fields.push(format!("\"assignmentVersion\":{version}"));
        }
    }
    fields.push(format!("\"companyId\":{}", json_text(&actor.company_id)));
    if let Some(branch) = &actor.branch_id {
        fields.push(format!("\"branchId\":{}", json_text(branch)));
    }
    if let Some(department) = &actor.department_id {
        fields.push(format!("\"departmentId\":{}", json_text(department)));
    }
    format!("{{{}}}", fields.join(","))
}

/// The native reader cannot yet prove a read kind (layer list facts are not
/// ported as `wp_cal_read_*` kinds). Fails closed 503, never partial data.
pub fn data_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "CALENDAR_DATA_UNAVAILABLE",
        "The native calendar reader is not available.",
    )
}

fn invalid_row() -> BusinessError {
    BusinessError::invalid(
        "WORK_CALENDAR_READ_INVALID",
        "The native calendar read returned an unexpected row.",
    )
}

const BANGKOK_OFFSET_MS: i64 = 7 * 3_600_000;
const DAY_MS: i64 = 86_400_000;

/// Retained `calendarTodayAt(now, "Asia/Bangkok")` default: the Bangkok
/// calendar date (`YYYY-MM-DD`) for an epoch-ms instant. Asia/Bangkok is a
/// fixed UTC+07:00 zone in the modern tz database, so the conversion is a
/// pure offset plus civil-date arithmetic (no tz lookup to drift).
pub fn bangkok_today(now_ms: i64) -> String {
    let days = now_ms.saturating_add(BANGKOK_OFFSET_MS).div_euclid(DAY_MS);
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Days since 1970-01-01 to a proleptic Gregorian `(year, month, day)`
/// (Howard Hinnant's `civil_from_days`, euclidean division throughout).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days.saturating_add(719_468);
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let mut year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    if month <= 2 {
        year += 1;
    }
    (year, month, day)
}

fn row_version(row: &Value) -> Result<i64, BusinessError> {
    row.get("version")
        .and_then(Value::as_i64)
        .ok_or_else(|| BusinessError::invalid(
            "WORK_CALENDAR_READ_INVALID",
            "The native calendar read returned an unexpected row.",
        ))
}

fn row_status_text(row: &Value) -> Result<&str, BusinessError> {
    row.get("status")
        .and_then(Value::as_str)
        .ok_or_else(|| BusinessError::invalid(
            "WORK_CALENDAR_READ_INVALID",
            "The native calendar read returned an unexpected row.",
        ))
}

fn announcement_status_text(row: &Value) -> Result<&str, BusinessError> {
    row_status_text(row)
}

/// Naive UTC `YYYY-MM-DD HH:MM:SS` rendering of an epoch-ms instant,
/// for the `wp_cal_read_01` local-time binds.
fn utc_timestamp_text(epoch_ms: i64) -> String {
    let days = epoch_ms.div_euclid(DAY_MS);
    let remainder = epoch_ms.rem_euclid(DAY_MS);
    let (year, month, day) = civil_from_days(days);
    let hour = remainder / 3_600_000;
    let minute = (remainder % 3_600_000) / 60_000;
    let second = (remainder % 60_000) / 1000;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}")
}

/// Scoped calendar reads bound to one transaction, one actor and one clock.
pub struct CalendarService<'a> {
    connection: &'a mut PgConnection,
    actor: CalendarActor,
    clock: Arc<dyn Clock + Send + Sync>,
}

impl<'a> CalendarService<'a> {
    pub fn new(
        connection: &'a mut PgConnection,
        actor: CalendarActor,
        clock: Arc<dyn Clock + Send + Sync>,
    ) -> Self {
        Self {
            connection,
            actor,
            clock,
        }
    }

    pub fn actor(&self) -> &CalendarActor {
        &self.actor
    }

    /// Retained Bangkok today default for `date: None` queries and the
    /// published-announcements day, at the service clock.
    pub fn today(&self) -> String {
        bangkok_today(self.clock.now().get())
    }

    /// Backend dispatch for one transport-validated read kind. Every kind
    /// still fails closed: the layer/availability/hierarchy/published list
    /// SELECT sets have no `wp_cal_read_*` kind, so no partial calendar may
    /// be returned. The typed helpers below are implemented today.
    pub async fn read(
        &mut self,
        _kind: CalendarReadKind,
    ) -> Result<CalendarHttpReadReply, BusinessError> {
        Err(data_unavailable())
    }

    async fn read_kind(
        &mut self,
        kind: &'static str,
        values: Vec<Value>,
    ) -> Result<Value, BusinessError> {
        let command = CalendarReadCommand {
            kind,
            values: &values,
            company_id: &self.actor.company_id,
        };
        execute_calendar_read(&mut *self.connection, &command).await
    }

    /// Retained organization scope for this actor (nodes + descendant
    /// scope ids). The beta gate and the 5000-node calendar limit fail
    /// before any row is read, exactly as in `calendarAccess`.
    pub async fn access(&mut self) -> Result<CalendarAccess, BusinessError> {
        if self.actor.beta {
            return Err(forbidden("Calendar is unavailable in this workspace."));
        }
        let nodes =
            crate::adapters::calendar_write_pg::organization_nodes(&mut *self.connection, &self.actor.company_id)
                .await
                .map_err(write_err)?;
        if nodes.len() > 5000 {
            return Err(BusinessError::invalid(
                "CALENDAR_LIMIT",
                "This organization exceeds the calendar navigation limit.",
            ));
        }
        let root = self
            .actor
            .department_id
            .as_deref()
            .or(self.actor.branch_id.as_deref())
            .unwrap_or(&self.actor.company_id);
        let scope_ids = descendants(&nodes, root);
        Ok(CalendarAccess { nodes, scope_ids })
    }

    /// Retained `requirePlacement`: the record's placement must land
    /// inside the selected workspace scope.
    pub fn require_placement(
        access: &CalendarAccess,
        company_id: &str,
        branch: Option<&str>,
        department: Option<&str>,
    ) -> Result<(), BusinessError> {
        if within_scope(access, company_id, branch, department) {
            Ok(())
        } else {
            Err(forbidden("This record is outside the selected workspace."))
        }
    }

    /// Retained `needPermission`: snapshot permission plus the current
    /// database role check, else 403 `PERMISSION_REQUIRED`.
    pub async fn need_permission(&mut self, permission: &str) -> Result<(), BusinessError> {
        let denied = || {
            BusinessError::new(
                FailureKind::Forbidden,
                "PERMISSION_REQUIRED",
                "Your selected role cannot perform this action.",
            )
        };
        if !self.actor.has_permission(permission) {
            return Err(denied());
        }
        let allowed = role_allows(
            &mut *self.connection,
            self.actor.role.as_deref(),
            &self.actor.company_id,
            permission,
        )
        .await
        .map_err(write_err)?;
        if allowed {
            Ok(())
        } else {
            Err(denied())
        }
    }

    /// One announcement row by id (`wp_cal_read_23` / `wp_cal_read_53`,
    /// the retained reschedule/status and save reads share one SQL
    /// shape), or `None` outside the actor's Company.
    pub async fn announcement_row(
        &mut self,
        announcement_id: &str,
        read_kind: &'static str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(
                read_kind,
                vec![json!(announcement_id), json!(self.actor.company_id)],
            )
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }

    /// Slice 1 dispatch: `announcement.save`, `announcement.reschedule`
    /// and `announcement.status`, in the retained order — receipt
    /// replay first, then access, then the per-action branch, the
    /// `write57` history row, and finally the transactional receipt
    /// commit shared with the other workflows. The caller owns the
    /// transaction (and, outside disabled purchase mode, the manual
    /// purchase boundary that wraps this method).
    pub async fn write_announcement(
        &mut self,
        kind: &CalendarCommandKind,
        key: &str,
    ) -> Result<CalendarCommandReceipt, BusinessError> {
        let operation = kind.operation();
        let record_id = kind.record_id(key);
        let now = self.clock.now().get();
        let actor = self.actor.clone();
        let fingerprint = command_fingerprint(&actor, &operation, &record_id, kind);
        if let Some(receipt) = self.stored_receipt(key, &fingerprint).await? {
            return Ok(receipt);
        }
        let access = self.access().await?;
        let result = match kind {
            CalendarCommandKind::AnnouncementSave {
                id,
                expected_version,
                audience_id,
                title,
                content,
                start_date,
                end_date,
            } => {
                self.need_permission("calendar.announcements.publish").await?;
                let old = match id {
                    Some(id) => self.announcement_row(id, READ_53).await?,
                    None => None,
                };
                if id.is_some() && old.is_none() {
                    return Err(not_found("Announcement not found."));
                }
                let mut status = "draft";
                let mut version = 1i64;
                let mut created_by = actor.user_id.as_str();
                let mut created_at = now;
                if let Some(old) = &old {
                    Self::require_placement(
                        &access,
                        &actor.company_id,
                        old.get("branch_id").and_then(Value::as_str),
                        old.get("department_id").and_then(Value::as_str),
                    )?;
                    expected(row_version(old)?, *expected_version)?;
                    status = announcement_status_text(old)?;
                    version = row_version(old)? + 1;
                    created_by = old
                        .get("created_by")
                        .and_then(Value::as_str)
                        .unwrap_or(&actor.user_id);
                    created_at = old.get("created_at").and_then(Value::as_i64).unwrap_or(now);
                }
                let audience = access
                    .nodes
                    .iter()
                    .find(|node| {
                        node.id == *audience_id
                            && matches!(node.kind.as_str(), "company" | "branch" | "department")
                    })
                    .filter(|node| access.scope_ids.contains(&node.id));
                let Some(audience) = audience else {
                    return Err(forbidden(
                        "Choose an audience inside the selected workspace.",
                    ));
                };
                let branch = if audience.kind == "branch" {
                    Some(audience.id.as_str())
                } else {
                    audience.branch_id.as_deref()
                };
                let department = if audience.kind == "department" {
                    Some(audience.id.as_str())
                } else {
                    None
                };
                announcement_upsert(
                    &mut *self.connection,
                    &record_id,
                    &actor.company_id,
                    branch,
                    department,
                    title,
                    content,
                    start_date,
                    end_date,
                    status,
                    version,
                    created_by,
                    created_at,
                    now,
                )
                .await
                .map_err(write_err)?;
                CalendarCommandReceipt {
                    id: record_id.clone(),
                    version,
                    status: status.to_owned(),
                    warnings: Vec::new(),
                }
            }
            CalendarCommandKind::AnnouncementReschedule {
                id,
                expected_version,
                start_date,
                end_date,
            } => {
                self.need_permission("calendar.announcements.publish").await?;
                let Some(old) = self.announcement_row(id, READ_23).await? else {
                    return Err(not_found("Announcement not found."));
                };
                Self::require_placement(
                    &access,
                    &actor.company_id,
                    old.get("branch_id").and_then(Value::as_str),
                    old.get("department_id").and_then(Value::as_str),
                )?;
                expected(row_version(&old)?, Some(*expected_version))?;
                let status = announcement_status_text(&old)?;
                if !matches!(status, "draft" | "published") {
                    return Err(conflict(
                        "INVALID_TRANSITION",
                        "Only active announcements can be rescheduled.",
                    ));
                }
                announcement_dates(
                    &mut *self.connection,
                    start_date,
                    end_date,
                    now,
                    id,
                    &actor.company_id,
                )
                .await
                .map_err(write_err)?;
                CalendarCommandReceipt {
                    id: id.clone(),
                    version: row_version(&old)? + 1,
                    status: status.to_owned(),
                    warnings: Vec::new(),
                }
            }
            CalendarCommandKind::AnnouncementStatus {
                id,
                expected_version,
                status: wanted,
            } => {
                self.need_permission("calendar.announcements.publish").await?;
                let Some(old) = self.announcement_row(id, READ_23).await? else {
                    return Err(not_found("Announcement not found."));
                };
                Self::require_placement(
                    &access,
                    &actor.company_id,
                    old.get("branch_id").and_then(Value::as_str),
                    old.get("department_id").and_then(Value::as_str),
                )?;
                expected(row_version(&old)?, Some(*expected_version))?;
                let current = announcement_status_text(&old)?;
                if current == wanted.as_str()
                    || (*wanted == AnnouncementStatus::Withdrawn && current != "published")
                {
                    return Err(conflict(
                        "INVALID_TRANSITION",
                        "This announcement cannot make that transition.",
                    ));
                }
                announcement_status(
                    &mut *self.connection,
                    wanted.as_str(),
                    now,
                    id,
                    &actor.company_id,
                )
                .await
                .map_err(write_err)?;
                CalendarCommandReceipt {
                    id: id.clone(),
                    version: row_version(&old)? + 1,
                    status: wanted.as_str().to_owned(),
                    warnings: Vec::new(),
                }
            }
            _ => return Err(invalid_action()),
        };
        self.finish_command(kind, key, &operation, &record_id, &fingerprint, result, now)
            .await
    }

    /// Replay probe shared by both write families: a stored receipt
    /// for this key returns verbatim (hash mismatch is a conflict);
    /// no stored receipt is `None` and the dispatch runs.
    async fn stored_receipt(
        &mut self,
        key: &str,
        fingerprint: &str,
    ) -> Result<Option<CalendarCommandReceipt>, BusinessError> {
        let Some(stored) = replay_receipt(&mut *self.connection, key)
            .await
            .map_err(write_err)?
        else {
            return Ok(None);
        };
        if stored.request_hash != fingerprint {
            return Err(conflict(
                "IDEMPOTENCY_CONFLICT",
                "This command key belongs to a different request.",
            ));
        }
        let receipt: CalendarCommandReceipt =
            serde_json::from_str(&stored.result_json).map_err(|_| {
                conflict(
                    "COLLABORATION_RECEIPT_INVALID",
                    "The stored receipt is unavailable.",
                )
            })?;
        Ok(Some(receipt))
    }

    /// Retained shared tail (`write57` history row, then the
    /// transactional receipt commit). The history source is the
    /// action prefix (`announcement` / `appointment`).
    #[allow(clippy::too_many_arguments)]
    async fn finish_command(
        &mut self,
        kind: &CalendarCommandKind,
        key: &str,
        operation: &str,
        record_id: &str,
        fingerprint: &str,
        result: CalendarCommandReceipt,
        now: i64,
    ) -> Result<CalendarCommandReceipt, BusinessError> {
        let actor = self.actor.clone();
        let source = kind.action().split('.').next().unwrap_or(kind.action());
        history_insert(
            &mut *self.connection,
            key,
            &actor.company_id,
            source,
            record_id,
            &kind.history_action(),
            &actor.user_id,
            result.version,
            now,
        )
        .await
        .map_err(write_err)?;
        let result_json = serde_json::to_string(&result).map_err(|_| {
            conflict(
                "COLLABORATION_RECEIPT_INVALID",
                "The owner result could not be encoded.",
            )
        })?;
        write_command_receipt(
            &mut *self.connection,
            key,
            operation,
            &actor.user_id,
            actor.assignment_id.as_deref().unwrap_or_default(),
            fingerprint,
            record_id,
            &result_json,
            &authority_json(&actor),
            result.version,
            now,
        )
        .await
        .map_err(write_err)?;
        Ok(result)
    }

    /// Slice 2 dispatch: `appointment.respond` and
    /// `appointment.reminder.set`, in the retained order — receipt
    /// replay first, then access, then the per-action branch, the
    /// `write57` history row, and the shared receipt commit. Neither
    /// action enforces `expectedVersion`: its receipt version is
    /// always the stored row version + 1. One `now` per dispatch
    /// (the Slice 1 clock deviation the retained TS tail inherits).
    pub async fn write_appointment_invitation(
        &mut self,
        kind: &CalendarCommandKind,
        key: &str,
    ) -> Result<CalendarCommandReceipt, BusinessError> {
        let operation = kind.operation();
        let record_id = kind.record_id(key);
        let now = self.clock.now().get();
        let actor = self.actor.clone();
        let fingerprint = command_fingerprint(&actor, &operation, &record_id, kind);
        if let Some(receipt) = self.stored_receipt(key, &fingerprint).await? {
            return Ok(receipt);
        }
        let _access = self.access().await?;
        let result = match kind {
            CalendarCommandKind::AppointmentRespond {
                id,
                response,
                occurrence_id,
                scope,
                ..
            } => {
                let Some(row) = self.appointment_row_with(id, READ_37).await? else {
                    return Err(not_found("Meeting unavailable."));
                };
                if row_status_text(&row)? != "scheduled" {
                    return Err(not_found("Meeting unavailable."));
                }
                let attendance = self.attendance_row(id, &actor.user_id).await?;
                let unavailable = match &attendance {
                    None => true,
                    Some(attendance) => {
                        attendance.get("attendance").and_then(Value::as_str)
                            == Some("organizer")
                    }
                };
                if unavailable {
                    return Err(invitation_unavailable());
                }
                let series = self.series_row(id).await?;
                if *scope == AppointmentScope::Single && let Some(occurrence) = occurrence_id {
                    let Some(series) = series else {
                        return Err(BusinessError::new(
                            FailureKind::NotFound,
                            "OCCURRENCE_NOT_FOUND",
                            "This meeting does not repeat.",
                        ));
                    };
                    self.assert_occurrence(&row, &series, occurrence).await?;
                    occurrence_response_upsert(
                        &mut *self.connection,
                        &actor.company_id,
                        id,
                        occurrence,
                        &actor.user_id,
                        response.as_str(),
                        now,
                    )
                    .await
                    .map_err(write_err)?;
                } else {
                    attendee_response_update(
                        &mut *self.connection,
                        response.as_str(),
                        now,
                        &actor.company_id,
                        id,
                        &actor.user_id,
                    )
                    .await
                    .map_err(write_err)?;
                }
                appointment_version_bump(
                    &mut *self.connection,
                    now,
                    id,
                    &actor.company_id,
                )
                .await
                .map_err(write_err)?;
                let result = CalendarCommandReceipt {
                    id: id.clone(),
                    version: row_version(&row)? + 1,
                    status: row_status_text(&row)?.to_owned(),
                    warnings: Vec::new(),
                };
                let organizer = self.organizer_row(id).await?;
                let users: Vec<String> = organizer
                    .and_then(|row| {
                        row.get("user_id")
                            .and_then(Value::as_str)
                            .map(str::to_owned)
                    })
                    .into_iter()
                    .collect();
                self.calendar_notice(
                    id,
                    result.version,
                    &format!("response:{}:{key}", actor.user_id),
                    &format!("Meeting response: {}", response.as_str()),
                    &users,
                    now,
                )
                .await?;
                result
            }
            CalendarCommandKind::AppointmentReminderSet { id, minutes, .. } => {
                let Some(row) = self.appointment_row_with(id, READ_37).await? else {
                    return Err(not_found("Meeting unavailable."));
                };
                if row_status_text(&row)? != "scheduled" {
                    return Err(not_found("Meeting unavailable."));
                }
                let changed = attendee_reminder_update(
                    &mut *self.connection,
                    *minutes,
                    &actor.company_id,
                    id,
                    &actor.user_id,
                )
                .await
                .map_err(write_err)?;
                if changed.is_none() {
                    return Err(invitation_unavailable());
                }
                reminder_delivery_delete(
                    &mut *self.connection,
                    &actor.company_id,
                    id,
                    &actor.user_id,
                )
                .await
                .map_err(write_err)?;
                appointment_version_bump(
                    &mut *self.connection,
                    now,
                    id,
                    &actor.company_id,
                )
                .await
                .map_err(write_err)?;
                CalendarCommandReceipt {
                    id: id.clone(),
                    version: row_version(&row)? + 1,
                    status: row_status_text(&row)?.to_owned(),
                    warnings: Vec::new(),
                }
            }
            _ => return Err(invalid_action()),
        };
        self.finish_command(kind, key, &operation, &record_id, &fingerprint, result, now)
            .await
    }

    /// Retained `calendarNotice`: no users means no inbox event at
    /// all; the actor is filtered out of the recipients.
    async fn calendar_notice(
        &mut self,
        appointment_id: &str,
        version: i64,
        kind: &str,
        preview: &str,
        users: &[String],
        now: i64,
    ) -> Result<(), BusinessError> {
        if users.is_empty() {
            return Ok(());
        }
        let recipients: Vec<String> = users
            .iter()
            .filter(|user| **user != self.actor.user_id)
            .cloned()
            .collect();
        publish_calendar_notice(
            &mut *self.connection,
            &self.actor.company_id,
            &format!("calendar:{appointment_id}:{version}:{kind}"),
            appointment_id,
            version,
            &self.actor.user_id,
            preview,
            &recipients,
            now,
        )
        .await
        .map_err(write_err)
    }

    /// Retained `assertOccurrence` for the single supplied key: the
    /// pure membership test, then the key validated through
    /// PostgreSQL `AT TIME ZONE` (`wp_cal_read_68`). A nonexistent
    /// local time shifts under PostgreSQL instead of throwing as it
    /// does under Intl — the accepted Slice 2 deviation (the default
    /// Asia/Bangkok zone has no DST).
    async fn assert_occurrence(
        &mut self,
        appointment: &Value,
        series: &Value,
        key: &str,
    ) -> Result<(), BusinessError> {
        let starts_at = appointment
            .get("starts_at")
            .and_then(Value::as_i64)
            .ok_or_else(invalid_row)?;
        let ends_at = appointment
            .get("ends_at")
            .and_then(Value::as_i64)
            .ok_or_else(invalid_row)?;
        let timezone = appointment
            .get("timezone")
            .and_then(Value::as_str)
            .ok_or_else(invalid_row)?;
        let rule = RecurrenceRule::from_series_row(series).ok_or_else(invalid_row)?;
        let (start_local, end_local) = self
            .local_start_end(starts_at, ends_at, timezone)
            .await?;
        if !occurrence_key_matches(&start_local, &end_local, &rule, key) {
            return Err(occurrence_not_found());
        }
        self.interval_bounds(key, key, timezone).await?;
        Ok(())
    }

    /// Local `YYYY-MM-DDTHH:MM` renderings of two instants in
    /// `timezone` (`wp_cal_read_01`): the instant binds travel as UTC
    /// timestamps through the `AT TIME ZONE 'UTC'` leg, then render
    /// in the appointment zone.
    pub async fn local_start_end(
        &mut self,
        starts_at: i64,
        ends_at: i64,
        timezone: &str,
    ) -> Result<(String, String), BusinessError> {
        let start_utc = utc_timestamp_text(starts_at);
        let end_utc = utc_timestamp_text(ends_at);
        let result = self
            .read_kind(
                READ_01,
                vec![
                    json!(start_utc),
                    json!(timezone),
                    json!(end_utc),
                    json!(timezone),
                    json!(start_utc),
                    json!("UTC"),
                    json!(timezone),
                    json!(end_utc),
                    json!("UTC"),
                    json!(timezone),
                ],
            )
            .await?;
        let start_local = result
            .get("start_local")
            .and_then(Value::as_str)
            .ok_or_else(invalid_row)?
            .to_owned();
        let end_local = result
            .get("end_local")
            .and_then(Value::as_str)
            .ok_or_else(invalid_row)?
            .to_owned();
        Ok((start_local, end_local))
    }

    /// `calendar-index-facts.ts::read2` bounds: local `from`/`to` wall times
    /// in `timezone` to epoch milliseconds (`wp_cal_read_68`).
    pub async fn interval_bounds(
        &mut self,
        from: &str,
        to: &str,
        timezone: &str,
    ) -> Result<(i64, i64), BusinessError> {
        let result = self
            .read_kind(
                READ_68,
                vec![json!(from), json!(timezone), json!(to), json!(timezone)],
            )
            .await?;
        let from_ms = result
            .get("from_ms")
            .and_then(Value::as_i64)
            .ok_or_else(invalid_row)?;
        let to_ms = result
            .get("to_ms")
            .and_then(Value::as_i64)
            .ok_or_else(invalid_row)?;
        Ok((from_ms, to_ms))
    }

    /// Authorized calendar history for record ids (`wp_cal_read_69`, the
    /// retired index read5). Rows carry `record_id/action/actor/at`.
    pub async fn history(&mut self, record_ids: &[String]) -> Result<Vec<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_69,
                vec![json!(self.actor.company_id), json!(record_ids)],
            )
            .await?;
        result.as_array().cloned().ok_or_else(invalid_row)
    }

    /// One appointment row by id (`wp_cal_read_12`), or `None` outside the
    /// actor's Company.
    pub async fn appointment_row(
        &mut self,
        appointment_id: &str,
    ) -> Result<Option<Value>, BusinessError> {
        self.appointment_row_with(appointment_id, READ_12).await
    }

    /// One appointment row by id under an explicit read kind
    /// (`wp_cal_read_37` serves the Slice 2 invitation arms; the SQL
    /// literal is the same as `wp_cal_read_12`).
    pub async fn appointment_row_with(
        &mut self,
        appointment_id: &str,
        read_kind: &'static str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(
                read_kind,
                vec![json!(appointment_id), json!(self.actor.company_id)],
            )
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }

    /// The actor's attendance row for an appointment (`wp_cal_read_38`:
    /// company, appointment, user), or `None` when not attending.
    pub async fn attendance_row(
        &mut self,
        appointment_id: &str,
        user_id: &str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_38,
                vec![
                    json!(self.actor.company_id),
                    json!(appointment_id),
                    json!(user_id),
                ],
            )
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }

    /// The organizer attendee row for an appointment (`wp_cal_read_42`).
    pub async fn organizer_row(
        &mut self,
        appointment_id: &str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_42,
                vec![json!(appointment_id), json!(self.actor.company_id)],
            )
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }

    /// The recurrence series row for an appointment (`wp_cal_read_03`,
    /// appointment bind only, no Company predicate), or `None` when
    /// the appointment does not repeat.
    pub async fn series_row(
        &mut self,
        appointment_id: &str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(READ_03, vec![json!(appointment_id)])
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }

    /// The exact reminder-configuration image for one attendee
    /// (`wp_cal_read_66`), or `None` when no joined row exists.
    pub async fn reminder_configuration(
        &mut self,
        appointment_id: &str,
        user_id: &str,
    ) -> Result<Option<String>, BusinessError> {
        let result = self
            .read_kind(
                READ_66,
                vec![
                    json!(appointment_id),
                    json!(self.actor.company_id),
                    json!(user_id),
                ],
            )
            .await?;
        Ok(result
            .get("image")
            .and_then(Value::as_str)
            .map(str::to_owned))
    }

    /// Occurrence exception/ moved rows for an appointment list
    /// (`wp_cal_read_63`).
    pub async fn occurrence_exceptions(
        &mut self,
        appointment_ids: &[String],
    ) -> Result<Vec<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_63,
                vec![json!(self.actor.company_id), json!(appointment_ids)],
            )
            .await?;
        result.as_array().cloned().ok_or_else(invalid_row)
    }

    /// Occurrence responses for an appointment list (`wp_cal_read_64`).
    pub async fn occurrence_responses(
        &mut self,
        appointment_ids: &[String],
    ) -> Result<Vec<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_64,
                vec![json!(self.actor.company_id), json!(appointment_ids)],
            )
            .await?;
        result.as_array().cloned().ok_or_else(invalid_row)
    }

    /// Moved (rescheduled, non-cancelled) occurrences of one appointment
    /// (`wp_cal_read_62`).
    pub async fn moved_occurrences(
        &mut self,
        appointment_id: &str,
    ) -> Result<Vec<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_62,
                vec![json!(appointment_id), json!(self.actor.company_id)],
            )
            .await?;
        result.as_array().cloned().ok_or_else(invalid_row)
    }

    /// One occurrence exception change by key (`wp_cal_read_60`).
    pub async fn occurrence_exception(
        &mut self,
        appointment_id: &str,
        occurrence_key: &str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_60,
                vec![
                    json!(appointment_id),
                    json!(self.actor.company_id),
                    json!(occurrence_key),
                ],
            )
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }

    /// One occurrence response by key and user (`wp_cal_read_61`).
    pub async fn occurrence_response(
        &mut self,
        appointment_id: &str,
        occurrence_key: &str,
        user_id: &str,
    ) -> Result<Option<Value>, BusinessError> {
        let result = self
            .read_kind(
                READ_61,
                vec![
                    json!(appointment_id),
                    json!(self.actor.company_id),
                    json!(occurrence_key),
                    json!(user_id),
                ],
            )
            .await?;
        Ok(if result.is_null() { None } else { Some(result) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor() -> CalendarActor {
        CalendarActor {
            company_id: "company-1".into(),
            user_id: "user-1".into(),
            branch_id: None,
            department_id: None,
            ..Default::default()
        }
    }

    #[test]
    fn calendar_actor_requires_company_and_user() {
        assert!(actor().valid());
        assert!(
            !CalendarActor {
                company_id: String::new(),
                ..actor()
            }
            .valid()
        );
        assert!(
            !CalendarActor {
                user_id: String::new(),
                ..actor()
            }
            .valid()
        );
    }

    #[test]
    fn descendants_and_within_scope_match_the_retained_access_rules() {
        let nodes = vec![
            CalendarNode {
                id: "company-1".into(),
                parent_id: None,
                name: "Co".into(),
                kind: "company".into(),
                branch_id: None,
            },
            CalendarNode {
                id: "branch-1".into(),
                parent_id: Some("company-1".into()),
                name: "Br".into(),
                kind: "branch".into(),
                branch_id: None,
            },
            CalendarNode {
                id: "dept-1".into(),
                parent_id: Some("branch-1".into()),
                name: "De".into(),
                kind: "department".into(),
                branch_id: Some("branch-1".into()),
            },
            CalendarNode {
                id: "dept-2".into(),
                parent_id: Some("branch-1".into()),
                name: "De2".into(),
                kind: "department".into(),
                branch_id: Some("branch-1".into()),
            },
        ];
        assert_eq!(
            descendants(&nodes, "branch-1"),
            vec!["branch-1".to_owned(), "dept-1".to_owned(), "dept-2".to_owned()]
        );
        assert_eq!(descendants(&nodes, "company-1").len(), 4);
        let access = CalendarAccess {
            nodes: nodes.clone(),
            scope_ids: descendants(&nodes, "branch-1"),
        };
        assert!(within_scope(&access, "company-1", None, Some("dept-1")));
        assert!(within_scope(&access, "company-1", Some("branch-1"), None));
        assert!(!within_scope(&access, "company-1", None, None));
        assert!(!within_scope(&access, "company-1", Some("company-1"), None));
    }

    #[test]
    fn has_permission_uses_snapshot_then_builtin_publish_roles() {
        let mut actor = actor();
        actor.role = Some("hr_admin".into());
        assert!(actor.has_permission("calendar.announcements.publish"));
        assert!(!actor.has_permission("calendar.appointments.manage"));
        actor.permissions = vec!["something.else".into()];
        assert!(!actor.has_permission("calendar.announcements.publish"));
        actor.permissions = vec!["calendar.announcements.publish".into()];
        assert!(actor.has_permission("calendar.announcements.publish"));
        actor.permissions = Vec::new();
        actor.role = Some("viewer".into());
        assert!(!actor.has_permission("calendar.announcements.publish"));
    }

    #[test]
    fn fingerprint_omits_absent_members_and_is_deterministic() {
        let kind = crate::domain::calendar_command::parse_calendar_command(&json!({
            "action":"announcement.status","id":"ann-1","expectedVersion":1,"status":"published"
        }))
        .unwrap();
        let first = command_fingerprint(&actor(), "calendar.announcement.status", "ann-1", &kind);
        let second = command_fingerprint(&actor(), "calendar.announcement.status", "ann-1", &kind);
        assert_eq!(first, second);
        assert_eq!(first.len(), 64);
        let mut other = actor();
        other.branch_id = Some("branch-1".into());
        assert_ne!(first, command_fingerprint(&other, "calendar.announcement.status", "ann-1", &kind));
        assert_eq!(
            authority_json(&actor()),
            r#"{"companyId":"company-1"}"#
        );
    }

    #[test]
    fn calendar_data_unavailable_is_the_fail_closed_code() {
        let error = data_unavailable();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "CALENDAR_DATA_UNAVAILABLE");
    }

    #[test]
    fn bangkok_today_matches_the_retained_today_default() {
        // 1970-01-01T00:00Z is 07:00 the same day in Bangkok.
        assert_eq!(bangkok_today(0), "1970-01-01");
        // 2026-12-12T00:00Z -> 07:00 Bangkok, same date.
        assert_eq!(bangkok_today(1_797_033_600_000), "2026-12-12");
        // One millisecond before 2026-12-12T17:00Z is still 2026-12-12
        // 23:59:59.999 in Bangkok; at 17:00Z Bangkok rolls to the 13th.
        assert_eq!(bangkok_today(1_797_094_799_999), "2026-12-12");
        assert_eq!(bangkok_today(1_797_094_800_000), "2026-12-13");
        // Leap day and year boundary stay on their civil dates.
        assert_eq!(bangkok_today(1_835_438_400_000), "2028-02-29");
        assert_eq!(bangkok_today(1_767_225_600_000), "2026-01-01");
    }

    #[test]
    fn utc_timestamp_text_renders_epoch_milliseconds_in_utc() {
        assert_eq!(utc_timestamp_text(0), "1970-01-01 00:00:00");
        assert_eq!(utc_timestamp_text(1_797_033_600_000), "2026-12-12 00:00:00");
        assert_eq!(utc_timestamp_text(-1), "1969-12-31 23:59:59");
        assert_eq!(utc_timestamp_text(1_835_395_200_000), "2028-02-29 00:00:00");
    }
}
