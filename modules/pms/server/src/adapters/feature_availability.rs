//! Rust port of the retained TypeScript `feature-availability.ts`
//! scheduled predicates (`scheduledFeaturePredicate`,
//! `activeRolloutPredicate`, `isReleaseModule`).
//!
//! `scheduled_feature_predicate` mirrors the TS dispatch exactly:
//! outside production it is `TRUE`; in production the engineering
//! predicate (only for module-registry ids) decides between the plain
//! rollout EXISTS, `FALSE`, and the `(SELECT (accepted OR engineering)
//! FROM engineering_subject)` wrapper. `NODE_ENV` and the engineering
//! context (process env + sealed attestation) are read at call time
//! inside these generators, as in TS; the binding supplies only the
//! company expression and module id. This module only renders
//! strings; consumers keep their own binds and transactions.

use erpx_platform_administration_server::public::engineering_verification::engineering_verification_predicate;
use erpx_platform_administration_server::public::release_predicate::{
    ReleaseScopeVersion, accepted_release_predicate_for_scope,
    accepted_release_predicate_with_artifact,
};

/// Production pilot modules (`productionScope.modules` in
/// `platform/catalogue/src/production-scope.ts`).
const PILOT_MODULE_IDS: &[&str] = &[
    "organization",
    "identity_access",
    "people_payroll",
    "operations",
    "procurement",
    "inventory",
    "finance",
    "pos",
    "pms",
    "crm",
    "marketing",
    "collaboration",
];

/// Module registry ids (`platform/catalogue/src/module-registry.json`),
/// in registry order. A drift test pins this list to the JSON file.
const MODULE_REGISTRY_IDS: &[&str] = &[
    "brand",
    "commercial",
    "identity_access",
    "organization",
    "platform_administration",
    "customer_360",
    "customer_authority",
    "support",
    "finance",
    "pos",
    "sales",
    "assets",
    "inventory",
    "maintenance",
    "operations",
    "procurement",
    "quality",
    "legal",
    "people_payroll",
    "crm",
    "marketing",
    "manufacturing",
    "planning",
    "projects",
    "ecommerce",
    "benefits",
    "learning",
    "talent",
    "field_service",
    "agent",
    "collaboration",
    "pms",
    "manage_erpx",
];

/// `isPilotModule(moduleId)` from the TS hospitality-rollout helper.
pub fn is_pilot_module(module_id: &str) -> bool {
    PILOT_MODULE_IDS.contains(&module_id)
}

/// `isReleaseModule(moduleId)`: pilot modules plus `legal`.
pub fn is_release_module(module_id: &str) -> bool {
    is_pilot_module(module_id) || module_id == "legal"
}

pub(crate) fn is_registered_module(module_id: &str) -> bool {
    MODULE_REGISTRY_IDS.contains(&module_id)
}

/// `activeRolloutPredicate(alias)` with the compiled artifact version.
pub fn active_rollout_predicate(alias: &str) -> String {
    active_rollout_with(alias, &|company, scope| {
        accepted_release_predicate_for_scope(company, scope)
    })
}

/// Explicit-artifact core of `activeRolloutPredicate`.
pub fn active_rollout_predicate_with_artifact(alias: &str, artifact: &str) -> String {
    active_rollout_with(alias, &|company, scope| {
        accepted_release_predicate_with_artifact(company, scope, artifact)
    })
}

fn active_rollout_with(
    alias: &str,
    accepted: &dyn Fn(&str, ReleaseScopeVersion) -> String,
) -> String {
    let company = format!("{alias}.company_id");
    format!(
        "(CASE WHEN {alias}.module_id='legal' THEN {alias}.rollout_state IN ('pilot','available') AND {legal} ELSE ({alias}.rollout_state='pilot' OR ({alias}.rollout_state='available' AND {prod})) END)",
        legal = accepted(&company, ReleaseScopeVersion::Legal),
        prod = accepted(&company, ReleaseScopeVersion::Production),
    )
}

/// `scheduledFeaturePredicate(companyExpression, moduleId)` with
/// `NODE_ENV` and the engineering context read at call time.
pub fn scheduled_feature_predicate(company_expression: &str, module_id: &str) -> String {
    if std::env::var("NODE_ENV").ok().as_deref() != Some("production") {
        return "TRUE".to_owned();
    }
    let engineering = if is_registered_module(module_id) {
        engineering_verification_predicate("engineering_subject.company_id")
    } else {
        "FALSE".to_owned()
    };
    scheduled_feature_with(company_expression, module_id, true, &engineering, &|| {
        active_rollout_predicate("f")
    })
}

/// Pure core of `scheduledFeaturePredicate` with the production flag,
/// engineering predicate and active-rollout predicate supplied by the
/// caller (the public generator computes the last two from env).
pub(crate) fn scheduled_feature_with(
    company_expression: &str,
    module_id: &str,
    production: bool,
    engineering: &str,
    active_rollout: &dyn Fn() -> String,
) -> String {
    if !production {
        return "TRUE".to_owned();
    }
    if engineering == "FALSE" {
        if !is_release_module(module_id) {
            return "FALSE".to_owned();
        }
        return format!(
            "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id={company_expression} AND f.module_id='{module_id}' AND {})",
            active_rollout()
        );
    }
    let accepted = if is_release_module(module_id) {
        format!(
            "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='{module_id}' AND {})",
            active_rollout()
        )
    } else {
        "FALSE".to_owned()
    };
    format!(
        "(SELECT ({accepted} OR {engineering}) FROM (SELECT {company_expression}::text company_id) engineering_subject)"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn sha(value: &str) -> String {
        hex::encode(Sha256::digest(value.as_bytes()))
    }

    const BUILT: &str =
        "release-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    // TS `engineeringVerificationPredicate('engineering_subject.company_id')`
    // for the sealed plain fixture (run 0123456789ab), oracle 2026-12-10.
    const ENG_SUBJECT: &str = "(current_database() IN ('erpx_browser_0123456789ab_h001_db','erpx_browser_0123456789ab_h002_db','erpx_browser_0123456789ab_h003_db') AND EXISTS(SELECT 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=engineering_subject.company_id AND engineering.run_id='0123456789ab' AND engineering.source_fingerprint='aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' AND engineering.software_version='release-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa' AND engineering.release_manifest_sha256='0ea201a8391a8e229ccc1db7bc7b862eefec9db85012b0e4e992448e669b584c' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))";

    fn active(artifact: &str) -> String {
        active_rollout_predicate_with_artifact("f", artifact)
    }

    #[test]
    fn non_production_is_true_for_every_module() {
        for module in ["legal", "collaboration", "agent", "nope"] {
            assert_eq!(
                scheduled_feature_with("c.id", module, false, "FALSE", &|| active("unbuilt")),
                "TRUE",
                "{module}"
            );
            // Even a present engineering predicate is not consulted.
            assert_eq!(
                scheduled_feature_with("c.id", module, false, ENG_SUBJECT, &|| active(BUILT)),
                "TRUE",
                "{module}"
            );
        }
    }

    #[test]
    fn production_without_engineering_uses_plain_rollout_or_false() {
        // Unbuilt artifact: accepted predicates collapse to FALSE
        // inside the retained active-rollout CASE (TS oracle string).
        assert_eq!(
            scheduled_feature_with("c.id", "legal", true, "FALSE", &|| active("unbuilt")),
            "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=c.id AND f.module_id='legal' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))"
        );
        assert_eq!(
            scheduled_feature_with(
                "worker_company.id",
                "collaboration",
                true,
                "FALSE",
                &|| active("unbuilt")
            ),
            "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=worker_company.id AND f.module_id='collaboration' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))"
        );
        // Registered non-release and unregistered modules are FALSE.
        for module in ["agent", "ecommerce", "nope"] {
            assert_eq!(
                scheduled_feature_with("c.id", module, true, "FALSE", &|| active("unbuilt")),
                "FALSE",
                "{module}"
            );
        }
        // Built artifact: legal/collaboration carry the full guard.
        let legal = scheduled_feature_with("c.id", "legal", true, "FALSE", &|| active(BUILT));
        assert_eq!(legal.len(), 6709);
        assert_eq!(
            sha(&legal),
            // TS scheduledFeaturePredicate('c.id','legal') built oracle.
            "b73babcf627786339d9338a2f9fa362b6a514a7f512daaa514aebb3801aae40e"
        );
    }

    #[test]
    fn production_with_engineering_wraps_subject() {
        let legal =
            scheduled_feature_with("c.id", "legal", true, ENG_SUBJECT, &|| active(BUILT));
        assert!(legal.starts_with("(SELECT (EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='legal' AND "));
        assert!(legal.ends_with("FROM (SELECT c.id::text company_id) engineering_subject)"));
        assert_eq!(legal.len(), 7535);
        assert_eq!(
            sha(&legal),
            "1a58b4b9b0ebcf35b06ffa53f06224598d5d381b56ffe923c6d8ba3fb5233464"
        );

        // Non-release registered module: accepted arm is FALSE.
        let agent =
            scheduled_feature_with("c.id", "agent", true, ENG_SUBJECT, &|| active(BUILT));
        assert_eq!(
            agent,
            format!(
                "(SELECT (FALSE OR {ENG_SUBJECT}) FROM (SELECT c.id::text company_id) engineering_subject)"
            )
        );
        assert_eq!(agent.len(), 805);
        assert_eq!(
            sha(&agent),
            "886c08d1d8c068d041fd405e8c715190b5e3c505dda825a3051056ba0f74eb45"
        );
    }

    #[test]
    fn active_rollout_matches_existing_pms_template() {
        use crate::adapters::native_read_dynamic_sql::{ROLLOUT_ACTIVE, ROLLOUT_ACTIVE_UNBUILT};
        assert_eq!(active("unbuilt"), ROLLOUT_ACTIVE_UNBUILT);
        assert_eq!(
            active(BUILT),
            ROLLOUT_ACTIVE.replace("__PMS_RELEASE__", BUILT)
        );
        assert_eq!(active(BUILT).len(), 6608);
        assert_eq!(
            sha(&active(BUILT)),
            "c46afe358b1b4b795dd76060c858ffbdc23b9ee89c4e2844637c6791402a13d8"
        );
    }

    #[test]
    fn release_and_registry_membership() {
        for module in [
            "legal",
            "organization",
            "identity_access",
            "people_payroll",
            "operations",
            "procurement",
            "inventory",
            "finance",
            "pos",
            "pms",
            "crm",
            "marketing",
            "collaboration",
        ] {
            assert!(is_release_module(module), "{module}");
            assert!(is_registered_module(module), "{module}");
        }
        assert!(!is_pilot_module("legal"));
        for module in ["agent", "ecommerce", "sales", "projects", "nope", ""] {
            assert!(!is_release_module(module), "{module}");
        }
        assert!(is_registered_module("agent"));
        assert!(is_registered_module("legal"));
        assert!(!is_registered_module("nope"));
    }

    #[test]
    fn registry_ids_match_the_catalogue_json() {
        let value: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../../platform/catalogue/src/module-registry.json"
        ))
        .unwrap();
        let ids: Vec<&str> = value
            .as_array()
            .unwrap()
            .iter()
            .map(|module| module["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids.as_slice(), MODULE_REGISTRY_IDS);
    }

    #[test]
    fn env_wrapper_reads_node_env_at_call_time() {
        // No env mutation (parallel-safe): whatever the runner env
        // holds, the wrapper must agree with the core over that env.
        let production = std::env::var("NODE_ENV").ok().as_deref() == Some("production");
        let rendered = scheduled_feature_predicate("c.id", "legal");
        if !production {
            assert_eq!(rendered, "TRUE");
        } else {
            assert!(
                rendered.starts_with("EXISTS(SELECT 1 FROM company_feature_rollouts")
                    || rendered.starts_with("(SELECT (EXISTS("),
                "{rendered}"
            );
        }
    }
}
