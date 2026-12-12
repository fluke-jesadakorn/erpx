//! Native R3 owner slice for `GET|POST .../leave/admin`.
//!
//! The six administration collections (types, policies, calendars,
//! engagements, assignments, eligibilities) are People-owned SQL executed
//! with sqlx in `postgres`, in the retained assembly order. The retained
//! `administerLeave` engine (company authority, purchase-cast
//! replay/commit, per-resource staged statements for type/calendar/
//! policy/holiday/assignment/adjustment) stays behind
//! `LeaveAdminCommandPort`; the HTTP layer owns only Origin,
//! Idempotency-Key, the `leave.policy.manage` header gate and the resource
//! discriminant. No TypeScript SQL or fallback is added, and the retained
//! Next route is left in place for the lead.

mod application;
mod domain;
mod http;
mod postgres;

pub use application::{LeaveAdminCommandPort, LeaveAdminFuture, LeaveAdminRead};
pub use domain::{
    ADMIN_RESOURCES, LeaveAdminActor, LeaveAdminTarget, MAX_BODY, MAX_KEY, admin_resource,
    company_authority_required, configuration_invalid, forbidden, invalid, not_found,
    origin_forbidden, unavailable, valid_id, valid_origin, valid_slug,
};
pub use http::{LeaveAdminPorts, router, router_with_ports};
pub use postgres::{
    PgLeaveAdminRead, SQL_LEAVE_ADMIN_ASSIGNMENTS, SQL_LEAVE_ADMIN_CALENDARS,
    SQL_LEAVE_ADMIN_ELIGIBILITIES, SQL_LEAVE_ADMIN_ENGAGEMENTS, SQL_LEAVE_ADMIN_POLICIES,
    SQL_LEAVE_ADMIN_TYPES,
};

#[cfg(test)]
mod tests {
    use super::domain::valid_id;

    #[test]
    fn owner_slice_exports_pure_contracts() {
        assert!(valid_id("acme-co"));
        assert!(!valid_id("bad id"));
    }
}
