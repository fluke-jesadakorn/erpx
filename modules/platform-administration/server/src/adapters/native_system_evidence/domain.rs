//! Pure types, validation and invariants for the native system-evidence bind.
//!
//! The TypeScript authority is `application/system-evidence.ts` plus
//! `domain/system-evidence.ts` in this crate: one strict input, three owner
//! targets, Company scope with fresh MFA, the target permission, a locked
//! owner row, attachment preparation, then the owner version advance. No SQL
//! execution and no transport live in this module; lock/advance statement text
//! is the registered identity control-plan rendering (`pc_system_evidence_*`).

use erpx_platform_shared_server::public::{BusinessError, FailureKind};
use serde_json::Value;

pub const MAX_COMPANY: usize = 200;
pub const MAX_ID: usize = 200;
pub const MAX_SETS: usize = 20;
pub const REASON_MIN: usize = 3;
pub const REASON_MAX: usize = 2_000;

/// `SELECT version,status ... FOR UPDATE` per target, binds `(id, company_id)`.
pub const LOCK_IAM_REVIEW_SQL: &str =
    "SELECT version,status FROM iam_reviews WHERE id=$1 AND company_id=$2 FOR UPDATE";
pub const LOCK_IAM_MIGRATION_SQL: &str =
    "SELECT version,status FROM iam_migrations WHERE id=$1 AND company_id=$2 FOR UPDATE";
pub const LOCK_PEOPLE_PROVISION_OPERATION_SQL: &str =
    "SELECT version,status FROM people_provision_operations WHERE id=$1 AND company_id=$2 FOR UPDATE";
/// Owner version advance per target; the provisioning form also stamps
/// `updated_at=$3` with the bind time, mirroring the retained transaction.
pub const ADVANCE_IAM_REVIEW_SQL: &str =
    "UPDATE iam_reviews SET version=version+1 WHERE id=$1 AND company_id=$2";
pub const ADVANCE_IAM_MIGRATION_SQL: &str =
    "UPDATE iam_migrations SET version=version+1 WHERE id=$1 AND company_id=$2";
pub const ADVANCE_PEOPLE_PROVISION_OPERATION_SQL: &str =
    "UPDATE people_provision_operations SET version=version+1,updated_at=$3 WHERE id=$1 AND company_id=$2";

pub fn valid_company(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_COMPANY
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b':'
        })
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_ID
        && value.bytes().all(|b| {
            b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b':'
        })
}

/// The three retained evidence owners (`systemEvidenceOwners` in TS).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SystemEvidenceTarget {
    IamReview,
    IamMigration,
    PeopleProvisionOperation,
}

impl SystemEvidenceTarget {
    pub fn purpose(self) -> &'static str {
        match self {
            Self::IamReview => "sanitized_review_evidence",
            Self::IamMigration => "migration_evidence",
            Self::PeopleProvisionOperation => "sanitized_provisioning_evidence",
        }
    }

    pub fn permission(self) -> &'static str {
        match self {
            Self::IamReview | Self::IamMigration => "iam.manage",
            Self::PeopleProvisionOperation => "iam.directory.apply",
        }
    }

    /// `<targetType>.evidence.bind`, the retained command operation name.
    pub fn operation(self) -> &'static str {
        match self {
            Self::IamReview => "iam_review.evidence.bind",
            Self::IamMigration => "iam_migration.evidence.bind",
            Self::PeopleProvisionOperation => "people_provision_operation.evidence.bind",
        }
    }

    pub fn lock_sql(self) -> &'static str {
        match self {
            Self::IamReview => LOCK_IAM_REVIEW_SQL,
            Self::IamMigration => LOCK_IAM_MIGRATION_SQL,
            Self::PeopleProvisionOperation => LOCK_PEOPLE_PROVISION_OPERATION_SQL,
        }
    }

    pub fn advance_sql(self) -> &'static str {
        match self {
            Self::IamReview => ADVANCE_IAM_REVIEW_SQL,
            Self::IamMigration => ADVANCE_IAM_MIGRATION_SQL,
            Self::PeopleProvisionOperation => ADVANCE_PEOPLE_PROVISION_OPERATION_SQL,
        }
    }

    /// Only the provisioning advance carries the transaction clock.
    pub fn advance_takes_now(self) -> bool {
        matches!(self, Self::PeopleProvisionOperation)
    }

    pub fn all() -> [Self; 3] {
        [Self::IamReview, Self::IamMigration, Self::PeopleProvisionOperation]
    }
}

/// Strict retained input: exactly `expectedVersion`, `attachmentSetIds`,
/// `reason` (zod `.strict()`), version a positive integer, 1..=20 bounded
/// set ids, reason trimmed to 3..=2000 characters.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemEvidenceInput {
    pub expected_version: i64,
    pub attachment_set_ids: Vec<String>,
    pub reason: String,
}

impl SystemEvidenceInput {
    pub fn parse(raw: &Value) -> Result<Self, BusinessError> {
        let object = raw.as_object().ok_or_else(input_invalid)?;
        if object.len() != 3
            || !object.contains_key("expectedVersion")
            || !object.contains_key("attachmentSetIds")
            || !object.contains_key("reason")
        {
            return Err(input_invalid());
        }
        let expected_version = object["expectedVersion"]
            .as_i64()
            .filter(|version| *version > 0)
            .ok_or_else(input_invalid)?;
        let sets = object["attachmentSetIds"].as_array().ok_or_else(input_invalid)?;
        if sets.is_empty() || sets.len() > MAX_SETS {
            return Err(input_invalid());
        }
        let mut attachment_set_ids = Vec::with_capacity(sets.len());
        for set in sets {
            let set = set.as_str().filter(|set| valid_id(set)).ok_or_else(input_invalid)?;
            attachment_set_ids.push(set.to_owned());
        }
        let reason = object["reason"].as_str().ok_or_else(input_invalid)?.trim();
        let reason_len = reason.chars().count();
        if !(REASON_MIN..=REASON_MAX).contains(&reason_len) {
            return Err(input_invalid());
        }
        Ok(Self {
            expected_version,
            attachment_set_ids,
            reason: reason.to_owned(),
        })
    }
}

/// Session-derived actor facts the composition backend resolves before the
/// owner transaction; the router never mints them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SystemEvidenceActor {
    pub company_id: String,
    pub permissions: Vec<String>,
    /// Fresh-MFA horizon (epoch millis); `None` is never fresh.
    pub fresh_until: Option<i64>,
}

impl SystemEvidenceActor {
    pub fn has_permission(&self, permission: &str) -> bool {
        self.permissions.iter().any(|value| value == permission)
    }
}

pub fn input_invalid() -> BusinessError {
    BusinessError::invalid(
        "SYSTEM_EVIDENCE_INPUT_INVALID",
        "Invalid sanitized evidence binding.",
    )
}

pub fn company_scope_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "COMPANY_SCOPE_REQUIRED",
        "Choose an authorized company scope for this operation.",
    )
}

pub fn fresh_mfa_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "FRESH_MFA_REQUIRED",
        "Sign in and verify MFA before changing access.",
    )
}

pub fn permission_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PERMISSION_REQUIRED",
        "Your selected role does not grant this permission.",
    )
}

pub fn owner_not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "SYSTEM_EVIDENCE_OWNER_NOT_FOUND",
        "The evidence owner is unavailable in this Company.",
    )
}

pub fn stale_version() -> BusinessError {
    BusinessError::new(
        FailureKind::Conflict,
        "STALE_VERSION",
        "Reload the owner before binding its sanitized evidence.",
    )
}

/// `assertCompanyScope` + `requireFreshMfa` boundary: a valid Company scope
/// and a fresh-MFA horizon in the future are both required.
pub fn require_company_with_fresh_mfa(
    actor: &SystemEvidenceActor,
    now: i64,
) -> Result<(), BusinessError> {
    if !valid_company(&actor.company_id) {
        return Err(company_scope_required());
    }
    match actor.fresh_until {
        Some(until) if until > now => Ok(()),
        _ => Err(fresh_mfa_required()),
    }
}

pub fn require_permission(
    actor: &SystemEvidenceActor,
    target: SystemEvidenceTarget,
) -> Result<(), BusinessError> {
    if actor.has_permission(target.permission()) {
        Ok(())
    } else {
        Err(permission_required())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn targets_carry_the_retained_purpose_permission_and_sql() {
        assert_eq!(SystemEvidenceTarget::IamReview.purpose(), "sanitized_review_evidence");
        assert_eq!(SystemEvidenceTarget::IamReview.permission(), "iam.manage");
        assert_eq!(SystemEvidenceTarget::IamMigration.purpose(), "migration_evidence");
        assert_eq!(
            SystemEvidenceTarget::PeopleProvisionOperation.purpose(),
            "sanitized_provisioning_evidence"
        );
        assert_eq!(
            SystemEvidenceTarget::PeopleProvisionOperation.permission(),
            "iam.directory.apply"
        );
        assert_eq!(
            LOCK_PEOPLE_PROVISION_OPERATION_SQL,
            "SELECT version,status FROM people_provision_operations WHERE id=$1 AND company_id=$2 FOR UPDATE"
        );
        assert_eq!(
            ADVANCE_PEOPLE_PROVISION_OPERATION_SQL,
            "UPDATE people_provision_operations SET version=version+1,updated_at=$3 WHERE id=$1 AND company_id=$2"
        );
        assert!(SystemEvidenceTarget::PeopleProvisionOperation.advance_takes_now());
        assert!(!SystemEvidenceTarget::IamReview.advance_takes_now());
    }

    #[test]
    fn input_parse_is_strict_and_bounded() {
        let ok = SystemEvidenceInput::parse(&json!({
            "expectedVersion": 3,
            "attachmentSetIds": ["set-1"],
            "reason": "  Sanitized evidence attached.  "
        }))
        .unwrap();
        assert_eq!(ok.expected_version, 3);
        assert_eq!(ok.reason, "Sanitized evidence attached.");
        for raw in [
            json!({"expectedVersion": 0, "attachmentSetIds": ["s"], "reason": "abc"}),
            json!({"expectedVersion": 1.5, "attachmentSetIds": ["s"], "reason": "abc"}),
            json!({"expectedVersion": 1, "attachmentSetIds": [], "reason": "abc"}),
            json!({"expectedVersion": 1, "attachmentSetIds": ["s"], "reason": "ab"}),
            json!({"expectedVersion": 1, "attachmentSetIds": ["s"], "reason": "abc", "x": 1}),
            json!({"expectedVersion": 1, "attachmentSetIds": ["bad'id"], "reason": "abc"}),
        ] {
            assert_eq!(SystemEvidenceInput::parse(&raw).unwrap_err().code, "SYSTEM_EVIDENCE_INPUT_INVALID");
        }
    }
}
