//! Native Billing owner-write command kinds.
//!
//! Every remaining TypeScript write literal in the Billing owner is a
//! typed, allow-listed kind here. The SQL for each kind lives only in the
//! owner adapter; transport callers send a kind plus positional values and
//! never send or hold statement text. Any unknown kind fails closed.

use erpx_platform_shared_server::public::{BusinessError, FailureKind};

pub const BETA_RETAIN_CUSTOMER: &str = "beta_retain_customer";
pub const BETA_ENQUEUE_EVENT: &str = "beta_enqueue_event";
pub const BETA_IGNORE_EVENT: &str = "beta_ignore_event";
pub const BETA_APPLY_SUBSCRIPTION: &str = "beta_apply_subscription";
pub const BETA_APPLY_EVENT: &str = "beta_apply_event";
pub const BETA_PREPARE_BILLING: &str = "beta_prepare_billing";
pub const BETA_MANAGEMENT_BILLING_STATUS: &str = "beta_management_billing_status";
pub const BETA_CUSTOMER: &str = "beta_customer";
pub const BETA_INBOX_STATE: &str = "beta_inbox_state";
pub const BETA_LEGACY_CUSTOMER: &str = "beta_legacy_customer";
pub const FORECAST_CURRENT_PRICE: &str = "forecast_current_price";
pub const FORECAST_FUTURE_PRICE: &str = "forecast_future_price";
pub const FORECAST_USAGE_SNAPSHOT: &str = "forecast_usage_snapshot";
pub const FORECAST_RETAINED_STORAGE_TOTALS: &str = "forecast_retained_storage_totals";
pub const TARGET_ROLLOUT_EFFECTIVE_PRICE: &str = "target_rollout_effective_price";
pub const TARGET_ROLLOUT_RATED_SHADOW_PERIOD: &str = "target_rollout_rated_shadow_period";
pub const TARGET_ROLLOUT_AVAILABLE_OPERATING_COSTS: &str = "target_rollout_available_operating_costs";
pub const TARGET_ROLLOUT_CAPACITY_REVIEW: &str = "target_rollout_capacity_review";
pub const TARGET_STATEMENTS: &str = "target_statements";
pub const EVIDENCE_RETAIN: &str = "evidence_retain";
pub const EVIDENCE_STORAGE_LEDGER: &str = "evidence_storage_ledger";
pub const EVIDENCE_SCAN_ATTEMPT: &str = "evidence_scan_attempt";
pub const EVIDENCE_EVENT_QUARANTINED: &str = "evidence_event_quarantined";
pub const EVIDENCE_SCOPED_READ: &str = "evidence_scoped_read";
pub const EVIDENCE_EXISTING_READ: &str = "evidence_existing_read";
pub const AVAILABLE_EVIDENCE: &str = "available_evidence";
pub const BILLING_ACCOUNT_EXISTS: &str = "billing_account_exists";
pub const SCAN_SOURCE: &str = "scan_source";
pub const RECONCILIATION_RUN: &str = "reconciliation_run";
pub const SCAN_CLAIM: &str = "scan_claim";
pub const SCAN_MARK_SCANNING: &str = "scan_mark_scanning";
pub const SCAN_CLEAN_ATTEMPT: &str = "scan_clean_attempt";
pub const SCAN_CLEAN_EVIDENCE: &str = "scan_clean_evidence";
pub const SCAN_CLEAN_EVENT: &str = "scan_clean_event";
pub const SCAN_INFECTED_ATTEMPT: &str = "scan_infected_attempt";
pub const SCAN_INFECTED_EVIDENCE: &str = "scan_infected_evidence";
pub const SCAN_INFECTED_EVENT: &str = "scan_infected_event";
pub const SCAN_ERROR_ATTEMPT: &str = "scan_error_attempt";
pub const SCAN_ERROR_EVIDENCE: &str = "scan_error_evidence";
pub const SCAN_ERROR_EVENT: &str = "scan_error_event";
pub const SCAN_RETRY_ATTEMPT: &str = "scan_retry_attempt";
pub const MIRROR_INVOICE_STATE: &str = "mirror_invoice_state";
pub const RELEASE_VOIDED_COSTS: &str = "release_voided_costs";
pub const MARK_VOIDED_PERIOD_INCOMPLETE: &str = "mark_voided_period_incomplete";
pub const RETAIN_TEST_FINANCE_PROJECTION: &str = "retain_test_finance_projection";
pub const APP_FINANCE_PROJECTION: &str = "app_finance_projection";
pub const RETAIN_JOB_PROGRESS: &str = "retain_job_progress";
pub const RETAIN_STRIPE_INVOICE: &str = "retain_stripe_invoice";
pub const RETAIN_INVOICE_MODE: &str = "retain_invoice_mode";
pub const COMPLETE_JOB: &str = "complete_job";
pub const RETAIN_CURRENT_CARD: &str = "retain_current_card";
pub const RESCHEDULE_JOB: &str = "reschedule_job";
pub const RETAIN_SETUP_STATE: &str = "retain_setup_state";
pub const RETAIN_SETUP_CARD: &str = "retain_setup_card";
pub const APPLY_STRIPE_EVENT: &str = "apply_stripe_event";
pub const RESCHEDULE_STRIPE_EVENT: &str = "reschedule_stripe_event";
pub const JOBS_RETRY_LEGACY_EVENT: &str = "jobs_retry_legacy_event";
pub const RECORD_RATING_RUN: &str = "record_rating_run";
pub const RETAIN_RATED_PERIOD: &str = "retain_rated_period";
pub const APPROVED_RATED_PERIOD: &str = "approved_rated_period";
pub const ACTIVE_TARGET_ENROLLMENT: &str = "active_target_enrollment";
pub const SELECTED_TARGET_PRICE: &str = "selected_target_price";
pub const CURRENT_TARGET_PRICE: &str = "current_target_price";
pub const RECORD_SCHEDULED_CHANGE: &str = "record_scheduled_change";
pub const END_ENROLLMENT: &str = "end_enrollment";
pub const ACTIVATE_PENDING_PLAN: &str = "activate_pending_plan";
pub const CREATE_BILLING_PERIOD: &str = "create_billing_period";
pub const CLOSE_ELAPSED_PERIODS: &str = "close_elapsed_periods";
pub const ENSURE_ACCOUNT: &str = "ensure_account";
pub const RETAIN_CUSTOMER: &str = "retain_customer";
pub const ENROLL: &str = "enroll";
pub const SCHEDULE_ENROLLMENT_CHANGE: &str = "schedule_enrollment_change";
pub const RETAIN_CONSENTED_CARD: &str = "retain_consented_card";
pub const QUEUE_MANUAL_INVOICE: &str = "queue_manual_invoice";
pub const WITHDRAW_CONSENT: &str = "withdraw_consent";
pub const SET_PAYMENT_MODE: &str = "set_payment_mode";
pub const INSERT_PLAN_REVISION: &str = "insert_plan_revision";
pub const ASSIGN_TARGET_PRICE: &str = "assign_target_price";
pub const RECORD_PROVIDER_COST: &str = "record_provider_cost";
pub const RECORD_PROVIDER_STATEMENT: &str = "record_provider_statement";
pub const RECORD_OPERATING_COST: &str = "record_operating_cost";
pub const RECORD_CAPACITY_REVIEW: &str = "record_capacity_review";
pub const RECORD_ROLLOUT_APPROVAL: &str = "record_rollout_approval";
pub const RECORD_TARGET_EXTRA: &str = "record_target_extra";
pub const ENROLL_TARGET: &str = "enroll_target";
pub const INSERT_TARGET_INVOICE: &str = "insert_target_invoice";
pub const APPROVE_TARGET_RATING: &str = "approve_target_rating";
pub const QUEUE_TARGET_ISSUE: &str = "queue_target_issue";
pub const RETRY_LEGACY_EVENT: &str = "retry_legacy_event";
pub const RETRY_JOB: &str = "retry_job";
pub const INCREMENT_ACCOUNT_VERSION: &str = "increment_account_version";
pub const RECORD_COMMAND_AUDIT: &str = "record_command_audit";
pub const RECORD_COMMAND_RECEIPT: &str = "record_command_receipt";
pub const BILLING_RD_SUCCESSFUL_PLATFORM_METER: &str = "billing_rd_successful_platform_meter";
pub const BILLING_RD_TARGET_SNAPSHOT_LOCK: &str = "billing_rd_target_snapshot_lock";
pub const BILLING_RD_ADVISORY_XACT_LOCK: &str = "billing_rd_advisory_xact_lock";
pub const BILLING_RD_ADVISORY_UNLOCK: &str = "billing_rd_advisory_unlock";
pub const BILLING_RD_TX_BEGIN: &str = "billing_rd_tx_begin";
pub const BILLING_RD_TX_COMMIT: &str = "billing_rd_tx_commit";
pub const BILLING_RD_TX_ROLLBACK: &str = "billing_rd_tx_rollback";
pub const BILLING_RD_ACTIVE_ENROLLMENT_LOCK: &str = "billing_rd_active_enrollment_lock";
pub const BILLING_RD_LOCKED_ACCOUNT: &str = "billing_rd_locked_account";
pub const BILLING_RD_PLAN_REVISION_LOCK: &str = "billing_rd_plan_revision_lock";
pub const BILLING_RD_RECEIPT: &str = "billing_rd_receipt";
pub const BILLING_RD_LATEST_ENROLLMENT_PERIOD: &str = "billing_rd_latest_enrollment_period";
pub const BILLING_RD_EFFECTIVE_PLAN: &str = "billing_rd_effective_plan";
pub const BILLING_RD_ACTIVE_ENROLLMENT: &str = "billing_rd_active_enrollment";
pub const BILLING_RD_AUTOMATIC_OPEN_INVOICES: &str = "billing_rd_automatic_open_invoices";
pub const BILLING_RD_LATEST_PLAN_REVISION: &str = "billing_rd_latest_plan_revision";
pub const BILLING_RD_SANDBOX_HOLDING: &str = "billing_rd_sandbox_holding";
pub const BILLING_RD_APPROVED_ROLLOUT: &str = "billing_rd_approved_rollout";
pub const BILLING_RD_TARGET_ROLLOUT_ELIGIBLE: &str = "billing_rd_target_rollout_eligible";
pub const BILLING_RD_LEGACY_ENROLLMENT_OVERLAP: &str = "billing_rd_legacy_enrollment_overlap";
pub const BILLING_RD_MONTH_INVOICE_EXISTS: &str = "billing_rd_month_invoice_exists";
pub const BILLING_RD_TARGET_PERIOD: &str = "billing_rd_target_period";
pub const BILLING_RD_TARGET_OPERATING_COSTS: &str = "billing_rd_target_operating_costs";
pub const BILLING_RD_TARGET_ASSIGNMENT: &str = "billing_rd_target_assignment";
pub const BILLING_RD_TARGET_APPROVED_RATING: &str = "billing_rd_target_approved_rating";
pub const BILLING_RD_TARGET_APPROVED_INVOICE: &str = "billing_rd_target_approved_invoice";
pub const BILLING_RD_TARGET_PAYMENT_CONSENT: &str = "billing_rd_target_payment_consent";
pub const BILLING_RD_TARGET_PROVIDER_COSTS: &str = "billing_rd_target_provider_costs";
pub const BILLING_RD_TARGET_APPROVED_EXTRAS: &str = "billing_rd_target_approved_extras";
pub const BILLING_RD_INVOICE_BY_ID: &str = "billing_rd_invoice_by_id";
pub const BILLING_RD_USAGE_SNAPSHOT_IDENTITY: &str = "billing_rd_usage_snapshot_identity";
pub const BILLING_RD_USAGE_SNAPSHOT_SEATS: &str = "billing_rd_usage_snapshot_seats";
pub const BILLING_RD_USAGE_MEASURED_METERS: &str = "billing_rd_usage_measured_meters";
pub const BILLING_RD_USAGE_MEASURED_SEAT_INTERVALS: &str = "billing_rd_usage_measured_seat_intervals";
pub const BILLING_RD_USAGE_RATING_SNAPSHOT: &str = "billing_rd_usage_rating_snapshot";
pub const BILLING_RD_USAGE_RATING_METERS: &str = "billing_rd_usage_rating_meters";
pub const BILLING_RD_USAGE_RATING_SEAT_INTERVALS: &str = "billing_rd_usage_rating_seat_intervals";
pub const BILLING_RD_ACCOUNT: &str = "billing_rd_account";
pub const BILLING_RD_ACCOUNT_CUSTOMER: &str = "billing_rd_account_customer";
pub const BILLING_RD_PENDING_JOBS: &str = "billing_rd_pending_jobs";
pub const BILLING_RD_PENDING_EVENTS: &str = "billing_rd_pending_events";
pub const BILLING_RD_EVENT_INVOICES: &str = "billing_rd_event_invoices";
pub const BILLING_RD_STALE_INVOICES: &str = "billing_rd_stale_invoices";
pub const BILLING_RD_ACCOUNT_HOLDINGS: &str = "billing_rd_account_holdings";
pub const BILLING_RD_LEGACY_EVENTS: &str = "billing_rd_legacy_events";
pub const BILLING_RD_ADVISORY_TRY_LOCK: &str = "billing_rd_advisory_try_lock";
pub const BILLING_RD_EVIDENCE_READINESS_COUNTS: &str = "billing_rd_evidence_readiness_counts";
pub const BILLING_RD_EVIDENCE_LATEST_FINAL_RECONCILIATION: &str = "billing_rd_evidence_latest_final_reconciliation";
pub const BILLING_RD_EVIDENCE_SOURCES: &str = "billing_rd_evidence_sources";
pub const BILLING_RD_EVIDENCE_SOURCE_LEDGER: &str = "billing_rd_evidence_source_ledger";
pub const BILLING_RD_EVIDENCE_STORED_TOTALS: &str = "billing_rd_evidence_stored_totals";
pub const BILLING_RD_EVIDENCE_PENDING_SCANS: &str = "billing_rd_evidence_pending_scans";

/// Fixed owner statements that carry no caller binds: transaction boundaries,
/// the plan revision lock, the unbound whole-account holding read and the fixed
/// evidence read family. Only these kinds may return an empty values array;
/// every other owner kind stays parameterized.
pub const FIXED_STATEMENT_KINDS: &[&str] = &[
    BILLING_RD_TX_BEGIN,
    BILLING_RD_TX_COMMIT,
    BILLING_RD_TX_ROLLBACK,
    BILLING_RD_PLAN_REVISION_LOCK,
    BILLING_RD_ACCOUNT_HOLDINGS,
    BILLING_RD_EVIDENCE_READINESS_COUNTS,
    BILLING_RD_EVIDENCE_LATEST_FINAL_RECONCILIATION,
    BILLING_RD_EVIDENCE_SOURCES,
    BILLING_RD_EVIDENCE_STORED_TOTALS,
    BILLING_RD_EVIDENCE_PENDING_SCANS,
];

/// Every owner write kind. Anything else is rejected before an owner unit opens.
pub const BILLING_RD_EXEC_METRIC_ACTIVE_SUBSCRIPTIONS_STATUS: &str = "billing_rd_exec_metric_active_subscriptions_status";
pub const BILLING_RD_EXEC_METRIC_ACTIVE_SUBSCRIPTIONS_PLAN: &str = "billing_rd_exec_metric_active_subscriptions_plan";
pub const BILLING_RD_EXEC_METRIC_ACTIVE_SUBSCRIPTIONS_DEFAULT: &str = "billing_rd_exec_metric_active_subscriptions_default";
pub const BILLING_RD_EXEC_METRIC_OVERDUE_INVOICES_MONTH: &str = "billing_rd_exec_metric_overdue_invoices_month";
pub const BILLING_RD_EXEC_METRIC_OVERDUE_INVOICES_STATUS: &str = "billing_rd_exec_metric_overdue_invoices_status";
pub const BILLING_RD_EXEC_METRIC_OVERDUE_INVOICES_DEFAULT: &str = "billing_rd_exec_metric_overdue_invoices_default";
pub const BILLING_RD_PAID_TARGET_INVOICES: &str = "billing_rd_paid_target_invoices";
pub const OWNER_WRITE_KINDS: &[&str] = &[
    BETA_RETAIN_CUSTOMER,
    BETA_ENQUEUE_EVENT,
    BETA_IGNORE_EVENT,
    BETA_APPLY_SUBSCRIPTION,
    BETA_APPLY_EVENT,
    BETA_PREPARE_BILLING,
    BETA_MANAGEMENT_BILLING_STATUS,
    BETA_CUSTOMER,
    BETA_INBOX_STATE,
    BETA_LEGACY_CUSTOMER,
    FORECAST_CURRENT_PRICE,
    FORECAST_FUTURE_PRICE,
    FORECAST_USAGE_SNAPSHOT,
    FORECAST_RETAINED_STORAGE_TOTALS,
    TARGET_ROLLOUT_EFFECTIVE_PRICE,
    TARGET_ROLLOUT_RATED_SHADOW_PERIOD,
    TARGET_ROLLOUT_AVAILABLE_OPERATING_COSTS,
    TARGET_ROLLOUT_CAPACITY_REVIEW,
    TARGET_STATEMENTS,
    EVIDENCE_RETAIN,
    EVIDENCE_STORAGE_LEDGER,
    EVIDENCE_SCAN_ATTEMPT,
    EVIDENCE_EVENT_QUARANTINED,
    EVIDENCE_SCOPED_READ,
    EVIDENCE_EXISTING_READ,
    AVAILABLE_EVIDENCE,
    BILLING_ACCOUNT_EXISTS,
    SCAN_SOURCE,
    RECONCILIATION_RUN,
    SCAN_CLAIM,
    SCAN_MARK_SCANNING,
    SCAN_CLEAN_ATTEMPT,
    SCAN_CLEAN_EVIDENCE,
    SCAN_CLEAN_EVENT,
    SCAN_INFECTED_ATTEMPT,
    SCAN_INFECTED_EVIDENCE,
    SCAN_INFECTED_EVENT,
    SCAN_ERROR_ATTEMPT,
    SCAN_ERROR_EVIDENCE,
    SCAN_ERROR_EVENT,
    SCAN_RETRY_ATTEMPT,
    MIRROR_INVOICE_STATE,
    RELEASE_VOIDED_COSTS,
    MARK_VOIDED_PERIOD_INCOMPLETE,
    RETAIN_TEST_FINANCE_PROJECTION,
    APP_FINANCE_PROJECTION,
    RETAIN_JOB_PROGRESS,
    RETAIN_STRIPE_INVOICE,
    RETAIN_INVOICE_MODE,
    COMPLETE_JOB,
    RETAIN_CURRENT_CARD,
    RESCHEDULE_JOB,
    RETAIN_SETUP_STATE,
    RETAIN_SETUP_CARD,
    APPLY_STRIPE_EVENT,
    RESCHEDULE_STRIPE_EVENT,
    JOBS_RETRY_LEGACY_EVENT,
    RECORD_RATING_RUN,
    RETAIN_RATED_PERIOD,
    APPROVED_RATED_PERIOD,
    ACTIVE_TARGET_ENROLLMENT,
    SELECTED_TARGET_PRICE,
    CURRENT_TARGET_PRICE,
    RECORD_SCHEDULED_CHANGE,
    END_ENROLLMENT,
    ACTIVATE_PENDING_PLAN,
    CREATE_BILLING_PERIOD,
    CLOSE_ELAPSED_PERIODS,
    ENSURE_ACCOUNT,
    RETAIN_CUSTOMER,
    ENROLL,
    SCHEDULE_ENROLLMENT_CHANGE,
    RETAIN_CONSENTED_CARD,
    QUEUE_MANUAL_INVOICE,
    WITHDRAW_CONSENT,
    SET_PAYMENT_MODE,
    INSERT_PLAN_REVISION,
    ASSIGN_TARGET_PRICE,
    RECORD_PROVIDER_COST,
    RECORD_PROVIDER_STATEMENT,
    RECORD_OPERATING_COST,
    RECORD_CAPACITY_REVIEW,
    RECORD_ROLLOUT_APPROVAL,
    RECORD_TARGET_EXTRA,
    ENROLL_TARGET,
    INSERT_TARGET_INVOICE,
    APPROVE_TARGET_RATING,
    QUEUE_TARGET_ISSUE,
    RETRY_LEGACY_EVENT,
    RETRY_JOB,
    INCREMENT_ACCOUNT_VERSION,
    RECORD_COMMAND_AUDIT,
    RECORD_COMMAND_RECEIPT,
    BILLING_RD_SUCCESSFUL_PLATFORM_METER,
    BILLING_RD_TARGET_SNAPSHOT_LOCK,
    BILLING_RD_ADVISORY_XACT_LOCK,
    BILLING_RD_ADVISORY_UNLOCK,
    BILLING_RD_TX_BEGIN,
    BILLING_RD_TX_COMMIT,
    BILLING_RD_TX_ROLLBACK,
    BILLING_RD_ACTIVE_ENROLLMENT_LOCK,
    BILLING_RD_LOCKED_ACCOUNT,
    BILLING_RD_PLAN_REVISION_LOCK,
    BILLING_RD_RECEIPT,
    BILLING_RD_LATEST_ENROLLMENT_PERIOD,
    BILLING_RD_EFFECTIVE_PLAN,
    BILLING_RD_ACTIVE_ENROLLMENT,
    BILLING_RD_AUTOMATIC_OPEN_INVOICES,
    BILLING_RD_LATEST_PLAN_REVISION,
    BILLING_RD_SANDBOX_HOLDING,
    BILLING_RD_APPROVED_ROLLOUT,
    BILLING_RD_TARGET_ROLLOUT_ELIGIBLE,
    BILLING_RD_LEGACY_ENROLLMENT_OVERLAP,
    BILLING_RD_MONTH_INVOICE_EXISTS,
    BILLING_RD_TARGET_PERIOD,
    BILLING_RD_TARGET_OPERATING_COSTS,
    BILLING_RD_TARGET_ASSIGNMENT,
    BILLING_RD_TARGET_APPROVED_RATING,
    BILLING_RD_TARGET_APPROVED_INVOICE,
    BILLING_RD_TARGET_PAYMENT_CONSENT,
    BILLING_RD_TARGET_PROVIDER_COSTS,
    BILLING_RD_TARGET_APPROVED_EXTRAS,
    BILLING_RD_INVOICE_BY_ID,
    BILLING_RD_ACCOUNT,
    BILLING_RD_ACCOUNT_CUSTOMER,
    BILLING_RD_PENDING_JOBS,
    BILLING_RD_PENDING_EVENTS,
    BILLING_RD_EVENT_INVOICES,
    BILLING_RD_STALE_INVOICES,
    BILLING_RD_ACCOUNT_HOLDINGS,
    BILLING_RD_LEGACY_EVENTS,
    BILLING_RD_ADVISORY_TRY_LOCK,
    BILLING_RD_EVIDENCE_READINESS_COUNTS,
    BILLING_RD_EVIDENCE_LATEST_FINAL_RECONCILIATION,
    BILLING_RD_EVIDENCE_SOURCES,
    BILLING_RD_EVIDENCE_SOURCE_LEDGER,
    BILLING_RD_EVIDENCE_STORED_TOTALS,
    BILLING_RD_EVIDENCE_PENDING_SCANS,
    BILLING_RD_USAGE_SNAPSHOT_IDENTITY,
    BILLING_RD_USAGE_SNAPSHOT_SEATS,
    BILLING_RD_USAGE_MEASURED_METERS,
    BILLING_RD_USAGE_MEASURED_SEAT_INTERVALS,
    BILLING_RD_USAGE_RATING_SNAPSHOT,
    BILLING_RD_USAGE_RATING_METERS,
    BILLING_RD_USAGE_RATING_SEAT_INTERVALS,
    BILLING_RD_EXEC_METRIC_ACTIVE_SUBSCRIPTIONS_STATUS,
    BILLING_RD_EXEC_METRIC_ACTIVE_SUBSCRIPTIONS_PLAN,
    BILLING_RD_EXEC_METRIC_ACTIVE_SUBSCRIPTIONS_DEFAULT,
    BILLING_RD_EXEC_METRIC_OVERDUE_INVOICES_MONTH,
    BILLING_RD_EXEC_METRIC_OVERDUE_INVOICES_STATUS,
    BILLING_RD_EXEC_METRIC_OVERDUE_INVOICES_DEFAULT,
    BILLING_RD_PAID_TARGET_INVOICES,
];

fn invalid() -> BusinessError {
    BusinessError::new(
        FailureKind::InvalidInput,
        "BILLING_OWNER_WRITE_INVALID",
        "Review the Billing owner write request.",
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct OwnerWriteKind(&'static str);

impl OwnerWriteKind {
    /// Resolve a transport kind against the owner allow-list.
    pub fn parse(kind: &str) -> Result<Self, BusinessError> {
        OWNER_WRITE_KINDS
            .iter()
            .find(|candidate| **candidate == kind)
            .map(|candidate| Self(*candidate))
            .ok_or_else(invalid)
    }
    pub fn as_str(self) -> &'static str { self.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_parses_and_unknown_is_rejected() {
        for kind in OWNER_WRITE_KINDS {
            assert_eq!(OwnerWriteKind::parse(kind).unwrap().as_str(), *kind);
        }
        assert!(OwnerWriteKind::parse("not_a_billing_write").is_err());
    }
}
