//! Native Platform Administration release-predicate string generators.
//! Pure SQL-string rendering for scheduled-feature dispatch; executes
//! nothing and grants nothing.
pub use crate::adapters::release_predicate::{
    ReleaseScopeVersion, accepted_release_predicate, accepted_release_predicate_for_scope,
    accepted_release_predicate_with_artifact, release_revision_table,
};
