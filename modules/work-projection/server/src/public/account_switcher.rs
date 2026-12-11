//! Native Work Projection Account switcher HTTP contract for composition.
//!
//! The lead mounts [`account_switcher_router`] with one exact
//! `(Host, audience, origin)` target per registered product Host plus an
//! [`AccountSwitcherBackend`] that resolves the current Account session,
//! launcher choices, role choices/selections and product handoffs. Only
//! `GET /api/v1/account/switcher-context` and
//! `POST /api/v1/account/role-selection` are shipped; the TS
//! `accountContinueRequest` redirect layer stays blocked (see the adapter
//! module docs) and its entry files remain until a successor slice lands.
pub const CONTRACT_VERSION: &str = "work-projection.account-switcher.v1";

pub use crate::adapters::account_switcher_http::{
    AccountSwitcherBackend, AccountSwitcherFuture, AccountSwitcherHttpState, AccountSwitcherTarget,
    FrontRoleScope, MAX_ROLE_SELECTION_BYTES, ProviderChoice, ProviderContext, RoleSelectionInput,
    SwitcherRole, SwitcherRoleVersion, SwitcherRoles, SwitcherUser, SwitcherWorkspace,
    SwitcherWorkspaceKind, account_switcher_router, front_parts, parse_role_selection, query_param,
};
