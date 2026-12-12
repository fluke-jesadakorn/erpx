//! Native Assets closed caller-unit statement contract consumed by the
//! synchronous attachment guard/step and Finance physical-lock adapters.
pub use crate::adapters::caller_unit_plans::{
    ASSET_CALLER_UNIT_PLANS_JSON, AssetCallerUnitPlans, PLAN_ATTACHMENT_VERSION_GUARD,
    PLAN_ATTACHMENT_VERSION_STEP, PLAN_FINANCIAL_PHYSICAL_LOCK, asset_caller_unit_plan,
    asset_caller_unit_plans,
};
