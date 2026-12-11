//! Pure types and bounded body rules for the native R3 overtime command
//! family (`POST|PATCH .../overtime-requests[...]`). The GET reads already
//! live in `native_r3_overtime_requests`; this module owns the mounted
//! writes' transport and body gates, mirroring the retired route's
//! `overtimeDetailsSchema` / `overtimeCommandSchema` / eligibility-object
//! bounds. Orchestration (preview computation, approval workflow,
//! attachment binding, notification, replay/commit) stays composition
//! ports; the eight People-owned write statements live in `postgres`.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;

pub const MAX_BODY: usize = 64 * 1024;
pub const MAX_KEY: usize = 180;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OvertimeTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OvertimeActor {
    pub company_id: String,
    pub user_id: String,
    pub assignment_id: String,
    pub permissions: Vec<String>,
}

/// Retained `overtimeCommandSchema` actions.
pub const COMMAND_ACTIONS: [&str; 9] = [
    "save", "submit", "authorize", "actuals", "verify", "approve", "return", "reject",
    "withdraw",
];

fn str_field<'a>(body: &'a Value, key: &str) -> Option<&'a str> {
    body.get(key).and_then(Value::as_str)
}

fn trimmed_len(value: &str) -> usize {
    value.trim().len()
}

/// Bounded `overtimeDetailsSchema` gate (route-level; the preview port
/// re-validates timezone existence against PostgreSQL `pg_timezone_names`
/// semantics exactly as the retained preview did).
pub fn valid_details(body: &Value) -> bool {
    let mode_ok = matches!(str_field(body, "mode"), Some("advance" | "retrospective"));
    let local_ok = |key: &str| {
        str_field(body, key)
            .is_some_and(|v| !v.is_empty() && v.len() <= 32 && v.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'T' | b':')))
    };
    let timezone_ok = str_field(body, "timezone").is_some_and(|v| !v.is_empty() && v.len() <= 80);
    let reason_ok = str_field(body, "reason").is_some_and(|v| (3..=2048).contains(&trimmed_len(v)));
    let late_ok = str_field(body, "lateExplanation").is_none_or(|v| v.len() <= 2048);
    let break_ok = body
        .get("breakMinutes")
        .and_then(Value::as_i64)
        .is_none_or(|v| (0..=1439).contains(&v));
    let shift_ok = body
        .get("rosterShiftId")
        .is_none_or(|v| v.is_null() || v.as_str().is_some_and(|s| s.len() <= 180));
    mode_ok && local_ok("startLocal") && local_ok("endLocal") && timezone_ok && reason_ok && late_ok
        && break_ok && shift_ok
}

/// Bounded `overtimeCommandSchema` gate.
pub fn valid_command(body: &Value) -> bool {
    let action_ok = str_field(body, "action").is_some_and(|a| COMMAND_ACTIONS.contains(&a));
    let version_ok = body
        .get("expectedVersion")
        .and_then(Value::as_i64)
        .is_some_and(|v| v > 0);
    let note_ok = str_field(body, "note").is_none_or(|v| v.len() <= 2048);
    let details_ok = body.get("details").is_none_or(valid_details);
    let attachments_ok = body
        .get("attachmentSetIds")
        .and_then(Value::as_array)
        .is_none_or(|items| {
            items.len() <= 20
                && items
                    .iter()
                    .all(|item| item.as_str().is_some_and(|s| !s.is_empty()))
        });
    action_ok && version_ok && note_ok && details_ok && attachments_ok
}

/// Bounded eligibility-object gate (`engagementId`, `eligible`,
/// `reason` 3..500 trimmed, `expectedVersion` &ge; 0, `topLevel` bool).
pub fn valid_eligibility(body: &Value) -> bool {
    let engagement_ok = str_field(body, "engagementId").is_some_and(|v| !v.is_empty() && v.len() <= 200);
    let eligible_ok = body.get("eligible").and_then(Value::as_bool).is_some();
    let reason_ok = str_field(body, "reason").is_some_and(|v| (3..=500).contains(&trimmed_len(v)));
    let version_ok = body
        .get("expectedVersion")
        .and_then(Value::as_i64)
        .is_none_or(|v| v >= 0);
    let top_ok = body.get("topLevel").and_then(Value::as_bool).is_none_or(|_| true);
    engagement_ok && eligible_ok && reason_ok && version_ok && top_ok
}

pub fn invalid(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::invalid(code, message)
}

pub fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

pub fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin.",
    )
}

pub fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PEOPLE_PAYROLL_OVERTIME_COMMAND_UNAVAILABLE",
        "The native People Payroll overtime service is unavailable.",
    )
}

pub fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "PEOPLE_PAYROLL_OVERTIME_COMMAND_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 200
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

pub fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn valid_origin(origin: &str) -> bool {
    origin.starts_with("https://")
        && origin.len() > 8
        && !origin.ends_with('/')
        && !origin[8..].contains('/')
        && !origin.contains('@')
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn details() -> Value {
        json!({
            "mode": "advance",
            "startLocal": "2026-11-28T08:00",
            "endLocal": "2026-11-28T10:00",
            "timezone": "Asia/Bangkok",
            "breakMinutes": 0,
            "reason": "Release work",
            "lateExplanation": "",
            "rosterShiftId": null
        })
    }

    #[test]
    fn detail_and_command_gates_match_the_schemas() {
        assert!(valid_details(&details()));
        let mut bad = details();
        bad["mode"] = json!("later");
        assert!(!valid_details(&bad));
        let mut bad = details();
        bad["reason"] = json!("ab");
        assert!(!valid_details(&bad));
        let mut bad = details();
        bad["breakMinutes"] = json!(1440);
        assert!(!valid_details(&bad));

        assert!(valid_command(&json!({"action": "submit", "expectedVersion": 1})));
        assert!(!valid_command(&json!({"action": "delete", "expectedVersion": 1})));
        assert!(!valid_command(&json!({"action": "submit", "expectedVersion": 0})));
        assert!(valid_command(&json!({"action": "save", "expectedVersion": 2, "details": details()})));

        assert!(valid_eligibility(&json!({"engagementId": "e-1", "expectedVersion": 0, "eligible": true, "topLevel": false, "reason": "Promoted"})));
        assert!(!valid_eligibility(&json!({"engagementId": "e-1", "eligible": true, "reason": "no"})));
    }
}
