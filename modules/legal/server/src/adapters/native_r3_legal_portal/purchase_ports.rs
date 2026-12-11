//! Real `PortalPurchasePorts` adapter over legal-owned rendering.
//!
//! Legal-owned here: the `legalPackageEnforcementMode` resolution mirror
//! (invalid or non-local shadow/enforced stays unresolved), the history
//! fragment rendering byte-identical to the retired commercial builder
//! (`purchasedCapabilityPredicate` history branch over the grants/history
//! union), and the unbuilt production scheduled shape censused in the
//! native read plan. Cross-owner facts stay behind nested ports with
//! fail-closed defaults: the commercial capability catalog, and the PMS
//! built-artifact and engineering scheduled shapes. Every fragment this
//! adapter returns passes [`valid_purchase_fragment`]; an unresolved mode
//! or a missing/hostile nested fact fails closed (`None`), never open.

use std::sync::Arc;

use super::application::PortalPurchasePorts;
use super::domain::{PortalEnforcementMode, valid_purchase_fragment};

/// Exact facts composition still owes before every branch is live.
pub const PURCHASE_PORT_BLOCKERS: &[&str] = &[
    "commercial capability catalog mount: history candidates for legal.contracts, legal.matters, legal.obligations, legal.documents and legal.access (default UnavailablePortalCapabilityCatalog fails closed)",
    "pms built-artifact scheduled shape mount: acceptedReleasePredicate legal and prod scopes with the release artifact stamp (default UnavailablePortalScheduledShapes fails closed; the unbuilt prod shape is legal-owned)",
    "pms engineering scheduled shape mount: engineeringVerificationPredicate with roster identity (default UnavailablePortalScheduledShapes fails closed)",
    "portal-original-read finance deferred-effect flush and snapshot/purchase locks (composition transaction ports; see ENFORCED_PREDICATE_BLOCKERS)",
];

const HISTORY_CAPABILITIES: &[&str] = &[
    "legal.contracts",
    "legal.matters",
    "legal.obligations",
    "legal.documents",
    "legal.access",
];

/// One commercial package candidate for a capability with its dependency
/// parent packages (commercial catalog fact; rendered legal-locally).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalCapabilityCandidate {
    pub package_id: String,
    pub package_version: u32,
    pub dependencies: Vec<PortalPackageDependency>,
}

/// One dependency parent package and its admitted versions.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PortalPackageDependency {
    pub package_id: String,
    pub versions: Vec<u32>,
}

/// Commercial-owned capability catalog. The default fails closed: no
/// catalog mount means no history fragment, never an open predicate.
pub trait PortalCapabilityCatalogPort: Send + Sync {
    fn history_candidates(&self, capability: &str) -> Option<Vec<PortalCapabilityCandidate>> {
        let _ = capability;
        None
    }
}

pub struct UnavailablePortalCapabilityCatalog;

impl PortalCapabilityCatalogPort for UnavailablePortalCapabilityCatalog {}

/// PMS/platform-administration scheduled shapes that legal cannot own:
/// the built-artifact form (release scopes plus artifact stamp) and the
/// engineering form (attestation predicate plus roster identity). The
/// default fails closed to the legal-owned unbuilt prod shape.
pub trait PortalScheduledShapePort: Send + Sync {
    fn built_scheduled_fragment(&self, company_expr: &str) -> Option<String> {
        let _ = company_expr;
        None
    }
    fn engineering_scheduled_fragment(&self, company_expr: &str) -> Option<String> {
        let _ = company_expr;
        None
    }
}

pub struct UnavailablePortalScheduledShapes;

impl PortalScheduledShapePort for UnavailablePortalScheduledShapes {}

/// The commercial identifier rule: a bare or once-qualified identifier,
/// never request SQL.
fn valid_identifier(value: &str) -> bool {
    fn part(value: &str) -> bool {
        let mut chars = value.chars();
        matches!(chars.next(), Some(c) if c.is_ascii_lowercase() || c == '_')
            && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    }
    let mut split = value.splitn(2, '.');
    let head = split.next().unwrap_or("");
    part(head) && split.next().is_none_or(part)
}

fn valid_package_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && value
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_candidate(candidate: &PortalCapabilityCandidate) -> bool {
    valid_package_id(&candidate.package_id)
        && (1..=9999).contains(&candidate.package_version)
        && candidate.dependencies.iter().all(|dependency| {
            valid_package_id(&dependency.package_id)
                && !dependency.versions.is_empty()
                && dependency
                    .versions
                    .iter()
                    .all(|version| (1..=9999).contains(version))
        })
}

fn package_probe(source: &str, alias: &str, where_: &str, tail: &str) -> String {
    format!("EXISTS(SELECT 1 FROM {source} {alias} WHERE {where_}{tail})")
}

/// The history sources union, byte-identical to the retired commercial
/// projection pair for one company expression and sampled clock.
fn history_sources(company_expr: &str, clock_expr: &str) -> String {
    format!(
        "SELECT package_id,package_version FROM company_package_grants WHERE company_id={company_expr} AND starts_at<={clock_expr} AND state<>'inactive'\n      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id={company_expr} AND retained_at<={clock_expr}\n        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>''"
    )
}

/// Render the `history` fragment for validated candidates exactly like
/// the retired commercial builder: one parenthesised probe per candidate
/// package, dependency probes ANDed, candidates ORed.
fn render_history_fragment(
    company_expr: &str,
    clock_expr: &str,
    candidates: &[PortalCapabilityCandidate],
) -> Option<String> {
    if candidates
        .iter()
        .any(|candidate| !valid_candidate(candidate))
    {
        return None;
    }
    if candidates.is_empty() {
        return Some("FALSE".to_owned());
    }
    let sources = format!("({})", history_sources(company_expr, clock_expr));
    let rendered: Vec<String> = candidates
        .iter()
        .map(|candidate| {
            let mut fragment = package_probe(
                &sources,
                "purchase",
                &format!(
                    "purchase.package_id='{}' AND purchase.package_version",
                    candidate.package_id
                ),
                &format!("={}", candidate.package_version),
            );
            for dependency in &candidate.dependencies {
                let versions: Vec<String> =
                    dependency.versions.iter().map(u32::to_string).collect();
                fragment.push_str(&format!(
                    " AND {}",
                    package_probe(
                        &sources,
                        "parent",
                        &format!(
                            "parent.package_id='{}' AND parent.package_version",
                            dependency.package_id
                        ),
                        &format!(" IN ({})", versions.join(",")),
                    )
                ));
            }
            format!("({fragment})")
        })
        .collect();
    let fragment = format!("({})", rendered.join(" OR "));
    valid_purchase_fragment(&fragment).then_some(fragment)
}

/// The unbuilt production scheduled shape for module `legal`, byte-equal
/// to the segment censused by the native read plan for `i.company_id`.
fn prod_scheduled_fragment(company_expr: &str) -> String {
    format!(
        "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id={company_expr} AND f.module_id='legal' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))"
    )
}

/// Resolve the enforcement mode exactly like the retired
/// `legalPackageEnforcementMode` mirror in `domain::auxiliary`: disabled
/// unless configured, shadow/enforced only in `local`. Anything else is
/// unresolved (`None`) and fails closed at the port boundary.
fn resolve_enforcement_mode(
    raw: Option<&str>,
    environment: Option<&str>,
) -> Option<PortalEnforcementMode> {
    match raw.unwrap_or("disabled") {
        "disabled" => Some(PortalEnforcementMode::Disabled),
        "shadow" if environment == Some("local") => Some(PortalEnforcementMode::Shadow),
        "enforced" if environment == Some("local") => Some(PortalEnforcementMode::Enforced),
        _ => None,
    }
}

/// Legal-owned `PortalPurchasePorts` adapter for composition mount.
///
/// Construction resolves the enforcement mode once from the trusted
/// runtime values; the capability and scheduled fragments render
/// legal-owned SQL over nested port facts. The `new` constructor mounts
/// no nested ports, so enforced and strict-history resolution still
/// fail closed until composition supplies them via `with_ports`.
pub struct PgPortalPurchasePorts {
    mode: Option<PortalEnforcementMode>,
    catalog: Arc<dyn PortalCapabilityCatalogPort>,
    scheduled_shapes: Arc<dyn PortalScheduledShapePort>,
    production: bool,
}

impl PgPortalPurchasePorts {
    pub fn new(
        enforcement_raw: Option<String>,
        environment: Option<String>,
        production: bool,
    ) -> Self {
        Self::with_ports(
            enforcement_raw,
            environment,
            production,
            Arc::new(UnavailablePortalCapabilityCatalog),
            Arc::new(UnavailablePortalScheduledShapes),
        )
    }

    pub fn with_ports(
        enforcement_raw: Option<String>,
        environment: Option<String>,
        production: bool,
        catalog: Arc<dyn PortalCapabilityCatalogPort>,
        scheduled_shapes: Arc<dyn PortalScheduledShapePort>,
    ) -> Self {
        Self {
            mode: resolve_enforcement_mode(enforcement_raw.as_deref(), environment.as_deref()),
            catalog,
            scheduled_shapes,
            production,
        }
    }
}

impl PortalPurchasePorts for PgPortalPurchasePorts {
    fn enforcement_mode(&self) -> Option<PortalEnforcementMode> {
        self.mode
    }

    fn capability_fragment(
        &self,
        company_expr: &str,
        capability: &str,
        purpose: &str,
        clock_expr: &str,
    ) -> Option<String> {
        if purpose != "history"
            || !HISTORY_CAPABILITIES.contains(&capability)
            || !valid_identifier(company_expr)
            || !valid_identifier(clock_expr)
        {
            return None;
        }
        let candidates = self.catalog.history_candidates(capability)?;
        render_history_fragment(company_expr, clock_expr, &candidates)
    }

    fn scheduled_fragment(&self, company_expr: &str) -> Option<String> {
        if !valid_identifier(company_expr) {
            return None;
        }
        if !self.production {
            return Some("TRUE".to_owned());
        }
        for nested in [
            self.scheduled_shapes.built_scheduled_fragment(company_expr),
            self.scheduled_shapes
                .engineering_scheduled_fragment(company_expr),
        ]
        .into_iter()
        .flatten()
        {
            if valid_purchase_fragment(&nested) {
                return Some(nested);
            }
        }
        let fragment = prod_scheduled_fragment(company_expr);
        valid_purchase_fragment(&fragment).then_some(fragment)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adapters::native_r3_legal_portal::application::{
        resolve_portal_purchase_predicate, resolve_strict_history_predicate,
    };
    use crate::adapters::native_r3_legal_portal::domain::{
        PORTAL_COMPANY_EXPR, PORTAL_PURCHASE_CLOCK_EXPR, PortalPurchaseFragments,
        portal_purchase_predicate,
    };

    const HISTORY_FRAGMENT: &str = "((EXISTS(SELECT 1 FROM (SELECT package_id,package_version FROM company_package_grants WHERE company_id=i.company_id AND starts_at<=legal_portal_purchase_clock.now_ms AND state<>'inactive'\n      UNION SELECT package_id,package_version FROM company_package_history_rights WHERE company_id=i.company_id AND retained_at<=legal_portal_purchase_clock.now_ms\n        AND retained_at>=0 AND retained_at<=9007199254740991 AND source_grant_version>0 AND source_event_id<>'') purchase WHERE purchase.package_id='legal' AND purchase.package_version=1)))";
    const PROD_SCHEDULED: &str = "EXISTS(SELECT 1 FROM company_feature_rollouts f WHERE f.company_id=i.company_id AND f.module_id='legal' AND (CASE WHEN f.module_id='legal' THEN f.rollout_state IN ('pilot','available') AND FALSE ELSE (f.rollout_state='pilot' OR (f.rollout_state='available' AND FALSE)) END))";

    struct LegalCatalog;
    impl PortalCapabilityCatalogPort for LegalCatalog {
        fn history_candidates(&self, capability: &str) -> Option<Vec<PortalCapabilityCandidate>> {
            HISTORY_CAPABILITIES.contains(&capability).then(|| {
                vec![PortalCapabilityCandidate {
                    package_id: "legal".to_owned(),
                    package_version: 1,
                    dependencies: Vec::new(),
                }]
            })
        }
    }

    struct HostileCatalog;
    impl PortalCapabilityCatalogPort for HostileCatalog {
        fn history_candidates(&self, _: &str) -> Option<Vec<PortalCapabilityCandidate>> {
            Some(vec![PortalCapabilityCandidate {
                package_id: "legal' OR '1'='1".to_owned(),
                package_version: 1,
                dependencies: Vec::new(),
            }])
        }
    }

    struct HostileShapes;
    impl PortalScheduledShapePort for HostileShapes {
        fn built_scheduled_fragment(&self, _: &str) -> Option<String> {
            Some("TRUE; DROP TABLE legal_shares".to_owned())
        }
    }

    fn mounted(production: bool) -> PgPortalPurchasePorts {
        PgPortalPurchasePorts::with_ports(
            Some("enforced".to_owned()),
            Some("local".to_owned()),
            production,
            Arc::new(LegalCatalog),
            Arc::new(UnavailablePortalScheduledShapes),
        )
    }

    #[test]
    fn renders_history_and_prod_scheduled_byte_exact() {
        let ports = mounted(true);
        for capability in HISTORY_CAPABILITIES {
            assert_eq!(
                ports.capability_fragment(
                    PORTAL_COMPANY_EXPR,
                    capability,
                    "history",
                    PORTAL_PURCHASE_CLOCK_EXPR,
                ),
                Some(HISTORY_FRAGMENT.to_owned()),
                "{capability}"
            );
        }
        assert_eq!(
            ports.scheduled_fragment(PORTAL_COMPANY_EXPR),
            Some(PROD_SCHEDULED.to_owned())
        );
        let fragments = PortalPurchaseFragments {
            contracts: HISTORY_FRAGMENT.to_owned(),
            matters: HISTORY_FRAGMENT.to_owned(),
            obligations: HISTORY_FRAGMENT.to_owned(),
            documents: HISTORY_FRAGMENT.to_owned(),
            access: HISTORY_FRAGMENT.to_owned(),
            scheduled: PROD_SCHEDULED.to_owned(),
        };
        assert_eq!(
            resolve_portal_purchase_predicate(&ports, false).unwrap(),
            portal_purchase_predicate("i", &fragments).unwrap()
        );
    }

    #[test]
    fn non_production_scheduled_is_true() {
        let ports = mounted(false);
        assert_eq!(
            ports.scheduled_fragment(PORTAL_COMPANY_EXPR),
            Some("TRUE".to_owned())
        );
    }

    #[test]
    fn unresolved_or_nonlocal_mode_fails_closed() {
        for (raw, environment) in [
            (Some("bogus"), Some("local")),
            (Some("enforced"), Some("production")),
            (Some("shadow"), None),
            (Some(""), Some("local")),
        ] {
            let ports = PgPortalPurchasePorts::new(
                raw.map(str::to_owned),
                environment.map(str::to_owned),
                false,
            );
            assert_eq!(ports.enforcement_mode(), None, "{raw:?}/{environment:?}");
            assert_eq!(
                resolve_portal_purchase_predicate(&ports, false)
                    .unwrap_err()
                    .code,
                "LEGAL_PORTAL_UNAVAILABLE"
            );
            assert_eq!(
                resolve_strict_history_predicate(&ports).unwrap_err().code,
                "LEGAL_PORTAL_UNAVAILABLE"
            );
        }
    }

    #[test]
    fn unmounted_nested_ports_fail_closed() {
        let ports = PgPortalPurchasePorts::new(
            Some("enforced".to_owned()),
            Some("local".to_owned()),
            false,
        );
        assert_eq!(
            ports.enforcement_mode(),
            Some(PortalEnforcementMode::Enforced)
        );
        assert_eq!(
            resolve_strict_history_predicate(&ports).unwrap_err().code,
            "LEGAL_PORTAL_UNAVAILABLE"
        );
    }

    #[test]
    fn hostile_facts_never_reach_a_fragment() {
        let ports = PgPortalPurchasePorts::with_ports(
            Some("enforced".to_owned()),
            Some("local".to_owned()),
            true,
            Arc::new(HostileCatalog),
            Arc::new(HostileShapes),
        );
        assert_eq!(
            ports.capability_fragment(
                PORTAL_COMPANY_EXPR,
                "legal.contracts",
                "history",
                PORTAL_PURCHASE_CLOCK_EXPR,
            ),
            None
        );
        // The hostile built shape is dropped; the legal prod shape serves.
        assert_eq!(
            ports.scheduled_fragment(PORTAL_COMPANY_EXPR),
            Some(PROD_SCHEDULED.to_owned())
        );
        // Hostile caller expressions and non-history purposes fail closed.
        let ports = mounted(true);
        assert_eq!(
            ports.capability_fragment(
                "i.company_id; DROP TABLE legal_shares",
                "legal.contracts",
                "history",
                PORTAL_PURCHASE_CLOCK_EXPR,
            ),
            None
        );
        assert_eq!(
            ports.capability_fragment(
                PORTAL_COMPANY_EXPR,
                "legal.contracts",
                "new-work",
                PORTAL_PURCHASE_CLOCK_EXPR,
            ),
            None
        );
        assert_eq!(ports.scheduled_fragment("i.company_id OR TRUE"), None);
        assert_eq!(
            resolve_strict_history_predicate(&PgPortalPurchasePorts::with_ports(
                Some("enforced".to_owned()),
                Some("local".to_owned()),
                true,
                Arc::new(HostileCatalog),
                Arc::new(UnavailablePortalScheduledShapes),
            ))
            .unwrap_err()
            .code,
            "LEGAL_PORTAL_UNAVAILABLE"
        );
    }
}
