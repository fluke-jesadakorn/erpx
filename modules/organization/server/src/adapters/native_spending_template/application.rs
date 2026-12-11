//! Owner application handler for the native spending-template save.

use crate::adapters::native_spending_template::domain::{
    SpendingEnvelope, SpendingInput, SpendingQuery, SpendingResult, forbidden, invalid,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use std::{future::Future, pin::Pin};
use std::time::{SystemTime, UNIX_EPOCH};

pub type StoreFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// Facts gathered and effects applied by the owner store in one unit.
#[derive(Clone, Debug, PartialEq)]
pub struct SaveOutcome {
    pub authority: bool,
    pub inactive_position: Option<String>,
    pub guard_ok: bool,
}

pub trait SpendingStore: Send + Sync {
    fn save<'a>(
        &'a self,
        query: &'a SpendingQuery,
        input: &'a SpendingInput,
        exceptions_json: &'a str,
        now: i64,
    ) -> StoreFuture<'a, SaveOutcome>;
}

fn now_millis() -> i64 {
    i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis())
        .unwrap_or(i64::MAX)
}

fn position_invalid() -> BusinessError {
    BusinessError::invalid("POSITION_INVALID", "Choose an active company position.")
}

fn changed() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "SPENDING_TEMPLATE_CHANGED",
        "Refresh the spending template and try again.",
    )
}

pub fn exceptions_json(exceptions: &[crate::adapters::native_spending_template::domain::SpendingException]) -> String {
    let rows: Vec<serde_json::Value> = exceptions
        .iter()
        .map(|e| {
            serde_json::json!({
                "positionId": e.position_id,
                "requestKind": e.request_kind,
                "action": e.action,
                "supervisorUserId": e.supervisor_user_id,
                "reason": e.reason,
            })
        })
        .collect();
    serde_json::Value::Array(rows).to_string()
}

/// Validate, run the owner save, then map facts to the retained errors: no
/// authority is forbidden, an inactive selector position is invalid, and a
/// stale expected version conflicts (the version guard).
pub async fn handle<S: SpendingStore + ?Sized>(
    store: &S,
    query: &SpendingQuery,
    input: &SpendingInput,
    key: &str,
) -> Result<SpendingEnvelope, BusinessError> {
    if key.len() < 8
        || key.len() > 180
        || !key.bytes().all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'.' | b'-'))
    {
        return Err(invalid());
    }
    query.validate()?;
    input.validate()?;
    let json = exceptions_json(&input.exceptions);
    let outcome = store.save(query, input, &json, now_millis()).await?;
    if !outcome.authority {
        return Err(forbidden());
    }
    if outcome.inactive_position.is_some() {
        return Err(position_invalid());
    }
    if !outcome.guard_ok {
        return Err(changed());
    }
    Ok(SpendingEnvelope {
        data: SpendingResult {
            id: query.company.clone(),
            version: input.expected_version + 1,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::native_spending_template::domain::{SpendingException, invalid};

    struct Stub {
        outcome: Result<SaveOutcome, BusinessError>,
    }

    impl SpendingStore for Stub {
        fn save<'a>(&'a self, _: &'a SpendingQuery, _: &'a SpendingInput, _: &'a str, _: i64) -> StoreFuture<'a, SaveOutcome> {
            let outcome = self.outcome.clone();
            Box::pin(async move { outcome })
        }
    }

    fn query() -> SpendingQuery {
        SpendingQuery {
            company: "acme-co".into(),
            user: "user-1".into(),
            assignment: "assignment-1".into(),
            permissions: vec!["organization.manage".into()],
            scope: "holding".into(),
            branch: None,
            department: None,
        }
    }

    fn input() -> SpendingInput {
        SpendingInput {
            expected_version: 2,
            reason: "Company default routing".into(),
            exceptions: vec![SpendingException {
                position_id: Some("pos-1".into()),
                request_kind: None,
                action: "skip_supervisor".into(),
                supervisor_user_id: None,
                reason: "No supervisor needed".into(),
            }],
        }
    }

    fn ok() -> SaveOutcome {
        SaveOutcome { authority: true, inactive_position: None, guard_ok: true }
    }

    #[tokio::test]
    async fn handler_returns_next_version() {
        let envelope = handle(&Stub { outcome: Ok(ok()) }, &query(), &input(), "command-key-1").await.unwrap();
        assert_eq!(envelope.data.id, "acme-co");
        assert_eq!(envelope.data.version, 3);
    }

    #[tokio::test]
    async fn stale_version_conflicts_and_bad_position_is_invalid() {
        let stale = SaveOutcome { guard_ok: false, ..ok() };
        assert_eq!(handle(&Stub { outcome: Ok(stale) }, &query(), &input(), "command-key-1").await.unwrap_err().kind, FailureKind::Conflict);
        let bad_pos = SaveOutcome { inactive_position: Some("pos-1".into()), ..ok() };
        assert_eq!(handle(&Stub { outcome: Ok(bad_pos) }, &query(), &input(), "command-key-1").await.unwrap_err().code, "POSITION_INVALID");
        let no_auth = SaveOutcome { authority: false, ..ok() };
        assert_eq!(handle(&Stub { outcome: Ok(no_auth) }, &query(), &input(), "command-key-1").await.unwrap_err().code, "COMPANY_AUTHORITY_REQUIRED");
    }

    #[tokio::test]
    async fn store_failure_propagates() {
        let error = BusinessError::new(
            FailureKind::Unavailable,
            "SPENDING_TEMPLATE_DOWN",
            "The native spending-template save is unavailable.",
        );
        assert_eq!(
            handle(&Stub { outcome: Err(error.clone()) }, &query(), &input(), "command-key-1").await,
            Err(error)
        );
    }

    #[tokio::test]
    async fn unnamed_supervisor_and_overlong_key_fail_before_store() {
        let mut bad = input();
        bad.exceptions[0].action = "named_supervisor".into();
        assert_eq!(
            handle(&Stub { outcome: Ok(ok()) }, &query(), &bad, "command-key-1").await.unwrap_err().code,
            "SUPERVISOR_REQUIRED"
        );
        let long_key = "k".repeat(181);
        assert_eq!(
            handle(&Stub { outcome: Ok(ok()) }, &query(), &input(), &long_key).await,
            Err(invalid())
        );
    }

    #[tokio::test]
    async fn malformed_key_and_narrow_scope_fail_before_store() {
        assert_eq!(handle(&Stub { outcome: Ok(ok()) }, &query(), &input(), "short").await, Err(invalid()));
        let mut scoped = query();
        scoped.scope = "branch".into();
        scoped.branch = Some("branch-1".into());
        assert!(handle(&Stub { outcome: Ok(ok()) }, &scoped, &input(), "command-key-1").await.is_err());
    }
}
