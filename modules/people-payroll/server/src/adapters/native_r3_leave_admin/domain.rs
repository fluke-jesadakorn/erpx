//! Pure types and route rules for the native R3 leave-administration
//! family (`GET|POST .../leave/admin`). The resource set mirrors the
//! retained `leaveAdminSchema` discriminated union; full per-resource
//! zod validation and the staged writes stay with the command port.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;

pub const MAX_BODY: usize = 64 * 1024;
pub const MAX_KEY: usize = 180;

/// Retained `leaveAdminSchema` resources, in schema order.
pub const ADMIN_RESOURCES: [&str; 7] = [
    "type",
    "calendar",
    "policy",
    "holiday",
    "assignment",
    "assignment_end",
    "adjustment",
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeaveAdminTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LeaveAdminActor {
    pub company_id: String,
    pub user_id: String,
    pub assignment_id: String,
    pub permissions: Vec<String>,
}

impl LeaveAdminActor {
    pub fn has(&self, permission: &str) -> bool {
        self.permissions.iter().any(|p| p == permission)
    }
}

/// Bounded route-level gate: the body must name one retained resource.
/// Deeper field validation is the command port's retained zod schema.
pub fn admin_resource(body: &Value) -> Option<String> {
    let resource = body.get("resource").and_then(Value::as_str)?;
    ADMIN_RESOURCES
        .contains(&resource)
        .then(|| resource.to_owned())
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

pub fn forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "FORBIDDEN",
        "Your role cannot administer leave.",
    )
}

/// Retained `requireCompanyAuthority(actor, 'leave.policy.manage')` surface
/// behind `GET .../leave/admin`.
pub fn company_authority_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "COMPANY_AUTHORITY_REQUIRED",
        "A company-authorized HR administrator or owner is required.",
    )
}

pub fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PEOPLE_PAYROLL_LEAVE_ADMIN_UNAVAILABLE",
        "The native People Payroll leave administration service is unavailable.",
    )
}

pub fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "PEOPLE_PAYROLL_LEAVE_ADMIN_CONFIG_INVALID",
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

    #[test]
    fn resource_gate_matches_the_retained_union() {
        assert_eq!(
            admin_resource(&json!({"resource": "assignment_end"})).as_deref(),
            Some("assignment_end")
        );
        assert_eq!(
            admin_resource(&json!({"resource": "policy"})).as_deref(),
            Some("policy")
        );
        assert_eq!(admin_resource(&json!({"resource": "bogus"})), None);
        assert_eq!(admin_resource(&json!({})), None);
        assert_eq!(admin_resource(&json!({"resource": 7})), None);
    }

    #[test]
    fn bounds_are_pure() {
        assert!(valid_id("co-1"));
        assert!(!valid_slug("Acme"));
        assert!(valid_origin("https://acme.test"));
    }
}
