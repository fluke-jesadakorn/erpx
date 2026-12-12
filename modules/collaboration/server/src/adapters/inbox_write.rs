//! Postgres execution for the native Inbox write commands.
//!
//! The only layer that owns inbox SQL text or touches the caller's
//! connection for writes. Every statement is the byte-identical owner
//! literal retired from `notification_statement.rs`
//! (`inbox_event_insert`, `inbox_delivery_insert`, `inbox_delivery_state`,
//! `inbox_staff_notification_read`, `inbox_notice_insert`,
//! `inbox_notice_target_insert`, `inbox_event_by_key`,
//! `inbox_notice_exists`, `inbox_recent_notice_count`, `inbox_candidate`,
//! `inbox_delivery_native_owned`), with `?` rendered to sqlx `$n` in
//! order. Calendar visibility reuses the retained calendar reads from
//! `inbox_calendar`. The identity/organization audience statements stay
//! composition delegates and fail closed when no delegate is supplied,
//! exactly as the retained cross-owner ports do.

use crate::adapters::command_ledger::{self, LedgerRows};
use crate::application::inbox_write::{
    CandidateFacts, InboxWriteError, InboxWriteFuture, InboxWriteRepository,
};
use crate::domain::inbox_write::{
    AudienceNode, InboxActor, NoticeReceipt,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use sqlx::{PgConnection, Row};
use std::sync::Arc;

type Error = InboxWriteError;

fn unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "INBOX_WRITE_UNAVAILABLE",
        "The native Inbox write is unavailable.",
    )
    .into()
}

fn audience_unavailable() -> Error {
    BusinessError::new(
        FailureKind::Unavailable,
        "INBOX_AUDIENCE_PORT_UNAVAILABLE",
        "This notice audience requires its owning workspace.",
    )
    .into()
}

/// Identity/organization audience delegate, supplied by composition over
/// the retained native control-read plans (`pc_role_allows_query`,
/// `pc_inbox_audience_recipients`, `pc_active_recipients_json`) and the
/// organization node read. The owner never copies those statements.
pub trait InboxAudienceDelegate: Send + Sync {
    fn broadcast_permission<'a>(
        &'a self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
    ) -> InboxWriteFuture<'a, bool>;

    fn audience_node<'a>(
        &'a self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<AudienceNode>>;

    fn audience_recipients<'a>(
        &'a self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        kind: &'static str,
        id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>>;

    fn active_recipients<'a>(
        &'a self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        ids: &'a [String],
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>>;
}

/// Fail-closed delegate used when composition has not supplied the
/// identity/organization audience ports.
pub struct UnavailableInboxAudience;

impl InboxAudienceDelegate for UnavailableInboxAudience {
    fn broadcast_permission<'a>(
        &'a self,
        _connection: Option<&'a mut PgConnection>,
        _actor: &'a InboxActor,
    ) -> InboxWriteFuture<'a, bool> {
        Box::pin(async move { Err(audience_unavailable()) })
    }

    fn audience_node<'a>(
        &'a self,
        _connection: Option<&'a mut PgConnection>,
        _actor: &'a InboxActor,
        _id: &'a str,
    ) -> InboxWriteFuture<'a, Option<AudienceNode>> {
        Box::pin(async move { Err(audience_unavailable()) })
    }

    fn audience_recipients<'a>(
        &'a self,
        _connection: Option<&'a mut PgConnection>,
        _actor: &'a InboxActor,
        _kind: &'static str,
        _id: &'a str,
        _now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>> {
        Box::pin(async move { Err(audience_unavailable()) })
    }

    fn active_recipients<'a>(
        &'a self,
        _connection: Option<&'a mut PgConnection>,
        _actor: &'a InboxActor,
        _ids: &'a [String],
        _now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>> {
        Box::pin(async move { Err(audience_unavailable()) })
    }
}

/// Postgres-backed Inbox write repository on the caller's serializable
/// unit. Composition supplies the audience delegate; visibility and
/// field-state ports stay with the composition backend that opens the
/// unit, mirroring the retained adapter split.
pub struct PgInboxWriteRepository {
    audience: Arc<dyn InboxAudienceDelegate>,
}

impl PgInboxWriteRepository {
    pub fn new(audience: Arc<dyn InboxAudienceDelegate>) -> Self {
        Self { audience }
    }

    pub fn without_audience() -> Self {
        Self {
            audience: Arc::new(UnavailableInboxAudience),
        }
    }
}

impl Default for PgInboxWriteRepository {
    fn default() -> Self {
        Self::without_audience()
    }
}

impl InboxWriteRepository for PgInboxWriteRepository {
    fn replay<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        key: &'a str,
        operation: &'a str,
        record_id: &'a str,
        fingerprint: &'a str,
    ) -> InboxWriteFuture<'a, Option<NoticeReceipt>> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let value = command_ledger::replay(
                connection,
                key,
                operation,
                &actor.user_id,
                record_id,
                fingerprint,
            )
            .await?;
            match value {
                None => Ok(None),
                Some(value) => {
                    let receipt: NoticeReceipt = serde_json::from_value(value)
                        .map_err(|_| unavailable())?;
                    Ok(Some(receipt))
                }
            }
        })
    }

    fn commit_notice<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        key: &'a str,
        operation: &'a str,
        fingerprint: &'a str,
        result: &'a NoticeReceipt,
        now: i64,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let value = serde_json::to_value(result).map_err(|_| unavailable())?;
            command_ledger::write_ledger(
                connection,
                LedgerRows {
                    key,
                    operation,
                    actor: &actor.user_id,
                    assignment: &actor.assignment_id,
                    record_id: &result.id,
                    record_version: 1,
                    fingerprint,
                    result: &value,
                    record_type: "inbox_notice",
                    purpose: "Send notice",
                    event_type: "inbox.notice.sent",
                    now,
                },
            )
            .await?;
            Ok(())
        })
    }

    fn broadcast_permission<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
    ) -> InboxWriteFuture<'a, bool> {
        self.audience.broadcast_permission(connection, actor)
    }

    fn audience_node<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<AudienceNode>> {
        self.audience.audience_node(connection, actor, id)
    }

    fn recent_notice_count<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        after: i64,
    ) -> InboxWriteFuture<'a, i64> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            // Retained `SELECT count(*)::int n ...`: exactly one row.
            let count: i64 = sqlx::query_scalar(
                "SELECT count(*)::int8 FROM inbox_notices WHERE company_id=$1 AND sender_user_id=$2 AND created_at>$3",
            )
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .bind(after)
            .fetch_one(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(count)
        })
    }

    fn audience_recipients<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        kind: &'static str,
        id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>> {
        self.audience
            .audience_recipients(connection, actor, kind, id, now)
    }

    fn active_recipients<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        ids: &'a [String],
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>> {
        self.audience.active_recipients(connection, actor, ids, now)
    }

    fn insert_notice<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        notice_id: &'a str,
        actor: &'a InboxActor,
        title: &'a str,
        body: &'a str,
        audience_json: &'a str,
        recipient_count: i64,
        now: i64,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            sqlx::query(
                "INSERT INTO inbox_notices(id,company_id,sender_user_id,title,body,audience_json,recipient_count,created_at) VALUES($1,$2,$3,$4,$5,$6::jsonb,$7,$8)",
            )
            .bind(notice_id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .bind(title)
            .bind(body)
            .bind(audience_json)
            .bind(recipient_count)
            .bind(now)
            .execute(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(())
        })
    }

    fn insert_event<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        event_id: &'a str,
        actor: &'a InboxActor,
        key: &'a str,
        source_id: &'a str,
        preview: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            sqlx::query(
                "INSERT INTO inbox_events(id,company_id,event_key,source_type,source_id,source_version,actor_user_id,category,preview,created_at) VALUES($1,$2,$3,'notice',$4,1,$5,'notice',$6,$7) ON CONFLICT(company_id,event_key) DO NOTHING",
            )
            .bind(event_id)
            .bind(&actor.company_id)
            .bind(key)
            .bind(source_id)
            .bind(&actor.user_id)
            .bind(preview)
            .bind(now)
            .execute(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(())
        })
    }

    fn event_id_by_key<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        key: &'a str,
    ) -> InboxWriteFuture<'a, Option<String>> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let id: Option<String> =
                sqlx::query_scalar("SELECT id FROM inbox_events WHERE company_id=$1 AND event_key=$2")
                    .bind(&actor.company_id)
                    .bind(key)
                    .fetch_optional(&mut *connection)
                    .await
                    .map_err(|_| unavailable())?;
            Ok(id)
        })
    }

    fn insert_delivery<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        delivery_id: &'a str,
        event_id: &'a str,
        actor: &'a InboxActor,
        user_id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            sqlx::query(
                "INSERT INTO inbox_deliveries(id,event_id,company_id,user_id,delivered_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(event_id,user_id) DO NOTHING",
            )
            .bind(delivery_id)
            .bind(event_id)
            .bind(&actor.company_id)
            .bind(user_id)
            .bind(now)
            .execute(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(())
        })
    }

    fn insert_target<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        notice_id: &'a str,
        actor: &'a InboxActor,
        user_id: &'a str,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            sqlx::query(
                "INSERT INTO inbox_notice_targets(notice_id,company_id,user_id) VALUES($1,$2,$3)",
            )
            .bind(notice_id)
            .bind(&actor.company_id)
            .bind(user_id)
            .execute(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(())
        })
    }

    fn candidate<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<CandidateFacts>> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let row = sqlx::query(
                "SELECT d.id,d.event_id,d.read_at,d.archived_at,e.source_type,e.source_id FROM inbox_deliveries d JOIN inbox_events e ON e.id=d.event_id WHERE d.id=$1 AND d.company_id=$2 AND d.user_id=$3",
            )
            .bind(id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            match row {
                None => Ok(None),
                Some(row) => Ok(Some(CandidateFacts {
                    id: row.try_get("id").map_err(|_| unavailable())?,
                    event_id: row.try_get("event_id").map_err(|_| unavailable())?,
                    read_at: row.try_get("read_at").map_err(|_| unavailable())?,
                    archived_at: row
                        .try_get("archived_at")
                        .map_err(|_| unavailable())?,
                    source_type: row.try_get("source_type").map_err(|_| unavailable())?,
                    source_id: row.try_get("source_id").map_err(|_| unavailable())?,
                })),
            }
        })
    }

    fn delivery_native_owned<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, bool> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let owned: Option<i32> = sqlx::query_scalar(
                "SELECT CASE WHEN e.source_type IN('field_service_order','operational_exception','collaboration_action','support_ticket','stock_count','invoice','journal') AND erpx_field_push_source(e.source_type,e.source_id,e.company_id) THEN 1 ELSE 0 END FROM inbox_deliveries d JOIN inbox_events e ON e.id=d.event_id AND e.company_id=d.company_id WHERE d.id=$1 AND d.company_id=$2 AND d.user_id=$3",
            )
            .bind(id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(owned == Some(1))
        })
    }

    fn notice_exists<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let hit: Option<String> =
                sqlx::query_scalar("SELECT id FROM inbox_notices WHERE id=$1 AND company_id=$2")
                    .bind(source_id)
                    .bind(&actor.company_id)
                    .fetch_optional(&mut *connection)
                    .await
                    .map_err(|_| unavailable())?;
            Ok(hit.is_some())
        })
    }

    fn calendar_appointment_exists<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let hit: Option<String> = sqlx::query_scalar(
                "SELECT id FROM calendar_appointments WHERE id=$1 AND company_id=$2",
            )
            .bind(source_id)
            .bind(&actor.company_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(hit.is_some())
        })
    }

    fn calendar_recipient_exists<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            let hit: Option<i32> = sqlx::query_scalar(
                "SELECT 1 FROM calendar_attendees WHERE appointment_id=$1 AND company_id=$2 AND user_id=$3 UNION ALL SELECT 1 FROM calendar_appointments WHERE id=$4 AND company_id=$5 AND created_by=$6 LIMIT 1",
            )
            .bind(source_id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .bind(source_id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .fetch_optional(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(hit.is_some())
        })
    }

    fn change_delivery_state<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
        read_at: Option<i64>,
        archived_at: Option<i64>,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            sqlx::query(
                "UPDATE inbox_deliveries SET read_at=$1,archived_at=$2 WHERE id=$3 AND company_id=$4 AND user_id=$5",
            )
            .bind(read_at)
            .bind(archived_at)
            .bind(id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .execute(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(())
        })
    }

    fn change_legacy_state<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
        read_at: Option<i64>,
    ) -> InboxWriteFuture<'a, ()> {
        Box::pin(async move {
            let connection = connection.ok_or_else(unavailable)?;
            sqlx::query(
                "UPDATE staff_notifications SET read_at=$1 WHERE id=$2 AND company_id=$3 AND user_id=$4",
            )
            .bind(read_at)
            .bind(id)
            .bind(&actor.company_id)
            .bind(&actor.user_id)
            .execute(&mut *connection)
            .await
            .map_err(|_| unavailable())?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audience_kind_labels_match_the_retained_vocabulary() {
        use crate::domain::inbox_write::AudienceKind;
        assert_eq!(AudienceKind::Company.as_str(), "company");
        assert_eq!(AudienceKind::Branch.as_str(), "branch");
        assert_eq!(AudienceKind::Department.as_str(), "department");
    }
}
