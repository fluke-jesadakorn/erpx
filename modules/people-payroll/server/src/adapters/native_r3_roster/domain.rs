//! Pure types and invariants for the native R3 roster family
//! (`GET|POST .../people/roster`). Monday/week arithmetic and the bounded
//! identity rules mirror the retained `rosterData` preconditions
//! (`application/people-roster.ts`); SQL lives in `postgres`.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};

pub const MAX_BODY: usize = 64 * 1024;
pub const MAX_KEY: usize = 180;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RosterTarget {
    pub host: String,
    pub holding_slug: String,
    pub origin: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RosterActor {
    pub company_id: String,
    pub user_id: String,
    pub assignment_id: String,
    pub permissions: Vec<String>,
}

impl RosterActor {
    pub fn manager(&self) -> bool {
        self.permissions.iter().any(|p| {
            matches!(
                p.as_str(),
                "roster.manage" | "roster.approve" | "roster.read"
            )
        })
    }
    pub fn can_manage(&self) -> bool {
        self.has("roster.manage")
    }
    pub fn can_approve(&self) -> bool {
        self.has("roster.approve")
    }
    pub fn has(&self, permission: &str) -> bool {
        self.permissions.iter().any(|p| p == permission)
    }
}

/// Retained `rosterPending(state)` gate for `permittedActions`.
pub fn roster_pending(state: &str) -> bool {
    matches!(state, "pending_coworker" | "pending_manager")
}

pub fn invalid(code: &'static str, message: &'static str) -> BusinessError {
    BusinessError::invalid(code, message)
}

pub fn not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Not found.")
}

/// Retained `shift()` miss inside the roster data assembly.
pub fn shift_not_found() -> BusinessError {
    BusinessError::new(FailureKind::NotFound, "NOT_FOUND", "Shift not found.")
}

pub fn origin_forbidden() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "ORIGIN_FORBIDDEN",
        "Use the application origin for this action.",
    )
}

pub fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PEOPLE_PAYROLL_ROSTER_UNAVAILABLE",
        "The native People Payroll roster service is unavailable.",
    )
}

pub fn configuration_invalid() -> BusinessError {
    BusinessError::invalid(
        "PEOPLE_PAYROLL_ROSTER_CONFIG_INVALID",
        "Use exact distinct registered Holding targets.",
    )
}

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 200
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b':'))
}

pub fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

pub fn valid_origin(origin: &str) -> bool {
    origin.starts_with("https://")
        && origin.len() > 8
        && !origin.ends_with('/')
        && !origin[8..].contains('/')
        && !origin.contains('@')
}

/// Days since civil 1970-01-01 (Howard Hinnant's algorithm); `None` when the
/// value is not a real `YYYY-MM-DD` date.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn parse_date(value: &str) -> Option<(i64, i64, i64)> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let num = |range: std::ops::Range<usize>| -> Option<i64> {
        let text = &value[range];
        if !text.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        text.parse().ok()
    };
    let (year, month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
    if !(1..=12).contains(&month) {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let month_days = [
        31,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    if day < 1 || day > month_days[(month - 1) as usize] {
        return None;
    }
    Some((year, month, day))
}

fn format_date(days: i64) -> String {
    let shifted = days + 719468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146096
    } / 146097;
    let doe = shifted - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02}")
}

/// Retained `rosterMonday(start) === start` gate: a real date that is a Monday.
pub fn valid_monday(value: &str) -> bool {
    let Some((year, month, day)) = parse_date(value) else {
        return false;
    };
    // 1970-01-01 (day 0) was a Thursday; Monday is offset 4 in a Sunday week.
    (days_from_civil(year, month, day) + 4).rem_euclid(7) == 1
}

/// Retained `rosterMonday(date)` for a real `YYYY-MM-DD` date.
pub fn monday_of(value: &str) -> Option<String> {
    let (year, month, day) = parse_date(value)?;
    let days = days_from_civil(year, month, day);
    // Sunday-based weekday with Monday == 1 (see `valid_monday`).
    let weekday = (days + 4).rem_euclid(7);
    Some(format_date(days - (weekday + 6) % 7))
}

pub fn add_days(value: &str, days: i64) -> Option<String> {
    let (year, month, day) = parse_date(value)?;
    Some(format_date(days_from_civil(year, month, day) + days))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monday_gate_matches_retained() {
        assert!(valid_monday("2026-11-23")); // Monday
        assert!(!valid_monday("2026-11-24")); // Tuesday
        assert!(!valid_monday("2026-02-30"));
        assert!(!valid_monday("23-11-2026"));
        assert!(!valid_monday(""));
    }

    #[test]
    fn day_arithmetic_round_trips() {
        assert_eq!(add_days("2026-11-23", -35).as_deref(), Some("2026-10-19"));
        assert_eq!(add_days("2026-11-23", 35).as_deref(), Some("2026-12-28"));
        assert_eq!(add_days("2024-02-28", 1).as_deref(), Some("2024-02-29"));
        assert_eq!(add_days("not-a-date", 1), None);
    }

    #[test]
    fn monday_of_matches_retained() {
        assert_eq!(monday_of("2026-11-23").as_deref(), Some("2026-11-23")); // Monday
        assert_eq!(monday_of("2026-11-24").as_deref(), Some("2026-11-23")); // Tuesday
        assert_eq!(monday_of("2026-11-29").as_deref(), Some("2026-11-23")); // Sunday
        assert_eq!(monday_of("2026-11-30").as_deref(), Some("2026-11-30")); // next Monday
        assert_eq!(monday_of("2026-02-30"), None);
        assert!(roster_pending("pending_manager"));
        assert!(roster_pending("pending_coworker"));
        assert!(!roster_pending("approved"));
    }

    #[test]
    fn bounds_are_pure() {
        assert!(valid_id("wk-1"));
        assert!(!valid_id("bad id"));
        assert!(!valid_slug("Acme"));
        assert!(valid_origin("https://acme.test"));
        assert!(!valid_origin("acme.test"));
    }
}
