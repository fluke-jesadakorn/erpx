//! Rust port of the retained TypeScript `release-predicate.ts` string
//! generators used by the PMS scheduled-feature dispatch.
//!
//! `accepted_release_predicate` is byte-identical to
//! `acceptedReleasePredicate(companyExpression, scope)`: `FALSE` for an
//! `unbuilt` artifact, otherwise the commented EXISTS guard over the
//! latest unrevoked acceptance for the scope. The production scope adds
//! the exactly-one-active-branch and THB-currency clauses; the legal
//! scope intentionally does not. SQL heads are rendered through the
//! owner read-head contract (`platform_read_head`), and every owner
//! projection below is copied byte-exact from the owning module's
//! TypeScript platform-owner-projection source.
//!
//! This module only renders strings. It executes nothing and grants
//! nothing; callers keep their own binds, locks and transactions.

use crate::adapters::platform_read_head::{
    render_projection_from_head, render_row_head, render_select_one_from_where,
};
use std::sync::OnceLock;

/// Release scope versions from `platform/catalogue/src/production-scope.ts`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReleaseScopeVersion {
    Production,
    Legal,
}

impl ReleaseScopeVersion {
    pub fn version(&self) -> &'static str {
        match self {
            Self::Production => "thai-hotel-v1-crm-analytics",
            Self::Legal => "legal-th-operations-v1",
        }
    }

    /// `(id, permission)` criteria in retained order, from
    /// `criteriaForScope(scope)` in production-scope.ts. A drift test
    /// pins these against the validated release catalogue resources.
    pub fn criteria(&self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Production => PRODUCTION_CRITERIA,
            Self::Legal => LEGAL_CRITERIA,
        }
    }
}

const PRODUCTION_CRITERIA: &[(&str, &str)] = &[
    ("documentation", "organization.manage"),
    ("hotel", "pms.approve"),
    ("crm_analytics", "commerce.approve"),
    ("marketing_analytics", "records.write"),
    ("restaurant", "pos.approve"),
    ("procurement", "organization.manage"),
    ("hr", "people.manage"),
    ("thai_payroll", "payroll.approve"),
    ("ai", "organization.manage"),
    ("money_access", "finance.approve"),
    ("release", "organization.manage"),
    ("operations", "organization.manage"),
    ("hotel_signoff", "pms.approve"),
    ("payroll_signoff", "payroll.approve"),
    ("finance_signoff", "finance.approve"),
];

const LEGAL_CRITERIA: &[(&str, &str)] = &[
    ("legal_workflows", "legal.manage"),
    ("legal_content", "legal.manage"),
    ("legal_access", "organization.manage"),
    ("legal_documents", "legal.manage"),
    ("legal_ai", "legal.manage"),
    ("legal_release", "organization.manage"),
    ("legal_operations", "organization.manage"),
];

/// `releaseRevisionTable(scope)` from the TS generator.
pub fn release_revision_table(scope: ReleaseScopeVersion) -> &'static str {
    match scope {
        ReleaseScopeVersion::Legal => "company_legal_release_revisions",
        ReleaseScopeVersion::Production => "company_release_revisions",
    }
}

/// Compiled release artifact version (`release-artifact.json`
/// `softwareVersion`), read once from the same catalogue file the TS
/// generator imports; `unbuilt` when absent or unreadable.
pub(crate) fn current_artifact_version() -> &'static str {
    static VERSION: OnceLock<String> = OnceLock::new();
    VERSION
        .get_or_init(|| {
            serde_json::from_str::<serde_json::Value>(include_str!(
                "../../../../../platform/catalogue/src/release-artifact.json"
            ))
            .ok()
            .and_then(|value| value.get("softwareVersion")?.as_str().map(str::to_owned))
            .unwrap_or_else(|| "unbuilt".to_owned())
        })
        .as_str()
}

/// `acceptedReleasePredicate(companyExpression)` with the default
/// production scope and the compiled artifact version.
pub fn accepted_release_predicate(company_expression: &str) -> String {
    accepted_release_predicate_with_artifact(
        company_expression,
        ReleaseScopeVersion::Production,
        current_artifact_version(),
    )
}

/// `acceptedReleasePredicate(companyExpression, scope)` with the
/// compiled artifact version.
pub fn accepted_release_predicate_for_scope(
    company_expression: &str,
    scope: ReleaseScopeVersion,
) -> String {
    accepted_release_predicate_with_artifact(
        company_expression,
        scope,
        current_artifact_version(),
    )
}

/// Explicit-artifact core of `acceptedReleasePredicate`. The compiled
/// artifact is substituted literally (single-quoted, `'` doubled),
/// exactly as the TS `literal` helper does.
pub fn accepted_release_predicate_with_artifact(
    company_expression: &str,
    scope: ReleaseScopeVersion,
    artifact: &str,
) -> String {
    if artifact == "unbuilt" {
        return "FALSE".to_owned();
    }
    let criteria = scope
        .criteria()
        .iter()
        .map(|(id, permission)| format!("({},{})", literal(id), literal(permission)))
        .collect::<Vec<_>>()
        .join(",");
    let branch_currency = if scope == ReleaseScopeVersion::Production {
        format!(
            "AND ({})=1 AND {}",
            active_branch_count_sql("release.company_id"),
            release_currency_predicate("release.company_id")
        )
    } else {
        String::new()
    };
    format!(
        "EXISTS(SELECT 1 FROM company_release_acceptances release\n    JOIN {table} revision ON revision.company_id=release.company_id\n    JOIN ({setup}) setup ON setup.company_id=release.company_id\n    WHERE release.company_id={company} AND release.revoked_at IS NULL\n    AND release.scope_version={scope} AND release.software_version={artifact}\n    AND release.configuration_revision=revision.revision AND setup.status='accepted' AND setup.version=release.setup_version\n    AND release.id={latest}\n    {branch_currency}\n    AND NOT EXISTS({derived}))",
        table = release_revision_table(scope),
        setup = COMPANY_BUSINESS_ACCEPTANCE,
        company = company_expression,
        scope = literal(scope.version()),
        artifact = literal(artifact),
        latest = latest_release_id_sql("release.company_id", "release.scope_version"),
        branch_currency = branch_currency,
        derived = derived_source_exists_sql(
            &format!("VALUES {criteria}"),
            "AS required(id,permission)",
            &format!(
                "NOT EXISTS(\n      SELECT 1 FROM company_release_gate_reviews gate JOIN ({assignments}) reviewer ON reviewer.id=gate.assignment_id\n      WHERE gate.company_id=release.company_id AND gate.release_id=release.id AND gate.criterion_id=required.id\n      AND gate.state='passed' AND gate.permission=required.permission AND reviewer.user_id=gate.reviewer_id\n      AND reviewer.company_id=release.company_id AND reviewer.scope_kind='holding'\n      AND iam_assignment_active(reviewer.id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n      AND iam_principal_active(reviewer.user_id,reviewer.company_id,floor(extract(epoch FROM clock_timestamp())*1000)::bigint)\n      AND iam_role_allows(reviewer.role,reviewer.company_id,required.permission)\n      AND NOT iam_same_person(gate.reviewer_id,release.requested_by,release.company_id))",
                assignments = ASSIGNMENTS_COMPACT,
            ),
        ),
    )
}

/// `releaseTableExistsSql(from, where)` from the TS generator.
pub(crate) fn release_table_exists_sql(from: &str, predicate: &str) -> String {
    format!(
        "EXISTS({})",
        render_select_one_from_where(from, predicate, " ")
    )
}

fn derived_source_exists_sql(source: &str, alias: &str, predicate: &str) -> String {
    render_select_one_from_where(&format!("({source}) {alias}"), predicate, " ")
}

fn projection_source_head_sql(columns: &str, projection: &str, alias: &str, predicate: &str) -> String {
    render_projection_from_head(columns, projection, alias, predicate)
}

fn active_branch_count_sql(company_expression: &str) -> String {
    projection_source_head_sql(
        "count(*)",
        ORGANIZATION_NODES,
        "branch",
        &format!(
            "branch.company_id={company_expression} AND branch.kind='branch' AND branch.status='active'"
        ),
    )
}

fn latest_release_id_sql(company_expression: &str, scope_expression: &str) -> String {
    format!(
        "({})",
        render_row_head(
            "latest.id",
            &format!(
                "latest.company_id={company_expression} AND latest.scope_version={scope_expression}"
            ),
            " ORDER BY latest.created_at DESC,latest.id DESC LIMIT 1",
            "company_release_acceptances latest",
        )
    )
}

fn thb_currency_probe_sql(source: &str, condition: &str) -> String {
    projection_source_head_sql(
        "1",
        source,
        "c",
        &format!("c.company_id=scope_company.id AND {condition}"),
    )
}

pub(crate) fn release_currency_predicate(company_expression: &str) -> String {
    format!(
        "(SELECT NOT EXISTS({})\n    AND NOT EXISTS({})\n    AND NOT EXISTS({})\n    AND NOT EXISTS({})\n    AND NOT EXISTS({})\n    FROM (SELECT {company_expression}::text AS id) scope_company)",
        thb_currency_probe_sql(FINANCE_CHARTS, "c.base_currency<>'THB'"),
        thb_currency_probe_sql(COMMERCE_SETTINGS, "c.currency<>'THB'"),
        thb_currency_probe_sql(POS_SETTINGS, "c.currency<>'THB'"),
        thb_currency_probe_sql(
            PMS_PROPERTIES,
            "c.config_json::jsonb->>'currency' IS DISTINCT FROM 'THB'",
        ),
        thb_currency_probe_sql(
            HR_PAY_GROUPS,
            "c.status='active' AND (c.country_code<>'TH' OR c.currency<>'THB')",
        ),
    )
}

fn literal(value: &str) -> String {
    format!("'{}'", value.replace('\'', "''"))
}

// Owner projections copied byte-exact from each owner's TS
// platform-owner-projection-sources (see module docs).
const COMPANY_BUSINESS_ACCEPTANCE: &str =
    "SELECT \"company_id\",\"status\",\"version\" FROM company_business_acceptance";
const ORGANIZATION_NODES: &str = "SELECT \"id\",\"kind\",\"slug\",\"display_name\",\"parent_id\",\"company_id\",\"branch_id\",\"status\",\"hierarchy_revision\" FROM organization_nodes";
const ASSIGNMENTS_COMPACT: &str = "SELECT \"id\",\"user_id\",\"role\",\"modules_json\",\"company_id\",\"branch_id\",\"valid_from\",\"valid_until\",\"revoked_at\",\"version\",\"scope_kind\",\"scope_node_id\",\"parent_id\",\"source\",\"source_id\" FROM assignments";
const FINANCE_CHARTS: &str = "SELECT \"id\",\"company_id\",\"name\",\"base_currency\",\"accounting_basis\",\"status\",\"version\",\"created_by\",\"created_at\",\"updated_at\" FROM finance_charts";
const COMMERCE_SETTINGS: &str = "SELECT \"company_id\",\"chart_id\",\"currency\",\"receivable_account_id\",\"payable_account_id\",\"revenue_account_id\",\"inventory_account_id\",\"clearing_account_id\",\"cogs_account_id\",\"input_tax_account_id\",\"output_tax_account_id\",\"cash_account_id\" FROM commerce_settings";
const POS_SETTINGS: &str = "SELECT \"company_id\",\"currency\" FROM pos_settings";
const PMS_PROPERTIES: &str = "SELECT \"id\",\"company_id\",\"branch_id\",\"name\",\"business_date\",\"state\",\"config_json\",\"version\",\"created_by\",\"updated_at\" FROM pms_properties";
const HR_PAY_GROUPS: &str = "SELECT \"id\",\"company_id\",\"name\",\"country_code\",\"currency\",\"frequency\",\"timezone\",\"calendar_json\",\"status\",\"created_by\",\"created_at\",\"updated_at\",\"overtime_multiplier_bps\",\"proration_method\",\"schedule_enabled\",\"pay_delay_days\",\"schedule_anchor_date\",\"schedule_version\" FROM hr_pay_groups";

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn sha(value: &str) -> String {
        hex::encode(Sha256::digest(value.as_bytes()))
    }

    const BUILT: &str =
        "release-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn unbuilt_artifact_is_false_for_both_scopes() {
        assert_eq!(
            accepted_release_predicate_with_artifact(
                "f.company_id",
                ReleaseScopeVersion::Production,
                "unbuilt"
            ),
            "FALSE"
        );
        assert_eq!(
            accepted_release_predicate_with_artifact(
                "f.company_id",
                ReleaseScopeVersion::Legal,
                "unbuilt"
            ),
            "FALSE"
        );
        // The compiled artifact in this checkout is unbuilt, so the
        // TS-named wrappers render the same FALSE arm.
        assert_eq!(current_artifact_version(), "unbuilt");
        assert_eq!(accepted_release_predicate("f.company_id"), "FALSE");
        assert_eq!(
            accepted_release_predicate_for_scope(
                "f.company_id",
                ReleaseScopeVersion::Legal
            ),
            "FALSE"
        );
    }

    #[test]
    fn built_predicates_are_byte_identical_to_typescript() {
        // Hashes/lengths of the strings rendered by the retained TS
        // `acceptedReleasePredicate('f.company_id'[,'legal-th-operations-v1'])`
        // with artifact `release-<64 a>` (oracle generated 2026-12-10).
        let prod = accepted_release_predicate_with_artifact(
            "f.company_id",
            ReleaseScopeVersion::Production,
            BUILT,
        );
        assert_eq!(prod.len(), 4245);
        assert_eq!(
            sha(&prod),
            "c6483cbd7f813ef4fc1bf374c1b72e29576a329b7be31aeca1c2477b07bf90b7"
        );
        assert!(prod.contains("JOIN company_release_revisions revision"));
        assert!(prod.contains("AND (SELECT count(*) FROM"));
        assert!(prod.contains("scope_company)"));

        let legal = accepted_release_predicate_with_artifact(
            "f.company_id",
            ReleaseScopeVersion::Legal,
            BUILT,
        );
        assert_eq!(legal.len(), 2208);
        assert_eq!(
            sha(&legal),
            "63629e29b3ec01913a2ee43bbd85aa50209c59e33df1df1103ddc64b059bcd7d"
        );
        assert!(legal.contains("JOIN company_legal_release_revisions revision"));
        // Legal scope carries no branch-count/currency clauses; the
        // retained blank conditional line stays byte-exact.
        assert!(!legal.contains("organization_nodes"));
        assert!(!legal.contains("scope_company"));
        assert!(legal.contains("LIMIT 1)\n    \n    AND NOT EXISTS"));
    }

    #[test]
    fn criteria_match_the_validated_release_catalogues() {
        let prod = crate::adapters::production_release::current_production_release_catalogue()
            .unwrap();
        let prod_criteria: Vec<(&str, &str)> = prod
            .criteria()
            .iter()
            .map(|c| (c.id.as_str(), c.permission.as_str()))
            .collect();
        assert_eq!(prod_criteria.as_slice(), ReleaseScopeVersion::Production.criteria());
        assert_eq!(prod.scope_version(), ReleaseScopeVersion::Production.version());

        let legal = crate::adapters::legal_release::current_legal_release_catalogue().unwrap();
        let legal_criteria: Vec<(&str, &str)> = legal
            .criteria()
            .iter()
            .map(|c| (c.id.as_str(), c.permission.as_str()))
            .collect();
        assert_eq!(legal_criteria.as_slice(), ReleaseScopeVersion::Legal.criteria());
        assert_eq!(legal.scope_version(), ReleaseScopeVersion::Legal.version());
    }

    #[test]
    fn literals_escape_single_quotes_like_typescript() {
        let rendered = accepted_release_predicate_with_artifact(
            "f.company_id",
            ReleaseScopeVersion::Legal,
            "o'brien",
        );
        assert!(rendered.contains("release.software_version='o''brien'"));
        assert_eq!(release_revision_table(ReleaseScopeVersion::Legal), "company_legal_release_revisions");
        assert_eq!(release_revision_table(ReleaseScopeVersion::Production), "company_release_revisions");
    }
}
