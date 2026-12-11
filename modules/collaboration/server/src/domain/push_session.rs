//! Push registration and session-removal decisions (POST/DELETE push-session).
//!
//! Pure port of the retired TypeScript `domain/web-push.ts` subscription,
//! origin and session rules for `registerPush`, `removePushDevice` and the
//! current-session cleanup. Delivery, sealing and SQL belong to adapters;
//! session/Company resolution belongs to composition. Shape failures keep the
//! retired Zod codes/messages; unsupported services keep
//! `INVALID_PUSH_SUBSCRIPTION`.
use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushSubscriptionInput {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

pub fn invalid_subscription() -> BusinessError {
    BusinessError::invalid(
        "INVALID_PUSH_SUBSCRIPTION",
        "This browser's push service is not supported.",
    )
}

pub fn push_disabled() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PUSH_DISABLED",
        "Push is not configured. Inbox remains available.",
    )
}

pub fn push_origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PUSH_ORIGIN_FORBIDDEN",
        "Use this workspace's own origin.",
    )
}

pub fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use this workspace's own origin.",
    )
}

pub fn unauthenticated() -> BusinessError {
    BusinessError::new(
        FailureKind::Unauthenticated,
        "UNAUTHENTICATED",
        "Sign in to continue.",
    )
}

pub fn push_context_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PUSH_CONTEXT_REQUIRED",
        "Choose a work role before enabling push.",
    )
}

fn shape(message: &'static str) -> BusinessError {
    BusinessError::invalid("VALIDATION_FAILED", message)
}

fn type_error(value: Option<&Value>, expected: &str) -> BusinessError {
    let received = match value {
        None => "undefined",
        Some(Value::Null) => "null",
        Some(Value::Bool(_)) => "boolean",
        Some(Value::Number(_)) => "number",
        Some(Value::String(_)) => "string",
        Some(Value::Array(_)) => "array",
        Some(Value::Object(_)) => "object",
    };
    let message = match (expected, received) {
        ("object", "undefined") => "Invalid input: expected object, received undefined",
        ("object", "null") => "Invalid input: expected object, received null",
        ("object", "boolean") => "Invalid input: expected object, received boolean",
        ("object", "number") => "Invalid input: expected object, received number",
        ("object", "string") => "Invalid input: expected object, received string",
        ("object", "array") => "Invalid input: expected object, received array",
        ("string", "undefined") => "Invalid input: expected string, received undefined",
        ("string", "null") => "Invalid input: expected string, received null",
        ("string", "boolean") => "Invalid input: expected string, received boolean",
        ("string", "number") => "Invalid input: expected string, received number",
        ("string", "object") => "Invalid input: expected string, received object",
        _ => "Invalid input.",
    };
    shape(message)
}

fn string<'a>(value: Option<&'a Value>) -> Result<&'a str, BusinessError> {
    value
        .and_then(Value::as_str)
        .ok_or_else(|| type_error(value, "string"))
}

fn b64url(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// Validate a registration payload. Zod stage order is retained: endpoint URL
/// before endpoint length, then keys shape, alphabet, then key length.
/// Unknown fields are stripped, matching the non-strict TS schema.
pub fn validate_push_subscription(raw: &Value) -> Result<PushSubscriptionInput, BusinessError> {
    let object = raw
        .as_object()
        .ok_or_else(|| type_error(Some(raw), "object"))?;
    let endpoint = string(object.get("endpoint"))?;
    let url = url::Url::parse(endpoint).map_err(|_| shape("Invalid URL"))?;
    if endpoint.encode_utf16().count() > 2048 {
        return Err(shape("Too big: expected string to have <=2048 characters"));
    }
    let keys_value = object.get("keys");
    let keys = keys_value
        .and_then(Value::as_object)
        .ok_or_else(|| type_error(keys_value, "object"))?;
    let validate_key = |value: Option<&Value>, max: usize, message: &'static str| {
        let value = string(value)?;
        if !b64url(value) {
            return Err(shape(
                "Invalid string: must match pattern /^[A-Za-z0-9_-]+$/",
            ));
        }
        if value.encode_utf16().count() > max {
            return Err(shape(message));
        }
        Ok(value.to_owned())
    };
    let p256dh = validate_key(
        keys.get("p256dh"),
        160,
        "Too big: expected string to have <=160 characters",
    )?;
    let auth = validate_key(
        keys.get("auth"),
        80,
        "Too big: expected string to have <=80 characters",
    )?;
    let host = url.host_str().unwrap_or_default().to_lowercase();
    let known = matches!(
        host.as_str(),
        "fcm.googleapis.com"
            | "updates.push.services.mozilla.com"
            | "web.push.apple.com"
            | "wns2-pn1p.notify.windows.com"
    ) || host.ends_with(".notify.windows.com");
    if url.scheme() != "https"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.port().is_some()
        || !known
        || p256dh.len() * 6 / 8 != 65
        || auth.len() * 6 / 8 != 16
    {
        return Err(invalid_subscription());
    }
    Ok(PushSubscriptionInput {
        endpoint: endpoint.to_owned(),
        p256dh,
        auth,
    })
}

/// Exact TS `pushOriginAllowed`: configured origins always pass; local
/// `http://localhost` / `127.0.0.1` with optional `:3100` only outside
/// production.
pub fn push_origin_allowed(origin: &str, origins: &[&str], production: bool) -> bool {
    if origins.contains(&origin) {
        return true;
    }
    if production {
        return false;
    }
    let Some(rest) = origin.strip_prefix("http://") else {
        return false;
    };
    matches!(
        rest,
        "localhost" | "127.0.0.1" | "localhost:3100" | "127.0.0.1:3100"
    )
}

pub fn require_session_id(session_id: Option<&str>) -> Result<&str, BusinessError> {
    session_id
        .filter(|value| !value.is_empty())
        .ok_or_else(push_context_required)
}

/// SHA-256 hex of the endpoint, the `hashEndpoint` owner key.
pub fn endpoint_hash(endpoint: &str) -> String {
    crate::domain::collaboration_work::sha256_hex(endpoint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // Buffer.alloc(65,1) / Buffer.alloc(16,2) base64url, as in the TS fixture:
    // 87 chars for 65 bytes and 22 chars for 16 bytes, unpadded.
    fn valid() -> Value {
        json!({
            "endpoint": "https://fcm.googleapis.com/fcm/send/test-token",
            "keys": {
                "p256dh": format!("{}AQE", "AQEB".repeat(21)),
                "auth": format!("{}Ag", "AgIC".repeat(5))
            }
        })
    }

    #[test]
    fn accepts_known_https_service_and_strips_unknown_fields() {
        let mut raw = valid();
        raw["extra"] = json!(true);
        raw["keys"]["extra"] = json!(1);
        let input = validate_push_subscription(&raw).unwrap();
        assert_eq!(input.endpoint.len(), 46);
        assert_eq!(input.p256dh.len(), 87);
        assert_eq!(input.auth.len(), 22);
    }

    #[test]
    fn accepts_windows_notify_subdomain() {
        let mut raw = valid();
        raw["endpoint"] = json!("https://wns2-pn1p.notify.windows.com/w/?token=x");
        assert!(validate_push_subscription(&raw).is_ok());
        raw["endpoint"] = json!("https://evil.notify.windows.com.evil.test/x");
        assert_eq!(
            validate_push_subscription(&raw).unwrap_err().code,
            "INVALID_PUSH_SUBSCRIPTION"
        );
    }

    #[test]
    fn rejects_unknown_host_http_credentials_and_port() {
        for endpoint in [
            "https://127.0.0.1/secret",
            "http://fcm.googleapis.com/fcm/send/x",
            "https://user@fcm.googleapis.com/x",
            "https://fcm.googleapis.com:8443/x",
            "https://fcm.googleapis.com.attacker.test/x",
        ] {
            let mut raw = valid();
            raw["endpoint"] = json!(endpoint);
            assert_eq!(
                validate_push_subscription(&raw).unwrap_err().code,
                "INVALID_PUSH_SUBSCRIPTION",
                "{endpoint}"
            );
        }
    }

    #[test]
    fn rejects_wrong_key_lengths_and_alphabet() {
        let mut raw = valid();
        raw["keys"]["auth"] = json!("AgIC");
        assert_eq!(
            validate_push_subscription(&raw).unwrap_err().code,
            "INVALID_PUSH_SUBSCRIPTION"
        );
        raw = valid();
        raw["keys"]["p256dh"] = json!("AQEBAQEBAQ==");
        let error = validate_push_subscription(&raw).unwrap_err();
        assert_eq!(error.code, "VALIDATION_FAILED");
        assert!(error.message.contains("must match pattern"));
    }

    #[test]
    fn shape_errors_keep_zod_order_and_codes() {
        assert_eq!(
            validate_push_subscription(&json!(null)).unwrap_err().code,
            "VALIDATION_FAILED"
        );
        assert_eq!(
            validate_push_subscription(&json!({})).unwrap_err().message,
            "Invalid input: expected string, received undefined"
        );
        let mut raw = valid();
        raw["endpoint"] = json!("not a url");
        assert_eq!(
            validate_push_subscription(&raw).unwrap_err().message,
            "Invalid URL"
        );
        raw = valid();
        raw["keys"]["p256dh"] = Value::String("A".repeat(161));
        assert!(
            validate_push_subscription(&raw)
                .unwrap_err()
                .message
                .contains("<=160")
        );
        raw = valid();
        raw["keys"].as_object_mut().unwrap().remove("auth");
        assert_eq!(
            validate_push_subscription(&raw).unwrap_err().message,
            "Invalid input: expected string, received undefined"
        );
    }

    #[test]
    fn origin_rule_matches_ts_localhost_exception() {
        let origins = ["https://work.example.test"];
        assert!(push_origin_allowed(
            "https://work.example.test",
            &origins,
            true
        ));
        assert!(!push_origin_allowed("http://localhost", &origins, true));
        assert!(push_origin_allowed("http://localhost", &origins, false));
        assert!(push_origin_allowed(
            "http://127.0.0.1:3100",
            &origins,
            false
        ));
        assert!(!push_origin_allowed(
            "http://localhost:9999",
            &origins,
            false
        ));
        assert!(!push_origin_allowed(
            "http://localhost.evil.test",
            &origins,
            false
        ));
        assert!(!push_origin_allowed("https://localhost", &origins, false));
    }

    #[test]
    fn session_is_required_and_endpoint_hash_is_sha256_hex() {
        assert_eq!(require_session_id(Some("s-1")).unwrap(), "s-1");
        for missing in [None, Some("")] {
            let error = require_session_id(missing).unwrap_err();
            assert_eq!(error.code, "PUSH_CONTEXT_REQUIRED");
            assert_eq!(error.kind, FailureKind::Forbidden);
        }
        assert_eq!(
            endpoint_hash(""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }

    #[test]
    fn disabled_and_origin_errors_carry_retired_codes() {
        let error = push_disabled();
        assert_eq!(error.kind, FailureKind::Unavailable);
        assert_eq!(error.code, "PUSH_DISABLED");
        assert_eq!(push_origin_forbidden().code, "PUSH_ORIGIN_FORBIDDEN");
        assert_eq!(origin_forbidden().code, "ORIGIN_FORBIDDEN");
        assert_eq!(unauthenticated().code, "UNAUTHENTICATED");
        assert_eq!(unauthenticated().kind, FailureKind::Unauthenticated);
    }
}
