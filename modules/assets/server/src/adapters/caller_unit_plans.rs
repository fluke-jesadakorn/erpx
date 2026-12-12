//! Native-owned closed caller-unit plans for the Assets TypeScript tail.
//!
//! Three fixed statements remain outside the read-plan registry because their
//! callers must return a `SqlStatement` synchronously: the attachment owner
//! version guard, its CAS version step, and the Finance physical source lock.
//! Their exact text lives in this owner's JSON contract, bound into Rust with
//! `include_str!` and imported by the TypeScript adapter. Kinds are closed
//! owner discriminators; no caller supplies SQL or a relation name.
use serde::Deserialize;
use std::sync::OnceLock;

/// Native-owned Assets caller-unit statement contract.
pub const ASSET_CALLER_UNIT_PLANS_JSON: &str = include_str!("asset-caller-unit-plans.json");

#[derive(Clone, Debug, Deserialize)]
pub struct AssetCallerUnitPlans {
    #[serde(rename = "attachmentVersionGuard")]
    pub attachment_version_guard: String,
    #[serde(rename = "attachmentVersionStep")]
    pub attachment_version_step: String,
    #[serde(rename = "financialPhysicalLock")]
    pub financial_physical_lock: String,
}

static PLANS: OnceLock<AssetCallerUnitPlans> = OnceLock::new();

pub fn asset_caller_unit_plans() -> &'static AssetCallerUnitPlans {
    PLANS.get_or_init(|| {
        serde_json::from_str(ASSET_CALLER_UNIT_PLANS_JSON)
            .expect("assets caller-unit SQL contract must be valid JSON")
    })
}

/// Closed statement kinds shared with the TypeScript `native-caller-unit` port.
pub const PLAN_ATTACHMENT_VERSION_GUARD: &str = "attachmentVersionGuard";
pub const PLAN_ATTACHMENT_VERSION_STEP: &str = "attachmentVersionStep";
pub const PLAN_FINANCIAL_PHYSICAL_LOCK: &str = "financialPhysicalLock";

/// Exact fixed statement of one closed caller-unit kind.
pub fn asset_caller_unit_plan(kind: &str) -> Option<&'static str> {
    let plans = asset_caller_unit_plans();
    match kind {
        PLAN_ATTACHMENT_VERSION_GUARD => Some(&plans.attachment_version_guard),
        PLAN_ATTACHMENT_VERSION_STEP => Some(&plans.attachment_version_step),
        PLAN_FINANCIAL_PHYSICAL_LOCK => Some(&plans.financial_physical_lock),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUARD: &str =
        "EXISTS(SELECT 1 FROM operational_assets WHERE id=? AND company_id=? AND version=?)";
    const STEP: &str =
        "UPDATE operational_assets SET version=version+1,updated_at=? WHERE id=? AND version=?";
    const LOCK: &str = "LOCK TABLE operational_assets,operational_asset_events,operational_asset_finance_links,maintenance_work_orders IN SHARE MODE";

    #[test]
    fn retired_caller_unit_plans_are_byte_identical_and_bound_in_order() {
        assert_eq!(
            asset_caller_unit_plan(PLAN_ATTACHMENT_VERSION_GUARD),
            Some(GUARD)
        );
        assert_eq!(
            asset_caller_unit_plan(PLAN_ATTACHMENT_VERSION_STEP),
            Some(STEP)
        );
        assert_eq!(
            asset_caller_unit_plan(PLAN_FINANCIAL_PHYSICAL_LOCK),
            Some(LOCK)
        );
        assert_eq!(GUARD.matches('?').count(), 3);
        assert_eq!(STEP.matches('?').count(), 3);
        assert_eq!(LOCK.matches('?').count(), 0);
        assert!(GUARD.starts_with("EXISTS("));
        assert!(STEP.starts_with("UPDATE operational_assets SET version=version+1,updated_at=?"));
        assert!(STEP.ends_with(" WHERE id=? AND version=?"));
        assert!(LOCK.starts_with("LOCK TABLE ") && LOCK.ends_with(" IN SHARE MODE"));
    }

    #[test]
    fn contract_is_one_cas_update_one_guard_and_one_lock_without_other_tokens() {
        let plans = asset_caller_unit_plans();
        assert_eq!(plans.attachment_version_guard, GUARD);
        assert_eq!(plans.attachment_version_step, STEP);
        assert_eq!(plans.financial_physical_lock, LOCK);
        assert_eq!(
            ASSET_CALLER_UNIT_PLANS_JSON
                .matches("\"attachmentVersionGuard\"")
                .count(),
            1
        );
        assert_eq!(
            ASSET_CALLER_UNIT_PLANS_JSON
                .matches("\"attachmentVersionStep\"")
                .count(),
            1
        );
        assert_eq!(
            ASSET_CALLER_UNIT_PLANS_JSON
                .matches("\"financialPhysicalLock\"")
                .count(),
            1
        );
        assert!(!ASSET_CALLER_UNIT_PLANS_JSON.contains(';'));
        assert!(!ASSET_CALLER_UNIT_PLANS_JSON.contains("DELETE"));
        assert!(!ASSET_CALLER_UNIT_PLANS_JSON.contains("INSERT"));
        assert!(!ASSET_CALLER_UNIT_PLANS_JSON.contains("FOR UPDATE"));
        assert!(!ASSET_CALLER_UNIT_PLANS_JSON.contains("FOR SHARE"));
        assert!(!ASSET_CALLER_UNIT_PLANS_JSON.contains("PG_ADVISORY"));
    }

    #[test]
    fn kind_discriminator_is_closed_and_never_accepts_caller_sql() {
        assert_eq!(asset_caller_unit_plan("operational_assets"), None);
        assert_eq!(
            asset_caller_unit_plan("attachmentVersionStep SET status='x'"),
            None
        );
        assert_eq!(asset_caller_unit_plan(""), None);
    }
}
