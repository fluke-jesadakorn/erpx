//! Typed calendar write commands for the native calendar POST
//! migration (`.scratch/dev/rust-migration-baseline-20261212/
//! calendar-post-w24.md` §3.2), Slice 1 announcements
//! (`announcement.save`, `announcement.reschedule`,
//! `announcement.status`) plus Slice 2 invitation responses
//! (`appointment.respond`, `appointment.reminder.set`).
//!
//! Parsing mirrors the retained zod members in
//! `modules/work-projection/ui/src/lib/calendar-domain.ts`
//! (`announcementInput` and the inline `announcement.reschedule` /
//! `announcement.status` members of `calendarCommandSchema`) field by
//! field, in schema order so the first validation failure matches:
//! `id` is 1..=180 chars of `[A-Za-z0-9:_.-]`, titles/contents are
//! trimmed before the 160 / 5000 UTF-16 length bounds, dates are real
//! ISO calendar dates, and `endDate >= startDate` is the member refine.
//! Unknown fields are stripped, exactly like the non-strict zod objects.
//! Every failure is the retained envelope's `VALIDATION_FAILED` (422)
//! with the first issue's message class.
use erpx_platform_shared_server::public::BusinessError;
use serde::{Deserialize, Serialize};
use serde_json::Value;

fn validation(message: &'static str) -> BusinessError {
    BusinessError::invalid("VALIDATION_FAILED", message)
}

fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

fn js_trim(value: &str) -> &str {
    value.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

/// The retained `id` schema: 1..=180 chars from the key charset.
fn is_calendar_id(value: &str) -> bool {
    !value.is_empty()
        && utf16_len(value) <= 180
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'_' | b'.' | b'-'))
}

fn is_iso_date(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    if !bytes
        .iter()
        .enumerate()
        .all(|(index, byte)| index == 4 || index == 7 || byte.is_ascii_digit())
    {
        return false;
    }
    let year: i64 = value[0..4].parse().unwrap_or(-1);
    let month: u32 = value[5..7].parse().unwrap_or(0);
    let day: u32 = value[8..10].parse().unwrap_or(0);
    if year < 0 || !(1..=12).contains(&month) {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=days).contains(&day)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnnouncementStatus {
    Published,
    Withdrawn,
}

impl AnnouncementStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            AnnouncementStatus::Published => "published",
            AnnouncementStatus::Withdrawn => "withdrawn",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppointmentResponse {
    Accepted,
    Tentative,
    Declined,
}

impl AppointmentResponse {
    pub fn as_str(&self) -> &'static str {
        match self {
            AppointmentResponse::Accepted => "accepted",
            AppointmentResponse::Tentative => "tentative",
            AppointmentResponse::Declined => "declined",
        }
    }
}

/// The retained `scope` enum defaulting to `series` (zod
/// `.default("series")` materializes it into the parsed input even
/// when absent, hence into the receipt fingerprint).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum AppointmentScope {
    Single,
    #[default]
    Series,
}

impl AppointmentScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            AppointmentScope::Single => "single",
            AppointmentScope::Series => "series",
        }
    }
}

/// The retained `appointment.status` enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppointmentStatus {
    Cancelled,
    Completed,
    NoShow,
}

impl AppointmentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            AppointmentStatus::Cancelled => "cancelled",
            AppointmentStatus::Completed => "completed",
            AppointmentStatus::NoShow => "no_show",
        }
    }
}

/// The retained reschedule/status `scope` enum. Unlike the respond
/// scope it has no zod default: absent stays absent, including in
/// the receipt fingerprint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChangeScope {
    Single,
    Future,
    Series,
}

impl ChangeScope {
    pub fn as_str(&self) -> &'static str {
        match self {
            ChangeScope::Single => "single",
            ChangeScope::Future => "future",
            ChangeScope::Series => "series",
        }
    }
}

/// The retained save `attendees[].attendance` enum.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppointmentAttendance {
    Required,
    Optional,
}

impl AppointmentAttendance {
    pub fn as_str(&self) -> &'static str {
        match self {
            AppointmentAttendance::Required => "required",
            AppointmentAttendance::Optional => "optional",
        }
    }
}

/// One validated save attendee entry (`attendees[]` member).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentAttendeeInput {
    pub user_id: String,
    pub attendance: AppointmentAttendance,
}

/// One validated save guest entry (`guests[]` member).
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct AppointmentGuest {
    pub name: String,
    pub email: String,
    pub phone: String,
}

/// The retained save `recurrence` object with its zod defaults
/// materialized (`intervalCount`, `weekdays`, `endKind`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AppointmentRecurrence {
    pub frequency: RecurrenceFrequency,
    pub interval_count: i64,
    pub weekdays: Vec<i64>,
    pub end_kind: RecurrenceEndKind,
    pub occurrence_count: Option<i64>,
    pub until_date: Option<String>,
}

/// One validated calendar command (Slice 1 announcements, Slice 2
/// invitation responses, Slice 3 appointment lifecycle). Every other
/// calendar action stays with the retained TypeScript
/// `calendarCommand` until its own slice lands.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CalendarCommandKind {
    AnnouncementSave {
        id: Option<String>,
        expected_version: Option<i64>,
        audience_id: String,
        title: String,
        content: String,
        start_date: String,
        end_date: String,
    },
    AnnouncementReschedule {
        id: String,
        expected_version: i64,
        start_date: String,
        end_date: String,
    },
    AnnouncementStatus {
        id: String,
        expected_version: i64,
        status: AnnouncementStatus,
    },
    AppointmentRespond {
        id: String,
        expected_version: Option<i64>,
        response: AppointmentResponse,
        occurrence_id: Option<String>,
        scope: AppointmentScope,
    },
    /// `minutes: None` is the retained JSON `null` (clear the reminder).
    AppointmentReminderSet {
        id: String,
        expected_version: Option<i64>,
        minutes: Option<i64>,
    },
}

impl CalendarCommandKind {
    pub fn action(&self) -> &'static str {
        match self {
            CalendarCommandKind::AnnouncementSave { .. } => "announcement.save",
            CalendarCommandKind::AnnouncementReschedule { .. } => "announcement.reschedule",
            CalendarCommandKind::AnnouncementStatus { .. } => "announcement.status",
            CalendarCommandKind::AppointmentRespond { .. } => "appointment.respond",
            CalendarCommandKind::AppointmentReminderSet { .. } => "appointment.reminder.set",
        }
    }

    /// The retained dispatch operation name (`calendar.{action}`).
    pub fn operation(&self) -> String {
        format!("calendar.{}", self.action())
    }

    pub fn supplied_id(&self) -> Option<&str> {
        match self {
            CalendarCommandKind::AnnouncementSave { id, .. } => id.as_deref(),
            CalendarCommandKind::AnnouncementReschedule { id, .. }
            | CalendarCommandKind::AnnouncementStatus { id, .. }
            | CalendarCommandKind::AppointmentRespond { id, .. }
            | CalendarCommandKind::AppointmentReminderSet { id, .. } => Some(id.as_str()),
        }
    }

    /// `("id" in input && input.id) || calendar-{key}` from the retained
    /// application dispatch.
    pub fn record_id(&self, key: &str) -> String {
        self.supplied_id()
            .filter(|id| !id.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("calendar-{key}"))
    }

    /// The `write57` history action: the action name, plus `.{status}`
    /// when the retained input carries a `status` member.
    pub fn history_action(&self) -> String {
        match self {
            CalendarCommandKind::AnnouncementStatus { status, .. } => {
                format!("{}.{}", self.action(), status.as_str())
            }
            _ => self.action().to_owned(),
        }
    }

    /// Purchase purpose from the retained `calendarCommandPurpose`
    /// rule: `announcement.save`, a publish transition and a non-null
    /// reminder set are `new-work`; everything else here settles
    /// existing work.
    pub fn is_new_work(&self) -> bool {
        match self {
            CalendarCommandKind::AnnouncementSave { .. } => true,
            CalendarCommandKind::AnnouncementStatus { status, .. } => {
                *status == AnnouncementStatus::Published
            }
            CalendarCommandKind::AppointmentReminderSet { minutes, .. } => minutes.is_some(),
            CalendarCommandKind::AnnouncementReschedule { .. }
            | CalendarCommandKind::AppointmentRespond { .. } => false,
        }
    }

    /// The zod output object in schema key order, serialized exactly as
    /// `JSON.stringify` would for the receipt fingerprint: optional
    /// absent members are omitted, unknown members were stripped at
    /// parse time, and trimmed strings carry their retained values.
    pub fn fingerprint_input_json(&self) -> String {
        let text = |value: &str| serde_json::to_string(value).unwrap_or_default();
        let mut fields = vec![format!("\"action\":{}", text(self.action()))];
        match self {
            CalendarCommandKind::AnnouncementSave {
                id,
                expected_version,
                audience_id,
                title,
                content,
                start_date,
                end_date,
            } => {
                if let Some(id) = id {
                    fields.push(format!("\"id\":{}", text(id)));
                }
                if let Some(version) = expected_version {
                    fields.push(format!("\"expectedVersion\":{version}"));
                }
                fields.push(format!("\"audienceId\":{}", text(audience_id)));
                fields.push(format!("\"title\":{}", text(title)));
                fields.push(format!("\"content\":{}", text(content)));
                fields.push(format!("\"startDate\":{}", text(start_date)));
                fields.push(format!("\"endDate\":{}", text(end_date)));
            }
            CalendarCommandKind::AnnouncementReschedule {
                id,
                expected_version,
                start_date,
                end_date,
            } => {
                fields.push(format!("\"id\":{}", text(id)));
                fields.push(format!("\"expectedVersion\":{expected_version}"));
                fields.push(format!("\"startDate\":{}", text(start_date)));
                fields.push(format!("\"endDate\":{}", text(end_date)));
            }
            CalendarCommandKind::AnnouncementStatus {
                id,
                expected_version,
                status,
            } => {
                fields.push(format!("\"id\":{}", text(id)));
                fields.push(format!("\"expectedVersion\":{expected_version}"));
                fields.push(format!("\"status\":{}", text(status.as_str())));
            }
            CalendarCommandKind::AppointmentRespond {
                id,
                expected_version,
                response,
                occurrence_id,
                scope,
            } => {
                fields.push(format!("\"id\":{}", text(id)));
                if let Some(version) = expected_version {
                    fields.push(format!("\"expectedVersion\":{version}"));
                }
                fields.push(format!("\"response\":{}", text(response.as_str())));
                if let Some(occurrence) = occurrence_id {
                    fields.push(format!("\"occurrenceId\":{}", text(occurrence)));
                }
                // The zod `.default("series")` materializes `scope`
                // into the parsed input, so it is always fingerprinted.
                fields.push(format!("\"scope\":{}", text(scope.as_str())));
            }
            CalendarCommandKind::AppointmentReminderSet {
                id,
                expected_version,
                minutes,
            } => {
                fields.push(format!("\"id\":{}", text(id)));
                if let Some(version) = expected_version {
                    fields.push(format!("\"expectedVersion\":{version}"));
                }
                match minutes {
                    Some(minutes) => fields.push(format!("\"minutes\":{minutes}")),
                    None => fields.push("\"minutes\":null".to_owned()),
                }
            }
        }
        format!("{{{}}}", fields.join(","))
    }
}

/// The retained command receipt (`{id, version, status, warnings}`),
/// browser-validated at every action.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CalendarCommandReceipt {
    pub id: String,
    pub version: i64,
    pub status: String,
    pub warnings: Vec<String>,
}

fn required_id(
    object: &serde_json::Map<String, Value>,
    name: &'static str,
) -> Result<String, BusinessError> {
    object
        .get(name)
        .and_then(Value::as_str)
        .filter(|value| is_calendar_id(value))
        .map(str::to_owned)
        .ok_or_else(|| validation("Required"))
}

fn optional_id(
    object: &serde_json::Map<String, Value>,
    name: &'static str,
) -> Result<Option<String>, BusinessError> {
    match object.get(name) {
        None => Ok(None),
        Some(value) => value
            .as_str()
            .filter(|text| is_calendar_id(text))
            .map(|text| Some(text.to_owned()))
            .ok_or_else(|| validation("Required")),
    }
}

fn positive_version(value: &Value) -> Option<i64> {
    let number = value.as_i64().or_else(|| {
        value
            .as_f64()
            .filter(|float| {
                float.fract() == 0.0 && *float >= 1.0 && *float <= 9_007_199_254_740_991.0
            })
            .map(|float| float as i64)
    })?;
    (number >= 1).then_some(number)
}

fn required_version(object: &serde_json::Map<String, Value>) -> Result<i64, BusinessError> {
    object
        .get("expectedVersion")
        .and_then(positive_version)
        .ok_or_else(|| validation("Required"))
}

fn optional_version(object: &serde_json::Map<String, Value>) -> Result<Option<i64>, BusinessError> {
    match object.get("expectedVersion") {
        None => Ok(None),
        Some(value) => positive_version(value)
            .map(Some)
            .ok_or_else(|| validation("Required")),
    }
}

fn required_trimmed(
    object: &serde_json::Map<String, Value>,
    name: &'static str,
    max_utf16: usize,
    message: &'static str,
) -> Result<String, BusinessError> {
    let text = object
        .get(name)
        .and_then(Value::as_str)
        .ok_or_else(|| validation("Required"))?;
    let trimmed = js_trim(text);
    if trimmed.is_empty() || utf16_len(trimmed) > max_utf16 {
        return Err(validation(message));
    }
    Ok(trimmed.to_owned())
}

fn required_date(
    object: &serde_json::Map<String, Value>,
    name: &'static str,
) -> Result<String, BusinessError> {
    object
        .get(name)
        .and_then(Value::as_str)
        .filter(|text| is_iso_date(text))
        .map(str::to_owned)
        .ok_or_else(|| validation("Required"))
}

/// The retained `localDateTime` schema: the
/// `^\d{4}-\d{2}-\d{2}T([01]\d|2[0-3]):[0-5]\d$` shape plus a real ISO
/// date part. No trimming: zod does not trim this member.
fn is_local_date_time(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.len() != 16
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || !bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 4 | 7 | 10 | 13) || byte.is_ascii_digit())
    {
        return false;
    }
    let hour: u32 = value[11..13].parse().unwrap_or(99);
    let minute: u32 = value[14..16].parse().unwrap_or(99);
    hour <= 23 && minute <= 59 && is_iso_date(&value[0..10])
}

fn optional_local_date_time(
    object: &serde_json::Map<String, Value>,
    name: &'static str,
) -> Result<Option<String>, BusinessError> {
    match object.get(name) {
        None => Ok(None),
        Some(value) => value
            .as_str()
            .filter(|text| is_local_date_time(text))
            .map(|text| Some(text.to_owned()))
            .ok_or_else(|| validation("Required")),
    }
}

/// The retained `minutes` member: required, nullable, integral
/// `0..=10080`. JSON `null` clears the reminder (`None`).
fn required_minutes(
    object: &serde_json::Map<String, Value>,
) -> Result<Option<i64>, BusinessError> {
    match object.get("minutes") {
        Some(Value::Null) => Ok(None),
        Some(value) => {
            let number = value.as_i64().or_else(|| {
                value
                    .as_f64()
                    .filter(|float| float.fract() == 0.0)
                    .map(|float| float as i64)
            });
            match number.filter(|minutes| (0..=10080).contains(minutes)) {
                Some(minutes) => Ok(Some(minutes)),
                None => Err(validation("Required")),
            }
        }
        None => Err(validation("Required")),
    }
}

fn date_range(start: &str, end: &str) -> Result<(), BusinessError> {
    if end < start {
        return Err(validation(
            "The visible end date must follow the start date.",
        ));
    }
    Ok(())
}

/// Parse one calendar command object. The caller has already run
/// the transport guards (product policy, then the per-resource prefix
/// check); an action outside Slices 1–2 fails closed here as
/// `INVALID_CALENDAR_ACTION` rather than dispatching.
pub fn parse_calendar_command(raw: &Value) -> Result<CalendarCommandKind, BusinessError> {
    let object = raw.as_object().ok_or_else(|| {
        BusinessError::invalid(
            "INVALID_CALENDAR_ACTION",
            "Use an action for this calendar resource.",
        )
    })?;
    match object.get("action").and_then(Value::as_str) {
        Some("announcement.save") => {
            let id = optional_id(object, "id")?;
            let expected_version = optional_version(object)?;
            let audience_id = required_id(object, "audienceId")?;
            let title = required_trimmed(object, "title", 160, "Required")?;
            let content = required_trimmed(object, "content", 5000, "Required")?;
            let start_date = required_date(object, "startDate")?;
            let end_date = required_date(object, "endDate")?;
            date_range(&start_date, &end_date)?;
            Ok(CalendarCommandKind::AnnouncementSave {
                id,
                expected_version,
                audience_id,
                title,
                content,
                start_date,
                end_date,
            })
        }
        Some("announcement.reschedule") => {
            let id = required_id(object, "id")?;
            let expected_version = required_version(object)?;
            let start_date = required_date(object, "startDate")?;
            let end_date = required_date(object, "endDate")?;
            date_range(&start_date, &end_date)?;
            Ok(CalendarCommandKind::AnnouncementReschedule {
                id,
                expected_version,
                start_date,
                end_date,
            })
        }
        Some("announcement.status") => {
            let id = required_id(object, "id")?;
            let expected_version = required_version(object)?;
            let status = match object.get("status").and_then(Value::as_str) {
                Some("published") => AnnouncementStatus::Published,
                Some("withdrawn") => AnnouncementStatus::Withdrawn,
                _ => return Err(validation("Required")),
            };
            Ok(CalendarCommandKind::AnnouncementStatus {
                id,
                expected_version,
                status,
            })
        }
        Some("appointment.respond") => {
            let id = required_id(object, "id")?;
            let expected_version = optional_version(object)?;
            let response = match object.get("response").and_then(Value::as_str) {
                Some("accepted") => AppointmentResponse::Accepted,
                Some("tentative") => AppointmentResponse::Tentative,
                Some("declined") => AppointmentResponse::Declined,
                _ => return Err(validation("Required")),
            };
            let occurrence_id = optional_local_date_time(object, "occurrenceId")?;
            let scope = match object.get("scope") {
                None => AppointmentScope::Series,
                Some(value) => match value.as_str() {
                    Some("single") => AppointmentScope::Single,
                    Some("series") => AppointmentScope::Series,
                    _ => return Err(validation("Required")),
                },
            };
            Ok(CalendarCommandKind::AppointmentRespond {
                id,
                expected_version,
                response,
                occurrence_id,
                scope,
            })
        }
        Some("appointment.reminder.set") => {
            let id = required_id(object, "id")?;
            let expected_version = optional_version(object)?;
            let minutes = required_minutes(object)?;
            Ok(CalendarCommandKind::AppointmentReminderSet {
                id,
                expected_version,
                minutes,
            })
        }
        _ => Err(BusinessError::invalid(
            "INVALID_CALENDAR_ACTION",
            "Use an action for this calendar resource.",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn save_parses_trimmed_bounded_fields_and_strips_unknown() {
        let kind = parse_calendar_command(&json!({
            "action": "announcement.save",
            "audienceId": "company-1",
            "title": "  Holiday notice  ",
            "content": "  Closed on Friday. ",
            "startDate": "2026-12-24",
            "endDate": "2026-12-26",
            "surprise": true
        }))
        .unwrap();
        assert_eq!(
            kind,
            CalendarCommandKind::AnnouncementSave {
                id: None,
                expected_version: None,
                audience_id: "company-1".into(),
                title: "Holiday notice".into(),
                content: "Closed on Friday.".into(),
                start_date: "2026-12-24".into(),
                end_date: "2026-12-26".into(),
            }
        );
        assert_eq!(kind.action(), "announcement.save");
        assert_eq!(kind.operation(), "calendar.announcement.save");
        assert_eq!(kind.record_id("key-0001"), "calendar-key-0001");
        assert!(kind.is_new_work());
        assert_eq!(
            kind.fingerprint_input_json(),
            r#"{"action":"announcement.save","audienceId":"company-1","title":"Holiday notice","content":"Closed on Friday.","startDate":"2026-12-24","endDate":"2026-12-26"}"#
        );
    }

    #[test]
    fn save_with_id_and_version_keeps_schema_key_order() {
        let kind = parse_calendar_command(&json!({
            "action": "announcement.save",
            "id": "ann-1",
            "expectedVersion": 2,
            "audienceId": "branch-1",
            "title": "T",
            "content": "C",
            "startDate": "2026-01-01",
            "endDate": "2026-01-01"
        }))
        .unwrap();
        assert_eq!(kind.record_id("key-0001"), "ann-1");
        assert_eq!(
            kind.fingerprint_input_json(),
            r#"{"action":"announcement.save","id":"ann-1","expectedVersion":2,"audienceId":"branch-1","title":"T","content":"C","startDate":"2026-01-01","endDate":"2026-01-01"}"#
        );
    }

    #[test]
    fn reschedule_and_status_parse_with_purposes() {
        let reschedule = parse_calendar_command(&json!({
            "action": "announcement.reschedule", "id": "ann-1", "expectedVersion": 3,
            "startDate": "2026-02-01", "endDate": "2026-02-02"
        }))
        .unwrap();
        assert_eq!(reschedule.action(), "announcement.reschedule");
        assert!(!reschedule.is_new_work());
        assert_eq!(reschedule.history_action(), "announcement.reschedule");

        let publish = parse_calendar_command(&json!({
            "action": "announcement.status", "id": "ann-1", "expectedVersion": 1,
            "status": "published"
        }))
        .unwrap();
        assert!(publish.is_new_work());
        assert_eq!(publish.history_action(), "announcement.status.published");

        let withdraw = parse_calendar_command(&json!({
            "action": "announcement.status", "id": "ann-1", "expectedVersion": 1,
            "status": "withdrawn"
        }))
        .unwrap();
        assert!(!withdraw.is_new_work());
        assert_eq!(withdraw.history_action(), "announcement.status.withdrawn");
        assert_eq!(
            withdraw.fingerprint_input_json(),
            r#"{"action":"announcement.status","id":"ann-1","expectedVersion":1,"status":"withdrawn"}"#
        );
    }

    #[test]
    fn invalid_members_fail_validation_with_date_refine_message() {
        let cases = [
            // end before start hits the retained refine message.
            (
                json!({"action":"announcement.save","audienceId":"c1","title":"T","content":"C","startDate":"2026-12-26","endDate":"2026-12-24"}),
                "The visible end date must follow the start date.",
            ),
            (
                json!({"action":"announcement.reschedule","id":"a1","expectedVersion":1,"startDate":"2026-13-01","endDate":"2026-12-01"}),
                "Required",
            ),
            (
                json!({"action":"announcement.save","audienceId":"bad id","title":"T","content":"C","startDate":"2026-12-01","endDate":"2026-12-02"}),
                "Required",
            ),
            (
                json!({"action":"announcement.save","audienceId":"c1","title":"   ","content":"C","startDate":"2026-12-01","endDate":"2026-12-02"}),
                "Required",
            ),
            (
                json!({"action":"announcement.save","audienceId":"c1","title":"T","content":"C","startDate":"2026-02-30","endDate":"2026-12-02"}),
                "Required",
            ),
            (
                json!({"action":"announcement.status","id":"a1","expectedVersion":0,"status":"published"}),
                "Required",
            ),
            (
                json!({"action":"announcement.status","id":"a1","expectedVersion":1.5,"status":"published"}),
                "Required",
            ),
            (
                json!({"action":"announcement.status","id":"a1","expectedVersion":1,"status":"draft"}),
                "Required",
            ),
            (
                json!({"action":"announcement.save","id":null,"audienceId":"c1","title":"T","content":"C","startDate":"2026-12-01","endDate":"2026-12-02"}),
                "Required",
            ),
        ];
        for (raw, message) in cases {
            let error = parse_calendar_command(&raw).unwrap_err();
            assert_eq!(error.code, "VALIDATION_FAILED", "{raw}");
            assert_eq!(error.message, message, "{raw}");
        }
        let too_long = "x".repeat(161);
        let error = parse_calendar_command(&json!({
            "action":"announcement.save","audienceId":"c1","title":too_long,
            "content":"C","startDate":"2026-12-01","endDate":"2026-12-02"
        }))
        .unwrap_err();
        assert_eq!(error.code, "VALIDATION_FAILED");
        // Non-Slice-1 actions never dispatch from the domain parser.
        for raw in [
            json!({"action":"appointment.save"}),
            json!({"action":"task.plan"}),
            json!({"id":"a1"}),
            json!(["announcement.save"]),
        ] {
            let error = parse_calendar_command(&raw).unwrap_err();
            assert_eq!(error.code, "INVALID_CALENDAR_ACTION", "{raw}");
            assert_eq!(error.message, "Use an action for this calendar resource.");
        }
    }

    #[test]
    fn respond_parses_with_materialized_series_scope_in_fingerprint() {
        let kind = parse_calendar_command(&json!({
            "action": "appointment.respond",
            "id": "appt-1",
            "response": "accepted"
        }))
        .unwrap();
        assert_eq!(
            kind,
            CalendarCommandKind::AppointmentRespond {
                id: "appt-1".into(),
                expected_version: None,
                response: AppointmentResponse::Accepted,
                occurrence_id: None,
                scope: AppointmentScope::Series,
            }
        );
        assert_eq!(kind.action(), "appointment.respond");
        assert_eq!(kind.operation(), "calendar.appointment.respond");
        assert_eq!(kind.supplied_id(), Some("appt-1"));
        assert_eq!(kind.record_id("key-0001"), "appt-1");
        assert!(!kind.is_new_work());
        assert_eq!(kind.history_action(), "appointment.respond");
        // Absent scope still fingerprints as the zod default.
        assert_eq!(
            kind.fingerprint_input_json(),
            r#"{"action":"appointment.respond","id":"appt-1","response":"accepted","scope":"series"}"#
        );

        let single = parse_calendar_command(&json!({
            "action": "appointment.respond",
            "id": "appt-1",
            "expectedVersion": 4,
            "response": "tentative",
            "occurrenceId": "2026-12-01T09:00",
            "scope": "single",
            "surprise": true
        }))
        .unwrap();
        assert_eq!(
            single.fingerprint_input_json(),
            r#"{"action":"appointment.respond","id":"appt-1","expectedVersion":4,"response":"tentative","occurrenceId":"2026-12-01T09:00","scope":"single"}"#
        );
        assert_eq!(
            parse_calendar_command(&json!({
                "action":"appointment.respond","id":"a1","response":"declined","scope":"series"
            }))
            .unwrap()
            .fingerprint_input_json(),
            r#"{"action":"appointment.respond","id":"a1","response":"declined","scope":"series"}"#
        );
    }

    #[test]
    fn reminder_set_parses_nullable_minutes_bounds_and_purpose() {
        for (minutes, new_work) in [(json!(0), true), (json!(10080), true), (json!(null), false)] {
            let kind = parse_calendar_command(&json!({
                "action": "appointment.reminder.set",
                "id": "appt-1",
                "minutes": minutes
            }))
            .unwrap();
            assert_eq!(kind.action(), "appointment.reminder.set");
            assert_eq!(kind.is_new_work(), new_work, "{minutes}");
            assert_eq!(kind.history_action(), "appointment.reminder.set");
            assert_eq!(kind.supplied_id(), Some("appt-1"));
        }
        let null_kind = parse_calendar_command(&json!({
            "action":"appointment.reminder.set","id":"appt-1","minutes":null
        }))
        .unwrap();
        assert_eq!(
            null_kind.fingerprint_input_json(),
            r#"{"action":"appointment.reminder.set","id":"appt-1","minutes":null}"#
        );
        let set_kind = parse_calendar_command(&json!({
            "action":"appointment.reminder.set","id":"appt-1","expectedVersion":2,"minutes":15
        }))
        .unwrap();
        assert_eq!(
            set_kind.fingerprint_input_json(),
            r#"{"action":"appointment.reminder.set","id":"appt-1","expectedVersion":2,"minutes":15}"#
        );
    }

    #[test]
    fn respond_and_reminder_reject_invalid_members() {
        let cases = [
            json!({"action":"appointment.respond","id":"a1","response":"maybe"}),
            json!({"action":"appointment.respond","id":"a1"}),
            json!({"action":"appointment.respond","id":"a1","response":"accepted","scope":"future"}),
            json!({"action":"appointment.respond","id":"a1","response":"accepted","scope":null}),
            json!({"action":"appointment.respond","id":"a1","response":"accepted","occurrenceId":"2026-02-30T09:00"}),
            json!({"action":"appointment.respond","id":"a1","response":"accepted","occurrenceId":"2026-01-01T24:00"}),
            json!({"action":"appointment.respond","id":"a1","response":"accepted","occurrenceId":"2026-01-01 09:00"}),
            json!({"action":"appointment.respond","id":"a1","response":"accepted","occurrenceId":null}),
            json!({"action":"appointment.respond","id":"a1","expectedVersion":0,"response":"accepted"}),
            json!({"action":"appointment.reminder.set","id":"a1"}),
            json!({"action":"appointment.reminder.set","id":"a1","minutes":-1}),
            json!({"action":"appointment.reminder.set","id":"a1","minutes":10081}),
            json!({"action":"appointment.reminder.set","id":"a1","minutes":1.5}),
            json!({"action":"appointment.reminder.set","id":"a1","minutes":"15"}),
            json!({"action":"appointment.reminder.set","id":"a1","minutes":true}),
        ];
        for raw in cases {
            let error = parse_calendar_command(&raw).unwrap_err();
            assert_eq!(error.code, "VALIDATION_FAILED", "{raw}");
            assert_eq!(error.message, "Required", "{raw}");
        }
        // A DST-gap-shaped string is valid at parse time; its validity
        // is a dispatch-side (timezone) question.
        assert!(parse_calendar_command(&json!({
            "action":"appointment.respond","id":"a1","response":"accepted",
            "occurrenceId":"2026-03-08T02:30","scope":"single"
        }))
        .is_ok());
        // Non-Slice-2 appointment actions still fail closed at parse.
        for action in ["appointment.save", "appointment.reschedule", "appointment.status"] {
            let error = parse_calendar_command(&json!({"action": action})).unwrap_err();
            assert_eq!(error.code, "INVALID_CALENDAR_ACTION", "{action}");
        }
    }

    #[test]
    fn receipt_serializes_the_retained_shape() {
        let receipt = CalendarCommandReceipt {
            id: "ann-1".into(),
            version: 2,
            status: "published".into(),
            warnings: Vec::new(),
        };
        assert_eq!(
            serde_json::to_value(&receipt).unwrap(),
            json!({"id":"ann-1","version":2,"status":"published","warnings":[]})
        );
    }
}
