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
    PortalActor, PortalFuture, PortalPreferences, PortalSaveInput, PortalSource,
};
use super::domain::{PURCHASE_PREDICATE_OPEN, PortalShareWire, QuickAccessPreferenceWire};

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
            .match_indices("assert_session_preference_authority(")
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
