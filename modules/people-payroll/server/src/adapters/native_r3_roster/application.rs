//! Ports for the native R3 roster reads and commands. No SQL and no HTTP
//! here: the People-owned roster tables are read in `postgres`; the roster
//! command engine (capacity/overlap checks, notifications, purchase-cast
//! transaction and command replay) stays a composition port.

use super::domain::RosterActor;
use erpx_platform_shared_server::public::BusinessError;
use serde_json::Value;
use std::{future::Future, pin::Pin};

pub type RosterFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, BusinessError>> + Send + 'a>>;

/// People-owned roster data read (`people_payroll_rd_roster_data_*` plans):
/// weeks in the ±35-day window, their shifts/assignments, templates,
/// requests and history for one department. A missing `week_start` defaults
/// to the current Bangkok Monday, as the retained route did.
pub trait RosterRead: Send + Sync {
    fn data<'a>(
        &'a self,
        actor: &'a RosterActor,
        department_id: Option<&'a str>,
        week_start: Option<&'a str>,
        self_person_id: Option<&'a str>,
    ) -> RosterFuture<'a, Value>;
}

/// The retained `rosterCommand` engine (serializable re-checks, staffing
/// facts, notifications and purchase-cast replay/commit) is cross-owner
/// orchestration; composition supplies it through this port.
pub trait RosterCommandPort: Send + Sync {
    fn command<'a>(
        &'a self,
        actor: &'a RosterActor,
        body: &'a Value,
        key: &'a str,
    ) -> RosterFuture<'a, Value>;
}
