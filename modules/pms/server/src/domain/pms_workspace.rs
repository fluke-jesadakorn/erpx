//! Bare PMS workspace read selection facts.
//!
//! Transport/selection mirror of the retained TS `pmsReadSelectionSchema`
//! (`modules/pms/ui/src/lib/pms-read-selection.ts`) as consumed by the bare
//! `GET /api/v1/holdings/{slug}/pms` route through `pmsReadSelectionFromSearch`.
//! The `rooms`, `housekeeping` and `front-desk` list views are deliberately
//! absent: those exact subpaths are already native (`/pms/rooms`,
//! `/pms/front-desk`) and this selection covers only the remaining workspace
//! payload (complete, dashboard, setup, report, choices, calendar, detail and
//! the other list sections). Session, scope, permissions, package entitlement
//! and the snapshot assembly itself stay composition/backend-owned.
use super::room_board::{MAX_PAGE, cp_len, ecma_trim, parse_date};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};

/// Retained Zod `idField` (`z.string().min(1).max(128)`, Unicode scalars, no trim).
pub(crate) const ID_MAX: usize = 128;
pub const WORKSPACE_Q_MAX: usize = 200;
pub const WORKSPACE_BUILDING_MAX: usize = 120;
pub const WORKSPACE_FLOOR_MAX: usize = 40;
/// Calendar and list ranges span at most 93 days (retained refine).
pub const WORKSPACE_RANGE_MAX_DAYS: i64 = 93;

/// The nine retained list sections. `rooms`, `housekeeping` and `front-desk`
/// parse here only so the workspace ingress can refuse them explicitly; they
/// are served by the native subpaths, never by the bare workspace handler.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PmsWorkspaceListSection {
    Reservations,
    GuestAccounts,
    Cashier,
    Inventory,
    Guests,
    NightAudit,
}

impl PmsWorkspaceListSection {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "reservations" => Some(Self::Reservations),
            "guest-accounts" => Some(Self::GuestAccounts),
            "cashier" => Some(Self::Cashier),
            "inventory" => Some(Self::Inventory),
            "guests" => Some(Self::Guests),
            "night-audit" => Some(Self::NightAudit),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Reservations => "reservations",
            Self::GuestAccounts => "guest-accounts",
            Self::Cashier => "cashier",
            Self::Inventory => "inventory",
            Self::Guests => "guests",
            Self::NightAudit => "night-audit",
        }
    }
    /// Sections the bare workspace handler must refuse (native elsewhere).
    pub fn is_native_elsewhere(value: &str) -> bool {
        matches!(value, "rooms" | "housekeeping" | "front-desk")
    }
}

/// Retained list `status` enum (empty string is the default/no-filter value).
pub const WORKSPACE_LIST_STATUSES: &[&str] = &[
    "",
    "arrivals",
    "departures",
    "reserved",
    "in_house",
    "cancelled",
    "no_show",
    "completed",
    "checked_out",
    "payment_pending",
    "confirmed",
    "open",
    "closed",
    "reviewed",
    "dirty",
    "clean",
    "inspected",
    "running",
    "blocked",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PmsWorkspaceChoicesKind {
    Guest,
    Block,
}

impl PmsWorkspaceChoicesKind {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "guest" => Some(Self::Guest),
            "block" => Some(Self::Block),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Guest => "guest",
            Self::Block => "block",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PmsWorkspaceView {
    /// No `view` parameter: the retained complete workspace payload.
    Complete,
    Dashboard,
    Setup,
    Report,
    Choices {
        kind: PmsWorkspaceChoicesKind,
        q: String,
        selected_id: Option<String>,
    },
    Calendar {
        from: String,
        to: String,
    },
    Detail {
        id: String,
    },
    List {
        section: PmsWorkspaceListSection,
        from: Option<String>,
        to: Option<String>,
        page: u32,
        q: String,
        status: String,
        building: String,
        floor: String,
        type_id: Option<String>,
        selected_id: Option<String>,
    },
}

impl Default for PmsWorkspaceView {
    fn default() -> Self {
        Self::Complete
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PmsWorkspaceSelection {
    /// Route-level `property` selector (no retained bound; the bounded
    /// 200-scalar ingress cap lives in the adapter). Empty stays empty so
    /// the backend keeps the retained not-found outcome.
    pub property_id: Option<String>,
    /// Retained route flag: only the exact value `1` includes day controls.
    pub day_controls: bool,
    pub view: PmsWorkspaceView,
}

pub fn invalid() -> BusinessError {
    BusinessError::invalid(
        "PMS_WORKSPACE_REQUEST_INVALID",
        "Use one bounded PMS workspace selection.",
    )
}

pub fn invalid_range() -> BusinessError {
    BusinessError::invalid(
        "PMS_WORKSPACE_RANGE_INVALID",
        "Choose a workspace date range of at most 93 days.",
    )
}

/// Retained `idField` rule: 1..=128 Unicode scalars, no trim.
pub(crate) fn valid_id_field(value: &str) -> bool {
    !value.is_empty() && cp_len(value) <= ID_MAX
}

fn check_range(from: &str, to: &str, strict: bool) -> Result<(), BusinessError> {
    let from_days = parse_date(from).ok_or_else(invalid_range)?;
    let to_days = parse_date(to).ok_or_else(invalid_range)?;
    let ordered = if strict {
        from_days < to_days
    } else {
        from_days <= to_days
    };
    if !ordered || to_days - from_days > WORKSPACE_RANGE_MAX_DAYS {
        return Err(invalid_range());
    }
    Ok(())
}

impl PmsWorkspaceSelection {
    /// Retained Zod `.trim()` fields measure the trimmed text (`q`,
    /// `building`, `floor`); ids are measured untrimmed.
    pub fn normalize(&mut self) {
        match &mut self.view {
            PmsWorkspaceView::Choices { q, .. } => {
                *q = ecma_trim(q).to_owned();
            }
            PmsWorkspaceView::List {
                q, building, floor, ..
            } => {
                *q = ecma_trim(q).to_owned();
                *building = ecma_trim(building).to_owned();
                *floor = ecma_trim(floor).to_owned();
            }
            _ => {}
        }
    }

    pub fn validate(&self) -> Result<(), BusinessError> {
        if self
            .property_id
            .as_ref()
            .is_some_and(|value| cp_len(value) > 200)
        {
            return Err(invalid());
        }
        match &self.view {
            PmsWorkspaceView::Complete
            | PmsWorkspaceView::Dashboard
            | PmsWorkspaceView::Setup
            | PmsWorkspaceView::Report => Ok(()),
            PmsWorkspaceView::Choices { q, selected_id, .. } => {
                if cp_len(ecma_trim(q)) > WORKSPACE_Q_MAX
                    || selected_id.as_ref().is_some_and(|id| !valid_id_field(id))
                {
                    return Err(invalid());
                }
                Ok(())
            }
            PmsWorkspaceView::Calendar { from, to } => check_range(from, to, true),
            PmsWorkspaceView::Detail { id } => {
                if valid_id_field(id) {
                    Ok(())
                } else {
                    Err(invalid())
                }
            }
            PmsWorkspaceView::List {
                section: _,
                from,
                to,
                page,
                q,
                status,
                building,
                floor,
                type_id,
                selected_id,
            } => {
                if *page > MAX_PAGE
                    || !WORKSPACE_LIST_STATUSES.contains(&status.as_str())
                    || cp_len(ecma_trim(q)) > WORKSPACE_Q_MAX
                    || cp_len(ecma_trim(building)) > WORKSPACE_BUILDING_MAX
                    || cp_len(ecma_trim(floor)) > WORKSPACE_FLOOR_MAX
                    || type_id.as_ref().is_some_and(|value| !valid_id_field(value))
                    || selected_id
                        .as_ref()
                        .is_some_and(|value| !valid_id_field(value))
                {
                    return Err(invalid());
                }
                match (from, to) {
                    (Some(from), Some(to)) => check_range(from, to, false),
                    (Some(from), None) => {
                        parse_date(from).ok_or_else(invalid_range)?;
                        Ok(())
                    }
                    (None, Some(to)) => {
                        parse_date(to).ok_or_else(invalid_range)?;
                        Ok(())
                    }
                    (None, None) => Ok(()),
                }
            }
        }
    }

    /// The retained route only reads day controls for the complete and
    /// night-audit selections; the backend still owns the permission gate.
    pub fn day_controls_requested(&self) -> bool {
        self.day_controls
            && (matches!(self.view, PmsWorkspaceView::Complete)
                || matches!(
                    &self.view,
                    PmsWorkspaceView::List {
                        section: PmsWorkspaceListSection::NightAudit,
                        ..
                    }
                ))
    }
}

pub fn read_invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "PMS_WORKSPACE_READ_INVALID",
        "The hotel workspace could not be read.",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_elsewhere_sections_are_refused_by_list_parse() {
        for section in ["rooms", "housekeeping", "front-desk"] {
            assert!(PmsWorkspaceListSection::is_native_elsewhere(section));
            assert_eq!(PmsWorkspaceListSection::parse(section), None, "{section}");
        }
        for section in [
            "reservations",
            "guest-accounts",
            "cashier",
            "inventory",
            "guests",
            "night-audit",
        ] {
            assert!(!PmsWorkspaceListSection::is_native_elsewhere(section));
            assert_eq!(
                PmsWorkspaceListSection::parse(section).map(|s| s.as_str()),
                Some(section)
            );
        }
    }

    #[test]
    fn calendar_requires_strict_order_within_93_days() {
        let ok = PmsWorkspaceSelection {
            view: PmsWorkspaceView::Calendar {
                from: "2026-01-01".to_owned(),
                to: "2026-04-04".to_owned(),
            },
            ..Default::default()
        };
        ok.validate().expect("93-day calendar");
        for (from, to) in [
            ("2026-01-01", "2026-01-01"),
            ("2026-01-02", "2026-01-01"),
            ("2026-01-01", "2026-04-05"),
            ("2026-02-30", "2026-03-01"),
        ] {
            let selection = PmsWorkspaceSelection {
                view: PmsWorkspaceView::Calendar {
                    from: from.to_owned(),
                    to: to.to_owned(),
                },
                ..Default::default()
            };
            assert_eq!(
                selection.validate().expect_err("bad calendar").code,
                "PMS_WORKSPACE_RANGE_INVALID",
                "{from}..{to}"
            );
        }
    }

    #[test]
    fn id_fields_measure_untrimmed_scalars() {
        let padded = format!(" {} ", "x".repeat(126));
        assert!(valid_id_field(&padded));
        let selection = PmsWorkspaceSelection {
            view: PmsWorkspaceView::Detail { id: padded },
            ..Default::default()
        };
        selection.validate().expect("untrimmed id within cap");
        let empty = PmsWorkspaceSelection {
            view: PmsWorkspaceView::Detail { id: String::new() },
            ..Default::default()
        };
        assert_eq!(
            empty.validate().expect_err("empty id").code,
            "PMS_WORKSPACE_REQUEST_INVALID"
        );
    }

    #[test]
    fn day_controls_only_complete_or_night_audit() {
        let complete = PmsWorkspaceSelection {
            day_controls: true,
            ..Default::default()
        };
        assert!(complete.day_controls_requested());
        let night = PmsWorkspaceSelection {
            day_controls: true,
            view: PmsWorkspaceView::List {
                section: PmsWorkspaceListSection::NightAudit,
                from: None,
                to: None,
                page: 0,
                q: String::new(),
                status: String::new(),
                building: String::new(),
                floor: String::new(),
                type_id: None,
                selected_id: None,
            },
            ..Default::default()
        };
        assert!(night.day_controls_requested());
        let setup = PmsWorkspaceSelection {
            day_controls: true,
            view: PmsWorkspaceView::Setup,
            ..Default::default()
        };
        assert!(!setup.day_controls_requested());
    }
}
