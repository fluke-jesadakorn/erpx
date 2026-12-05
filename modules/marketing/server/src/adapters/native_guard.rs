//! Fixed Marketing caller-unit guard registry.
//!
//! A guard is a byte-exact boolean condition the retired TypeScript assertion
//! built. The owner returns only the condition; the caller hands it to the
//! unchanged Workflow assertion writer and executes it on its own open unit.
//! No caller SQL, no values and no connection cross this transport.
use erpx_platform_shared_server::public::BusinessError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeGuard {
    pub kind: &'static str,
    pub condition: &'static str,
    pub bind_count: usize,
}

pub const GUARD_ATTACHMENT_ASSET_VERSION: &str = "marketing_guard_attachment_asset_version";
pub const GUARD_ATTACHMENT_CAMPAIGN_VERSION: &str =
    "marketing_guard_attachment_campaign_version";
pub const GUARD_FORM_CONTENT_EXISTS: &str = "marketing_guard_form_content_exists";
pub const GUARD_MODULE_MEMBER_EXISTS: &str = "marketing_guard_module_member_exists";

const GUARD_ATTACHMENT_ASSET_VERSION_CONDITION: &str =
    "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND version=?)";
const GUARD_ATTACHMENT_CAMPAIGN_VERSION_CONDITION: &str =
    "EXISTS(SELECT 1 FROM marketing_campaigns WHERE id=? AND company_id=? AND version=?)";
const GUARD_FORM_CONTENT_EXISTS_CONDITION: &str =
    "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?)";
const GUARD_MODULE_MEMBER_EXISTS_CONDITION: &str =
    "EXISTS(SELECT 1 FROM assignments WHERE id=? AND (jsonb_array_length(modules_json::jsonb)=0 OR modules_json::jsonb @> jsonb_build_array('marketing'::text)))";

const GUARDS: &[NativeGuard] = &[
    NativeGuard {
        kind: GUARD_ATTACHMENT_ASSET_VERSION,
        condition: GUARD_ATTACHMENT_ASSET_VERSION_CONDITION,
        bind_count: 3,
    },
    NativeGuard {
        kind: GUARD_ATTACHMENT_CAMPAIGN_VERSION,
        condition: GUARD_ATTACHMENT_CAMPAIGN_VERSION_CONDITION,
        bind_count: 3,
    },
    NativeGuard {
        kind: GUARD_FORM_CONTENT_EXISTS,
        condition: GUARD_FORM_CONTENT_EXISTS_CONDITION,
        bind_count: 3,
    },
    NativeGuard {
        kind: GUARD_MODULE_MEMBER_EXISTS,
        condition: GUARD_MODULE_MEMBER_EXISTS_CONDITION,
        bind_count: 1,
    },
];

pub fn guard(kind: &str) -> Option<&'static NativeGuard> {
    GUARDS.iter().find(|entry| entry.kind == kind)
}

pub fn is_guard(kind: &str) -> bool {
    guard(kind).is_some()
}

pub fn plan(kind: &str) -> Result<&'static NativeGuard, BusinessError> {
    guard(kind).ok_or_else(invalid)
}

pub fn invalid() -> BusinessError {
    BusinessError::invalid(
        "MARKETING_GUARD_PLAN_INVALID",
        "Review the Marketing owner guard plan.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_guard_is_an_exact_boolean_condition() {
        assert_eq!(GUARDS.len(), 4);
        for entry in GUARDS {
            assert!(
                entry.condition.starts_with("EXISTS(SELECT 1 FROM "),
                "{}",
                entry.kind
            );
            assert_eq!(
                entry.condition.matches('?').count(),
                entry.bind_count,
                "{}",
                entry.kind
            );
            assert!(guard(entry.kind).is_some(), "{}", entry.kind);
        }
        assert_eq!(guard("marketing_guard_unknown"), None);
    }

    #[test]
    fn retired_attachment_and_form_guards_are_byte_identical() {
        assert_eq!(
            plan(GUARD_ATTACHMENT_ASSET_VERSION).unwrap().condition,
            "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND version=?)"
        );
        assert_eq!(
            plan(GUARD_ATTACHMENT_CAMPAIGN_VERSION).unwrap().condition,
            "EXISTS(SELECT 1 FROM marketing_campaigns WHERE id=? AND company_id=? AND version=?)"
        );
        assert_eq!(
            plan(GUARD_FORM_CONTENT_EXISTS).unwrap().condition,
            "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?)"
        );
        assert_eq!(
            plan(GUARD_MODULE_MEMBER_EXISTS).unwrap().condition,
            "EXISTS(SELECT 1 FROM assignments WHERE id=? AND (jsonb_array_length(modules_json::jsonb)=0 OR modules_json::jsonb @> jsonb_build_array('marketing'::text)))"
        );
    }

    #[test]
    fn unknown_guard_fails_closed() {
        assert_eq!(
            plan("marketing_guard_unknown").unwrap_err().code,
            "MARKETING_GUARD_PLAN_INVALID"
        );
        assert!(!is_guard("marketing_guard_unknown"));
    }
}
