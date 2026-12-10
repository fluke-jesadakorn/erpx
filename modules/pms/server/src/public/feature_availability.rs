//! Native PMS scheduled-feature predicate string generators. Pure
//! SQL-string rendering for scheduled availability dispatch; executes
//! nothing and grants nothing. Environment (NODE_ENV and the sealed
//! engineering context) is read inside the generators at call time.
pub use crate::adapters::feature_availability::{
    active_rollout_predicate, active_rollout_predicate_with_artifact, is_pilot_module,
    is_release_module, scheduled_feature_predicate,
};
