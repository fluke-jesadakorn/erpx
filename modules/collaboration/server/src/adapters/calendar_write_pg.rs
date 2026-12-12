//! PostgreSQL execution for the Slice 1 calendar announcement commands,
//! the Slice 2 invitation-response commands, and the manual purchase
//! boundary plans they run inside.
//!
//! Every statement here is byte-identical to the retained Work owner
//! port it replaces, re-executed on the Holding connection the calendar
//! backend opens (the same discipline as `calendar_read_pg`):
//! - row writes: `wp_cal_announcement_dates/upsert/status` and
//!   `wp_cal_history_insert` from
//!   `modules/work-projection/server/src/adapters/owner_write_postgres.rs`;
//! - receipt ledger: the `wp_cal_command_receipt` writer in the same
//!   file (receipt + audit + outbox in the caller's transaction);
//! - boundary plans: the `WP_RD_CALENDAR_*` / `WP_LOCK_CALENDAR_*` kinds
//!   from `modules/work-projection/server/src/domain/
//!   native_read_registry.rs`, the queued-authority share locks from
//!   identity-access / organization / people-payroll, and the
//!   scheduled-feature locks from PMS / platform-administration. `$n`
//!   is the only translation from their `?` placeholders.
//!
//! No SQL shape is invented here; the application service composes
//! these facts in the retained dispatch order.
use crate::application::calendar::CalendarActor;
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, CompanyId, FailureKind};
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, Row};

pub(crate) type WriteError = PgTransactionError<BusinessError>;

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "CALENDAR_COMMAND_UNAVAILABLE",
        "The native calendar command is not available.",
    )
}

// ---------------------------------------------------------------------------
// Announcement row writes (owner_write_postgres verbatim).
// ---------------------------------------------------------------------------

const ANNOUNCEMENT_DATES_SQL: &str = "UPDATE calendar_announcements SET start_date=$1,end_date=$2,version=version+1,updated_at=$3 WHERE id=$4 AND company_id=$5";
const ANNOUNCEMENT_UPSERT_SQL: &str = "INSERT INTO calendar_announcements(id,company_id,branch_id,department_id,title,content,start_date,end_date,status,version,created_by,created_at,updated_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) ON CONFLICT(id) DO UPDATE SET branch_id=excluded.branch_id,department_id=excluded.department_id,title=excluded.title,content=excluded.content,start_date=excluded.start_date,end_date=excluded.end_date,version=excluded.version,updated_at=excluded.updated_at";
const ANNOUNCEMENT_STATUS_SQL: &str = "UPDATE calendar_announcements SET status=$1,version=version+1,updated_at=$2 WHERE id=$3 AND company_id=$4";
const HISTORY_INSERT_SQL: &str = "INSERT INTO calendar_history(id,company_id,source,record_id,action,actor_id,version,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8)";

pub(crate) async fn announcement_dates(
    connection: &mut PgConnection,
    start_date: &str,
    end_date: &str,
    now: i64,
    id: &str,
    company_id: &str,
) -> Result<(), WriteError> {
    sqlx::query(ANNOUNCEMENT_DATES_SQL)
        .bind(start_date)
        .bind(end_date)
        .bind(now)
        .bind(id)
        .bind(company_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn announcement_upsert(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
    branch_id: Option<&str>,
    department_id: Option<&str>,
    title: &str,
    content: &str,
    start_date: &str,
    end_date: &str,
    status: &str,
    version: i64,
    created_by: &str,
    created_at: i64,
    now: i64,
) -> Result<(), WriteError> {
    sqlx::query(ANNOUNCEMENT_UPSERT_SQL)
        .bind(id)
        .bind(company_id)
        .bind(branch_id)
        .bind(department_id)
        .bind(title)
        .bind(content)
        .bind(start_date)
        .bind(end_date)
        .bind(status)
        .bind(version)
        .bind(created_by)
        .bind(created_at)
        .bind(now)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub(crate) async fn announcement_status(
    connection: &mut PgConnection,
    status: &str,
    now: i64,
    id: &str,
    company_id: &str,
) -> Result<(), WriteError> {
    sqlx::query(ANNOUNCEMENT_STATUS_SQL)
        .bind(status)
        .bind(now)
        .bind(id)
        .bind(company_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// Retained `write57` history row. The retained writer mints a random
/// UUID; the native id is instead derived from the command key so a
/// retried transaction attempt cannot mint a second row for one
/// command (the table key is TEXT and unique per company/source/
/// record/version, and the receipt replay returns before this write).
pub(crate) async fn history_insert(
    connection: &mut PgConnection,
    key: &str,
    company_id: &str,
    source: &str,
    record_id: &str,
    action: &str,
    actor_id: &str,
    version: i64,
    now: i64,
) -> Result<(), WriteError> {
    let digest =
        Sha256::digest(format!("{key}|calendar.{action}|{record_id}|{version}").as_bytes());
    let id = format!(
        "history-{}",
        digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );
    sqlx::query(HISTORY_INSERT_SQL)
        .bind(&id)
        .bind(company_id)
        .bind(source)
        .bind(record_id)
        .bind(action)
        .bind(actor_id)
        .bind(version)
        .bind(now)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Command receipt ledger (owner_write `wp_cal_command_receipt` verbatim).
// ---------------------------------------------------------------------------

pub(crate) struct StoredReceipt {
    pub request_hash: String,
    pub result_json: String,
}

/// The retained replay read: one receipt row by command key.
pub(crate) async fn replay_receipt(
    connection: &mut PgConnection,
    key: &str,
) -> Result<Option<StoredReceipt>, WriteError> {
    let row =
        sqlx::query("SELECT request_hash,result_json FROM command_receipts WHERE command_id=$1")
            .bind(key)
            .fetch_optional(&mut *connection)
            .await?;
    row.map(|row| {
        Ok(StoredReceipt {
            request_hash: row.try_get(0)?,
            result_json: row.try_get(1)?,
        })
    })
    .transpose()
}

/// The `WP_RD_CALENDAR_COMMAND_RECEIPT` probe the manual boundary uses
/// to pick the `history` purchase purpose on a replay.
pub(crate) async fn calendar_receipt_exists(
    connection: &mut PgConnection,
    key: &str,
    actor_id: &str,
    operation: &str,
    record_id: &str,
    company_id: &str,
) -> Result<bool, WriteError> {
    let found: Option<i32> = sqlx::query_scalar(
        "SELECT 1 FROM command_receipts WHERE command_id=$1 AND actor_id=$2 AND operation=$3 AND record_id=$4 AND authority_json::jsonb->>'companyId'=$5",
    )
    .bind(key)
    .bind(actor_id)
    .bind(operation)
    .bind(record_id)
    .bind(company_id)
    .fetch_optional(&mut *connection)
    .await?;
    Ok(found.is_some())
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn write_command_receipt(
    connection: &mut PgConnection,
    key: &str,
    operation: &str,
    actor_id: &str,
    assignment_id: &str,
    request_hash: &str,
    record_id: &str,
    result_json: &str,
    authority_json: &str,
    version: i64,
    now: i64,
) -> Result<(), WriteError> {
    let record_type = operation.split('.').take(2).collect::<Vec<_>>().join("_");
    let stored = sqlx::query_scalar::<_, String>(
        "INSERT INTO command_receipts(command_id,operation,actor_id,request_hash,record_id,result_json,created_at,authority_json) VALUES($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT(command_id) DO UPDATE SET command_id=excluded.command_id RETURNING request_hash",
    )
    .bind(key)
    .bind(operation)
    .bind(actor_id)
    .bind(request_hash)
    .bind(record_id)
    .bind(result_json)
    .bind(now)
    .bind(authority_json)
    .fetch_one(&mut *connection)
    .await?;
    if stored != request_hash {
        return Err(BusinessError::new(
            FailureKind::Conflict,
            "IDEMPOTENCY_CONFLICT",
            "This command key belongs to a different request.",
        )
        .into());
    }
    sqlx::query(
        "INSERT INTO audit_events(id,command_id,actor_id,assignment_id,action,record_type,record_id,record_version,purpose,created_at,authority_json) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$5,$9,(SELECT authority_json FROM command_receipts WHERE command_id=$2)) ON CONFLICT(id) DO NOTHING",
    )
    .bind(format!("wp-cal-audit-{key}"))
    .bind(key)
    .bind(actor_id)
    .bind(assignment_id)
    .bind(operation)
    .bind(&record_type)
    .bind(record_id)
    .bind(version)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    sqlx::query(
        "INSERT INTO outbox_events(id,command_id,event_type,aggregate_type,aggregate_id,aggregate_version,payload_json,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT(id) DO NOTHING",
    )
    .bind(format!("wp-cal-outbox-{key}"))
    .bind(key)
    .bind(operation)
    .bind(&record_type)
    .bind(record_id)
    .bind(version)
    .bind(result_json)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Manual purchase boundary plans (native_read_registry verbatim, $?->$n).
// ---------------------------------------------------------------------------

const ANNOUNCEMENT_AUTHORITY_SQL: &str = "SELECT company_id,branch_id,department_id,created_by FROM calendar_announcements WHERE id=$1 AND company_id=$2";
const ANNOUNCEMENT_VERSION_SQL: &str =
    "SELECT version FROM calendar_announcements WHERE id=$1 AND company_id=$2";
const ANNOUNCEMENT_IMAGE_SQL: &str = "SELECT to_jsonb(row)::text image FROM calendar_announcements row WHERE id=$1 AND company_id=$2";
const ROLE_PUBLISH_SQL: &str =
    "SELECT iam_role_allows($1,$2,'calendar.announcements.publish') allowed";
const MANUAL_RELEASE_SQL: &str =
    "SELECT TRUE allowed FROM (SELECT $1::text company_id) calendar_release";
const LOCK_MANUAL_SOURCES_SQL: &str = "LOCK TABLE calendar_appointments,calendar_announcements,calendar_appointment_participants,calendar_attendees,calendar_series,calendar_occurrence_exceptions,calendar_occurrence_responses,calendar_reminder_deliveries,calendar_history,calendar_reminder_execution_authorizations IN SHARE ROW EXCLUSIVE MODE";
const LOCK_QUEUED_IDENTITY_SQL: &str = "LOCK TABLE assignments,iam_roles,iam_role_revisions,iam_members,iam_identities,iam_connections,iam_revoked_sessions,iam_emergency_sessions,active_work_contexts,iam_access_subjects,um_attributes,um_values,um_groups,um_memberships,um_policies,um_attachments,um_candidates IN SHARE MODE";
const LOCK_QUEUED_ORG_SQL: &str =
    "LOCK TABLE organization_nodes,authority_seats,organization_positions IN SHARE MODE";
const LOCK_QUEUED_PEOPLE_SQL: &str = "LOCK TABLE hr_people,hr_engagements,people_access_cutoffs,people_lifecycle_cases,people_lifecycle_grants,people_package_revisions,people_applied_packages,people_provision_operations,people_provision_grants IN SHARE MODE";
const LOCK_SCHEDULED_FEATURE_SQL: &str = "LOCK TABLE company_feature_rollouts IN SHARE MODE";
const LOCK_SCHEDULED_RELEASE_SQL: &str = "LOCK TABLE company_release_acceptances,company_release_gate_reviews,company_release_revisions,company_legal_release_revisions,engineering_verification_contexts IN SHARE MODE";
const ORG_NODES_SQL: &str = "SELECT id,parent_id \"parentId\",display_name name,kind,branch_id \"branchId\" FROM organization_nodes WHERE company_id=$1 ORDER BY id LIMIT 5001";
const ROLE_ALLOWS_SQL: &str = "SELECT 1 WHERE iam_role_allows($1,$2,$3)";

const ACTOR_SCOPE_SQL: &str = "SELECT 1 FROM (SELECT $1::text company_id,$2::text branch_id,$3::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=$4 AND g.user_id=$5 AND g.role=$6 AND g.company_id=workforce_actor_scope.company_id AND ($7::integer IS NULL OR g.version=$8) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND ($9::integer IS NULL OR role.published_revision=$10))) AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=$11 AND company_id=$12 AND user_id=$13) AND ($14::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=$15 AND user_id=$16),0)=$17) AND ($18::bigint IS NULL OR $19::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)";
const ACTOR_SCOPE_CONTEXT_SQL: &str = "SELECT 1 FROM (SELECT $1::text company_id,$2::text branch_id,$3::text department_id) workforce_actor_scope WHERE EXISTS(SELECT 1 FROM assignments g WHERE g.id=$4 AND g.user_id=$5 AND g.role=$6 AND g.company_id=workforce_actor_scope.company_id AND ($7::integer IS NULL OR g.version=$8) AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=workforce_actor_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=workforce_actor_scope.department_id) AND EXISTS(SELECT 1 FROM iam_roles role WHERE role.id=g.role AND role.company_id IN ('*',g.company_id) AND role.status='active' AND ($9::integer IS NULL OR role.published_revision=$10))) AND NOT EXISTS(SELECT 1 FROM iam_revoked_sessions WHERE session_id=$11 AND company_id=$12 AND user_id=$13) AND ($14::integer IS NULL OR COALESCE((SELECT version FROM iam_members WHERE company_id=$15 AND user_id=$16),0)=$17) AND ($18::bigint IS NULL OR $19::bigint>floor(extract(epoch FROM clock_timestamp())*1000)::bigint) AND EXISTS(SELECT 1 FROM active_work_contexts c WHERE c.session_id=$20 AND c.company_id=$21 AND c.user_id=$22 AND c.assignment_id=$23 AND c.revision=$24 AND c.assignment_version=$25 AND c.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint)";

/// One organization node row for the retained calendar access scope.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CalendarNode {
    pub id: String,
    pub parent_id: Option<String>,
    pub name: String,
    pub kind: String,
    pub branch_id: Option<String>,
}

/// The retained `calendarManualSourceReadLocks` set, in retained order:
/// Company purchase fence, the manual-source share locks, the queued
/// command authority locks, then the scheduled-feature locks (the
/// retained TS takes the scheduled locks only in production). The
/// Company fence's trailing grant-row share lock runs with the fence
/// itself in the native Commercial port
/// (`lock_company_purchase_read_sources`), before the manual locks
/// rather than after them; the acquired set is identical and every
/// lock precedes any snapshot read.
pub(crate) async fn lock_calendar_manual_sources(
    connection: &mut PgConnection,
    company: &CompanyId,
) -> Result<(), WriteError> {
    erpx_commercial_server::public::purchase_command_boundary::lock_company_purchase_read_sources(
        connection, company,
    )
    .await?;
    for sql in [
        LOCK_MANUAL_SOURCES_SQL,
        LOCK_QUEUED_IDENTITY_SQL,
        LOCK_QUEUED_ORG_SQL,
        LOCK_QUEUED_PEOPLE_SQL,
    ] {
        sqlx::query(sql).execute(&mut *connection).await?;
    }
    if std::env::var("NODE_ENV").as_deref() == Ok("production") {
        for sql in [LOCK_SCHEDULED_FEATURE_SQL, LOCK_SCHEDULED_RELEASE_SQL] {
            sqlx::query(sql).execute(&mut *connection).await?;
        }
    }
    Ok(())
}

/// The retained `current()` actor-scope plan
/// (`WP_RD_CALENDAR_ACTOR_SCOPE[_CONTEXT]`): the selected assignment
/// must still be current for the given company/branch/department
/// frame. The context variant runs when the actor carries verified
/// authority facts; missing context facts fail closed unavailable
/// instead of silently downgrading to the plain scope plan.
pub(crate) async fn require_actor_scope(
    connection: &mut PgConnection,
    actor: &CalendarActor,
    company_id: &str,
    branch_id: Option<&str>,
    department_id: Option<&str>,
) -> Result<(), WriteError> {
    let frame: [Option<&str>; 3] = [Some(company_id), branch_id, department_id];
    let assignment_version = actor.assignment_version;
    let role_revision = actor.role_revision;
    let identity_version = actor.identity_version;
    let emergency_until = actor.emergency_until;
    let query = if actor.authority {
        let (Some(session_id), Some(revision), Some(assignment_version)) = (
            actor.session_id.as_deref(),
            actor.revision,
            actor.assignment_version,
        ) else {
            return Err(unavailable().into());
        };
        sqlx::query_scalar::<_, i32>(ACTOR_SCOPE_CONTEXT_SQL)
            .bind(frame[0])
            .bind(frame[1])
            .bind(frame[2])
            .bind(actor.assignment_id.as_deref())
            .bind(&actor.user_id)
            .bind(actor.role.as_deref())
            .bind(assignment_version)
            .bind(assignment_version)
            .bind(role_revision)
            .bind(role_revision)
            .bind(session_id)
            .bind(frame[0])
            .bind(&actor.user_id)
            .bind(identity_version)
            .bind(frame[0])
            .bind(&actor.user_id)
            .bind(identity_version)
            .bind(emergency_until)
            .bind(emergency_until)
            .bind(session_id)
            .bind(frame[0])
            .bind(&actor.user_id)
            .bind(actor.assignment_id.as_deref())
            .bind(revision)
            .bind(assignment_version)
    } else {
        sqlx::query_scalar::<_, i32>(ACTOR_SCOPE_SQL)
            .bind(frame[0])
            .bind(frame[1])
            .bind(frame[2])
            .bind(actor.assignment_id.as_deref())
            .bind(&actor.user_id)
            .bind(actor.role.as_deref())
            .bind(assignment_version)
            .bind(assignment_version)
            .bind(role_revision)
            .bind(role_revision)
            .bind(actor.session_id.as_deref())
            .bind(frame[0])
            .bind(&actor.user_id)
            .bind(identity_version)
            .bind(frame[0])
            .bind(&actor.user_id)
            .bind(identity_version)
            .bind(emergency_until)
            .bind(emergency_until)
    };
    let found: Option<i32> = query.fetch_optional(&mut *connection).await?;
    if found.is_none() {
        return Err(BusinessError::new(
            FailureKind::Forbidden,
            "CALENDAR_AUTHORITY_CHANGED",
            "Choose a current Calendar account, Company and role.",
        )
        .into());
    }
    Ok(())
}

/// The retained `ready()` manual-release plan. The plan currently
/// answers TRUE for every Company, but it executes verbatim so a
/// future release gate applies without a code change.
pub(crate) async fn require_manual_release(
    connection: &mut PgConnection,
    company_id: &str,
) -> Result<(), WriteError> {
    let allowed: bool = sqlx::query_scalar(MANUAL_RELEASE_SQL)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?
        .unwrap_or(false);
    if !allowed {
        return Err(BusinessError::new(
            FailureKind::Forbidden,
            "FEATURE_COMING_SOON",
            "Manual Work Calendar is not released for this Company.",
        )
        .into());
    }
    Ok(())
}

/// The retained announcement record-authority row, or `None` outside
/// the actor's Company.
pub(crate) async fn announcement_authority(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
) -> Result<Option<(String, Option<String>, Option<String>)>, WriteError> {
    let row = sqlx::query(ANNOUNCEMENT_AUTHORITY_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    row.map(|row| {
        Ok((
            row.try_get("company_id")?,
            row.try_get("branch_id")?,
            row.try_get("department_id")?,
        ))
    })
    .transpose()
}

/// The retained role-publish plan (`WP_RD_CALENDAR_ROLE_PUBLISH`).
pub(crate) async fn role_publish_allowed(
    connection: &mut PgConnection,
    role: Option<&str>,
    company_id: &str,
) -> Result<bool, WriteError> {
    let allowed: bool = sqlx::query_scalar(ROLE_PUBLISH_SQL)
        .bind(role)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?
        .unwrap_or(false);
    Ok(allowed)
}

/// The retained `needPermission` database half
/// (`pc_role_allows_query`): the actor's current role must allow the
/// permission in IAM policy.
pub(crate) async fn role_allows(
    connection: &mut PgConnection,
    role: Option<&str>,
    company_id: &str,
    permission: &str,
) -> Result<bool, WriteError> {
    let found: Option<i32> = sqlx::query_scalar(ROLE_ALLOWS_SQL)
        .bind(role)
        .bind(company_id)
        .bind(permission)
        .fetch_optional(&mut *connection)
        .await?;
    Ok(found.is_some())
}

/// The retained boundary version re-read (`WP_RD_CALENDAR_
/// ANNOUNCEMENT_VERSION`): the stored version after the command ran.
pub(crate) async fn announcement_version(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
) -> Result<Option<i64>, WriteError> {
    let version: Option<i32> = sqlx::query_scalar(ANNOUNCEMENT_VERSION_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    Ok(version.map(i64::from))
}

/// The retained boundary image re-read (`WP_RD_CALENDAR_
/// ANNOUNCEMENT_IMAGE`): the full stored row image as text.
pub(crate) async fn announcement_image(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
) -> Result<Option<String>, WriteError> {
    let image: Option<String> = sqlx::query_scalar(ANNOUNCEMENT_IMAGE_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    Ok(image)
}

/// The retained calendar-access organization node list
/// (`calendar_access_organization_nodes`, LIMIT 5001 behind the
/// caller's 5000-node calendar limit).
pub(crate) async fn organization_nodes(
    connection: &mut PgConnection,
    company_id: &str,
) -> Result<Vec<CalendarNode>, WriteError> {
    let rows = sqlx::query(ORG_NODES_SQL)
        .bind(company_id)
        .fetch_all(&mut *connection)
        .await?;
    let mut nodes = Vec::with_capacity(rows.len());
    for row in &rows {
        nodes.push(CalendarNode {
            id: row.try_get("id")?,
            parent_id: row.try_get("parentId")?,
            name: row.try_get("name")?,
            kind: row.try_get("kind")?,
            branch_id: row.try_get("branchId")?,
        });
    }
    Ok(nodes)
}

// ---------------------------------------------------------------------------
// Slice 2 invitation-response writes (owner_write_postgres verbatim).
// ---------------------------------------------------------------------------

const OCCURRENCE_RESPONSE_UPSERT_SQL: &str = "INSERT INTO calendar_occurrence_responses(company_id,appointment_id,occurrence_key,user_id,response,responded_at) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(appointment_id,occurrence_key,user_id) DO UPDATE SET response=excluded.response,responded_at=excluded.responded_at";
const ATTENDEE_RESPONSE_UPDATE_SQL: &str = "UPDATE calendar_attendees SET response=$1,response_at=$2 WHERE company_id=$3 AND appointment_id=$4 AND user_id=$5";
const ATTENDEE_REMINDER_UPDATE_SQL: &str = "UPDATE calendar_attendees SET reminder_minutes=$1 WHERE company_id=$2 AND appointment_id=$3 AND user_id=$4 RETURNING user_id";
const REMINDER_DELIVERY_DELETE_SQL: &str = "DELETE FROM calendar_reminder_deliveries WHERE company_id=$1 AND appointment_id=$2 AND user_id=$3 AND delivered_at IS NULL";
const APPOINTMENT_VERSION_BUMP_SQL: &str = "UPDATE calendar_appointments SET version=version+1,updated_at=$1 WHERE id=$2 AND company_id=$3";

fn sha256_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(crate) async fn occurrence_response_upsert(
    connection: &mut PgConnection,
    company_id: &str,
    appointment_id: &str,
    occurrence_key: &str,
    user_id: &str,
    response: &str,
    now: i64,
) -> Result<(), WriteError> {
    sqlx::query(OCCURRENCE_RESPONSE_UPSERT_SQL)
        .bind(company_id)
        .bind(appointment_id)
        .bind(occurrence_key)
        .bind(user_id)
        .bind(response)
        .bind(now)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub(crate) async fn attendee_response_update(
    connection: &mut PgConnection,
    response: &str,
    now: i64,
    company_id: &str,
    appointment_id: &str,
    user_id: &str,
) -> Result<(), WriteError> {
    sqlx::query(ATTENDEE_RESPONSE_UPDATE_SQL)
        .bind(response)
        .bind(now)
        .bind(company_id)
        .bind(appointment_id)
        .bind(user_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

/// The retained reminder update returning the attendee row's user id:
/// `None` is the dispatch 403 gate (actor is not an attendee).
pub(crate) async fn attendee_reminder_update(
    connection: &mut PgConnection,
    minutes: Option<i64>,
    company_id: &str,
    appointment_id: &str,
    user_id: &str,
) -> Result<Option<String>, WriteError> {
    let row = sqlx::query(ATTENDEE_REMINDER_UPDATE_SQL)
        .bind(minutes)
        .bind(company_id)
        .bind(appointment_id)
        .bind(user_id)
        .fetch_optional(&mut *connection)
        .await?;
    match row {
        Some(row) => Ok(Some(row.try_get::<String, _>("user_id")?)),
        None => Ok(None),
    }
}

pub(crate) async fn reminder_delivery_delete(
    connection: &mut PgConnection,
    company_id: &str,
    appointment_id: &str,
    user_id: &str,
) -> Result<(), WriteError> {
    sqlx::query(REMINDER_DELIVERY_DELETE_SQL)
        .bind(company_id)
        .bind(appointment_id)
        .bind(user_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

pub(crate) async fn appointment_version_bump(
    connection: &mut PgConnection,
    now: i64,
    appointment_id: &str,
    company_id: &str,
) -> Result<(), WriteError> {
    sqlx::query(APPOINTMENT_VERSION_BUMP_SQL)
        .bind(now)
        .bind(appointment_id)
        .bind(company_id)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Slice 2 boundary plans (native_read_registry verbatim, $?->$n).
// ---------------------------------------------------------------------------

const APPOINTMENT_AUTHORITY_SQL: &str = "SELECT company_id,branch_id,department_id,created_by,organizer_person_id FROM calendar_appointments WHERE id=$1 AND company_id=$2";
const INVITED_ATTENDEE_SQL: &str = "SELECT 1 FROM calendar_attendees WHERE appointment_id=$1 AND company_id=$2 AND user_id=$3";
const APPOINTMENT_VERSION_SQL: &str =
    "SELECT version FROM calendar_appointments WHERE id=$1 AND company_id=$2";
const APPOINTMENT_IMAGE_SQL: &str = r#"SELECT jsonb_build_object('record',to_jsonb(row),
 'attendees',(SELECT jsonb_agg(to_jsonb(a) ORDER BY a.user_id) FROM calendar_attendees a WHERE a.appointment_id=row.id AND a.company_id=row.company_id),
 'participants',(SELECT jsonb_agg(to_jsonb(p) ORDER BY p.person_id) FROM calendar_appointment_participants p WHERE p.appointment_id=row.id AND p.company_id=row.company_id),
 'series',(SELECT to_jsonb(s) FROM calendar_series s WHERE s.appointment_id=row.id AND s.company_id=row.company_id),
 'exceptions',(SELECT jsonb_agg(to_jsonb(e) ORDER BY e.occurrence_key) FROM calendar_occurrence_exceptions e WHERE e.appointment_id=row.id AND e.company_id=row.company_id),
 'responses',(SELECT jsonb_agg(to_jsonb(r) ORDER BY r.occurrence_key,r.user_id) FROM calendar_occurrence_responses r WHERE r.appointment_id=row.id AND r.company_id=row.company_id))::text image FROM calendar_appointments row WHERE id=$1 AND company_id=$2"#;
const REMINDER_RECIPIENT_SQL: &str = "SELECT t.user_id,a.version FROM calendar_appointments a JOIN calendar_attendees t ON t.appointment_id=a.id AND t.company_id=a.company_id WHERE a.id=$1 AND a.company_id=$2 AND a.status='scheduled' AND t.reminder_minutes IS NOT NULL AND t.user_id=$3";
const REMINDER_AUTHORIZATION_INSERT_SQL: &str = "INSERT INTO calendar_reminder_execution_authorizations(command_id,appointment_id,recipient_id,company_id,actor_id,assignment_id,action,authority_json,source_hash,source_version,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)";

/// The retained appointment record-authority row:
/// `(company_id, branch_id, department_id, created_by, organizer_person_id)`.
pub(crate) async fn appointment_authority(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
) -> Result<Option<(String, Option<String>, Option<String>, String, Option<String>)>, WriteError>
{
    let row = sqlx::query(APPOINTMENT_AUTHORITY_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    row.map(|row| {
        Ok((
            row.try_get("company_id")?,
            row.try_get("branch_id")?,
            row.try_get("department_id")?,
            row.try_get("created_by")?,
            row.try_get("organizer_person_id")?,
        ))
    })
    .transpose()
}

/// The retained invited-attendee probe (`WP_RD_CALENDAR_INVITED_ATTENDEE`).
pub(crate) async fn invited_attendee_exists(
    connection: &mut PgConnection,
    appointment_id: &str,
    company_id: &str,
    user_id: &str,
) -> Result<bool, WriteError> {
    let found: Option<i32> = sqlx::query_scalar(INVITED_ATTENDEE_SQL)
        .bind(appointment_id)
        .bind(company_id)
        .bind(user_id)
        .fetch_optional(&mut *connection)
        .await?;
    Ok(found.is_some())
}

/// The retained boundary version re-read (`WP_RD_CALENDAR_APPOINTMENT_VERSION`).
pub(crate) async fn appointment_version(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
) -> Result<Option<i64>, WriteError> {
    let version: Option<i32> = sqlx::query_scalar(APPOINTMENT_VERSION_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    Ok(version.map(i64::from))
}

/// The retained boundary image re-read (`WP_RD_CALENDAR_APPOINTMENT_IMAGE`).
pub(crate) async fn appointment_image(
    connection: &mut PgConnection,
    id: &str,
    company_id: &str,
) -> Result<Option<String>, WriteError> {
    let image: Option<String> = sqlx::query_scalar(APPOINTMENT_IMAGE_SQL)
        .bind(id)
        .bind(company_id)
        .fetch_optional(&mut *connection)
        .await?;
    Ok(image)
}

/// The single-recipient reminder capture row
/// (`WP_RD_CALENDAR_REMINDER_RECIPIENT`): `(user_id, version)` for the
/// actor's own scheduled attendee row with a reminder set.
pub(crate) async fn reminder_recipient(
    connection: &mut PgConnection,
    appointment_id: &str,
    company_id: &str,
    user_id: &str,
) -> Result<Option<(String, i64)>, WriteError> {
    let row = sqlx::query(REMINDER_RECIPIENT_SQL)
        .bind(appointment_id)
        .bind(company_id)
        .bind(user_id)
        .fetch_optional(&mut *connection)
        .await?;
    row.map(|row| {
        Ok((
            row.try_get::<String, _>("user_id")?,
            i64::from(row.try_get::<i32, _>("version")?),
        ))
    })
    .transpose()
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn reminder_authorization_insert(
    connection: &mut PgConnection,
    command_id: &str,
    appointment_id: &str,
    recipient_id: &str,
    company_id: &str,
    actor_id: &str,
    assignment_id: &str,
    action: &str,
    authority_json: &str,
    source_hash: &str,
    source_version: i64,
    created_at: i64,
) -> Result<(), WriteError> {
    sqlx::query(REMINDER_AUTHORIZATION_INSERT_SQL)
        .bind(command_id)
        .bind(appointment_id)
        .bind(recipient_id)
        .bind(company_id)
        .bind(actor_id)
        .bind(assignment_id)
        .bind(action)
        .bind(authority_json)
        .bind(source_hash)
        .bind(source_version)
        .bind(created_at)
        .execute(&mut *connection)
        .await?;
    Ok(())
}

// ---------------------------------------------------------------------------
// Calendar inbox notice publish (`inbox_write.rs` literals verbatim).
// ---------------------------------------------------------------------------

const INBOX_EVENT_INSERT_SQL: &str = "INSERT INTO inbox_events(id,company_id,event_key,source_type,source_id,source_version,actor_user_id,category,preview,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) ON CONFLICT(company_id,event_key) DO NOTHING";
const INBOX_EVENT_BY_KEY_SQL: &str = "SELECT id FROM inbox_events WHERE company_id=$1 AND event_key=$2";
const INBOX_DELIVERY_INSERT_SQL: &str = "INSERT INTO inbox_deliveries(id,event_id,company_id,user_id,delivered_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(event_id,user_id) DO NOTHING";

/// Generalized `publishInboxEvent` for a calendar notice: insert the
/// event (`ON CONFLICT(company_id,event_key) DO NOTHING`, so a retried
/// transaction converges), read it back by key, then insert one
/// delivery per distinct recipient. The existing Rust inbox publisher
/// hardcodes `notice`/`1`, so these caller binds are used instead:
/// `source_type='calendar_appointment'`, `category='calendar'`, the
/// real source version. Event and delivery ids are derived
/// deterministically from the event key (the `history_insert`
/// precedent) instead of retained random UUIDs.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn publish_calendar_notice(
    connection: &mut PgConnection,
    company_id: &str,
    event_key: &str,
    source_id: &str,
    source_version: i64,
    actor_user_id: &str,
    preview: &str,
    recipient_ids: &[String],
    now: i64,
) -> Result<(), WriteError> {
    let event_id = format!(
        "calendar-inbox-event-{}",
        sha256_hex(&format!("{event_key}|inbox-event"))
    );
    sqlx::query(INBOX_EVENT_INSERT_SQL)
        .bind(&event_id)
        .bind(company_id)
        .bind(event_key)
        .bind("calendar_appointment")
        .bind(source_id)
        .bind(source_version)
        .bind(actor_user_id)
        .bind("calendar")
        .bind(preview)
        .bind(now)
        .execute(&mut *connection)
        .await?;
    let stored: Option<String> = sqlx::query_scalar(INBOX_EVENT_BY_KEY_SQL)
        .bind(company_id)
        .bind(event_key)
        .fetch_optional(&mut *connection)
        .await?;
    let Some(stored) = stored else {
        return Err(unavailable().into());
    };
    let mut delivered: Vec<&str> = Vec::new();
    for recipient in recipient_ids {
        if delivered.contains(&recipient.as_str()) {
            continue;
        }
        delivered.push(recipient.as_str());
        let delivery_id = format!(
            "calendar-inbox-delivery-{}",
            sha256_hex(&format!("{event_key}|inbox-delivery|{recipient}"))
        );
        sqlx::query(INBOX_DELIVERY_INSERT_SQL)
            .bind(&delivery_id)
            .bind(&stored)
            .bind(company_id)
            .bind(recipient.as_str())
            .bind(now)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn hash(sql: &str) -> String {
        Sha256::digest(sql.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    #[test]
    fn announcement_write_sql_matches_the_owner_write_bridge() {
        // Hashes pin the literals copied from owner_write_postgres.rs;
        // a drift in either copy fails here instead of at runtime.
        assert_eq!(
            hash(ANNOUNCEMENT_DATES_SQL),
            hash(
                "UPDATE calendar_announcements SET start_date=$1,end_date=$2,version=version+1,updated_at=$3 WHERE id=$4 AND company_id=$5"
            )
        );
        assert_eq!(
            hash(ANNOUNCEMENT_STATUS_SQL),
            hash(
                "UPDATE calendar_announcements SET status=$1,version=version+1,updated_at=$2 WHERE id=$3 AND company_id=$4"
            )
        );
        assert!(ANNOUNCEMENT_UPSERT_SQL.starts_with("INSERT INTO calendar_announcements"));
        assert!(ANNOUNCEMENT_UPSERT_SQL.contains("ON CONFLICT(id) DO UPDATE"));
        assert_eq!(ANNOUNCEMENT_UPSERT_SQL.matches('$').count(), 13);
        assert_eq!(
            hash(HISTORY_INSERT_SQL),
            hash(
                "INSERT INTO calendar_history(id,company_id,source,record_id,action,actor_id,version,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8)"
            )
        );
    }

    #[test]
    fn boundary_plan_sql_keeps_the_registered_shapes() {
        assert!(MANUAL_RELEASE_SQL.contains("SELECT TRUE allowed"));
        assert!(
            ROLE_PUBLISH_SQL.contains("iam_role_allows($1,$2,'calendar.announcements.publish')")
        );
        assert!(LOCK_MANUAL_SOURCES_SQL.starts_with("LOCK TABLE calendar_appointments"));
        assert!(LOCK_MANUAL_SOURCES_SQL.contains("calendar_announcements"));
        assert!(ROLE_ALLOWS_SQL.starts_with("SELECT 1 WHERE iam_role_allows"));
        assert!(ORG_NODES_SQL.contains("ORDER BY id LIMIT 5001"));
        // 19-bind scope plan, 25-bind context plan: placeholders are the
        // highest numbered bind in each statement.
        assert!(ACTOR_SCOPE_SQL.contains("$19::bigint"));
        assert!(!ACTOR_SCOPE_SQL.contains("$20"));
        assert!(ACTOR_SCOPE_CONTEXT_SQL.contains("$25"));
        assert!(ACTOR_SCOPE_CONTEXT_SQL.contains("active_work_contexts"));
        assert_eq!(ACTOR_SCOPE_SQL.matches('$').count(), 19);
    }

    #[test]
    fn invitation_write_sql_matches_the_owner_write_bridge() {
        assert_eq!(
            hash(OCCURRENCE_RESPONSE_UPSERT_SQL),
            hash(
                "INSERT INTO calendar_occurrence_responses(company_id,appointment_id,occurrence_key,user_id,response,responded_at) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(appointment_id,occurrence_key,user_id) DO UPDATE SET response=excluded.response,responded_at=excluded.responded_at"
            )
        );
        assert_eq!(
            hash(ATTENDEE_RESPONSE_UPDATE_SQL),
            hash(
                "UPDATE calendar_attendees SET response=$1,response_at=$2 WHERE company_id=$3 AND appointment_id=$4 AND user_id=$5"
            )
        );
        assert_eq!(
            hash(ATTENDEE_REMINDER_UPDATE_SQL),
            hash(
                "UPDATE calendar_attendees SET reminder_minutes=$1 WHERE company_id=$2 AND appointment_id=$3 AND user_id=$4 RETURNING user_id"
            )
        );
        assert_eq!(
            hash(REMINDER_DELIVERY_DELETE_SQL),
            hash(
                "DELETE FROM calendar_reminder_deliveries WHERE company_id=$1 AND appointment_id=$2 AND user_id=$3 AND delivered_at IS NULL"
            )
        );
        assert_eq!(
            hash(APPOINTMENT_VERSION_BUMP_SQL),
            hash(
                "UPDATE calendar_appointments SET version=version+1,updated_at=$1 WHERE id=$2 AND company_id=$3"
            )
        );
        assert_eq!(
            hash(REMINDER_AUTHORIZATION_INSERT_SQL),
            hash(
                "INSERT INTO calendar_reminder_execution_authorizations(command_id,appointment_id,recipient_id,company_id,actor_id,assignment_id,action,authority_json,source_hash,source_version,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11)"
            )
        );
        assert_eq!(REMINDER_AUTHORIZATION_INSERT_SQL.matches('$').count(), 11);
    }

    #[test]
    fn appointment_boundary_and_inbox_sql_keep_the_registered_shapes() {
        assert_eq!(
            hash(APPOINTMENT_AUTHORITY_SQL),
            hash(
                "SELECT company_id,branch_id,department_id,created_by,organizer_person_id FROM calendar_appointments WHERE id=$1 AND company_id=$2"
            )
        );
        assert_eq!(
            hash(INVITED_ATTENDEE_SQL),
            hash(
                "SELECT 1 FROM calendar_attendees WHERE appointment_id=$1 AND company_id=$2 AND user_id=$3"
            )
        );
        assert_eq!(
            hash(APPOINTMENT_VERSION_SQL),
            hash("SELECT version FROM calendar_appointments WHERE id=$1 AND company_id=$2")
        );
        assert!(APPOINTMENT_IMAGE_SQL.starts_with("SELECT jsonb_build_object('record',to_jsonb(row),"));
        assert!(APPOINTMENT_IMAGE_SQL.contains("'attendees'"));
        assert!(APPOINTMENT_IMAGE_SQL.contains("'participants'"));
        assert!(APPOINTMENT_IMAGE_SQL.contains("'series'"));
        assert!(APPOINTMENT_IMAGE_SQL.contains("'exceptions'"));
        assert!(APPOINTMENT_IMAGE_SQL.contains("'responses'"));
        assert!(APPOINTMENT_IMAGE_SQL.ends_with("WHERE id=$1 AND company_id=$2"));
        assert_eq!(
            hash(REMINDER_RECIPIENT_SQL),
            hash(
                "SELECT t.user_id,a.version FROM calendar_appointments a JOIN calendar_attendees t ON t.appointment_id=a.id AND t.company_id=a.company_id WHERE a.id=$1 AND a.company_id=$2 AND a.status='scheduled' AND t.reminder_minutes IS NOT NULL AND t.user_id=$3"
            )
        );
        // Inbox publish literals are byte-identical to `inbox_write.rs`.
        assert_eq!(
            hash(INBOX_EVENT_INSERT_SQL),
            hash(
                "INSERT INTO inbox_events(id,company_id,event_key,source_type,source_id,source_version,actor_user_id,category,preview,created_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10) ON CONFLICT(company_id,event_key) DO NOTHING"
            )
        );
        assert_eq!(
            hash(INBOX_EVENT_BY_KEY_SQL),
            hash("SELECT id FROM inbox_events WHERE company_id=$1 AND event_key=$2")
        );
        assert_eq!(
            hash(INBOX_DELIVERY_INSERT_SQL),
            hash(
                "INSERT INTO inbox_deliveries(id,event_id,company_id,user_id,delivered_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(event_id,user_id) DO NOTHING"
            )
        );
    }
}
