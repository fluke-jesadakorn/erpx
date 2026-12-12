//! Native calendar POST ingress (Slice 1: announcements; Slice 2:
//! appointment invitation responses; Slice 3: appointment lifecycle)
//! and the write port. Composition
//! mounts the router beside the calendar GET router and supplies the
//! backend (the same `CalendarBackend` object, additionally bound
//! with the Holding id via `with_purchase_holding`); the gateway
//! templates are the cutover switches (Slice 2 flips none), and
//! every other calendar POST stays with the retained TypeScript
//! handlers until its slice lands.

pub use crate::adapters::calendar_post_http::{
    CalendarPostBackend, CalendarPostFuture, CalendarPostReply, CalendarPostRequest,
    CalendarPostState, CalendarPostTarget, CalendarProduct, calendar_post_router,
    write_announcements, write_appointments, write_unknown,
};
pub use crate::domain::calendar_command::{
    AnnouncementStatus, AppointmentAttendance, AppointmentAttendeeInput, AppointmentGuest,
    AppointmentRecurrence, AppointmentResponse, AppointmentScope, AppointmentStatus,
    CalendarCommandKind, CalendarCommandReceipt, ChangeScope, parse_calendar_command,
};
