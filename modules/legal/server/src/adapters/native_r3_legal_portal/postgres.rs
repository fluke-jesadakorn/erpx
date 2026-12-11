//! Real sqlx execution for the native Legal portal list read.
//!
//! The statement is fixed: the purchase predicate is the owner-verified `TRUE`
//! fragment, the two binds are the verified actor's lowercased email and user
//! id, and the expiry clock is the same PostgreSQL expression the retired read
//! used. Enforced commercial predicates are not executed here.

use std::{collections::BTreeMap, sync::Arc};

use erpx_identity_access_server::public::private_session_preferences::{
    SessionPreferenceActor, assert_session_preference_authority,
};
use erpx_platform_runtime_server::public::postgres::{
    DatabasePool, PgTransactionError, PgUnitOfWork, TransactionOptions,
};
use erpx_platform_shared_server::public::{BusinessError, Clock, FailureKind};
use sqlx::{PgConnection, Row};

use super::application::{
    PortalActor, PortalDetailSource, PortalFuture, PortalPreferences, PortalSaveInput,
    PortalSource,
};
use super::domain::{
    PURCHASE_PREDICATE_OPEN, PortalShareFactsWire, PortalShareWire, QuickAccessPreferenceWire,
};

pub const SHARES_SQL: &str = concat!(
    "SELECT s.id,s.document_id,s.expires_at,s.user_id,d.name,d.version,d.checksum ",
    "FROM legal_shares s JOIN legal_items i ON i.id=s.item_id ",
    "JOIN legal_documents d ON d.id=s.document_id AND d.item_id=i.id ",
    "WHERE TRUE AND lower(s.email)=$1 AND (s.user_id IS NULL OR s.user_id=$2) ",
    "AND s.revoked_at IS NULL ",
    "AND s.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint ",
    "ORDER BY s.created_at DESC LIMIT 100"
);

/// Pg-backed share reader, dispatched per Holding.
///
/// `legal_shares` lives in each Holding's own database (the retired
/// TypeScript read `holdingResources(binding.id)`), so composition supplies
/// one pool per Holding binding id (`PortalVerified.context_key`) and the
/// read never falls back to another Holding's pool.
pub struct PgPortalSource {
    pools: BTreeMap<String, DatabasePool>,
}

impl PgPortalSource {
    /// Build the per-Holding dispatch table. Empty keys, an empty table and
    /// duplicate Holding ids are configuration errors, rejected before any
    /// route can serve a read on the wrong database.
    pub fn for_holdings(
        entries: Vec<(String, DatabasePool)>,
    ) -> Result<Self, BusinessError> {
        let mut pools = BTreeMap::new();
        for (holding_id, pool) in entries {
            if holding_id.is_empty() || pools.insert(holding_id, pool).is_some() {
                return Err(BusinessError::invalid(
                    "LEGAL_PORTAL_CONFIG_INVALID",
                    "Use exact distinct per-Holding portal pools.",
                ));
            }
        }
        if pools.is_empty() {
            return Err(BusinessError::invalid(
                "LEGAL_PORTAL_CONFIG_INVALID",
                "Use exact distinct per-Holding portal pools.",
            ));
        }
        Ok(Self { pools })
    }
}

fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_PORTAL_READ_UNAVAILABLE",
        "The shared Legal collection could not be read.",
    )
}

fn corrupt() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_PORTAL_CORRUPT_RECORD",
        "The shared Legal record is corrupt.",
    )
}

impl PortalSource for PgPortalSource {
    fn shares<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        predicate: &'a str,
    ) -> PortalFuture<'a, Vec<PortalShareWire>> {
        let pool = self.pools.get(context_key).cloned();
        let email = actor.email.clone();
        let user_id = actor.user_id.clone();
        let predicate_ok = predicate == PURCHASE_PREDICATE_OPEN;
        Box::pin(async move {
            // Fail closed when the verified Holding has no registered pool:
            // reading another Holding's `legal_shares` would leak its shares.
            let Some(pool) = pool else {
                return Err(unavailable());
            };
            if !predicate_ok {
                return Err(unavailable());
            }
            let rows = sqlx::query(SHARES_SQL)
                .bind(email)
                .bind(user_id)
                .fetch_all(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            rows.into_iter()
                .map(|r| {
                    Ok(PortalShareWire {
                        id: r.try_get("id").map_err(|_| corrupt())?,
                        document_id: r.try_get("document_id").map_err(|_| corrupt())?,
                        expires_at: r.try_get("expires_at").map_err(|_| corrupt())?,
                        user_id: r.try_get("user_id").map_err(|_| corrupt())?,
                        name: r.try_get("name").map_err(|_| corrupt())?,
                        version: i64::from(
                            r.try_get::<i32, _>("version").map_err(|_| corrupt())?,
                        ),
                        checksum: r.try_get("checksum").map_err(|_| corrupt())?,
                    })
                })
                .collect()
        })
    }
}

/// Consumed columns of `legal_rd_portal_share_open`; the expiry clock is
/// the PostgreSQL expression the list read uses instead of a bound `now`.
pub const SHARE_DETAIL_SQL: &str = concat!(
    "SELECT s.id,s.item_id,s.document_id,i.company_id,i.kind ",
    "FROM legal_shares s JOIN legal_items i ON i.id=s.item_id ",
    "JOIN legal_documents d ON d.id=s.document_id AND d.item_id=i.id ",
    "WHERE TRUE AND s.id=$1 AND lower(s.email)=$2 AND (s.user_id IS NULL OR s.user_id=$3) ",
    "AND s.revoked_at IS NULL ",
    "AND s.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint"
);
pub const RETENTION_FROZEN_SQL: &str =
    "SELECT 1 FROM legal_destructions WHERE item_id=$1 AND state IN ('executing','completed')";
pub const DOCUMENT_SUMMARY_SQL: &str =
    "SELECT id,name,body,version,checksum,media_type FROM legal_documents WHERE id=$1";
pub const COMMENTS_SQL: &str = concat!(
    "SELECT body,created_at,created_by FROM legal_comments ",
    "WHERE item_id=$1 AND document_id=$2 AND visibility='external' ",
    "ORDER BY created_at LIMIT 100"
);
pub const ENVELOPES_SQL: &str = concat!(
    "SELECT e.id,e.state,e.consent,e.expires_at,s.state signer_state,s.viewed_at ",
    "FROM legal_envelopes e JOIN legal_signers s ON s.envelope_id=e.id ",
    "WHERE e.item_id=$1 AND e.document_id=$2 AND s.user_id=$3 ",
    "ORDER BY e.created_at DESC LIMIT 10"
);
pub const BILLING_SQL: &str = concat!(
    "SELECT id,title,state,data,version FROM legal_counsel_entries ",
    "WHERE item_id=$1 AND created_by=$2 ORDER BY updated_at DESC LIMIT 100"
);

fn detail_pool(
    pools: &BTreeMap<String, DatabasePool>,
    context_key: &str,
) -> Result<DatabasePool, BusinessError> {
    pools.get(context_key).cloned().ok_or_else(unavailable)
}

fn json_row(row: &sqlx::postgres::PgRow) -> Result<serde_json::Value, BusinessError> {
    use serde_json::{Map, Value};
    use sqlx::Column as _;
    let mut object = Map::new();
    for column in row.columns() {
        let name = column.name();
        let value: Value = match name {
            "version" => Value::from(i64::from(row.try_get::<i32, _>(name).map_err(|_| corrupt())?)),
            "created_at" | "expires_at" => {
                Value::from(row.try_get::<i64, _>(name).map_err(|_| corrupt())?)
            }
            "viewed_at" => match row.try_get::<Option<i64>, _>(name).map_err(|_| corrupt())? {
                Some(at) => Value::from(at),
                None => Value::Null,
            },
            "data" => row.try_get::<Value, _>(name).map_err(|_| corrupt())?,
            _ => match row.try_get::<Option<String>, _>(name).map_err(|_| corrupt())? {
                Some(text) => Value::String(text),
                None => Value::Null,
            },
        };
        object.insert(name.to_owned(), value);
    }
    Ok(Value::Object(object))
}

/// Per-Holding detail reader over the fixed statements above. The share
/// SELECT carries the same open purchase fragment as the list read;
/// enforced predicates never reach SQL.
pub struct PgPortalDetailSource {
    pools: BTreeMap<String, DatabasePool>,
}

impl PgPortalDetailSource {
    pub fn for_holdings(
        entries: Vec<(String, DatabasePool)>,
    ) -> Result<Self, BusinessError> {
        let mut pools = BTreeMap::new();
        for (holding_id, pool) in entries {
            if holding_id.is_empty() || pools.insert(holding_id, pool).is_some() {
                return Err(BusinessError::invalid(
                    "LEGAL_PORTAL_CONFIG_INVALID",
                    "Use exact distinct per-Holding portal pools.",
                ));
            }
        }
        if pools.is_empty() {
            return Err(BusinessError::invalid(
                "LEGAL_PORTAL_CONFIG_INVALID",
                "Use exact distinct per-Holding portal pools.",
            ));
        }
        Ok(Self { pools })
    }
}

impl PortalDetailSource for PgPortalDetailSource {
    fn share<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        predicate: &'a str,
        share_id: &'a str,
    ) -> PortalFuture<'a, Option<PortalShareFactsWire>> {
        let pool = detail_pool(&self.pools, context_key);
        let email = actor.email.clone();
        let user_id = actor.user_id.clone();
        let share_id = share_id.to_owned();
        let predicate_ok = predicate == PURCHASE_PREDICATE_OPEN;
        Box::pin(async move {
            let pool = pool?;
            if !predicate_ok {
                return Err(unavailable());
            }
            let row = sqlx::query(SHARE_DETAIL_SQL)
                .bind(share_id)
                .bind(email)
                .bind(user_id)
                .fetch_optional(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            row.map(|r| {
                Ok(PortalShareFactsWire {
                    id: r.try_get("id").map_err(|_| corrupt())?,
                    item_id: r.try_get("item_id").map_err(|_| corrupt())?,
                    document_id: r.try_get("document_id").map_err(|_| corrupt())?,
                    company_id: r.try_get("company_id").map_err(|_| corrupt())?,
                    kind: r.try_get("kind").map_err(|_| corrupt())?,
                })
            })
            .transpose()
        })
    }

    fn retention_frozen<'a>(
        &'a self,
        context_key: &'a str,
        item_id: &'a str,
    ) -> PortalFuture<'a, bool> {
        let pool = detail_pool(&self.pools, context_key);
        let item_id = item_id.to_owned();
        Box::pin(async move {
            let pool = pool?;
            let row = sqlx::query(RETENTION_FROZEN_SQL)
                .bind(item_id)
                .fetch_optional(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            Ok(row.is_some())
        })
    }

    fn document_summary<'a>(
        &'a self,
        context_key: &'a str,
        document_id: &'a str,
    ) -> PortalFuture<'a, Option<serde_json::Value>> {
        let pool = detail_pool(&self.pools, context_key);
        let document_id = document_id.to_owned();
        Box::pin(async move {
            let pool = pool?;
            let row = sqlx::query(DOCUMENT_SUMMARY_SQL)
                .bind(document_id)
                .fetch_optional(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            row.map(|r| json_row(&r)).transpose()
        })
    }

    fn comments<'a>(
        &'a self,
        context_key: &'a str,
        item_id: &'a str,
        document_id: &'a str,
    ) -> PortalFuture<'a, Vec<serde_json::Value>> {
        let pool = detail_pool(&self.pools, context_key);
        let item_id = item_id.to_owned();
        let document_id = document_id.to_owned();
        Box::pin(async move {
            let pool = pool?;
            let rows = sqlx::query(COMMENTS_SQL)
                .bind(item_id)
                .bind(document_id)
                .fetch_all(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            rows.iter().map(json_row).collect()
        })
    }

    fn envelopes<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        item_id: &'a str,
        document_id: &'a str,
    ) -> PortalFuture<'a, Vec<serde_json::Value>> {
        let pool = detail_pool(&self.pools, context_key);
        let item_id = item_id.to_owned();
        let document_id = document_id.to_owned();
        let user_id = actor.user_id.clone();
        Box::pin(async move {
            let pool = pool?;
            let rows = sqlx::query(ENVELOPES_SQL)
                .bind(item_id)
                .bind(document_id)
                .bind(user_id)
                .fetch_all(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            rows.iter().map(json_row).collect()
        })
    }

    fn billing<'a>(
        &'a self,
        actor: &'a PortalActor,
        context_key: &'a str,
        item_id: &'a str,
    ) -> PortalFuture<'a, Vec<serde_json::Value>> {
        let pool = detail_pool(&self.pools, context_key);
        let item_id = item_id.to_owned();
        let user_id = actor.user_id.clone();
        Box::pin(async move {
            let pool = pool?;
            let rows = sqlx::query(BILLING_SQL)
                .bind(item_id)
                .bind(user_id)
                .fetch_all(pool.raw())
                .await
                .map_err(|_| unavailable())?;
            rows.iter().map(json_row).collect()
        })
    }
}

/// The existing quick-access preference SQL, executed on the caller's
/// transaction connection. Composition supplies this store (the Work
/// Projection owner); this crate owns the transaction and its session
/// re-assertions, never the preference statements.
pub trait PortalPreferenceStore: Send + Sync {
    fn read<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        user_id: &'a str,
        context_key: &'a str,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire>;
    fn save<'a>(
        &'a self,
        connection: &'a mut PgConnection,
        input: &'a PortalSaveInput,
        now: i64,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire>;
}

fn preferences_persistence() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "LEGAL_PORTAL_PREFERENCES_PERSISTENCE",
        "Your Legal portal shortcuts could not be saved.",
    )
}

fn preferences_business(error: PgTransactionError<BusinessError>) -> BusinessError {
    match error {
        PgTransactionError::Business(error) => error,
        PgTransactionError::Persistence(_) => preferences_persistence(),
    }
}

/// The verified-recipient session authority for one portal save, judged by
/// the identity-access owner inside the save transaction (fresh `now` per
/// assertion, exactly like the sibling session-preference transaction).
fn preference_actor(input: &PortalSaveInput) -> SessionPreferenceActor {
    SessionPreferenceActor {
        user_id: input.user_id.clone(),
        session_id: input.session_id.clone(),
        audience: input.audience.clone(),
        environment: input.environment.clone(),
        verified_recipient: true,
        email: Some(input.email.clone()),
    }
}

/// Control-pool `PortalPreferences` over the composition-supplied store.
///
/// `save` enforces the deferred session-expiry sequence of the sibling
/// session-preference transaction: lock the session/binding/preference
/// tables, re-assert authority, write through the store,
/// `SET CONSTRAINTS ALL IMMEDIATE`, then re-assert with a fresh clock
/// read — expiry or a verification withdrawal landing in between rolls
/// the preference and its receipt back with `SESSION_REVOKED`.
pub struct PgPortalPreferences {
    control: DatabasePool,
    clock: Arc<dyn Clock + Send + Sync>,
    store: Arc<dyn PortalPreferenceStore>,
}

impl PgPortalPreferences {
    pub fn new(
        control: DatabasePool,
        clock: Arc<dyn Clock + Send + Sync>,
        store: Arc<dyn PortalPreferenceStore>,
    ) -> Self {
        Self {
            control,
            clock,
            store,
        }
    }
}

impl PortalPreferences for PgPortalPreferences {
    fn read<'a>(
        &'a self,
        user_id: &'a str,
        context_key: &'a str,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire> {
        let control = self.control.clone();
        let store = self.store.clone();
        let user_id = user_id.to_owned();
        let context_key = context_key.to_owned();
        Box::pin(async move {
            PgUnitOfWork::new(control)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let store = store.clone();
                    let user_id = user_id.clone();
                    let context_key = context_key.clone();
                    Box::pin(async move {
                        store
                            .read(&mut *connection, &user_id, &context_key)
                            .await
                            .map_err(PgTransactionError::Business)
                    })
                })
                .await
                .map_err(preferences_business)
        })
    }

    fn save<'a>(
        &'a self,
        input: &'a PortalSaveInput,
    ) -> PortalFuture<'a, QuickAccessPreferenceWire> {
        let control = self.control.clone();
        let clock = self.clock.clone();
        let store = self.store.clone();
        let input = input.clone();
        Box::pin(async move {
            let now = clock.now().get();
            PgUnitOfWork::new(control)
                .run::<_, BusinessError, _>(TransactionOptions::default(), move |connection| {
                    let clock = clock.clone();
                    let store = store.clone();
                    let input = input.clone();
                    Box::pin(async move {
                        let actor = preference_actor(&input);
                        for statement in [
                            "SET LOCAL lock_timeout='5s'",
                            "LOCK TABLE session IN EXCLUSIVE MODE",
                            "LOCK TABLE sso_session_bindings IN SHARE MODE",
                            "LOCK TABLE quick_access_preferences,quick_access_preference_receipts IN SHARE ROW EXCLUSIVE MODE",
                        ] {
                            sqlx::query(statement)
                                .execute(&mut *connection)
                                .await
                                .map_err(|_| preferences_persistence())?;
                        }
                        assert_session_preference_authority(
                            &mut *connection,
                            &actor,
                            clock.now().get(),
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        let saved = store
                            .save(&mut *connection, &input, now)
                            .await
                            .map_err(PgTransactionError::Business)?;
                        sqlx::query("SET CONSTRAINTS ALL IMMEDIATE")
                            .execute(&mut *connection)
                            .await
                            .map_err(|_| preferences_persistence())?;
                        assert_session_preference_authority(
                            &mut *connection,
                            &actor,
                            clock.now().get(),
                        )
                        .await
                        .map_err(PgTransactionError::Business)?;
                        Ok(saved)
                    })
                })
                .await
                .map_err(preferences_business)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_list_statement_is_fixed_read_only_and_two_bind() {
        assert_eq!(
            SHARES_SQL,
            concat!(
                "SELECT s.id,s.document_id,s.expires_at,s.user_id,d.name,d.version,d.checksum ",
                "FROM legal_shares s JOIN legal_items i ON i.id=s.item_id ",
                "JOIN legal_documents d ON d.id=s.document_id AND d.item_id=i.id ",
                "WHERE TRUE AND lower(s.email)=$1 AND (s.user_id IS NULL OR s.user_id=$2) ",
                "AND s.revoked_at IS NULL ",
                "AND s.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint ",
                "ORDER BY s.created_at DESC LIMIT 100"
            )
        );
        assert_eq!(SHARES_SQL.matches('$').count(), 2);
        assert!(SHARES_SQL.contains("lower(s.email)=$1"));
        assert!(SHARES_SQL.contains("s.user_id=$2"));
        assert!(SHARES_SQL.contains("s.revoked_at IS NULL"));
        assert!(SHARES_SQL.contains("s.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint"));
        assert!(SHARES_SQL.ends_with("ORDER BY s.created_at DESC LIMIT 100"));
        for write in [
            "INSERT INTO",
            "DELETE FROM",
            "UPDATE ",
            "FOR UPDATE",
            "FOR SHARE",
            "LOCK TABLE",
            "pg_advisory",
        ] {
            assert!(!SHARES_SQL.contains(write), "{write}");
        }
        assert!(PURCHASE_PREDICATE_OPEN == "TRUE");
    }

    #[test]
    fn detail_statements_are_fixed_reads_with_bound_parameters() {
        assert!(SHARE_DETAIL_SQL.contains("s.id=$1 AND lower(s.email)=$2"));
        assert!(SHARE_DETAIL_SQL.contains("s.user_id=$3"));
        assert!(SHARE_DETAIL_SQL.contains("s.revoked_at IS NULL"));
        assert_eq!(
            RETENTION_FROZEN_SQL,
            "SELECT 1 FROM legal_destructions WHERE item_id=$1 AND state IN ('executing','completed')"
        );
        assert_eq!(
            DOCUMENT_SUMMARY_SQL,
            "SELECT id,name,body,version,checksum,media_type FROM legal_documents WHERE id=$1"
        );
        assert!(COMMENTS_SQL.contains("visibility='external'"));
        assert!(COMMENTS_SQL.ends_with("ORDER BY created_at LIMIT 100"));
        assert!(ENVELOPES_SQL.contains("s.state signer_state"));
        assert!(ENVELOPES_SQL.ends_with("ORDER BY e.created_at DESC LIMIT 10"));
        assert!(BILLING_SQL.ends_with("ORDER BY updated_at DESC LIMIT 100"));
        for sql in [
            SHARE_DETAIL_SQL,
            RETENTION_FROZEN_SQL,
            DOCUMENT_SUMMARY_SQL,
            COMMENTS_SQL,
            ENVELOPES_SQL,
            BILLING_SQL,
        ] {
            for write in ["INSERT INTO", "DELETE FROM", "UPDATE ", "FOR UPDATE", "LOCK TABLE"] {
                assert!(!sql.contains(write), "{write} in {sql}");
            }
        }
    }

    #[test]
    fn preference_actor_carries_the_verified_recipient_authority() {
        let actor = preference_actor(&PortalSaveInput {
            user_id: "user-1".into(),
            session_id: "session-1".into(),
            email: "reader@example.test".into(),
            audience: Some("holding:development:h001:legal.example.test".into()),
            environment: Some("development".into()),
            surface: "legal_portal".into(),
            context_key: "holding-1".into(),
            pinned_ids: None,
            expected_version: 0,
            available_ids: Vec::new(),
            request_key: "key-1".into(),
        });
        assert!(actor.verified_recipient);
        assert_eq!(actor.user_id, "user-1");
        assert_eq!(actor.session_id, "session-1");
        assert_eq!(actor.email.as_deref(), Some("reader@example.test"));
        assert_eq!(
            actor.audience.as_deref(),
            Some("holding:development:h001:legal.example.test")
        );
        assert_eq!(actor.environment.as_deref(), Some("development"));
    }

    #[test]
    fn save_reasserts_around_the_deferred_flush() {
        let source = include_str!("postgres.rs");
        let at = |needle: &str| source.find(needle).expect(needle);
        let asserts: Vec<usize> = source
            .match_indices(concat!("assert_session_preference_authority", "("))
            .map(|(index, _)| index)
            .collect();
        // The two in-transaction assertions (the import carries no call paren).
        assert_eq!(asserts.len(), 2, "{asserts:?}");
        let lock = at("LOCK TABLE session IN EXCLUSIVE MODE");
        let save = at(".save(&mut *connection, &input, now)");
        let flush = at("SET CONSTRAINTS ALL IMMEDIATE");
        assert!(lock < asserts[0] && asserts[0] < save, "first re-assert");
        assert!(save < flush && flush < asserts[1], "deferred re-assert");
    }
}
