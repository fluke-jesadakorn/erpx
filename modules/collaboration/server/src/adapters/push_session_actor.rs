//! Owner-local [`PushActorPort`] backed by the gateway-trusted context
//! headers, mirroring the Planning package-obligations header-session
//! precedent (`HeaderPlanningPackageObligationsSession`).
//!
//! The private gateway admits a push-session request only after verifying
//! the work session and forwards exactly one bounded value of each:
//! - `x-erpx-context-company` -> [`PushActor::company_id`]
//! - `x-erpx-context-user` -> [`PushActor::user_id`]
//! - `x-erpx-context-session` -> [`PushActor::session_id`] (the selected
//!   work-role session, as the lane-16 push read already receives it)
//!
//! Exact Host/Holding scope: the unique `Host` header must equal the
//! registered target host handed to the port, and the configured form
//! additionally pins the host, the Holding slug and the Holding company
//! (`holding_company_id`). Any missing, duplicated, malformed, overlong
//! or foreign value fails closed with `UNAUTHENTICATED` (401); no actor
//! is ever minted from partial context. `current_session` collapses the
//! same failures to `None`, which the backend answers with the same 401.
//! This adapter is pool-independent: it parses headers only.
//!
//! Binding map for the lead mount (one per registered Holding target,
//! passed as the `actors` argument of `LocalPushSessionBackend::new`):
//! `Arc::new(HeaderPushActorPort::new(host, holding_slug, Some(holding_company_id))?)`
//! The unscoped [`HeaderPushActorPort::default`] form parses the same
//! headers against the trait-passed target host/slug only and pins no
//! company; prefer the configured form. Seal/host-origin configuration
//! stays separate in `LocalPushSessionPorts`.
use crate::adapters::native_lane_16::valid_identifier;
use crate::adapters::push_session_backend::PushActorPort;
use crate::adapters::push_session_http::PushSessionHttpFuture;
use crate::application::push_session::PushActor;
use crate::domain::push_session::unauthenticated;
use erpx_platform_runtime_server::public::http_support::{HeaderMap, HeaderName, header};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};

const CONTEXT_COMPANY: HeaderName = HeaderName::from_static("x-erpx-context-company");
const CONTEXT_USER: HeaderName = HeaderName::from_static("x-erpx-context-user");
const CONTEXT_SESSION: HeaderName = HeaderName::from_static("x-erpx-context-session");

fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "PUSH_SESSION_ACTOR_CONFIGURATION_INVALID",
        "Use an exact registered Holding host, slug and company.",
    )
}

/// The one value of a header, or `None` when it is absent, duplicated or
/// not visible text, so callers fail closed on every drift shape.
fn unique_header<'a>(headers: &'a HeaderMap, name: HeaderName) -> Option<&'a str> {
    let mut values = headers.get_all(name).iter();
    let first = values.next()?;
    if values.next().is_some() {
        return None;
    }
    first.to_str().ok()
}

fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && !host
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '/' | '@'))
}

fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 128
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_'))
}

fn identifier<'a>(headers: &'a HeaderMap, name: HeaderName) -> Option<&'a str> {
    unique_header(headers, name).filter(|value| valid_identifier(value))
}

/// Real [`PushActorPort`] for gateway-forwarded push-session requests.
/// The `Default` form pins nothing and checks the trait-passed exact
/// target; [`Self::new`] additionally pins host, slug and company.
#[derive(Clone, Debug, Default)]
pub struct HeaderPushActorPort {
    host: Option<String>,
    holding_slug: Option<String>,
    holding_company_id: Option<String>,
}

impl HeaderPushActorPort {
    /// Exact-scope form: only this host, Holding slug and (when supplied)
    /// Holding company resolve; anything else fails closed with 401.
    pub fn new(
        host: &str,
        holding_slug: &str,
        holding_company_id: Option<&str>,
    ) -> Result<Self, BusinessError> {
        if !valid_host(host) || !valid_slug(holding_slug) {
            return Err(configuration_invalid());
        }
        if let Some(company) = holding_company_id
            && !valid_identifier(company)
        {
            return Err(configuration_invalid());
        }
        Ok(Self {
            host: Some(host.to_owned()),
            holding_slug: Some(holding_slug.to_owned()),
            holding_company_id: holding_company_id.map(str::to_owned),
        })
    }

    fn scope_matches(&self, headers: &HeaderMap, host: &str, holding_slug: &str) -> bool {
        if !valid_host(host) || !valid_slug(holding_slug) {
            return false;
        }
        if self.host.as_deref().is_some_and(|pinned| pinned != host) {
            return false;
        }
        if self
            .holding_slug
            .as_deref()
            .is_some_and(|pinned| pinned != holding_slug)
        {
            return false;
        }
        unique_header(headers, header::HOST) == Some(host)
    }
}

impl PushActorPort for HeaderPushActorPort {
    fn work_actor<'a>(
        &'a self,
        headers: &'a HeaderMap,
        host: &'a str,
        holding_slug: &'a str,
    ) -> PushSessionHttpFuture<'a, PushActor> {
        Box::pin(async move {
            if !self.scope_matches(headers, host, holding_slug) {
                return Err(unauthenticated());
            }
            let company_id = identifier(headers, CONTEXT_COMPANY)
                .filter(|value| {
                    self.holding_company_id
                        .as_deref()
                        .is_none_or(|pinned| pinned == *value)
                })
                .ok_or_else(unauthenticated)?;
            let user_id = identifier(headers, CONTEXT_USER).ok_or_else(unauthenticated)?;
            let session_id = identifier(headers, CONTEXT_SESSION).ok_or_else(unauthenticated)?;
            Ok(PushActor {
                company_id: company_id.to_owned(),
                user_id: user_id.to_owned(),
                session_id: Some(session_id.to_owned()),
            })
        })
    }

    fn current_session<'a>(
        &'a self,
        headers: &'a HeaderMap,
        host: &'a str,
        holding_slug: &'a str,
    ) -> PushSessionHttpFuture<'a, Option<(String, String)>> {
        Box::pin(async move {
            if !self.scope_matches(headers, host, holding_slug) {
                return Ok(None);
            }
            let user = identifier(headers, CONTEXT_USER);
            let session = identifier(headers, CONTEXT_SESSION);
            Ok(match (user, session) {
                (Some(user), Some(session)) => Some((user.to_owned(), session.to_owned())),
                _ => None,
            })
        })
    }

    fn holding_company_id<'a>(
        &'a self,
        holding_slug: &'a str,
    ) -> PushSessionHttpFuture<'a, Option<String>> {
        let resolved = match (&self.holding_slug, &self.holding_company_id) {
            (Some(slug), Some(company)) if slug == holding_slug => Some(company.clone()),
            _ => None,
        };
        Box::pin(async move { Ok(resolved) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use erpx_platform_runtime_server::public::http_support::HeaderValue;

    fn headers(pairs: &[(&str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in pairs {
            map.insert(
                name.parse::<HeaderName>().unwrap(),
                HeaderValue::from_str(value).unwrap(),
            );
        }
        map
    }

    fn good_headers() -> HeaderMap {
        headers(&[
            ("host", "acme.example.test"),
            ("x-erpx-context-company", "company-1"),
            ("x-erpx-context-user", "user-1"),
            ("x-erpx-context-session", "session-1"),
        ])
    }

    fn pinned() -> HeaderPushActorPort {
        HeaderPushActorPort::new("acme.example.test", "acme", Some("company-1")).unwrap()
    }

    #[tokio::test]
    async fn push_header_actor_resolves_exact_scope() {
        let port = pinned();
        let actor = port
            .work_actor(&good_headers(), "acme.example.test", "acme")
            .await
            .unwrap();
        assert_eq!(
            actor,
            PushActor {
                company_id: "company-1".into(),
                user_id: "user-1".into(),
                session_id: Some("session-1".into()),
            }
        );
        assert_eq!(
            port.holding_company_id("acme").await.unwrap(),
            Some("company-1".to_owned())
        );
        assert_eq!(port.holding_company_id("other").await.unwrap(), None);
        assert_eq!(
            port.current_session(&good_headers(), "acme.example.test", "acme")
                .await
                .unwrap(),
            Some(("user-1".to_owned(), "session-1".to_owned()))
        );
    }

    #[tokio::test]
    async fn push_header_actor_fails_closed_401_on_missing_or_foreign_context() {
        let port = pinned();
        let cases: Vec<HeaderMap> = vec![
            headers(&[("host", "acme.example.test")]),
            headers(&[
                ("host", "acme.example.test"),
                ("x-erpx-context-company", "foreign"),
                ("x-erpx-context-user", "user-1"),
                ("x-erpx-context-session", "session-1"),
            ]),
            headers(&[
                ("host", "acme.example.test"),
                ("x-erpx-context-company", "company-1"),
                ("x-erpx-context-user", ""),
                ("x-erpx-context-session", "session-1"),
            ]),
            headers(&[
                ("host", "acme.example.test"),
                ("x-erpx-context-company", "company-1"),
                ("x-erpx-context-user", "user-1"),
            ]),
            headers(&[
                ("x-erpx-context-company", "company-1"),
                ("x-erpx-context-user", "user-1"),
                ("x-erpx-context-session", "session-1"),
            ]),
        ];
        for map in &cases {
            let error = port
                .work_actor(map, "acme.example.test", "acme")
                .await
                .unwrap_err();
            assert_eq!(error.code, "UNAUTHENTICATED");
            assert_eq!(error.kind, FailureKind::Unauthenticated);
        }
        // Wrong registered host/slug scope fails closed even with good headers.
        let other_host = headers(&[
            ("host", "other.example.test"),
            ("x-erpx-context-company", "company-1"),
            ("x-erpx-context-user", "user-1"),
            ("x-erpx-context-session", "session-1"),
        ]);
        let_forbidden(&port, &other_host, "other.example.test", "acme").await;
        let_forbidden(&port, &good_headers(), "other.example.test", "acme").await;
        let_forbidden(&port, &good_headers(), "acme.example.test", "other").await;
        assert_eq!(
            port.current_session(&cases[0], "acme.example.test", "acme")
                .await
                .unwrap(),
            None
        );
    }

    async fn let_forbidden(port: &HeaderPushActorPort, map: &HeaderMap, host: &str, slug: &str) {
        let error = port.work_actor(map, host, slug).await.unwrap_err();
        assert_eq!(error.code, "UNAUTHENTICATED", "{host}/{slug}");
    }

    #[tokio::test]
    async fn push_header_actor_rejects_duplicate_and_malformed_values() {
        let port = pinned();
        let mut duplicated = good_headers();
        duplicated.append(
            CONTEXT_USER,
            HeaderValue::from_static("user-2"),
        );
        assert_eq!(
            port.work_actor(&duplicated, "acme.example.test", "acme")
                .await
                .unwrap_err()
                .code,
            "UNAUTHENTICATED"
        );
        assert_eq!(
            port.current_session(&duplicated, "acme.example.test", "acme")
                .await
                .unwrap(),
            None
        );
        let overlong = "x".repeat(201);
        let malformed = headers(&[
            ("host", "acme.example.test"),
            ("x-erpx-context-company", "company-1"),
            ("x-erpx-context-user", overlong.as_str()),
            ("x-erpx-context-session", "session-1"),
        ]);
        assert_eq!(
            port.work_actor(&malformed, "acme.example.test", "acme")
                .await
                .unwrap_err()
                .code,
            "UNAUTHENTICATED"
        );
    }

    #[tokio::test]
    async fn push_header_actor_default_parses_trait_scope_without_company_pin() {
        let port = HeaderPushActorPort::default();
        let actor = port
            .work_actor(&good_headers(), "acme.example.test", "acme")
            .await
            .unwrap();
        assert_eq!(actor.company_id, "company-1");
        assert_eq!(port.holding_company_id("acme").await.unwrap(), None);
    }

    #[test]
    fn push_header_actor_rejects_invalid_configuration() {
        assert_eq!(
            HeaderPushActorPort::new("", "acme", None).unwrap_err().code,
            "PUSH_SESSION_ACTOR_CONFIGURATION_INVALID"
        );
        assert!(HeaderPushActorPort::new("acme.example.test", "Bad Slug", None).is_err());
        assert!(HeaderPushActorPort::new("acme.example.test", "acme", Some("")).is_err());
        assert!(HeaderPushActorPort::new("acme.example.test", "acme", Some("company-1")).is_ok());
    }
}
