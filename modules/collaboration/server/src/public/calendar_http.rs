//! Native calendar HTTP read ingress. Slice 1 announcement write
//! commands live in the sibling `calendar_post_http` module; every
//! other write remains with the retained TypeScript `calendarCommand`
//! handler (see the census in `adapters/calendar_http.rs`).
pub const CONTRACT_VERSION: &str = "collaboration.calendar.http.v1";

pub use crate::adapters::calendar_http::{
    CALENDAR_LAYERS, CalendarHttpBackend, CalendarHttpFuture, CalendarHttpReadReply,
    CalendarHttpReadRequest, CalendarHttpState, CalendarHttpTarget, CalendarQueryInput,
    CalendarReadKind, calendar_router, read_announcements, read_appointments, read_availability,
    read_data, read_hierarchy, read_unknown,
};

/// Owner-local service + backend prerequisite. Composition supplies the
/// actor port and the Holding pool (`CalendarBackend::new`); the service
/// dispatch still fails closed per read kind until the layer list facts
/// are ported as `wp_cal_read_*` kinds (see `adapters/calendar_backend.rs`).
pub use crate::adapters::calendar_actor::{
    CalendarIdentityFacts, CalendarIdentityPort, CalendarIdentityRequest, HeaderCalendarActorPort,
    HoldingCalendarIdentityPort, SessionCalendarActorPort, calendar_actor_from_facts,
};
pub use crate::adapters::calendar_backend::{
    CalendarActorPort, CalendarBackend, UnavailableCalendarActorPort,
};
pub use crate::adapters::calendar_read_pg::{
    CALENDAR_HISTORY_SQL, CalendarReadCommand, INTERVAL_BOUNDS_SQL, arity, execute_calendar_read,
    supported, validate,
};
pub use crate::application::calendar::{CalendarActor, CalendarService, bangkok_today};
