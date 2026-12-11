//! Application use cases for the native Inbox write commands.
//!
//! Mirrors the retained `sendPreparedNotice` and `changeInboxState`
//! sequencing (application/inbox.ts) statement for statement: ledger
//! replay first, then broadcast permission/scope, the hourly rate limit,
//! audience resolution, active-recipient validation, the notice/event/
//! delivery/target writes and the ledger commit; and for state changes,
//! the native-owned field branch, candidate visibility resolution, the
//! timestamp projection and the delivery (+ legacy) updates. The caller
//! owns the serializable transaction; repositories execute owner SQL on
//! it and never commit.

use crate::adapters::command_ledger::fingerprint;
use crate::domain::inbox_write::{
    AudienceNode, InboxActor, InboxStateInput, InboxStateReceipt, NoticeInput, NoticeReceipt,
    STAFF_NOTIFICATION_SOURCE_TYPES, audience_json, broadcast_scope_allowed, field_required,
    item_not_found, named_audience_json, normalize_recipients, notice_preview,
    project_timestamps,
};
use erpx_platform_runtime_server::public::postgres::PgTransactionError;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use sqlx::PgConnection;
use std::future::Future;
use std::pin::Pin;

pub type InboxWriteError = PgTransactionError<BusinessError>;
pub type InboxWriteResult<T> = Result<T, InboxWriteError>;
pub type InboxWriteFuture<'a, T> = Pin<Box<dyn Future<Output = InboxWriteResult<T>> + Send + 'a>>;

fn business<T>(kind: FailureKind, code: &'static str, message: &'static str) -> InboxWriteResult<T> {
    Err(BusinessError::new(kind, code, message).into())
}

/// One delivery candidate row as the retained `candidate` read returns it.
#[derive(Clone, Debug)]
pub struct CandidateFacts {
    pub id: String,
    pub event_id: String,
    pub read_at: Option<i64>,
    pub archived_at: Option<i64>,
    pub source_type: String,
    pub source_id: String,
}

/// Owner repository port. The Postgres adapter in this crate implements
/// the collaboration-owned statements and the ledger rows; the identity /
/// organization statements stay composition ports reached through the
/// audience methods below, exactly as the retained adapter split them
/// (identity-access owner1, organization owner2).
pub trait InboxWriteRepository: Send {
    fn replay<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        key: &'a str,
        operation: &'a str,
        record_id: &'a str,
        fingerprint: &'a str,
    ) -> InboxWriteFuture<'a, Option<NoticeReceipt>>;

    fn commit_notice<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        key: &'a str,
        operation: &'a str,
        fingerprint: &'a str,
        result: &'a NoticeReceipt,
        now: i64,
    ) -> InboxWriteFuture<'a, ()>;

    /// `pc_role_allows_query(role, company, "inbox.notice.broadcast")`.
    fn broadcast_permission<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
    ) -> InboxWriteFuture<'a, bool>;

    /// Organization node read for the broadcast audience.
    fn audience_node<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<AudienceNode>>;

    fn recent_notice_count<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        after: i64,
    ) -> InboxWriteFuture<'a, i64>;

    /// `pc_inbox_audience_recipients` for one audience kind/id.
    fn audience_recipients<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        kind: &'static str,
        id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>>;

    /// `pc_active_recipients_json`: the active subset of `ids`.
    fn active_recipients<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        ids: &'a [String],
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>>;

    fn insert_notice<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        notice_id: &'a str,
        actor: &'a InboxActor,
        title: &'a str,
        body: &'a str,
        audience_json: &'a str,
        recipient_count: i64,
        now: i64,
    ) -> InboxWriteFuture<'a, ()>;

    fn insert_event<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        event_id: &'a str,
        actor: &'a InboxActor,
        key: &'a str,
        source_id: &'a str,
        preview: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, ()>;

    fn event_id_by_key<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        key: &'a str,
    ) -> InboxWriteFuture<'a, Option<String>>;

    fn insert_delivery<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        delivery_id: &'a str,
        event_id: &'a str,
        actor: &'a InboxActor,
        user_id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, ()>;

    fn insert_target<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        notice_id: &'a str,
        actor: &'a InboxActor,
        user_id: &'a str,
    ) -> InboxWriteFuture<'a, ()>;

    fn candidate<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<CandidateFacts>>;

    /// The retained `deliveryNativeOwned` probe (field-owned sources).
    fn delivery_native_owned<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn notice_exists<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn calendar_appointment_exists<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn calendar_recipient_exists<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn change_delivery_state<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        id: &'a str,
        read_at: Option<i64>,
        archived_at: Option<i64>,
    ) -> InboxWriteFuture<'a, ()>;

    fn change_legacy_state<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        id: &'a str,
        read_at: Option<i64>,
    ) -> InboxWriteFuture<'a, ()>;
}

/// Cross-owner visibility for legacy staff-notification sources
/// (`visibleNotifications` in the retained application). Composition
/// supplies the owning resolvers; this port only answers "is this
/// candidate visible to the actor".
pub trait InboxVisibilityPort: Send {
    fn staff_visible<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        candidate: &'a CandidateFacts,
    ) -> InboxWriteFuture<'a, bool>;
}

/// Native-owned Field Inbox state command (`nativeFieldInboxState`).
/// Composition supplies the field-service native client; an unconfigured
/// port fails closed exactly as the retained client does.
pub trait InboxFieldStatePort: Send {
    fn change_field_state<'a>(
        &'a mut self,
        connection: &'a mut PgConnection,
        actor: &'a InboxActor,
        id: &'a str,
        state: InboxStateInput,
        key: &'a str,
    ) -> InboxWriteFuture<'a, InboxStateReceipt>;
}

pub const NOTICE_SEND_OPERATION: &str = "inbox.notice.send";

/// Retained `sendPreparedNotice` sequencing. `now` is the caller's clock
/// read, matching `ports.clock.now()` in the retained application.
pub async fn send_notice<R: InboxWriteRepository>(
    connection: &mut PgConnection,
    repository: &mut R,
    actor: &InboxActor,
    input: &NoticeInput,
    key: &str,
    now: i64,
) -> InboxWriteResult<NoticeReceipt> {
    let id = format!("notice-{key}");
    let fingerprint = fingerprint(NOTICE_SEND_OPERATION, &input);
    if let Some(replay) = repository
        .replay(connection, actor, key, NOTICE_SEND_OPERATION, &id, &fingerprint)
        .await?
    {
        return Ok(replay);
    }

    if let Some(audience) = &input.audience {
        let allowed = actor.can_broadcast
            && repository.broadcast_permission(connection, actor).await?;
        if !allowed {
            return business(
                FailureKind::Forbidden,
                "BROADCAST_FORBIDDEN",
                "Your role cannot broadcast notices.",
            );
        }
        let node = repository
            .audience_node(connection, actor, &audience.id)
            .await?;
        if !broadcast_scope_allowed(actor, audience.clone(), node.as_ref()) {
            return business(
                FailureKind::Forbidden,
                "BROADCAST_SCOPE",
                "Choose an audience inside your current scope.",
            );
        }
    }

    let recent = repository
        .recent_notice_count(connection, actor, now - 3_600_000)
        .await?;
    if recent >= 20 {
        // 429 in the retained envelope; the HTTP layer maps this code.
        return business(
            FailureKind::InvalidInput,
            "NOTICE_RATE_LIMIT",
            "Try again after your notice limit resets.",
        );
    }

    let mut ids: Vec<String> = if let Some(audience) = &input.audience {
        let resolved = repository
            .audience_recipients(connection, actor, audience.kind.as_str(), &audience.id, now)
            .await?;
        if resolved.len() > 10_000 {
            return business(
                FailureKind::InvalidInput,
                "AUDIENCE_TOO_LARGE",
                "Choose a smaller audience.",
            );
        }
        resolved
    } else {
        input.recipients.clone()
    };
    ids = normalize_recipients(&actor.user_id, &ids);
    if ids.is_empty() {
        return business(
            FailureKind::InvalidInput,
            "NO_RECIPIENTS",
            "Choose at least one colleague.",
        );
    }
    let active = repository
        .active_recipients(connection, actor, &ids, now)
        .await?;
    if active.len() != ids.len() {
        return business(
            FailureKind::InvalidInput,
            "RECIPIENT_UNAVAILABLE",
            "Choose active accounts in this Company.",
        );
    }

    let result = NoticeReceipt {
        id: id.clone(),
        recipient_count: ids.len() as i64,
    };
    let audience_json = match &input.audience {
        Some(audience) => audience_json(audience.clone()),
        None => named_audience_json(&ids),
    };
    repository
        .insert_notice(
            connection,
            &id,
            actor,
            &input.title,
            &input.body,
            &audience_json,
            ids.len() as i64,
            now,
        )
        .await?;

    // Retained publishInboxEvent for the notice row: one event keyed
    // `notice:{id}`, direct deliveries for named sends, pending targets
    // for broadcasts (drained later by drainInboxNotices).
    let event_key = format!("notice:{id}");
    let provisional_event_id = format!("notice-event-{id}");
    repository
        .insert_event(
            connection,
            &provisional_event_id,
            actor,
            &event_key,
            &id,
            &notice_preview(&input.title, &input.body),
            now,
        )
        .await?;
    let event_id = repository
        .event_id_by_key(connection, actor, &event_key)
        .await?
        .ok_or_else(|| {
            BusinessError::new(
                FailureKind::Unavailable,
                "INBOX_EVENT_MISSING",
                "The notice event is unavailable.",
            )
        })?;
    if input.audience.is_some() {
        for user_id in &ids {
            repository.insert_target(connection, &id, actor, user_id).await?;
        }
    } else {
        for user_id in &ids {
            let delivery_id = format!("{event_id}-{user_id}");
            repository
                .insert_delivery(connection, &delivery_id, &event_id, actor, user_id, now)
                .await?;
        }
    }

    repository
        .commit_notice(
            connection,
            actor,
            key,
            NOTICE_SEND_OPERATION,
            &fingerprint,
            &result,
            now,
        )
        .await?;
    Ok(result)
}

/// Retained candidate visibility resolution for state changes.
async fn resolve_visible<R: InboxWriteRepository, V: InboxVisibilityPort>(
    connection: &mut PgConnection,
    repository: &mut R,
    visibility: &mut V,
    actor: &InboxActor,
    candidate: &CandidateFacts,
) -> InboxWriteResult<bool> {
    match candidate.source_type.as_str() {
        "notice" => repository
            .notice_exists(connection, actor, &candidate.source_id)
            .await,
        "calendar_appointment" => {
            if !repository
                .calendar_appointment_exists(connection, actor, &candidate.source_id)
                .await?
            {
                return Ok(false);
            }
            repository
                .calendar_recipient_exists(connection, actor, &candidate.source_id)
                .await
        }
        "calendar_removed" => {
            repository
                .calendar_appointment_exists(connection, actor, &candidate.source_id)
                .await
        }
        "field_service_order" => Err(field_required().into()),
        other => {
            if !STAFF_NOTIFICATION_SOURCE_TYPES.contains(&other) {
                return Ok(false);
            }
            visibility
                .staff_visible(connection, actor, candidate)
                .await
        }
    }
}

/// Retained `changeInboxState` including the adapter's native-owned
/// field branch, which runs before the candidate read.
pub async fn change_inbox_state<R: InboxWriteRepository, V: InboxVisibilityPort, F: InboxFieldStatePort>(
    connection: &mut PgConnection,
    repository: &mut R,
    visibility: &mut V,
    field: &mut F,
    actor: &InboxActor,
    id: &str,
    state: InboxStateInput,
    key: &str,
    now: i64,
) -> InboxWriteResult<InboxStateReceipt> {
    if repository
        .delivery_native_owned(connection, actor, id)
        .await?
    {
        return field
            .change_field_state(connection, actor, id, state, key)
            .await;
    }
    let candidate = repository.candidate(connection, actor, id).await?;
    let Some(candidate) = candidate else {
        return Err(item_not_found().into());
    };
    if !resolve_visible(connection, repository, visibility, actor, &candidate).await? {
        return Err(item_not_found().into());
    }
    let (read_at, archived_at) = project_timestamps(
        state,
        candidate.read_at,
        candidate.archived_at,
        now,
    );
    repository
        .change_delivery_state(connection, actor, id, read_at, archived_at)
        .await?;
    if candidate.event_id.starts_with("legacy:") {
        repository
            .change_legacy_state(connection, actor, id, read_at)
            .await?;
    }
    Ok(InboxStateReceipt {
        id: id.to_owned(),
        read_at,
        archived_at,
    })
}
