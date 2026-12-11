//! SQL-free ports and handlers for the native Legal portal slice.
//!
//! The verified external actor, the Holding binding and the session-change
//! assertion are composition facts; this owner never mints a session. Pins are
//! selectors only: available ids are read from the same share list the portal
//! shows, and are handed to the existing quick-access save owner unchanged.

use std::{future::Future, pin::Pin};

use erpx_platform_runtime_server::public::http_support::HeaderMap;
use erpx_platform_shared_server::public::{BusinessError, FailureKind};

use super::domain::{
    BODY_LIMIT, QUICK_ACCESS_SURFACE, QuickAccessBody, QuickAccessPreferenceWire, PortalDetailWire,
    PortalShareFactsWire, PortalShareWire, valid_body, valid_key, valid_predicate, valid_share_id,
    valid_slug,
};

pub type PortalFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

fn invalid(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::invalid(code, message)
}

fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

fn key_required() -> BusinessError {
    invalid("COMMAND_KEY_REQUIRED", "A command key is required.")
}

fn invalid_json() -> BusinessError {
    invalid("INVALID_JSON", "Invalid JSON.")
}

fn invalid_shortcuts() -> BusinessError {
    invalid("INVALID_SHORTCUTS", "Choose up to six unique shortcuts.")
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_PORTAL_UNAVAILABLE",
        "The native Legal portal is unavailable.",
    )
}

/// The actor verified by the external Portal sign-in. `email` is lowercased and
/// `email_verified` was checked before this value was created.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalActor {
    pub user_id: String,
    pub email: String,
    pub session_id: String,
}

/// Binding-scoped facts supplied by composition after session verification.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalVerified {
    pub actor: PortalActor,
    pub context_key: String,
    /// Host-derived SSO audience (`holdingAudience(host) ?? productHostForHost(host)`
    /// in the retired TS, `AccountPolicy::audience(host)` in Rust composition)
    /// and the policy environment, carried unchanged into the save transaction
    /// so its re-assertion judges the same session the authority verified.
    /// `None` audience retains the no-binding session rule, exactly like the
    /// retired omitted audience header.
    pub audience: Option<String>,
    pub environment: Option<String>,
}

pub struct PortalVerifyRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
}

pub trait PortalAuthority: Send + Sync {
    fn verify<'a>(
        &'a self,
        request: PortalVerifyRequest<'a>,
    ) -> PortalFuture<'a, PortalVerified>;
}

pub trait PortalSource: Send + Sync {
    /// The exact share-list SELECT, ordered as the retired owner ordered it.
    /// `context_key` is the verified Holding binding id
    /// (`PortalVerified.context_key`, the retired `holdingResources(binding.id)`
    /// dispatch): the read must run on that Holding's own database, never on a
    /// pool borrowed from another Holding.
    fn shares<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        predicate: &'a str,
    ) -> PortalFuture<'a, Vec<PortalShareWire>>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalSaveInput {
    pub user_id: String,
    /// The verified session id and recipient email, carried so the save
    /// owner can re-assert session authority inside its own transaction
    /// (see `PortalPreferences`); neither authorizes a share by itself.
    pub session_id: String,
    pub email: String,
    /// Verified host audience/environment (see `PortalVerified`), handed to
    /// the save transaction's session re-assertion unchanged.
    pub audience: Option<String>,
    pub environment: Option<String>,
    pub surface: String,
    pub context_key: String,
    pub pinned_ids: Option<Vec<String>>,
    pub expected_version: i64,
    pub available_ids: Vec<String>,
    pub request_key: String,
}

/// The existing quick-access preference owner (`quick_access_preferences.rs`).
/// Composition supplies its reader/writer; no preference SQL is duplicated here.
///
/// The in-crate `PgPortalPreferences` (`postgres.rs`) owns the `save`
/// transaction and enforces the deferred session-expiry semantics there,
/// following the sibling session preference transaction: it locks the
/// session tables, re-asserts the verified session/recipient authority
/// (`session_id`/`email`/`audience`/`environment` above) before the writes
/// and again after `SET CONSTRAINTS ALL IMMEDIATE`, so a session expiring
/// or a verification withdrawal landing during the deferred flush rolls
/// the preference and its receipt back with `SESSION_REVOKED` instead of
/// committing. Composition only supplies the preference store executed
/// inside that transaction and the verified audience/environment.
pub trait PortalPreferences: Send + Sync {
    fn read<'a>(
        &'a self,
        user_id: &'a str,
        context_key: &'a str,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire>;
    fn save<'a>(
        &'a self,
        input: &'a PortalSaveInput,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire>;
}

pub struct PortalReadRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
}

pub struct PortalSaveRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub body: &'a [u8],
    pub key: &'a str,
}

/// Facts handed to the composition audit port for the detail read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalViewFacts {
    pub company_id: String,
    pub item_id: String,
    pub document_id: String,
    pub actor_id: String,
}

/// The `portal.view` access-event write. The retired owner executed it
/// through the collaboration `legal_portal_access_event` statement on the
/// same Holding unit; the legal crate owns no such statement builder, so
/// composition supplies the write. It is never skipped silently: detail
/// fails closed when no audit port is mounted.
pub trait PortalDetailAudit: Send + Sync {
    fn record_view<'a>(&'a self, facts: &'a PortalViewFacts) -> PortalFuture<'a, ()>;
}

/// Owner reads behind `portalDetail`, one method per retired unit read.
/// Every method runs on the verified Holding's own database
/// (`context_key` dispatch, exactly like `PortalSource::shares`).
pub trait PortalDetailSource: Send + Sync {
    fn share<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        predicate: &'a str,
        share_id: &'a str,
    ) -> PortalFuture<'a, Option<PortalShareFactsWire>>;
    fn retention_frozen<'a>(
        &'a self,
        context_key: &'a str,
        item_id: &'a str,
    ) -> PortalFuture<'a, bool>;
    fn document_summary<'a>(
        &'a self,
        context_key: &'a str,
        document_id: &'a str,
    ) -> PortalFuture<'a, Option<serde_json::Value>>;
    fn comments<'a>(
        &'a self,
        context_key: &'a str,
        item_id: &'a str,
        document_id: &'a str,
    ) -> PortalFuture<'a, Vec<serde_json::Value>>;
    fn envelopes<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        item_id: &'a str,
        document_id: &'a str,
    ) -> PortalFuture<'a, Vec<serde_json::Value>>;
    fn billing<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        item_id: &'a str,
    ) -> PortalFuture<'a, Vec<serde_json::Value>>;
}

pub struct PortalDetailRequest<'a> {
    pub host: &'a str,
    pub holding_slug: &'a str,
    pub headers: &'a HeaderMap,
    pub share_id: &'a str,
}

fn share_unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "LEGAL_SHARE_UNAVAILABLE",
        "This share expired or is unavailable.",
    )
}

fn retention_frozen_error() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "LEGAL_RETENTION_FROZEN",
        "Document retention is in progress.",
    )
}

/// Billing rows: a string `data` cell is parsed as JSON, exactly like the
/// retired aggregate; unparseable text is corrupt, never passed through.
fn normalize_billing(rows: Vec<serde_json::Value>) -> Result<Vec<serde_json::Value>, BusinessError> {
    rows.into_iter()
        .map(|row| {
            let Some(object) = row.as_object() else {
                return Err(unavailable());
            };
            let mut object = object.clone();
            if let Some(serde_json::Value::String(text)) = object.get("data").cloned() {
                let parsed: serde_json::Value =
                    serde_json::from_str(&text).map_err(|_| unavailable())?;
                object.insert("data".to_owned(), parsed);
            }
            Ok(serde_json::Value::Object(object))
        })
        .collect()
}

/// `GET /api/legal-portal/{holdingSlug}/{shareId}`: share + retention gate,
/// document summary, external comments and signer envelopes, the
/// `portal.view` access event, then counsel billing rows. The retired
/// wrapper's purchase controls and signing flag are composition facts and
/// are not reproduced here; enforced predicates fail closed via
/// `valid_predicate`.
pub async fn portal_detail<
    A: PortalAuthority + ?Sized,
    S: PortalDetailSource + ?Sized,
    U: PortalDetailAudit + ?Sized,
>(
    authority: &A,
    source: &S,
    audit: &U,
    predicate: &str,
    request: PortalDetailRequest<'_>,
) -> Result<PortalDetailWire, BusinessError> {
    if !valid_predicate(predicate) {
        return Err(unavailable());
    }
    if !valid_share_id(request.share_id) {
        return Err(share_unavailable());
    }
    let verified = verified(
        authority,
        &PortalReadRequest {
            host: request.host,
            holding_slug: request.holding_slug,
            headers: request.headers,
        },
    )
    .await?;
    let share = source
        .share(
            &verified.actor,
            &verified.context_key,
            predicate,
            request.share_id,
        )
        .await?
        .ok_or_else(share_unavailable)?;
    if source
        .retention_frozen(&verified.context_key, &share.item_id)
        .await?
    {
        return Err(retention_frozen_error());
    }
    let doc = source
        .document_summary(&verified.context_key, &share.document_id)
        .await?;
    let comments = source
        .comments(&verified.context_key, &share.item_id, &share.document_id)
        .await?;
    let envelopes = source
        .envelopes(
            &verified.actor,
            &verified.context_key,
            &share.item_id,
            &share.document_id,
        )
        .await?;
    audit
        .record_view(&PortalViewFacts {
            company_id: share.company_id.clone(),
            item_id: share.item_id.clone(),
            document_id: share.document_id.clone(),
            actor_id: verified.actor.user_id.clone(),
        })
        .await?;
    let billing = if share.kind == "counsel" {
        normalize_billing(
            source
                .billing(&verified.actor, &verified.context_key, &share.item_id)
                .await?,
        )?
    } else {
        Vec::new()
    };
    Ok(PortalDetailWire {
        share_id: share.id,
        doc,
        comments,
        envelopes,
        kind: share.kind,
        billing,
    })
}

async fn verified<A: PortalAuthority + ?Sized>(
    authority: &A,
    request: &PortalReadRequest<'_>,
) -> Result<PortalVerified, BusinessError> {
    if !valid_slug(request.holding_slug) {
        return Err(not_found());
    }
    let verified = authority
        .verify(PortalVerifyRequest {
            host: request.host,
            holding_slug: request.holding_slug,
            headers: request.headers,
        })
        .await?;
    if verified.actor.user_id.is_empty()
        || verified.actor.email.is_empty()
        || verified.actor.session_id.is_empty()
        || verified.context_key.is_empty()
    {
        return Err(unavailable());
    }
    Ok(verified)
}

/// The retired Zod schema requires both keys, allows `pinnedIds: null` and
/// rejects unknown fields. Serde treats a missing `Option` as `None`, so the
/// key presence is checked explicitly before deserializing.
fn parse_body(bytes: &[u8]) -> Result<QuickAccessBody, BusinessError> {
    let value: serde_json::Value = serde_json::from_slice(bytes).map_err(|_| invalid_json())?;
    let object = value.as_object().ok_or_else(invalid_json)?;
    if !object.contains_key("pinnedIds") || !object.contains_key("expectedVersion") {
        return Err(invalid_json());
    }
    serde_json::from_value(value).map_err(|_| invalid_json())
}

/// `GET /api/legal-portal/{holdingSlug}` with no path.
pub async fn portal_list<A: PortalAuthority + ?Sized, S: PortalSource + ?Sized>(
    authority: &A,
    source: &S,
    predicate: &str,
    request: PortalReadRequest<'_>,
) -> Result<Vec<PortalShareWire>, BusinessError> {
    if !valid_predicate(predicate) {
        return Err(unavailable());
    }
    let verified = verified(authority, &request).await?;
    source.shares(&verified.actor, &verified.context_key, predicate).await
}

/// `GET /api/legal-portal/{holdingSlug}/quick-access`.
pub async fn portal_quick_access_get<A: PortalAuthority + ?Sized, P: PortalPreferences + ?Sized>(
    authority: &A,
    preferences: &P,
    request: PortalReadRequest<'_>,
) -> Result<QuickAccessPreferenceWire, BusinessError> {
    let verified = verified(authority, &request).await?;
    preferences
        .read(&verified.actor.user_id, &verified.context_key)
        .await
}

/// `POST /api/legal-portal/{holdingSlug}/quick-access`.
pub async fn portal_quick_access_post<
    A: PortalAuthority + ?Sized,
    S: PortalSource + ?Sized,
    P: PortalPreferences + ?Sized,
>(
    authority: &A,
    source: &S,
    preferences: &P,
    predicate: &str,
    request: PortalSaveRequest<'_>,
) -> Result<QuickAccessPreferenceWire, BusinessError> {
    if !valid_predicate(predicate) {
        return Err(unavailable());
    }
    if !valid_key(request.key) {
        return Err(key_required());
    }
    if request.body.len() > BODY_LIMIT {
        return Err(invalid("INPUT_TOO_LARGE", "Shorten the content before saving."));
    }
    let body = parse_body(request.body)?;
    if !valid_body(&body) {
        return Err(invalid_shortcuts());
    }
    let verified = verified(
        authority,
        &PortalReadRequest {
            host: request.host,
            holding_slug: request.holding_slug,
            headers: request.headers,
        },
    )
    .await?;
    let shares = source.shares(&verified.actor, &verified.context_key, predicate).await?;
    let input = PortalSaveInput {
        user_id: verified.actor.user_id.clone(),
        session_id: verified.actor.session_id.clone(),
        email: verified.actor.email.clone(),
        audience: verified.audience.clone(),
        environment: verified.environment.clone(),
        surface: QUICK_ACCESS_SURFACE.to_owned(),
        context_key: verified.context_key,
        pinned_ids: body.pinned_ids,
        expected_version: body.expected_version,
        available_ids: shares.iter().map(PortalShareWire::pin_id).collect(),
        request_key: request.key.to_owned(),
    };
    preferences.save(&input).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Authority {
        seen: Mutex<Vec<String>>,
    }

    impl PortalAuthority for Authority {
        fn verify<'a>(
            &'a self,
            request: PortalVerifyRequest<'a>,
        ) -> PortalFuture<'a, PortalVerified> {
            self.seen
                .lock()
                .unwrap()
                .push(format!("{}:{}", request.host, request.holding_slug));
            Box::pin(async move {
                Ok(PortalVerified {
                    actor: PortalActor {
                        user_id: "user-1".into(),
                        email: "reader@example.test".into(),
                        session_id: "session-1".into(),
                    },
                    context_key: "holding-1".into(),
                    audience: Some("holding:development:h001:legal.example.test".into()),
                    environment: Some("development".into()),
                })
            })
        }
    }

    struct Source {
        shares: Vec<PortalShareWire>,
        seen: Mutex<Vec<String>>,
    }

    impl PortalSource for Source {
        fn shares<'a>(
            &'a self,
            actor: &'a PortalActor,
            context_key: &'a str,
            predicate: &'a str,
        ) -> PortalFuture<'a, Vec<PortalShareWire>> {
            self.seen
                .lock()
                .unwrap()
                .push(format!("{}:{}:{}", actor.email, context_key, predicate));
            let shares = self.shares.clone();
            Box::pin(async move { Ok(shares) })
        }
    }

    #[derive(Default)]
    struct Preferences {
        saved: Mutex<Vec<PortalSaveInput>>,
    }

    impl PortalPreferences for Preferences {
        fn read<'a>(
            &'a self,
            user_id: &'a str,
            context_key: &'a str,
        ) -> PortalFuture<'a, QuickAccessPreferenceWire> {
            let id = format!("{user_id}:{context_key}");
            Box::pin(async move {
                Ok(QuickAccessPreferenceWire {
                    pinned_ids: None,
                    version: id.len() as i64,
                })
            })
        }
        fn save<'a>(
            &'a self,
            input: &'a PortalSaveInput,
        ) -> PortalFuture<'a, QuickAccessPreferenceWire> {
            self.saved.lock().unwrap().push(input.clone());
            let version = input.expected_version + 1;
            Box::pin(async move {
                Ok(QuickAccessPreferenceWire {
                    pinned_ids: input.pinned_ids.clone(),
                    version,
                })
            })
        }
    }

    fn share(id: &str) -> PortalShareWire {
        PortalShareWire {
            id: id.into(),
            document_id: "doc".into(),
            expires_at: 9,
            user_id: None,
            name: "Name".into(),
            version: 1,
            checksum: "sum".into(),
        }
    }

    fn headers() -> HeaderMap {
        HeaderMap::new()
    }

    #[tokio::test]
    async fn list_binds_the_verified_actor_to_the_owner_select() {
        let authority = Authority { seen: Mutex::new(Vec::new()) };
        let source = Source {
            shares: vec![share("s1")],
            seen: Mutex::new(Vec::new()),
        };
        let rows = portal_list(
            &authority,
            &source,
            "TRUE",
            PortalReadRequest {
                host: "legal.example.test",
                holding_slug: "acme",
                headers: &headers(),
            },
        )
        .await
        .unwrap();
        assert_eq!(rows, vec![share("s1")]);
        assert_eq!(
            authority.seen.lock().unwrap().as_slice(),
            ["legal.example.test:acme"]
        );
        assert_eq!(
            source.seen.lock().unwrap().as_slice(),
            ["reader@example.test:holding-1:TRUE"]
        );
    }

    #[tokio::test]
    async fn save_derives_available_ids_from_the_same_authorized_list() {
        let authority = Authority { seen: Mutex::new(Vec::new()) };
        let source = Source {
            shares: vec![share("s1"), share("s2")],
            seen: Mutex::new(Vec::new()),
        };
        let preferences = Preferences::default();
        let wire = portal_quick_access_post(
            &authority,
            &source,
            &preferences,
            "TRUE",
            PortalSaveRequest {
                host: "legal.example.test",
                holding_slug: "acme",
                headers: &headers(),
                body: br#"{"pinnedIds":["share:s2"],"expectedVersion":4}"#,
                key: "key-1",
            },
        )
        .await
        .unwrap();
        let saved = preferences.saved.lock().unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].surface, "legal_portal");
        assert_eq!(saved[0].session_id, "session-1");
        assert_eq!(saved[0].email, "reader@example.test");
        assert_eq!(
            saved[0].audience.as_deref(),
            Some("holding:development:h001:legal.example.test")
        );
        assert_eq!(saved[0].environment.as_deref(), Some("development"));
        assert_eq!(saved[0].context_key, "holding-1");
        assert_eq!(saved[0].expected_version, 4);
        assert_eq!(saved[0].available_ids, ["share:s1", "share:s2"]);
        assert_eq!(saved[0].request_key, "key-1");
        assert_eq!(
            serde_json::to_value(&wire).unwrap(),
            serde_json::json!({"pinnedIds": ["share:s2"], "version": 5})
        );
    }

    #[tokio::test]
    async fn guards_fail_before_any_owner_read_or_write() {
        let authority = Authority { seen: Mutex::new(Vec::new()) };
        let source = Source {
            shares: vec![share("s1")],
            seen: Mutex::new(Vec::new()),
        };
        let preferences = Preferences::default();
        fn read<'a>(slug: &'a str, hs: &'a HeaderMap) -> PortalReadRequest<'a> {
            PortalReadRequest {
                host: "legal.example.test",
                holding_slug: slug,
                headers: hs,
            }
        }
        let hs = headers();
        let cases = [
            portal_list(&authority, &source, "TRUE OR 1=1", read("acme", &hs)).await.unwrap_err().code,
            portal_list(&authority, &source, "TRUE", read("Acme", &hs)).await.unwrap_err().code,
            portal_quick_access_post(
                &authority,
                &source,
                &preferences,
                "TRUE",
                PortalSaveRequest {
                    host: "legal.example.test",
                    holding_slug: "acme",
                    headers: &headers(),
                    body: br#"{"pinnedIds":null,"expectedVersion":0}"#,
                    key: "",
                },
            )
            .await
            .unwrap_err()
            .code,
            portal_quick_access_post(
                &authority,
                &source,
                &preferences,
                "TRUE",
                PortalSaveRequest {
                    host: "legal.example.test",
                    holding_slug: "acme",
                    headers: &headers(),
                    body: b"{bad",
                    key: "key-1",
                },
            )
            .await
            .unwrap_err()
            .code,
            portal_quick_access_post(
                &authority,
                &source,
                &preferences,
                "TRUE",
                PortalSaveRequest {
                    host: "legal.example.test",
                    holding_slug: "acme",
                    headers: &headers(),
                    body: br#"{"expectedVersion":0}"#,
                    key: "key-1",
                },
            )
            .await
            .unwrap_err()
            .code,
        ];
        assert_eq!(cases[0], "LEGAL_PORTAL_UNAVAILABLE");
        assert_eq!(cases[1], "NOT_FOUND");
        assert_eq!(cases[2], "COMMAND_KEY_REQUIRED");
        assert_eq!(cases[3], "INVALID_JSON");
        assert_eq!(cases[4], "INVALID_JSON");
        assert!(authority.seen.lock().unwrap().is_empty());
        assert!(source.seen.lock().unwrap().is_empty());
        assert!(preferences.saved.lock().unwrap().is_empty());
    }

    struct DetailSource {
        share: Option<PortalShareFactsWire>,
        frozen: bool,
        billing_rows: Vec<serde_json::Value>,
        calls: Mutex<Vec<String>>,
    }

    fn detail_share(kind: &str) -> PortalShareFactsWire {
        PortalShareFactsWire {
            id: "s1".into(),
            item_id: "i1".into(),
            document_id: "d1".into(),
            company_id: "c1".into(),
            kind: kind.into(),
        }
    }

    impl PortalDetailSource for DetailSource {
        fn share<'a>(
            &'a self,
            _: &'a PortalActor,
            _: &'a str,
            _: &'a str,
            _: &'a str,
        ) -> PortalFuture<'a, Option<PortalShareFactsWire>> {
            self.calls.lock().unwrap().push("share".into());
            let share = self.share.clone();
            Box::pin(async move { Ok(share) })
        }
        fn retention_frozen<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
        ) -> PortalFuture<'a, bool> {
            self.calls.lock().unwrap().push("frozen".into());
            let frozen = self.frozen;
            Box::pin(async move { Ok(frozen) })
        }
        fn document_summary<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
        ) -> PortalFuture<'a, Option<serde_json::Value>> {
            self.calls.lock().unwrap().push("doc".into());
            Box::pin(async move { Ok(Some(serde_json::json!({"id":"d1","name":"Draft"}))) })
        }
        fn comments<'a>(
            &'a self,
            _: &'a str,
            _: &'a str,
            _: &'a str,
        ) -> PortalFuture<'a, Vec<serde_json::Value>> {
            self.calls.lock().unwrap().push("comments".into());
            Box::pin(async move { Ok(vec![serde_json::json!({"body":"hi"})]) })
        }
        fn envelopes<'a>(
            &'a self,
            _: &'a PortalActor,
            _: &'a str,
            _: &'a str,
            _: &'a str,
        ) -> PortalFuture<'a, Vec<serde_json::Value>> {
            self.calls.lock().unwrap().push("envelopes".into());
            Box::pin(async move { Ok(vec![]) })
        }
        fn billing<'a>(
            &'a self,
            _: &'a PortalActor,
            _: &'a str,
            _: &'a str,
        ) -> PortalFuture<'a, Vec<serde_json::Value>> {
            self.calls.lock().unwrap().push("billing".into());
            let rows = self.billing_rows.clone();
            Box::pin(async move { Ok(rows) })
        }
    }

    #[derive(Default)]
    struct Audit {
        seen: Mutex<Vec<PortalViewFacts>>,
        fail: bool,
    }

    impl PortalDetailAudit for Audit {
        fn record_view<'a>(&'a self, facts: &'a PortalViewFacts) -> PortalFuture<'a, ()> {
            self.seen.lock().unwrap().push(facts.clone());
            let fail = self.fail;
            Box::pin(async move {
                if fail {
                    Err(unavailable())
                } else {
                    Ok(())
                }
            })
        }
    }

    #[tokio::test]
    async fn detail_orders_view_audit_before_counsel_billing() {
        let authority = Authority { seen: Mutex::new(Vec::new()) };
        let source = DetailSource {
            share: Some(detail_share("counsel")),
            frozen: false,
            billing_rows: vec![serde_json::json!({"id":"b1","data":"{\"minutes\":\"5\"}"})],
            calls: Mutex::new(Vec::new()),
        };
        let audit = Audit::default();
        let hs = headers();
        let detail = portal_detail(
            &authority,
            &source,
            &audit,
            "TRUE",
            PortalDetailRequest {
                host: "legal.example.test",
                holding_slug: "acme",
                headers: &hs,
                share_id: "s1",
            },
        )
        .await
        .unwrap();
        assert_eq!(detail.share_id, "s1");
        assert_eq!(detail.kind, "counsel");
        assert_eq!(detail.billing[0]["data"], serde_json::json!({"minutes":"5"}));
        assert_eq!(
            source.calls.lock().unwrap().as_slice(),
            ["share", "frozen", "doc", "comments", "envelopes", "billing"]
        );
        assert_eq!(
            audit.seen.lock().unwrap().as_slice(),
            [PortalViewFacts {
                company_id: "c1".into(),
                item_id: "i1".into(),
                document_id: "d1".into(),
                actor_id: "user-1".into(),
            }]
        );
    }

    #[tokio::test]
    async fn detail_failures_are_fail_closed_and_skip_billing() {
        let authority = Authority { seen: Mutex::new(Vec::new()) };
        let hs = headers();
        let request = |share_id: &'static str| PortalDetailRequest {
            host: "legal.example.test",
            holding_slug: "acme",
            headers: &hs,
            share_id,
        };
        // Missing share -> 404 share-unavailable, no audit.
        let source = DetailSource {
            share: None,
            frozen: false,
            billing_rows: vec![],
            calls: Mutex::new(Vec::new()),
        };
        let audit = Audit::default();
        assert_eq!(
            portal_detail(&authority, &source, &audit, "TRUE", request("s1"))
                .await
                .unwrap_err()
                .code,
            "LEGAL_SHARE_UNAVAILABLE"
        );
        assert!(audit.seen.lock().unwrap().is_empty());
        // Frozen -> 409 before any aggregate read.
        let source = DetailSource {
            share: Some(detail_share("standard")),
            frozen: true,
            billing_rows: vec![],
            calls: Mutex::new(Vec::new()),
        };
        assert_eq!(
            portal_detail(&authority, &source, &audit, "TRUE", request("s1"))
                .await
                .unwrap_err()
                .code,
            "LEGAL_RETENTION_FROZEN"
        );
        assert_eq!(source.calls.lock().unwrap().as_slice(), ["share", "frozen"]);
        // Audit failure aborts before billing.
        let source = DetailSource {
            share: Some(detail_share("counsel")),
            frozen: false,
            billing_rows: vec![],
            calls: Mutex::new(Vec::new()),
        };
        let failing = Audit { seen: Mutex::new(Vec::new()), fail: true };
        assert_eq!(
            portal_detail(&authority, &source, &failing, "TRUE", request("s1"))
                .await
                .unwrap_err()
                .code,
            "LEGAL_PORTAL_UNAVAILABLE"
        );
        assert!(!source.calls.lock().unwrap().contains(&"billing".to_owned()));
        // Non-counsel shares never read billing.
        let source = DetailSource {
            share: Some(detail_share("standard")),
            frozen: false,
            billing_rows: vec![],
            calls: Mutex::new(Vec::new()),
        };
        let detail = portal_detail(&authority, &source, &audit, "TRUE", request("s1"))
            .await
            .unwrap();
        assert!(detail.billing.is_empty());
        // Bad predicate and oversized share id fail before authority.
        let seen_before = authority.seen.lock().unwrap().len();
        assert_eq!(
            portal_detail(&authority, &source, &audit, "TRUE OR 1=1", request("s1"))
                .await
                .unwrap_err()
                .code,
            "LEGAL_PORTAL_UNAVAILABLE"
        );
        assert_eq!(authority.seen.lock().unwrap().len(), seen_before);
    }
}
