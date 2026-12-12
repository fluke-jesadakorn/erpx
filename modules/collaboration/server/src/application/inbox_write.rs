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
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        key: &'a str,
        operation: &'a str,
        record_id: &'a str,
        fingerprint: &'a str,
    ) -> InboxWriteFuture<'a, Option<NoticeReceipt>>;

    fn commit_notice<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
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
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
    ) -> InboxWriteFuture<'a, bool>;

    /// Organization node read for the broadcast audience.
    fn audience_node<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<AudienceNode>>;

    fn recent_notice_count<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        after: i64,
    ) -> InboxWriteFuture<'a, i64>;

    /// `pc_inbox_audience_recipients` for one audience kind/id.
    fn audience_recipients<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        kind: &'static str,
        id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>>;

    /// `pc_active_recipients_json`: the active subset of `ids`.
    fn active_recipients<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        ids: &'a [String],
        now: i64,
    ) -> InboxWriteFuture<'a, Vec<String>>;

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
    ) -> InboxWriteFuture<'a, ()>;

    fn insert_event<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        event_id: &'a str,
        actor: &'a InboxActor,
        key: &'a str,
        source_id: &'a str,
        preview: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, ()>;

    fn event_id_by_key<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        key: &'a str,
    ) -> InboxWriteFuture<'a, Option<String>>;

    fn insert_delivery<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        delivery_id: &'a str,
        event_id: &'a str,
        actor: &'a InboxActor,
        user_id: &'a str,
        now: i64,
    ) -> InboxWriteFuture<'a, ()>;

    fn insert_target<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        notice_id: &'a str,
        actor: &'a InboxActor,
        user_id: &'a str,
    ) -> InboxWriteFuture<'a, ()>;

    fn candidate<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, Option<CandidateFacts>>;

    /// The retained `deliveryNativeOwned` probe (field-owned sources).
    fn delivery_native_owned<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn notice_exists<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn calendar_appointment_exists<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn calendar_recipient_exists<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        source_id: &'a str,
    ) -> InboxWriteFuture<'a, bool>;

    fn change_delivery_state<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
        actor: &'a InboxActor,
        id: &'a str,
        read_at: Option<i64>,
        archived_at: Option<i64>,
    ) -> InboxWriteFuture<'a, ()>;

    fn change_legacy_state<'a>(
        &'a mut self,
        connection: Option<&'a mut PgConnection>,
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
        connection: Option<&'a mut PgConnection>,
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
        connection: Option<&'a mut PgConnection>,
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
    mut connection: Option<&mut PgConnection>,
    repository: &mut R,
    actor: &InboxActor,
    input: &NoticeInput,
    key: &str,
    now: i64,
) -> InboxWriteResult<NoticeReceipt> {
    let id = format!("notice-{key}");
    let fingerprint = fingerprint(NOTICE_SEND_OPERATION, &input);
    if let Some(replay) = repository
        .replay(connection.as_deref_mut(), actor, key, NOTICE_SEND_OPERATION, &id, &fingerprint)
        .await?
    {
        return Ok(replay);
    }

    if let Some(audience) = &input.audience {
        let allowed = actor.can_broadcast
            && repository.broadcast_permission(connection.as_deref_mut(), actor).await?;
        if !allowed {
            return business(
                FailureKind::Forbidden,
                "BROADCAST_FORBIDDEN",
                "Your role cannot broadcast notices.",
            );
        }
        let node = repository
            .audience_node(connection.as_deref_mut(), actor, &audience.id)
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
        .recent_notice_count(connection.as_deref_mut(), actor, now - 3_600_000)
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
            .audience_recipients(connection.as_deref_mut(), actor, audience.kind.as_str(), &audience.id, now)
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
        .active_recipients(connection.as_deref_mut(), actor, &ids, now)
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
            connection.as_deref_mut(),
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
            connection.as_deref_mut(),
            &provisional_event_id,
            actor,
            &event_key,
            &id,
            &notice_preview(&input.title, &input.body),
            now,
        )
        .await?;
    let event_id = repository
        .event_id_by_key(connection.as_deref_mut(), actor, &event_key)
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
            repository.insert_target(connection.as_deref_mut(), &id, actor, user_id).await?;
        }
    } else {
        for user_id in &ids {
            let delivery_id = format!("{event_id}-{user_id}");
            repository
                .insert_delivery(connection.as_deref_mut(), &delivery_id, &event_id, actor, user_id, now)
                .await?;
        }
    }

    repository
        .commit_notice(
            connection.as_deref_mut(),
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
    mut connection: Option<&mut PgConnection>,
    repository: &mut R,
    visibility: &mut V,
    actor: &InboxActor,
    candidate: &CandidateFacts,
) -> InboxWriteResult<bool> {
    match candidate.source_type.as_str() {
        "notice" => repository
            .notice_exists(connection.as_deref_mut(), actor, &candidate.source_id)
            .await,
        "calendar_appointment" => {
            if !repository
                .calendar_appointment_exists(connection.as_deref_mut(), actor, &candidate.source_id)
                .await?
            {
                return Ok(false);
            }
            repository
                .calendar_recipient_exists(connection.as_deref_mut(), actor, &candidate.source_id)
                .await
        }
        "calendar_removed" => {
            repository
                .calendar_appointment_exists(connection.as_deref_mut(), actor, &candidate.source_id)
                .await
        }
        "field_service_order" => Err(field_required().into()),
        other => {
            if !STAFF_NOTIFICATION_SOURCE_TYPES.contains(&other) {
                return Ok(false);
            }
            visibility
                .staff_visible(connection.as_deref_mut(), actor, candidate)
                .await
        }
    }
}

/// Retained `changeInboxState` including the adapter's native-owned
/// field branch, which runs before the candidate read.
pub async fn change_inbox_state<R: InboxWriteRepository, V: InboxVisibilityPort, F: InboxFieldStatePort>(
    mut connection: Option<&mut PgConnection>,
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
        .delivery_native_owned(connection.as_deref_mut(), actor, id)
        .await?
    {
        return field
            .change_field_state(connection.as_deref_mut(), actor, id, state, key)
            .await;
    }
    let candidate = repository.candidate(connection.as_deref_mut(), actor, id).await?;
    let Some(candidate) = candidate else {
        return Err(item_not_found().into());
    };
    if !resolve_visible(connection.as_deref_mut(), repository, visibility, actor, &candidate).await? {
        return Err(item_not_found().into());
    }
    let (read_at, archived_at) = project_timestamps(
        state,
        candidate.read_at,
        candidate.archived_at,
        now,
    );
    repository
        .change_delivery_state(connection.as_deref_mut(), actor, id, read_at, archived_at)
        .await?;
    if candidate.event_id.starts_with("legacy:") {
        repository
            .change_legacy_state(connection.as_deref_mut(), actor, id, read_at)
            .await?;
    }
    Ok(InboxStateReceipt {
        id: id.to_owned(),
        read_at,
        archived_at,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor() -> InboxActor {
        InboxActor {
            company_id: "c-1".into(),
            user_id: "u-1".into(),
            role: "member".into(),
            branch_id: None,
            department_id: None,
            can_broadcast: false,
            assignment_id: "a-1".into(),
        }
    }

    fn candidate(source_type: &str, event_id: &str) -> CandidateFacts {
        CandidateFacts {
            id: "d-1".into(),
            event_id: event_id.into(),
            read_at: None,
            archived_at: Some(9),
            source_type: source_type.into(),
            source_id: "s-1".into(),
        }
    }

    #[derive(Default)]
    struct FakeRepo {
        native_owned: bool,
        candidate: Option<CandidateFacts>,
        notice: bool,
        appointment: bool,
        recipient: bool,
        candidate_reads: usize,
        delivery_writes: Vec<(Option<i64>, Option<i64>)>,
        legacy_writes: Vec<Option<i64>>,
    }

    impl InboxWriteRepository for FakeRepo {
        fn replay<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _k: &'a str,
            _o: &'a str,
            _r: &'a str,
            _f: &'a str,
        ) -> InboxWriteFuture<'a, Option<NoticeReceipt>> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn commit_notice<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _k: &'a str,
            _o: &'a str,
            _f: &'a str,
            _r: &'a NoticeReceipt,
            _n: i64,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn broadcast_permission<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
        ) -> InboxWriteFuture<'a, bool> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn audience_node<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _id: &'a str,
        ) -> InboxWriteFuture<'a, Option<AudienceNode>> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn recent_notice_count<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _after: i64,
        ) -> InboxWriteFuture<'a, i64> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn audience_recipients<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _kind: &'static str,
            _id: &'a str,
            _now: i64,
        ) -> InboxWriteFuture<'a, Vec<String>> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn active_recipients<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _ids: &'a [String],
            _now: i64,
        ) -> InboxWriteFuture<'a, Vec<String>> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn insert_notice<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _id: &'a str,
            _a: &'a InboxActor,
            _t: &'a str,
            _b: &'a str,
            _aj: &'a str,
            _rc: i64,
            _now: i64,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn insert_event<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _eid: &'a str,
            _a: &'a InboxActor,
            _k: &'a str,
            _sid: &'a str,
            _p: &'a str,
            _now: i64,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn event_id_by_key<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _k: &'a str,
        ) -> InboxWriteFuture<'a, Option<String>> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn insert_delivery<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _did: &'a str,
            _eid: &'a str,
            _a: &'a InboxActor,
            _uid: &'a str,
            _now: i64,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn insert_target<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _nid: &'a str,
            _a: &'a InboxActor,
            _uid: &'a str,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move { unreachable!("send path is not exercised here") })
        }
        fn candidate<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _id: &'a str,
        ) -> InboxWriteFuture<'a, Option<CandidateFacts>> {
            Box::pin(async move {
                self.candidate_reads += 1;
                Ok(self.candidate.clone())
            })
        }
        fn delivery_native_owned<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _id: &'a str,
        ) -> InboxWriteFuture<'a, bool> {
            Box::pin(async move { Ok(self.native_owned) })
        }
        fn notice_exists<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _sid: &'a str,
        ) -> InboxWriteFuture<'a, bool> {
            Box::pin(async move { Ok(self.notice) })
        }
        fn calendar_appointment_exists<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _sid: &'a str,
        ) -> InboxWriteFuture<'a, bool> {
            Box::pin(async move { Ok(self.appointment) })
        }
        fn calendar_recipient_exists<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _sid: &'a str,
        ) -> InboxWriteFuture<'a, bool> {
            Box::pin(async move { Ok(self.recipient) })
        }
        fn change_delivery_state<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _id: &'a str,
            read_at: Option<i64>,
            archived_at: Option<i64>,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move {
                self.delivery_writes.push((read_at, archived_at));
                Ok(())
            })
        }
        fn change_legacy_state<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _id: &'a str,
            read_at: Option<i64>,
        ) -> InboxWriteFuture<'a, ()> {
            Box::pin(async move {
                self.legacy_writes.push(read_at);
                Ok(())
            })
        }
    }

    struct FakeVisibility {
        visible: bool,
        calls: usize,
    }

    impl InboxVisibilityPort for FakeVisibility {
        fn staff_visible<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            _cand: &'a CandidateFacts,
        ) -> InboxWriteFuture<'a, bool> {
            Box::pin(async move {
                self.calls += 1;
                Ok(self.visible)
            })
        }
    }

    struct FakeField {
        receipt: InboxStateReceipt,
        seen: Vec<(String, InboxStateInput, String)>,
    }

    impl InboxFieldStatePort for FakeField {
        fn change_field_state<'a>(
            &'a mut self,
            _c: Option<&'a mut PgConnection>,
            _a: &'a InboxActor,
            id: &'a str,
            state: InboxStateInput,
            key: &'a str,
        ) -> InboxWriteFuture<'a, InboxStateReceipt> {
            Box::pin(async move {
                self.seen.push((id.to_owned(), state, key.to_owned()));
                Ok(self.receipt.clone())
            })
        }
    }

    fn fakes() -> (FakeRepo, FakeVisibility, FakeField) {
        (
            FakeRepo::default(),
            FakeVisibility {
                visible: true,
                calls: 0,
            },
            FakeField {
                receipt: InboxStateReceipt {
                    id: "d-1".into(),
                    read_at: Some(7),
                    archived_at: None,
                },
                seen: Vec::new(),
            },
        )
    }

    fn business(error: InboxWriteError) -> BusinessError {
        match error {
            PgTransactionError::Business(error) => error,
            PgTransactionError::Persistence(_) => panic!("expected a business error"),
        }
    }

    #[tokio::test]
    async fn native_owned_delivery_delegates_to_the_field_port_first() {
        let (mut repo, mut visibility, mut field) = fakes();
        repo.native_owned = true;
        repo.candidate = Some(candidate("task", "ev-1"));
        let receipt = change_inbox_state(
            None,
            &mut repo,
            &mut visibility,
            &mut field,
            &actor(),
            "d-1",
            InboxStateInput {
                read: Some(true),
                archived: None,
            },
            "key-1",
            100,
        )
        .await
        .unwrap();
        assert_eq!(receipt.read_at, Some(7));
        assert_eq!(repo.candidate_reads, 0);
        assert!(repo.delivery_writes.is_empty());
        assert_eq!(
            field.seen,
            [(
                "d-1".to_owned(),
                InboxStateInput {
                    read: Some(true),
                    archived: None
                },
                "key-1".to_owned()
            )]
        );
    }

    #[tokio::test]
    async fn missing_candidate_is_not_found_without_writes() {
        let (mut repo, mut visibility, mut field) = fakes();
        let error = business(
            change_inbox_state(
                None,
                &mut repo,
                &mut visibility,
                &mut field,
                &actor(),
                "d-1",
                InboxStateInput {
                    read: Some(true),
                    archived: None,
                },
                "key-1",
                100,
            )
            .await
            .unwrap_err(),
        );
        assert_eq!(error.code, "INBOX_ITEM_NOT_FOUND");
        assert_eq!(error.kind, FailureKind::NotFound);
        assert!(repo.delivery_writes.is_empty());
        assert!(field.seen.is_empty());
    }

    #[tokio::test]
    async fn invisible_sources_are_not_found() {
        // Notice source whose notice row is gone.
        let (mut repo, mut visibility, mut field) = fakes();
        repo.candidate = Some(candidate("notice", "ev-1"));
        let error = business(
            change_inbox_state(
                None,
                &mut repo,
                &mut visibility,
                &mut field,
                &actor(),
                "d-1",
                InboxStateInput {
                    read: Some(true),
                    archived: None,
                },
                "key-1",
                100,
            )
            .await
            .unwrap_err(),
        );
        assert_eq!(error.code, "INBOX_ITEM_NOT_FOUND");
        assert!(repo.delivery_writes.is_empty());

        // Unknown source type: not a staff type, visibility never consulted.
        let (mut repo, mut visibility, mut field) = fakes();
        repo.candidate = Some(candidate("mystery", "ev-1"));
        let error = business(
            change_inbox_state(
                None,
                &mut repo,
                &mut visibility,
                &mut field,
                &actor(),
                "d-1",
                InboxStateInput {
                    read: Some(true),
                    archived: None,
                },
                "key-1",
                100,
            )
            .await
            .unwrap_err(),
        );
        assert_eq!(error.code, "INBOX_ITEM_NOT_FOUND");
        assert_eq!(visibility.calls, 0);
    }

    #[tokio::test]
    async fn staff_visible_projects_timestamps_and_skips_the_legacy_tail() {
        let (mut repo, mut visibility, mut field) = fakes();
        repo.candidate = Some(candidate("task", "ev-1"));
        let receipt = change_inbox_state(
            None,
            &mut repo,
            &mut visibility,
            &mut field,
            &actor(),
            "d-1",
            InboxStateInput {
                read: Some(true),
                archived: None,
            },
            "key-1",
            100,
        )
        .await
        .unwrap();
        // read stamps `now` (was unset); archived keeps its current value.
        assert_eq!(receipt.read_at, Some(100));
        assert_eq!(receipt.archived_at, Some(9));
        assert_eq!(repo.delivery_writes, [(Some(100), Some(9))]);
        assert!(repo.legacy_writes.is_empty());
        assert_eq!(visibility.calls, 1);
    }

    #[tokio::test]
    async fn legacy_event_also_updates_the_staff_notification_read_at() {
        let (mut repo, mut visibility, mut field) = fakes();
        let mut row = candidate("task", "legacy:d-1");
        row.read_at = Some(5);
        repo.candidate = Some(row);
        let receipt = change_inbox_state(
            None,
            &mut repo,
            &mut visibility,
            &mut field,
            &actor(),
            "d-1",
            InboxStateInput {
                read: Some(false),
                archived: Some(false),
            },
            "key-1",
            100,
        )
        .await
        .unwrap();
        assert_eq!(receipt.read_at, None);
        assert_eq!(receipt.archived_at, None);
        assert_eq!(repo.delivery_writes, [(None, None)]);
        assert_eq!(repo.legacy_writes, [None]);
    }

    #[tokio::test]
    async fn calendar_appointment_needs_appointment_and_recipient() {
        let (mut repo, mut visibility, mut field) = fakes();
        repo.candidate = Some(candidate("calendar_appointment", "ev-1"));
        let state = InboxStateInput {
            read: Some(true),
            archived: None,
        };
        let error = business(
            change_inbox_state(
                None,
                &mut repo,
                &mut visibility,
                &mut field,
                &actor(),
                "d-1",
                state,
                "key-1",
                100,
            )
            .await
            .unwrap_err(),
        );
        assert_eq!(error.code, "INBOX_ITEM_NOT_FOUND");

        repo.appointment = true;
        let error = business(
            change_inbox_state(
                None,
                &mut repo,
                &mut visibility,
                &mut field,
                &actor(),
                "d-1",
                state,
                "key-1",
                100,
            )
            .await
            .unwrap_err(),
        );
        assert_eq!(error.code, "INBOX_ITEM_NOT_FOUND");
        assert!(repo.delivery_writes.is_empty());
    }

    #[tokio::test]
    async fn field_service_order_without_native_owner_requires_the_field_owner() {
        let (mut repo, mut visibility, mut field) = fakes();
        repo.candidate = Some(candidate("field_service_order", "ev-1"));
        let error = business(
            change_inbox_state(
                None,
                &mut repo,
                &mut visibility,
                &mut field,
                &actor(),
                "d-1",
                InboxStateInput {
                    read: Some(true),
                    archived: None,
                },
                "key-1",
                100,
            )
            .await
            .unwrap_err(),
        );
        assert_eq!(error.code, "NATIVE_FIELD_INBOX_REQUIRED");
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert!(repo.delivery_writes.is_empty());
        assert!(field.seen.is_empty());
    }
}
