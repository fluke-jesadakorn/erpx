//! Pure types and invariants for the native position pay-default save.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde::Serialize;

pub const MAX_ID: usize = 200;
pub const MAX_CONTEXT_VALUES: usize = 128;
pub const MAX_SAFE: i64 = 9_007_199_254_740_991;

/// Verified browser context injected by the native gateway as bounded headers.
/// Unlike the spending-template save there is no Holding-only fence: the
/// retained writer accepts branch- and department-scoped managers and narrows
/// the position lookup by their branch/department, so this query carries the
/// same scope facts instead of rejecting them.
#[derive(Clone, Debug)]
pub struct DefaultPayQuery {
    pub company: String,
    pub user: String,
    pub assignment: String,
    pub permissions: Vec<String>,
    pub scope: String,
    pub branch: Option<String>,
    pub department: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefaultPayInput {
    pub pay_group_id: String,
    pub currency: String,
    pub monthly_amount: i64,
    pub expected_version: i64,
}

pub fn invalid() -> BusinessError {
    BusinessError::invalid(
        "POSITION_PAY_DEFAULT_INVALID",
        "Use one bounded position pay-default save.",
    )
}

/// Parity with `requirePermission(actor, 'people.manage')`.
pub fn permission_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PERMISSION_REQUIRED",
        "Your selected role does not grant this permission.",
    )
}

/// Parity with `assertCompensationAccess`.
pub fn pay_access_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PAY_ACCESS_REQUIRED",
        "Compensation access is required.",
    )
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b':'))
}

impl DefaultPayQuery {
    pub fn validate(&self) -> Result<(), BusinessError> {
        if !valid_id(&self.company)
            || !valid_id(&self.user)
            || !valid_id(&self.assignment)
            || self.permissions.len() > MAX_CONTEXT_VALUES
            || self.permissions.iter().any(|value| !valid_id(value))
            || self.branch.as_deref().is_some_and(|value| !valid_id(value))
            || self.department.as_deref().is_some_and(|value| !valid_id(value))
        {
            return Err(invalid());
        }
        let scoped = match self.scope.as_str() {
            "holding" => self.branch.is_none() && self.department.is_none(),
            "branch" => self.branch.is_some() && self.department.is_none(),
            "department" => self.branch.is_some() && self.department.is_some(),
            _ => false,
        };
        if !scoped {
            return Err(invalid());
        }
        if !self.permissions.iter().any(|value| value == "people.manage") {
            return Err(permission_required());
        }
        if !self
            .permissions
            .iter()
            .any(|value| value == "people.compensation.read")
        {
            return Err(pay_access_required());
        }
        Ok(())
    }
}

impl DefaultPayInput {
    /// Parity with `positionPayInput` in the retained domain schema.
    pub fn validate(&self) -> Result<(), BusinessError> {
        if !valid_id(&self.pay_group_id)
            || self.currency.len() != 3
            || !(0..=MAX_SAFE).contains(&self.monthly_amount)
            || self.expected_version < 0
        {
            return Err(invalid());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultPayResult {
    pub id: String,
    pub version: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefaultPayEnvelope {
    pub data: DefaultPayResult,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn query() -> DefaultPayQuery {
        DefaultPayQuery {
            company: "acme-co".into(),
            user: "user-1".into(),
            assignment: "assignment-1".into(),
            permissions: vec![
                "people.manage".into(),
                "people.compensation.read".into(),
            ],
            scope: "holding".into(),
            branch: None,
            department: None,
        }
    }

    fn input() -> DefaultPayInput {
        DefaultPayInput {
            pay_group_id: "group-1".into(),
            currency: "THB".into(),
            monthly_amount: 5_000_000,
            expected_version: 2,
        }
    }

    #[test]
    fn valid_query_and_input_are_accepted() {
        assert!(query().validate().is_ok());
        assert!(input().validate().is_ok());
    }

    #[test]
    fn branch_and_department_scopes_carry_their_nodes() {
        let mut branch = query();
        branch.scope = "branch".into();
        branch.branch = Some("branch-1".into());
        assert!(branch.validate().is_ok());
        let mut department = query();
        department.scope = "department".into();
        department.branch = Some("branch-1".into());
        department.department = Some("dept-1".into());
        assert!(department.validate().is_ok());
        let mut holding_with_branch = query();
        holding_with_branch.branch = Some("branch-1".into());
        assert_eq!(holding_with_branch.validate(), Err(invalid()));
    }

    #[test]
    fn people_manage_then_compensation_access_are_required() {
        let mut no_manage = query();
        no_manage.permissions = vec!["people.compensation.read".into()];
        assert_eq!(no_manage.validate(), Err(permission_required()));
        let mut no_pay = query();
        no_pay.permissions = vec!["people.manage".into()];
        assert_eq!(no_pay.validate(), Err(pay_access_required()));
    }

    #[test]
    fn malformed_ids_and_amounts_fail() {
        let mut query = query();
        query.company = "../bad".into();
        assert_eq!(query.validate(), Err(invalid()));
        for mutate in [
            |input: &mut DefaultPayInput| input.pay_group_id = String::new(),
            |input: &mut DefaultPayInput| input.currency = "TH".into(),
            |input: &mut DefaultPayInput| input.monthly_amount = -1,
            |input: &mut DefaultPayInput| input.monthly_amount = MAX_SAFE + 1,
            |input: &mut DefaultPayInput| input.expected_version = -1,
        ] {
            let mut bad = input();
            mutate(&mut bad);
            assert_eq!(bad.validate(), Err(invalid()));
        }
    }
}
