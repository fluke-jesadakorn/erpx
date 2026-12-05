//! Native-owned caller-unit lock and fixed-write plans for Operations.
//!
//! The exact `LOCK TABLE` statements and the attachments version-step write
//! formerly embedded in Operations TypeScript adapters live in one owner JSON
//! contract. Rust binds the contract with `include_str!`; the TypeScript bridge
//! imports the same file and prepares the selected statement on the caller's
//! already-open unit, so lock order and transaction scope are unchanged.
//! Unknown kinds fail closed and no caller SQL is accepted.

use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Owner caller-unit plan contract shared byte-for-byte with
/// `operations-caller-unit-plans.json`.
pub const OPERATIONS_CALLER_UNIT_PLANS_JSON: &str =
    include_str!("operations-caller-unit-plans.json");

#[derive(serde::Deserialize)]
struct Plans {
    lock: BTreeMap<String, String>,
    write: BTreeMap<String, String>,
}

static PLANS: OnceLock<Plans> = OnceLock::new();

fn plans() -> &'static Plans {
    PLANS.get_or_init(|| {
        serde_json::from_str(OPERATIONS_CALLER_UNIT_PLANS_JSON)
            .expect("operations caller-unit plan contract must be valid JSON")
    })
}

/// Resolve one allow-listed lock kind to its exact owner statement.
pub fn lock_plan(kind: &str) -> Option<&'static str> {
    plans().lock.get(kind).map(String::as_str)
}

/// Positional bind count of one allow-listed lock kind.
pub fn lock_plan_bind_count(kind: &str) -> Option<usize> {
    lock_plan(kind).map(|sql| sql.matches('?').count())
}

/// Resolve one allow-listed fixed-write kind to its exact owner statement.
pub fn write_plan(kind: &str) -> Option<&'static str> {
    plans().write.get(kind).map(String::as_str)
}

/// Positional bind count of one allow-listed fixed-write kind.
pub fn write_plan_bind_count(kind: &str) -> Option<usize> {
    write_plan(kind).map(|sql| sql.matches('?').count())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fnv(value: &str) -> u64 {
        value.bytes().fold(0xcbf29ce484222325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        })
    }

    #[test]
    fn contract_is_closed_bounded_and_lock_or_fixed_write_only() {
        assert_eq!(fnv(OPERATIONS_CALLER_UNIT_PLANS_JSON), 0x37acaf1265158459);
        let plans = plans();
        assert_eq!(plans.lock.len(), 10);
        assert_eq!(plans.write.len(), 1);
        for (kind, sql) in &plans.lock {
            assert!(kind.starts_with("operations_lock_"), "{kind}");
            assert!(sql.starts_with("LOCK TABLE "), "{kind}:{sql}");
            assert!(sql.ends_with(" MODE"), "{kind}:{sql}");
            assert!(!sql.contains(';'), "{kind}");
            assert_eq!(lock_plan_bind_count(kind), Some(0), "{kind}");
        }
        for (kind, sql) in &plans.write {
            assert!(kind.starts_with("operations_write_"), "{kind}");
            assert!(sql.starts_with("UPDATE staff_tasks SET version=version+1"), "{kind}");
            assert!(sql.ends_with(" WHERE id=? AND version=?"), "{kind}");
            assert!(!sql.contains(';'), "{kind}");
            assert_eq!(write_plan_bind_count(kind), Some(3), "{kind}");
        }
        assert!(lock_plan("operations_lock_unknown").is_none());
        assert!(lock_plan("SELECT 1").is_none());
        assert!(write_plan("operations_lock_legacy_routine_sources").is_none());
    }

    #[test]
    fn locks_keep_the_retired_statements_byte_exact() {
        assert_eq!(
            lock_plan("operations_lock_legacy_routine_sources"),
            Some("LOCK TABLE routine_templates IN SHARE MODE")
        );
        assert_eq!(
            lock_plan("operations_lock_project_task_source"),
            Some("LOCK TABLE staff_tasks IN SHARE ROW EXCLUSIVE MODE")
        );
        assert_eq!(
            lock_plan("operations_lock_project_settlement_sources"),
            Some("LOCK TABLE staff_tasks,routine_templates,routine_schedules IN SHARE MODE")
        );
        assert_eq!(
            lock_plan("operations_lock_work_settlement_sources"),
            Some(
                "LOCK TABLE staff_tasks,routine_templates,routine_schedules,routine_schedule_pauses,staff_task_delegations,operations_exceptions,operations_queue_policies,operations_exception_events IN SHARE MODE"
            )
        );
        assert_eq!(
            lock_plan("operations_lock_command_receipts"),
            Some("LOCK TABLE command_receipts IN SHARE MODE")
        );
        for kind in [
            "operations_lock_task_attachment_sources",
            "operations_lock_task_attachment_read_sources",
            "operations_lock_work_task_alert_sources",
            "operations_lock_work_task_purchase_sources",
            "operations_lock_evaluation_task_sources",
        ] {
            assert_eq!(
                lock_plan(kind),
                Some("LOCK TABLE staff_tasks,staff_task_delegations,routine_templates,routine_schedules IN SHARE ROW EXCLUSIVE MODE"),
                "{kind}"
            );
        }
    }

    #[test]
    fn fixed_write_keeps_the_retired_attachments_step_byte_exact() {
        assert_eq!(
            write_plan("operations_write_staff_task_version_step"),
            Some("UPDATE staff_tasks SET version=version+1,updated_at=? WHERE id=? AND version=?")
        );
    }
}
