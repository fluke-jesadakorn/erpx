//! Native calendar HTTP read ingress. Calendar write commands remain with
//! the retained TypeScript `calendarCommand` handler (see the census in
//! `adapters/calendar_http.rs`); no POST route is registered natively.
pub const CONTRACT_VERSION: &str = "collaboration.calendar.http.v1";

pub use crate::adapters::calendar_http::{
    CALENDAR_LAYERS, CalendarHttpBackend, CalendarHttpFuture, CalendarHttpReadReply,
    CalendarHttpReadRequest, CalendarHttpState, CalendarHttpTarget, CalendarQueryInput,
    CalendarReadKind, calendar_router, read_announcements, read_appointments, read_availability,
    read_data, read_hierarchy, read_unknown,
};
