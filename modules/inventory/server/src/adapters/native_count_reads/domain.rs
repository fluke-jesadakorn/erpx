//! Pure contract for the native stock-count GET reads.
//!
//! Owns the public GET paths, the bounded identity allow-lists, the
//! retained list/probe statement-variant selection and the exact
//! error codes/messages of the retained TypeScript chains
//! (`adapters/inventory-counts.ts` + `adapters/count-purchases.ts` +
//! `domain/counts.ts` `canReadCounts`). No SQL, I/O or authority here.

use crate::adapters::native_command_sql::{
    INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_CURRENT, INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_STALE,
    INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_CURRENT, INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_STALE,
    INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_CURRENT,
    INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_STALE, INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_CURRENT,
    INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_STALE,
};
use erpx_platform_shared_server::public::{BusinessError, FailureKind};

/// Public native GET collection route (`{counts, options}` payload).
pub const LIST_PATH: &str = "/api/v1/holdings/{holding_slug}/stock-counts";

/// Public native GET detail route (`{count, lines, lotLines, history,
/// decisions}` payload). The retained path segment is cast `[[...path]]`
/// `p[0]`; composition mounts this exact one-segment detail route.
pub const DETAIL_PATH: &str = "/api/v1/holdings/{holding_slug}/stock-counts/{id}";

/// Retained purchase capability of `requireCountPurchasedRead` /
/// `requireCountListHistory` (quality-disposal capabilities join inside
/// the flow guard exactly like the retained TS).
pub const COUNT_CAPABILITIES: [&str; 1] = ["supply.counts"];

pub fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 200
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' || b == b':')
}

pub fn valid_slug(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Retained `readable(actor)` failure: `canReadCounts` is
/// `!departmentId && hasPermission(actor, "inventory.read")`.
pub fn scope_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "INVENTORY_SCOPE_REQUIRED",
        "Use a branch or holding inventory or finance assignment.",
    )
}

/// Retained `requireCountPurchasedRead` history failure.
pub fn package_required() -> BusinessError {
    BusinessError::new(
        FailureKind::Forbidden,
        "PACKAGE_REQUIRED",
        "Stock counts require the Supply purchase or retained history.",
    )
}

/// Retained `getCount` scoped-row miss.
pub fn not_found() -> BusinessError {
    BusinessError::new(
        FailureKind::NotFound,
        "COUNT_NOT_FOUND",
        "Stock count not found in your workspace.",
    )
}

pub fn invalid_request(code: &'static str) -> BusinessError {
    BusinessError::invalid(code, "Use one bounded native Inventory stock-count read.")
}

pub fn unavailable() -> BusinessError {
    BusinessError::new(
        FailureKind::Unavailable,
        "INVENTORY_COUNT_READ_UNAVAILABLE",
        "The native Inventory stock-count reader is unavailable.",
    )
}

/// Retained `countListScope` variant selection: `authority_current` is
/// the queued-authority outcome (`requireQueuedCommandAuthority`
/// 401/403 means stale, any other error propagates composition-side)
/// and `enforced` is `commercePackageEnforcementMode() === 'enforced'`
/// (shadow selects the plain variants, exactly like the TS).
pub fn list_kind(authority_current: bool, enforced: bool) -> &'static str {
    match (authority_current, enforced) {
        (true, true) => INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_CURRENT,
        (true, false) => INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_CURRENT,
        (false, true) => INVENTORY_RD_COUNT_HISTORY_LIST_ENFORCED_STALE,
        (false, false) => INVENTORY_RD_COUNT_HISTORY_LIST_PLAIN_STALE,
    }
}

/// Retained `requireCountListHistory` probe variant (same selection).
pub fn probe_kind(authority_current: bool, enforced: bool) -> &'static str {
    match (authority_current, enforced) {
        (true, true) => INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_CURRENT,
        (true, false) => INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_CURRENT,
        (false, true) => INVENTORY_RD_COUNT_HISTORY_PROBE_ENFORCED_STALE,
        (false, false) => INVENTORY_RD_COUNT_HISTORY_PROBE_PLAIN_STALE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_and_slug_allow_lists_are_bounded() {
        for id in ["company-1", "count-1", "warehouse.a:1", "x_y"] {
            assert!(valid_id(id));
        }
        let long = "x".repeat(201);
        for id in ["", long.as_str(), "a b", "a'b", "a;drop"] {
            assert!(!valid_id(id));
        }
        assert!(valid_slug("acme"));
        assert!(!valid_slug("Acme"));
        assert!(!valid_slug("a/b"));
    }

    #[test]
    fn retained_error_codes_and_messages_are_exact() {
        assert_eq!(scope_required().code, "INVENTORY_SCOPE_REQUIRED");
        assert_eq!(
            scope_required().message,
            "Use a branch or holding inventory or finance assignment."
        );
        assert_eq!(package_required().code, "PACKAGE_REQUIRED");
        assert_eq!(
            package_required().message,
            "Stock counts require the Supply purchase or retained history."
        );
        assert_eq!(not_found().code, "COUNT_NOT_FOUND");
        assert_eq!(not_found().message, "Stock count not found in your workspace.");
        assert_eq!(COUNT_CAPABILITIES, ["supply.counts"]);
    }

    #[test]
    fn list_and_probe_variants_follow_retained_selection() {
        assert_eq!(
            list_kind(true, true),
            "inventory_rd_count_history_list_enforced_current"
        );
        assert_eq!(
            list_kind(true, false),
            "inventory_rd_count_history_list_plain_current"
        );
        assert_eq!(
            list_kind(false, true),
            "inventory_rd_count_history_list_enforced_stale"
        );
        assert_eq!(
            list_kind(false, false),
            "inventory_rd_count_history_list_plain_stale"
        );
        assert_eq!(
            probe_kind(true, true),
            "inventory_rd_count_history_probe_enforced_current"
        );
        assert_eq!(
            probe_kind(false, false),
            "inventory_rd_count_history_probe_plain_stale"
        );
    }
}
