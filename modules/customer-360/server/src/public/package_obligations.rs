//! Public surface for the executing portal package-obligations fact read
//! and its HTTP ingress. Composition supplies the backend (connection,
//! authority, transaction) and mounts the router.
pub use crate::adapters::package_obligations::{portal_package_obligations, PortalPackageObligationFact};
pub use crate::adapters::package_obligations_http::{
    router_for_holdings, PortalPackageObligationsBackend, PortalPackageObligationsFuture,
    PortalPackageObligationsTarget,
};
