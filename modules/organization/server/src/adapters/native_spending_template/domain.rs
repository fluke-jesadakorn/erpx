//! Pure types and invariants for the native spending-template save.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Serialize;
use std::collections::BTreeSet;

pub const MAX_ID: usize = 200;
pub const MAX_EXCEPTIONS: usize = 100;
pub const MAX_REASON: usize = 1000;

#[derive(Clone, Debug)]
pub struct SpendingQuery {
    pub company: String,
    pub user: String,
    pub assignment: String,
    pub permissions: Vec<String>,
    pub scope: String,
    pub branch: Option<String>,
    pub department: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpendingException {
    pub position_id: Option<String>,
    pub request_kind: Option<String>,
    pub action: String,
    pub supervisor_user_id: Option<String>,
    pub reason: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpendingInput {
    pub expected_version: i64,
    pub reason: String,
    pub exceptions: Vec<SpendingException>,
}

pub fn invalid() -> BusinessError {
    BusinessError::invalid(
        "SPENDING_TEMPLATE_INVALID",
        "Use one bounded spending-template save.",
    )
}

pub fn forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "COMPANY_AUTHORITY_REQUIRED",
        "Company-authorized HR or an owner must manage spending templates.",
    )
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

fn bounded_text(value: &str, min: usize) -> bool {
    let trimmed = value.trim();
    trimmed.len() >= min && trimmed.len() <= MAX_REASON
}

impl SpendingQuery {
    pub fn validate(&self) -> Result<(), BusinessError> {
        if !valid_id(&self.company)
            || !valid_id(&self.user)
            || !valid_id(&self.assignment)
            || self.permissions.len() > 128
            || self.permissions.iter().any(|value| !valid_id(value))
            || self.branch.as_deref().is_some_and(|value| !valid_id(value))
            || self.department.as_deref().is_some_and(|value| !valid_id(value))
        {
            return Err(invalid());
        }
        if self.scope != "holding" || self.branch.is_some() || self.department.is_some() {
            return Err(forbidden());
        }
        if !self.permissions.iter().any(|value| value == "organization.manage") {
            return Err(forbidden());
        }
        Ok(())
    }
}

impl SpendingInput {
    /// Parity with `spendingTemplateSchema` plus the application selector and
    /// supervisor rules.
    pub fn validate(&self) -> Result<(), BusinessError> {
        if self.expected_version < 1 || !bounded_text(&self.reason, 3) || self.exceptions.len() > MAX_EXCEPTIONS {
            return Err(invalid());
        }
        let mut seen: BTreeSet<(Option<String>, Option<String>)> = BTreeSet::new();
        for exception in &self.exceptions {
            if exception.position_id.is_none() && exception.request_kind.is_none() {
                return Err(selector_required());
            }
            if !seen.insert((exception.position_id.clone(), exception.request_kind.clone())) {
                return Err(selector_required());
            }
            if exception.position_id.as_deref().is_some_and(|value| !valid_id(value))
                || exception.supervisor_user_id.as_deref().is_some_and(|value| !valid_id(value))
                || !matches!(exception.request_kind.as_deref(), None | Some("expense" | "purchase" | "payment"))
                || !matches!(exception.action.as_str(), "skip_supervisor" | "named_supervisor")
                || !bounded_text(&exception.reason, 3)
            {
                return Err(invalid());
            }
            if exception.action == "named_supervisor" && exception.supervisor_user_id.is_none() {
                return Err(supervisor_required());
            }
        }
        Ok(())
    }
}

fn selector_required() -> BusinessError {
    BusinessError::invalid(
        "EXCEPTION_SELECTOR_REQUIRED",
        "Use a unique position or request type for each exception.",
    )
}

fn supervisor_required() -> BusinessError {
    BusinessError::invalid(
        "SUPERVISOR_REQUIRED",
        "Choose an independent supervisor for this exception.",
    )
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingResult {
    pub id: String,
    pub version: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpendingEnvelope {
    pub data: SpendingResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> SpendingInput {
        SpendingInput {
            expected_version: 1,
            reason: "Company default routing".into(),
            exceptions: vec![SpendingException {
                position_id: Some("pos-1".into()),
                request_kind: None,
                action: "named_supervisor".into(),
                supervisor_user_id: Some("sup-1".into()),
                reason: "Director approves".into(),
            }],
        }
    }

    #[test]
    fn valid_input_is_accepted() {
        assert!(input().validate().is_ok());
    }

    #[test]
    fn duplicate_and_empty_selectors_fail() {
        let mut dup = input();
        dup.exceptions.push(dup.exceptions[0].clone());
        assert_eq!(dup.validate().unwrap_err().code, "EXCEPTION_SELECTOR_REQUIRED");
        let mut empty = input();
        empty.exceptions[0].position_id = None;
        assert_eq!(empty.validate().unwrap_err().code, "EXCEPTION_SELECTOR_REQUIRED");
    }

    #[test]
    fn named_supervisor_without_supervisor_fails() {
        let mut bad = input();
        bad.exceptions[0].supervisor_user_id = None;
        assert_eq!(bad.validate().unwrap_err().code, "SUPERVISOR_REQUIRED");
    }
}
