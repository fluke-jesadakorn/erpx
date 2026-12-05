//! Fixed Marketing caller-unit guard registry.
//!
//! A guard is a byte-exact boolean condition the retired TypeScript assertion
//! built. The owner returns only the condition; the caller hands it to the
//! unchanged Workflow assertion writer and executes it on its own open unit.
//! No caller SQL, no values and no connection cross this transport.
use crate::public::native_read::{PLAN_ATTACHMENT_REVIEWER_GUARD, PLAN_FILE_AUTHORITY_GUARD};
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
pub const GUARD_ATTACHMENT_REVIEWER: &str = "marketing_guard_attachment_reviewer";
pub const GUARD_FILE_AUTHORITY: &str = "marketing_guard_file_authority";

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
    NativeGuard {
        kind: GUARD_ATTACHMENT_REVIEWER,
        condition: PLAN_ATTACHMENT_REVIEWER_GUARD,
        bind_count: 9,
    },
    NativeGuard {
        kind: GUARD_FILE_AUTHORITY,
        condition: PLAN_FILE_AUTHORITY_GUARD,
        bind_count: 6,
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
        assert_eq!(GUARDS.len(), 6);
        for entry in GUARDS {
            assert!(
                entry.condition.starts_with("EXISTS(SELECT 1 FROM ")
                    || entry.condition.starts_with("(SELECT "),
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
        assert_eq!(plan(GUARD_ATTACHMENT_REVIEWER).unwrap().condition, "(SELECT (EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=marketing_file_review.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'records.review')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=marketing_file_review.branch_id OR g.scope_kind='department' AND g.scope_node_id=marketing_file_review.department_id)) OR EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=marketing_file_review.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'commerce.approve')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=marketing_file_review.branch_id OR g.scope_kind='department' AND g.scope_node_id=marketing_file_review.department_id))) FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) marketing_file_review)");
        assert_eq!(plan(GUARD_FILE_AUTHORITY).unwrap().condition, "(SELECT EXISTS(SELECT 1 FROM assignments g WHERE g.id=? AND g.user_id=? AND g.role=? AND g.company_id=marketing_file_scope.company_id\n    AND iam_assignment_active(g.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_principal_active(g.user_id,g.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n    AND iam_role_allows(g.role,g.company_id,'records.write')\n    AND (g.scope_kind='holding' OR g.scope_kind='branch' AND g.scope_node_id=marketing_file_scope.branch_id OR g.scope_kind='department' AND g.scope_node_id=marketing_file_scope.department_id)) FROM (SELECT ?::text company_id,?::text branch_id,?::text department_id) marketing_file_scope)");
        let reviewer = plan(GUARD_ATTACHMENT_REVIEWER).unwrap();
        assert!(reviewer.condition.starts_with("(SELECT (EXISTS(SELECT 1 FROM assignments g"));
        assert!(reviewer.condition.ends_with(" marketing_file_review)"));
        assert_eq!(reviewer.bind_count, 9);
        let file = plan(GUARD_FILE_AUTHORITY).unwrap();
        assert!(file.condition.starts_with("(SELECT EXISTS(SELECT 1 FROM assignments g"));
        assert!(file.condition.ends_with(" marketing_file_scope)"));
        assert_eq!(file.bind_count, 6);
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
