import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import type { SqlDatabase, SqlResult } from '@erpx/platform-runtime-server/public/runtime/types';
import { executeNativePlan } from '@erpx/platform-runtime-server/public/native-plan';
export { executeNativePlan } from '@erpx/platform-runtime-server/public/native-plan';

/**
 * Strict owner transport for the native People Payroll `command-plan` read route.
 *
 * The axum owner plans the exact statement for a registered read kind; this
 * bridge emits no SQL, accepts no SQL from a caller, and executes the returned
 * statement on the caller's already-open unit so the read observes uncommitted
 * effects in the caller's serializable transaction. Read kinds carry no
 * receipt/audit/outbox ledger. Missing configuration or any configured failure
 * fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

/** Read-kind ids shared with the Rust read registry in `native_read_sql.rs`. */
export const PEOPLE_PAYROLL_RD_RECORD_SUPPLEMENT_ROWS = 'people_payroll_rd_record_supplement_rows';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYEES = 'people_payroll_rd_expense_payees';
export const PEOPLE_PAYROLL_RD_EXPENSE_HISTORY = 'people_payroll_rd_expense_history';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_POLICY = 'people_payroll_rd_expense_ai_policy';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_DRAFTS = 'people_payroll_rd_expense_payment_drafts';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_SLIP_SETS = 'people_payroll_rd_expense_payment_slip_sets';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_CANCEL_IMAGE_TERMINAL = 'people_payroll_rd_expense_payment_cancel_image_terminal';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_LINK = 'people_payroll_rd_expense_payment_link';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_SLIP_PRESENCE = 'people_payroll_rd_expense_payment_slip_exists_v2';
export const PEOPLE_PAYROLL_RD_EXPENSE_BY_ID = 'people_payroll_rd_expense_by_id';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_CLAIM_CURRENT = 'people_payroll_rd_expense_attachments_claim_v2';
export const PEOPLE_PAYROLL_RD_EXPENSE_TREASURY_AUTHORITY = 'people_payroll_rd_expense_treasury_authority';
export const PEOPLE_PAYROLL_RD_EXPENSE_DRAFT_CLAIMANT = 'people_payroll_rd_expense_draft_claimant';
export const PEOPLE_PAYROLL_RD_EXPENSE_DRAFT_ENGAGEMENT = 'people_payroll_rd_expense_draft_engagement';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_CLAIM_LEGACY = 'people_payroll_rd_expense_attachments_claim_v1';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_PAYMENT_DRAFT = 'people_payroll_rd_expense_attachments_payment_draft';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_PAYMENT_BOUND = 'people_payroll_rd_expense_attachments_payment_bound';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_PAYMENT_LEGACY = 'people_payroll_rd_expense_attachments_payment_v1';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_RECEIPT_CURRENT = 'people_payroll_rd_expense_attachments_receipt_v2';
export const PEOPLE_PAYROLL_RD_EXPENSE_ATTACHMENTS_RECEIPT_LEGACY = 'people_payroll_rd_expense_attachments_receipt_v1';
export const PEOPLE_PAYROLL_RD_EXPENSE_CLAIM_LINK = 'people_payroll_rd_expense_claim_link';
export const PEOPLE_PAYROLL_RD_EXPENSE_CLAIM_LINK_DRAFT = 'people_payroll_rd_expense_claim_link_draft';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_SLIP_PRESENCE_LEGACY = 'people_payroll_rd_expense_payment_slip_exists_v1';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_CLAIM_INVOICE = 'people_payroll_rd_expense_payment_claim_invoice';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_CANCEL_IMAGE_CURRENT = 'people_payroll_rd_expense_payment_cancel_image_current';
export const PEOPLE_PAYROLL_RD_EXPENSE_AUDIT_ASSIGNMENT = 'people_payroll_rd_expense_audit_assignment';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_CLAIM = 'people_payroll_rd_expense_ai_claim';
export const PEOPLE_PAYROLL_RD_EXPENSE_LEGACY_TWO_COLUMN = 'people_payroll_rd_expense_legacy_two_column';
export const PEOPLE_PAYROLL_RD_LEAVE_BALANCE_EFFECT = 'people_payroll_rd_leave_balance_effect';
export const PEOPLE_PAYROLL_RD_PEOPLE_ACCESS_CUTOFF = 'people_payroll_rd_people_access_cutoff';
export const PEOPLE_PAYROLL_RD_EXEC_LIBRARY_ACCESS = 'people_payroll_rd_exec_library_access';
export const PEOPLE_PAYROLL_RD_EXEC_RECIPIENTS = 'people_payroll_rd_exec_recipients';
export const PEOPLE_PAYROLL_RD_EXEC_ACTIVE_SHARE = 'people_payroll_rd_exec_active_share';
export const PEOPLE_PAYROLL_RD_EXEC_OWNERSHIP_CANDIDATES = 'people_payroll_rd_exec_ownership_candidates';
export const PEOPLE_PAYROLL_RD_EXEC_ACTIVE_PERSON = 'people_payroll_rd_exec_active_person';
export const PEOPLE_PAYROLL_RD_LEAVE_PREVIEW_TYPE = 'people_payroll_rd_leave_preview_type';
export const PEOPLE_PAYROLL_RD_LEAVE_NORMALIZE_LEGACY = 'people_payroll_rd_leave_normalize_legacy';
export const PEOPLE_PAYROLL_RD_LEAVE_CALENDAR_EXISTS = 'people_payroll_rd_leave_calendar_exists';
export const PEOPLE_PAYROLL_RD_LEAVE_POLICY_VERSION_ROW = 'people_payroll_rd_leave_policy_version_row';
export const PEOPLE_PAYROLL_RD_EXPENSE_REROUTE_EFFECT = 'people_payroll_rd_expense_reroute_effect';
export const PEOPLE_PAYROLL_RD_EXPENSE_REROUTE_CLAIM = 'people_payroll_rd_expense_reroute_claim';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_DRAFT_PAYMENT = 'people_payroll_rd_expense_ai_draft_payment';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_PAYMENT = 'people_payroll_rd_expense_ai_payment';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_ACTOR = 'people_payroll_rd_expense_ai_actor';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_APPROVERS = 'people_payroll_rd_expense_ai_approvers';
export const PEOPLE_PAYROLL_RD_EXPENSE_PARTICIPANT = 'people_payroll_rd_expense_participant';
export const PEOPLE_PAYROLL_RD_EXPENSE_LEGACY_IDS = 'people_payroll_rd_expense_legacy_ids';
export const PEOPLE_PAYROLL_RD_EXPENSE_LEGACY_VERSION_ROW = 'people_payroll_rd_expense_legacy_version_row';
export const PEOPLE_PAYROLL_RD_EXPENSE_POSTING_MAPPING = 'people_payroll_rd_expense_posting_mapping';
export const PEOPLE_PAYROLL_RD_EXPENSE_CLAIM_JOURNAL = 'people_payroll_rd_expense_claim_journal';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_POLICY_VERSION = 'people_payroll_rd_expense_ai_policy_version';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_ACCOUNTS = 'people_payroll_rd_expense_ai_accounts';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_PERIODS = 'people_payroll_rd_expense_ai_periods';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_QUOTA = 'people_payroll_rd_expense_ai_quota';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENTS = 'people_payroll_rd_expense_payments';
export const PEOPLE_PAYROLL_RD_EXPENSE_ACCOUNTS = 'people_payroll_rd_expense_accounts';
export const PEOPLE_PAYROLL_RD_EXPENSE_OPEN_PERIODS = 'people_payroll_rd_expense_open_periods';
export const PEOPLE_PAYROLL_RD_ORG_ROSTER_EXIT_ENGAGEMENT_IDS = 'people_payroll_rd_org_roster_exit_engagement_ids';
export const PEOPLE_PAYROLL_RD_ORG_MONTHLY_PAY_GROUPS = 'people_payroll_rd_org_monthly_pay_groups';
export const PEOPLE_PAYROLL_RD_WORK_REPORT_PEOPLE = 'people_payroll_rd_work_report_people';
export const PEOPLE_PAYROLL_RD_FINAL_PAY_CANCELLATION_SCHEMA_AVAILABLE = 'people_payroll_rd_final_pay_cancellation_schema_available';
export const PEOPLE_PAYROLL_RD_FINAL_PAY_VALID = 'people_payroll_rd_final_pay_valid';
export const PEOPLE_PAYROLL_RD_PAYROLL_OTHER_SCHEMA_AVAILABLE = 'people_payroll_rd_payroll_other_schema_available';
export const PEOPLE_PAYROLL_RD_FLOW_ROUTING_PERSON_LEGAL_NAME = 'people_payroll_rd_flow_routing_person_legal_name';
export const PEOPLE_PAYROLL_RD_WORK_UI_HEAD_PLACEMENT = 'people_payroll_rd_work_ui_head_placement';
export const PEOPLE_PAYROLL_RD_ATTACHMENT_MIGRATION_PAYMENT_EXPORTS = 'people_payroll_rd_attachment_migration_payment_exports';
export const PEOPLE_PAYROLL_RD_ATTACHMENT_MIGRATION_PAYROLL_REVIEW_EXPORTS = 'people_payroll_rd_attachment_migration_payroll_review_exports';
export const PEOPLE_PAYROLL_RD_EXPENSE_PAYMENT_DRAFT_EXPENSE_ID = 'people_payroll_rd_expense_payment_draft_expense_id';
export const PEOPLE_PAYROLL_RD_LEAVE_LEGACY_EMPLOYEE = 'people_payroll_rd_leave_legacy_employee';
export const PEOPLE_PAYROLL_RD_PAYROLL_OPTIONS_GROUPS = 'people_payroll_rd_payroll_options_groups';
export const PEOPLE_PAYROLL_RD_PROJECT_WORKER_PERSON_USER = 'people_payroll_rd_project_worker_person_user';
export const PEOPLE_PAYROLL_RD_PAYROLL_ITEM_SOURCE_ROWS = 'people_payroll_rd_payroll_item_source_rows';
export const PEOPLE_PAYROLL_RD_EVALUATION_ENGAGEMENT_TIMEZONE = 'people_payroll_rd_evaluation_engagement_timezone';
export const PEOPLE_PAYROLL_RD_EVALUATION_PAY_BASIS_ROW = 'people_payroll_rd_evaluation_pay_basis_row';
export const PEOPLE_PAYROLL_RD_ROSTER_ASSIGNMENT_BY_ID = 'people_payroll_rd_roster_assignment_by_id';
export const PEOPLE_PAYROLL_RD_ROSTER_ASSIGNMENT_BY_SHIFT = 'people_payroll_rd_roster_assignment_by_shift';
export const PEOPLE_PAYROLL_RD_COMMAND_RECEIPT_PRIOR = 'people_payroll_rd_command_receipt_prior';
export const PEOPLE_PAYROLL_RD_ACTIVE_PAYEE = 'people_payroll_rd_active_payee';
export const PEOPLE_PAYROLL_RD_COUNTRY_PACKS = 'people_payroll_rd_country_packs';
export const PEOPLE_PAYROLL_RD_THAI_STATUTORY_EMPLOYEES = 'people_payroll_rd_thai_statutory_employees';
export const PEOPLE_PAYROLL_RD_PAYROLL_POSTING_ACCOUNT_MAPPINGS = 'people_payroll_rd_payroll_posting_account_mappings';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_DUPLICATE = 'people_payroll_rd_payment_batch_duplicate';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_SOURCE = 'people_payroll_rd_payment_batch_source';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_POSTED = 'people_payroll_rd_payment_batch_posted';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_RETRY = 'people_payroll_rd_payment_batch_retry';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_FAILED_COUNT = 'people_payroll_rd_payment_batch_failed_count';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_APPROVE = 'people_payroll_rd_payment_batch_approve';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_EXPORT = 'people_payroll_rd_payment_batch_export';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_EXPORT_ITEMS = 'people_payroll_rd_payment_batch_export_items';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_EXPORT_POSTED = 'people_payroll_rd_payment_batch_export_posted';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_CONFIRM = 'people_payroll_rd_payment_batch_confirm';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_CONFIRM_ITEMS = 'people_payroll_rd_payment_batch_confirm_items';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_CONFIRM_ITEM = 'people_payroll_rd_payment_batch_confirm_item';
export const PEOPLE_PAYROLL_RD_PAYMENT_BATCH_FILE = 'people_payroll_rd_payment_batch_file';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACCRUAL_RUN = 'people_payroll_rd_payroll_accrual_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACCRUAL_ITEMS = 'people_payroll_rd_payroll_accrual_items';
export const PEOPLE_PAYROLL_RD_PAYROLL_APPROVE_RUN = 'people_payroll_rd_payroll_approve_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_CORRECTION_RUN = 'people_payroll_rd_payroll_correction_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_CORRECTION_DETAIL = 'people_payroll_rd_payroll_correction_detail';
export const PEOPLE_PAYROLL_RD_PAYROLL_EXPORT_RUN = 'people_payroll_rd_payroll_export_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_EXPORT_EXISTING = 'people_payroll_rd_payroll_export_existing';
export const PEOPLE_PAYROLL_RD_PAYROLL_REVIEW_ITEMS = 'people_payroll_rd_payroll_review_items';
export const PEOPLE_PAYROLL_RD_PAYROLL_REVIEW_FILE = 'people_payroll_rd_payroll_review_file';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_EVIDENCE_ENGAGEMENTS = 'people_payroll_rd_payroll_cost_evidence_engagements';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_CURRENT = 'people_payroll_rd_payroll_source_current';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_GROUP = 'people_payroll_rd_payroll_source_group';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_ENGAGEMENT = 'people_payroll_rd_payroll_source_engagement';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_FRESH_RUN = 'people_payroll_rd_payroll_source_fresh_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_GUARDS_RUN = 'people_payroll_rd_payroll_source_guards_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_RUN = 'people_payroll_rd_payroll_readiness_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_TODAY = 'people_payroll_rd_payroll_readiness_today';
export const PEOPLE_PAYROLL_RD_PAYROLL_SUBMIT_REVIEW_RUN = 'people_payroll_rd_payroll_submit_review_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_SCHEDULE_GROUP = 'people_payroll_rd_payroll_schedule_group';
export const PEOPLE_PAYROLL_RD_PAYROLL_SCHEDULE_EXISTING = 'people_payroll_rd_payroll_schedule_existing';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_EMPLOYEES = 'people_payroll_rd_payroll_readiness_employees';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_CONTRACTORS = 'people_payroll_rd_payroll_readiness_contractors';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_PENDING_TIME = 'people_payroll_rd_payroll_readiness_pending_time';
export const PEOPLE_PAYROLL_RD_EVALUATION_DEFINITIONS = 'people_payroll_rd_evaluation_definitions';
export const PEOPLE_PAYROLL_RD_EVALUATION_ASSESSMENTS = 'people_payroll_rd_evaluation_assessments';
export const PEOPLE_PAYROLL_RD_EVALUATION_EVIDENCE_PROJECTION = 'people_payroll_rd_evaluation_evidence_projection';
export const PEOPLE_PAYROLL_RD_EVALUATION_DETAIL_EVIDENCE = 'people_payroll_rd_evaluation_detail_evidence';
export const PEOPLE_PAYROLL_RD_EVALUATION_DETAIL_HISTORY = 'people_payroll_rd_evaluation_detail_history';
export const PEOPLE_PAYROLL_RD_EVALUATION_DETAIL_SALARY = 'people_payroll_rd_evaluation_detail_salary';
export const PEOPLE_PAYROLL_RD_EVALUATION_EVIDENCE_BY_ID = 'people_payroll_rd_evaluation_evidence_by_id';
export const PEOPLE_PAYROLL_RD_EVALUATION_ENGAGEMENT = 'people_payroll_rd_evaluation_engagement';
export const PEOPLE_PAYROLL_RD_EVALUATION_LAST_RUN = 'people_payroll_rd_evaluation_last_run';
export const PEOPLE_PAYROLL_RD_EVALUATION_COMPENSATION_DRAFT = 'people_payroll_rd_evaluation_compensation_draft';
export const PEOPLE_PAYROLL_RD_EVALUATION_COMPENSATION_DRAFT_BY_ID = 'people_payroll_rd_evaluation_compensation_draft_by_id';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_EVIDENCE_ASSIGNMENTS = 'people_payroll_rd_payroll_cost_evidence_assignments';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_EVIDENCE_TIME = 'people_payroll_rd_payroll_cost_evidence_time';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_COMPENSATION = 'people_payroll_rd_payroll_source_compensation';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_ENTRIES = 'people_payroll_rd_payroll_source_entries';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_COST_ASSIGNMENTS = 'people_payroll_rd_payroll_source_cost_assignments';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_HANDOFFS = 'people_payroll_rd_payroll_source_handoffs';
export const PEOPLE_PAYROLL_RD_PAYROLL_SOURCE_ADVANCES = 'people_payroll_rd_payroll_source_advances';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_MISSING = 'people_payroll_rd_payroll_readiness_missing';
export const PEOPLE_PAYROLL_RD_PAYROLL_READINESS_MISSING_OVERTIME = 'people_payroll_rd_payroll_readiness_missing_overtime';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_ENGAGEMENT = 'people_payroll_rd_payroll_cost_engagement';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_ASSIGNMENTS = 'people_payroll_rd_payroll_cost_assignments';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_ASSIGNMENT_DETAIL = 'people_payroll_rd_payroll_cost_assignment_detail';
export const PEOPLE_PAYROLL_RD_PAYROLL_COST_HISTORY = 'people_payroll_rd_payroll_cost_history';
export const PEOPLE_PAYROLL_RD_PAYROLL_COMMAND_RECEIPT = 'people_payroll_rd_payroll_command_receipt';
export const PEOPLE_PAYROLL_RD_PAYROLL_PERSON_COMPENSATION = 'people_payroll_rd_payroll_person_compensation';
export const PEOPLE_PAYROLL_RD_PAYROLL_PERSON_REVISIONS = 'people_payroll_rd_payroll_person_revisions';
export const PEOPLE_PAYROLL_RD_PAYROLL_COUNTRY_PACK = 'people_payroll_rd_payroll_country_pack';
export const PEOPLE_PAYROLL_RD_PAYROLL_POST_RUN = 'people_payroll_rd_payroll_post_run';
export const PEOPLE_PAYROLL_RD_PAYROLL_FINAL_PAY_TASK = 'people_payroll_rd_payroll_final_pay_task';
export const PEOPLE_PAYROLL_RD_PAYROLL_RECOMMENDED_PAY = 'people_payroll_rd_payroll_recommended_pay';
export const PEOPLE_PAYROLL_RD_PAYROLL_RECOMMENDED_LEAVE = 'people_payroll_rd_payroll_recommended_leave';
export const PEOPLE_PAYROLL_RD_PAYROLL_LEAVE_ASSIGNMENT = 'people_payroll_rd_payroll_leave_assignment';
export const PEOPLE_PAYROLL_RD_PAYROLL_PERSON_ENGAGEMENT = 'people_payroll_rd_payroll_person_engagement';
export const PEOPLE_PAYROLL_RD_PAYROLL_ENGAGEMENT_SCOPED = 'people_payroll_rd_payroll_engagement_scoped';
export const PEOPLE_PAYROLL_RD_PAYROLL_COMPENSATION_DRAFT = 'people_payroll_rd_payroll_compensation_draft';
export const PEOPLE_PAYROLL_RD_PAYROLL_COMPENSATION_SCOPED = 'people_payroll_rd_payroll_compensation_scoped';
export const PEOPLE_PAYROLL_RD_PAYROLL_ENGAGEMENT_USER_SCOPED = 'people_payroll_rd_payroll_engagement_user_scoped';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACTIVE_ENGAGEMENT_USER_SCOPED = 'people_payroll_rd_payroll_active_engagement_user_scoped';
export const PEOPLE_PAYROLL_RD_PAYROLL_ADVANCE_REQUEST_ENGAGEMENT = 'people_payroll_rd_payroll_advance_request_engagement';
export const PEOPLE_PAYROLL_RD_PAYROLL_ADVANCE_ROW = 'people_payroll_rd_payroll_advance_row';
export const PEOPLE_PAYROLL_RD_PAYROLL_ADVANCE_PAGE_ROWS_PRIV = 'people_payroll_rd_payroll_advance_page_rows_priv';
export const PEOPLE_PAYROLL_RD_PAYROLL_ADVANCE_PAGE_ROWS_OWN = 'people_payroll_rd_payroll_advance_page_rows_own';
export const PEOPLE_PAYROLL_RD_PAYROLL_ADVANCE_OPTIONS_PRIV = 'people_payroll_rd_payroll_advance_options_priv';
export const PEOPLE_PAYROLL_RD_PAYROLL_ADVANCE_OPTIONS_OWN = 'people_payroll_rd_payroll_advance_options_own';
export const PEOPLE_PAYROLL_RD_PAYROLL_CALC_COMPENSATION = 'people_payroll_rd_payroll_calc_compensation';
export const PEOPLE_PAYROLL_RD_PAYROLL_CALC_TIME = 'people_payroll_rd_payroll_calc_time';
export const PEOPLE_PAYROLL_RD_PAYROLL_CALC_HANDOFFS = 'people_payroll_rd_payroll_calc_handoffs';
export const PEOPLE_PAYROLL_RD_PAYROLL_CALC_COST_ASSIGNMENTS = 'people_payroll_rd_payroll_calc_cost_assignments';
export const PEOPLE_PAYROLL_RD_PAYROLL_CALC_ADVANCE_REPAYMENTS = 'people_payroll_rd_payroll_calc_advance_repayments';
export const PEOPLE_PAYROLL_RD_PAYROLL_RUNS_OPEN_COUNT = 'people_payroll_rd_payroll_runs_open_count';
export const PEOPLE_PAYROLL_RD_PAYROLL_TIME_ENTRY_SCOPED = 'people_payroll_rd_payroll_time_entry_scoped';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACCOUNT_MAPPING_APPROVED = 'people_payroll_rd_payroll_account_mapping_approved';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACCOUNT_MAPPING_APPROVED_ID = 'people_payroll_rd_payroll_account_mapping_approved_id';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACTIVE_PAY_GROUP = 'people_payroll_rd_payroll_active_pay_group';
export const PEOPLE_PAYROLL_RD_PAYROLL_ACCOUNT_MAPPING_ROW = 'people_payroll_rd_payroll_account_mapping_row';
export const PEOPLE_PAYROLL_RD_PAYROLL_SUMMARY_PEOPLE = 'people_payroll_rd_payroll_summary_people';
export const PEOPLE_PAYROLL_RD_PAYROLL_SUMMARY_ACTIVE = 'people_payroll_rd_payroll_summary_active';
export const PEOPLE_PAYROLL_RD_PAYROLL_SUMMARY_CONTRACTOR = 'people_payroll_rd_payroll_summary_contractor';
export const PEOPLE_PAYROLL_RD_PAYROLL_SUMMARY_PENDING_LEAVE = 'people_payroll_rd_payroll_summary_pending_leave';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_POSITION_TASK = 'people_payroll_rd_lifecycle_position_task';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_ACTIVE_CASE = 'people_payroll_rd_lifecycle_active_case';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_LEGACY_CASE_ROW = 'people_payroll_rd_lifecycle_legacy_case_row';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_ACCESS_PACKAGES = 'people_payroll_rd_lifecycle_access_packages';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_SETTINGS = 'people_payroll_rd_lifecycle_settings';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_ACTIVE_PEOPLE = 'people_payroll_rd_lifecycle_active_people';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PACKAGE_ENGAGEMENTS = 'people_payroll_rd_lifecycle_package_engagements';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_ROSTER = 'people_payroll_rd_lifecycle_roster';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PACKAGE_REVISIONS = 'people_payroll_rd_lifecycle_package_revisions';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PACKAGE_ROW = 'people_payroll_rd_lifecycle_package_row';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_ENGAGEMENT_PERSON = 'people_payroll_rd_lifecycle_engagement_person';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_REVISION_DEFINITION = 'people_payroll_rd_lifecycle_revision_definition';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ROW = 'people_payroll_rd_lifecycle_case_row';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_POSITION_PACKAGE = 'people_payroll_rd_lifecycle_position_package';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_SETTINGS_DEFINITION = 'people_payroll_rd_lifecycle_settings_definition';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_MANAGER_USER = 'people_payroll_rd_lifecycle_manager_user';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_ENGAGEMENT_STATUS = 'people_payroll_rd_lifecycle_engagement_status';
export const PEOPLE_PAYROLL_RD_ADJ_ORIGINAL_RUN = 'people_payroll_rd_adj_original_run';
export const PEOPLE_PAYROLL_RD_ADJ_ORIGINAL_ITEM = 'people_payroll_rd_adj_original_item';
export const PEOPLE_PAYROLL_RD_ADJ_ORIGINAL_SLIPS = 'people_payroll_rd_adj_original_slips';
export const PEOPLE_PAYROLL_RD_ADJ_EDIT_ROW = 'people_payroll_rd_adj_edit_row';
export const PEOPLE_PAYROLL_RD_ADJ_PANEL_RUN = 'people_payroll_rd_adj_panel_run';
export const PEOPLE_PAYROLL_RD_ADJ_PANEL_REVISIONS = 'people_payroll_rd_adj_panel_revisions';
export const PEOPLE_PAYROLL_RD_ROSTER_WEEK = 'people_payroll_rd_roster_week';
export const PEOPLE_PAYROLL_RD_ROSTER_SHIFT = 'people_payroll_rd_roster_shift';
export const PEOPLE_PAYROLL_RD_ROSTER_CAPACITY = 'people_payroll_rd_roster_capacity';
export const PEOPLE_PAYROLL_RD_ROSTER_NOTICE = 'people_payroll_rd_roster_notice';
export const PEOPLE_PAYROLL_RD_ROSTER_REQUEST = 'people_payroll_rd_roster_request';
export const PEOPLE_PAYROLL_RD_ROSTER_PARTICIPANTS = 'people_payroll_rd_roster_participants';
export const PEOPLE_PAYROLL_RD_ROSTER_TEMPLATE = 'people_payroll_rd_roster_template';
export const PEOPLE_PAYROLL_RD_ROSTER_TIMEZONE = 'people_payroll_rd_roster_timezone';
export const PEOPLE_PAYROLL_RD_ROSTER_WEEK_EXISTS = 'people_payroll_rd_roster_week_exists';
export const PEOPLE_PAYROLL_RD_ROSTER_TEMPLATE_ACTIVE = 'people_payroll_rd_roster_template_active';
export const PEOPLE_PAYROLL_RD_ROSTER_TIMES = 'people_payroll_rd_roster_times';
export const PEOPLE_PAYROLL_RD_ROSTER_ISSUE_TIME = 'people_payroll_rd_roster_issue_time';
export const PEOPLE_PAYROLL_RD_ROSTER_LEAVE_ISSUE = 'people_payroll_rd_roster_leave_issue';
export const PEOPLE_PAYROLL_RD_ROSTER_OVERLAP_ISSUE = 'people_payroll_rd_roster_overlap_issue';
export const PEOPLE_PAYROLL_RD_ROSTER_SHIFTS_ACTIVE_ORDER = 'people_payroll_rd_roster_shifts_active_order';
export const PEOPLE_PAYROLL_RD_ROSTER_SHIFTS_ACTIVE = 'people_payroll_rd_roster_shifts_active';
export const PEOPLE_PAYROLL_RD_ROSTER_REQUEST_PENDING = 'people_payroll_rd_roster_request_pending';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_WEEKS = 'people_payroll_rd_roster_data_weeks';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_SHIFTS = 'people_payroll_rd_roster_data_shifts';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_ASSIGNMENTS = 'people_payroll_rd_roster_data_assignments';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_TEMPLATES = 'people_payroll_rd_roster_data_templates';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_REQUESTS = 'people_payroll_rd_roster_data_requests';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_ASSIGNMENT = 'people_payroll_rd_roster_data_assignment';
export const PEOPLE_PAYROLL_RD_ROSTER_DATA_HISTORY = 'people_payroll_rd_roster_data_history';
export const PEOPLE_PAYROLL_RD_ADJ_INPUTS_ROW = 'people_payroll_rd_adj_inputs_row';
export const PEOPLE_PAYROLL_RD_ADJ_PRIOR_ADJUSTMENTS = 'people_payroll_rd_adj_prior_adjustments';
export const PEOPLE_PAYROLL_RD_ADJ_SOURCE_FRESH_ROW = 'people_payroll_rd_adj_source_fresh_row';
export const PEOPLE_PAYROLL_RD_ADJ_PANEL_ADJUSTMENTS = 'people_payroll_rd_adj_panel_adjustments';
export const PEOPLE_PAYROLL_RD_ADJ_PANEL_SOURCE = 'people_payroll_rd_adj_panel_source';
export const PEOPLE_PAYROLL_RD_ADJ_PANEL_TIME_OPTIONS = 'people_payroll_rd_adj_panel_time_options';
export const PEOPLE_PAYROLL_RD_ADJ_TIME_SOURCES = 'people_payroll_rd_adj_time_sources';
export const PEOPLE_PAYROLL_RD_ADJ_INPUTS_ENGAGEMENT = 'people_payroll_rd_adj_inputs_engagement';
export const PEOPLE_PAYROLL_RD_EVAL_WORKSPACE_WAGES = 'people_payroll_rd_eval_workspace_wages';
export const PEOPLE_PAYROLL_RD_EVAL_DETAIL_SALARY = 'people_payroll_rd_eval_detail_salary';
export const PEOPLE_PAYROLL_RD_EVAL_DRAFT_WAGES = 'people_payroll_rd_eval_draft_wages';
export const PEOPLE_PAYROLL_RD_DEPARTMENT_OVERRIDE_APPROVER_NAME = 'people_payroll_rd_department_override_approver_name';
export const PEOPLE_PAYROLL_RD_PAY_GROUP_IMAGE = 'people_payroll_rd_pay_group_image';
export const PEOPLE_PAYROLL_RD_PROJECT_WORKER_ENGAGEMENT = 'people_payroll_rd_project_worker_engagement';
export const PEOPLE_PAYROLL_RD_LEAVE_TYPE_ID_COMPANY_EXISTS = 'people_payroll_rd_leave_type_id_company_exists';
export const PEOPLE_PAYROLL_RD_HR_ENGAGEMENT_ID_COMPANY_EXISTS = 'people_payroll_rd_hr_engagement_id_company_exists';
export const PEOPLE_PAYROLL_RD_IAM_REVIEW_BY_ID = 'people_payroll_rd_iam_review_by_id';
export const PEOPLE_PAYROLL_RD_EXPENSE_DECISIONS = 'people_payroll_rd_expense_decisions';
export const PEOPLE_PAYROLL_RD_EXPENSE_PEOPLE_OPTIONS = 'people_payroll_rd_expense_people_options';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSALS = 'people_payroll_rd_expense_ai_proposals';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_EXISTING = 'people_payroll_rd_expense_ai_existing';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_PROPOSAL_ROW = 'people_payroll_rd_expense_ai_proposal_row';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_LEASE = 'people_payroll_rd_expense_ai_lease';
export const PEOPLE_PAYROLL_RD_EXPENSE_AI_QUEUED = 'people_payroll_rd_expense_ai_queued';
export const PEOPLE_PAYROLL_RD_TECH_APPLICATIONS = 'people_payroll_rd_tech_applications';
export const PEOPLE_PAYROLL_RD_TECH_ACTIVE_APPLICATIONS = 'people_payroll_rd_tech_active_applications';
export const PEOPLE_PAYROLL_RD_TECH_ENGAGEMENT = 'people_payroll_rd_tech_engagement';
export const PEOPLE_PAYROLL_RD_TECH_RESTORATION_PLACEMENT = 'people_payroll_rd_tech_restoration_placement';
export const PEOPLE_PAYROLL_RD_TECH_POSITION_PACKAGE = 'people_payroll_rd_tech_position_package';
export const PEOPLE_PAYROLL_RD_TECH_PACKAGE_REVISION = 'people_payroll_rd_tech_package_revision';
export const PEOPLE_PAYROLL_RD_TECH_PERSON_IN_PROGRESS = 'people_payroll_rd_tech_person_in_progress';
export const PEOPLE_PAYROLL_RD_TECH_REVIEWER_IS_PERSON = 'people_payroll_rd_tech_reviewer_is_person';
export const PEOPLE_PAYROLL_RD_TECH_GRANT_USER_IS_PERSON = 'people_payroll_rd_tech_grant_user_is_person';
export const PEOPLE_PAYROLL_RD_TECH_DUE_OPERATIONS = 'people_payroll_rd_tech_due_operations';
export const PEOPLE_PAYROLL_RD_TECH_RESTORED_PLACEMENT = 'people_payroll_rd_tech_restored_placement';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_JOB_SAVED = 'people_payroll_rd_lifecycle_job_saved';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_COMPENSATION_EXISTS = 'people_payroll_rd_lifecycle_compensation_exists';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PRIOR_POLICY = 'people_payroll_rd_lifecycle_prior_policy';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_ACTIVE = 'people_payroll_rd_lifecycle_case_active';
export const PEOPLE_PAYROLL_RD_THAI_PAYROLL_PROFILE = 'people_payroll_rd_thai_payroll_profile';
export const PEOPLE_PAYROLL_RD_THAI_PAYROLL_PRIOR_ITEMS = 'people_payroll_rd_thai_payroll_prior_items';
export const PEOPLE_PAYROLL_RD_OVERTIME_ELIGIBILITY = 'people_payroll_rd_overtime_eligibility';
export const PEOPLE_PAYROLL_RD_OVERTIME_PREVIEW_TIME = 'people_payroll_rd_overtime_preview_time';
export const PEOPLE_PAYROLL_RD_OVERTIME_OVERLAP = 'people_payroll_rd_overtime_overlap';
export const PEOPLE_PAYROLL_RD_OVERTIME_ROSTER_SHIFT_EFFECT = 'people_payroll_rd_overtime_roster_shift_effect';
export const PEOPLE_PAYROLL_RD_OVERTIME_REVIEWER = 'people_payroll_rd_overtime_reviewer';
export const PEOPLE_PAYROLL_RD_OVERTIME_RECORD = 'people_payroll_rd_overtime_record';
export const PEOPLE_PAYROLL_RD_OVERTIME_TIME_CONFLICT = 'people_payroll_rd_overtime_time_conflict';
export const PEOPLE_PAYROLL_RD_PAYROLL_PENDING_TIME_COUNT = 'people_payroll_rd_payroll_pending_time_count';
export const PEOPLE_PAYROLL_RD_PAYROLL_CONTRACTOR_COUNT = 'people_payroll_rd_payroll_contractor_count';
export const PEOPLE_PAYROLL_RD_RECOVERY_REQUEST_EMPLOYEE = 'people_payroll_rd_recovery_request_employee';
export const PEOPLE_PAYROLL_RD_RECOVERY_REQUEST_PAID = 'people_payroll_rd_recovery_request_paid';
export const PEOPLE_PAYROLL_RD_RECOVERY_CONSENT_NAME = 'people_payroll_rd_recovery_consent_name';
export const PEOPLE_PAYROLL_RD_RECOVERY_RECOGNIZE_MAPPING = 'people_payroll_rd_recovery_recognize_mapping';
export const PEOPLE_PAYROLL_RD_DRAIN_SCHEDULED_ENGAGEMENTS = 'people_payroll_rd_drain_scheduled_engagements';
export const PEOPLE_PAYROLL_RD_DRAIN_SCHEDULED_INCOMPLETE = 'people_payroll_rd_drain_scheduled_incomplete';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PREPARATION_TASKS = 'people_payroll_rd_lifecycle_preparation_tasks';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PREPARATION_TASKS_DIRECTORY = 'people_payroll_rd_lifecycle_preparation_tasks_directory';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PUBLISHED_PACKAGE = 'people_payroll_rd_lifecycle_published_package';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_POSITION_ENGAGEMENTS = 'people_payroll_rd_lifecycle_position_engagements';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_REVISION_BY_KEY = 'people_payroll_rd_lifecycle_revision_by_key';
export const PEOPLE_PAYROLL_RD_RECOVERY_ROW = 'people_payroll_rd_recovery_row';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_GRANT_UNASSIGNED = 'people_payroll_rd_lifecycle_grant_unassigned';
export const PEOPLE_PAYROLL_RD_EVALUATION_DEFINITION_HISTORY = 'people_payroll_rd_evaluation_definition_history';
export const PEOPLE_PAYROLL_RD_EVALUATION_DEFINITION_CURRENT = 'people_payroll_rd_evaluation_definition_current';
export const PEOPLE_PAYROLL_RD_EVALUATION_ASSESSMENT = 'people_payroll_rd_evaluation_assessment';
export const PEOPLE_PAYROLL_RD_HOLDING_TEMPLATES_ADOPTED = 'people_payroll_rd_holding_templates_adopted';
export const PEOPLE_PAYROLL_RD_HOLDING_TEMPLATE = 'people_payroll_rd_holding_template';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_CASE_SOURCE_IMAGE = 'people_payroll_rd_lifecycle_case_source_image';
export const PEOPLE_PAYROLL_RD_HIRE_MATCHES = 'people_payroll_rd_hire_matches';
export const PEOPLE_PAYROLL_RD_THAI_PROFILES_OPTIONAL = 'people_payroll_rd_thai_profiles_optional';
export const PEOPLE_PAYROLL_RD_THAI_PROFILES_EFFECTIVE = 'people_payroll_rd_thai_profiles_effective';
export const PEOPLE_PAYROLL_RD_RECOVERY_PAGE_ALL = 'people_payroll_rd_recovery_page_all';
export const PEOPLE_PAYROLL_RD_RECOVERY_PAGE_OWN = 'people_payroll_rd_recovery_page_own';
export const PEOPLE_PAYROLL_RD_LIFECYCLE_PAYROLL_DATE = 'people_payroll_rd_lifecycle_payroll_date';
export const PEOPLE_PAYROLL_RD_HR_HOLIDAYS = 'people_payroll_rd_hr_holidays';
export const PEOPLE_PAYROLL_RD_HR_ASSIGNMENTS = 'people_payroll_rd_hr_assignments';
export const PEOPLE_PAYROLL_RD_HR_FUTURE_LEAVES = 'people_payroll_rd_hr_future_leaves';
export const PEOPLE_PAYROLL_RD_HR_ACTIVE_POLICIES = 'people_payroll_rd_hr_active_policies';
export const PEOPLE_PAYROLL_RD_HR_ACTIVE_CALENDARS = 'people_payroll_rd_hr_active_calendars';
export const PEOPLE_PAYROLL_RD_PROJECT_PEOPLE = 'people_payroll_rd_project_people';
export const PEOPLE_PAYROLL_RD_PROJECT_ENGAGEMENTS = 'people_payroll_rd_project_engagements';
export const PEOPLE_PAYROLL_RD_PROJECT_ACTIVE_SOURCES = 'people_payroll_rd_project_active_sources';
export const PEOPLE_PAYROLL_RD_IAM_CASE_IMAGE = 'people_payroll_rd_iam_case_image';
export const PEOPLE_PAYROLL_RD_IAM_CASE_GRANTS = 'people_payroll_rd_iam_case_grants';
export const PEOPLE_PAYROLL_RD_IAM_PACKAGE_REVISIONS = 'people_payroll_rd_iam_package_revisions';
export const PEOPLE_PAYROLL_RD_TECH_VERIFIED_USERS = 'people_payroll_rd_tech_verified_users';
export const PEOPLE_PAYROLL_RD_ORG_DEPARTMENT_POWER_KINDS = 'people_payroll_rd_org_department_power_kinds';
export const PEOPLE_PAYROLL_RD_ORG_AUTHORITY_PEOPLE = 'people_payroll_rd_org_authority_people';
export const PEOPLE_PAYROLL_RD_ORG_CHANNEL_MEMBER = 'people_payroll_rd_org_channel_member';
export const PEOPLE_PAYROLL_RD_ORG_ACTIVE_ENGAGEMENT_DEPARTMENT = 'people_payroll_rd_org_active_engagement_department';
export const PEOPLE_PAYROLL_RD_ORG_ACTIVE_ENGAGEMENT_COUNT_SCOPE = 'people_payroll_rd_org_active_engagement_count_scope';
export const PEOPLE_PAYROLL_RD_ORG_PAYROLL_PEOPLE_ROWS = 'people_payroll_rd_org_payroll_people_rows';
export const PEOPLE_PAYROLL_RD_ORG_DIRECTORY_PERSON = 'people_payroll_rd_org_directory_person';
export const PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGES_BY_PACKAGE = 'people_payroll_rd_org_position_packages_by_package';
export const PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGES_BY_POSITION = 'people_payroll_rd_org_position_packages_by_position';
export const PEOPLE_PAYROLL_RD_ORG_MANAGER_LEVEL_PROBE = 'people_payroll_rd_org_manager_level_probe';
export const PEOPLE_PAYROLL_RD_ORG_LEVEL_POLICY = 'people_payroll_rd_org_level_policy';
export const PEOPLE_PAYROLL_RD_ORG_ROSTER_ESCALATION_DEPARTMENTS = 'people_payroll_rd_org_roster_escalation_departments';
export const PEOPLE_PAYROLL_RD_ORG_LEAVE_DEFAULT_CATALOG = 'people_payroll_rd_org_leave_default_catalog';
export const PEOPLE_PAYROLL_RD_IAM_PERSON_COMPANY_USER = 'people_payroll_rd_iam_person_company_user';
export const PEOPLE_PAYROLL_RD_ORG_AUTHORITY_SEAT_OVERVIEW = 'people_payroll_rd_org_authority_seat_overview';
export const PEOPLE_PAYROLL_RD_ORG_ENGAGEMENT_ACTIVE_LEVEL_ABSENT = 'people_payroll_rd_org_engagement_active_level_absent';
export const PEOPLE_PAYROLL_RD_ORG_POSITION_PACKAGE_BY_POSITION = 'people_payroll_rd_org_position_package_by_position';
export const PEOPLE_PAYROLL_RD_ORG_MANAGER_LEVEL_COMPARE = 'people_payroll_rd_org_manager_level_compare';
export const PEOPLE_PAYROLL_RD_ORG_LEVEL_POLICY_VERSION = 'people_payroll_rd_org_level_policy_version';
export const PEOPLE_PAYROLL_RD_ORG_ROSTER_NOTIFY_MANAGERS = 'people_payroll_rd_org_roster_notify_managers';
export const PEOPLE_PAYROLL_RD_ORG_ACTIVE_RESERVATION_DEPARTMENT = 'people_payroll_rd_org_active_reservation_department';
export const PEOPLE_PAYROLL_RD_IAM_SERVICE_PEOPLE_SCOPE = 'people_payroll_rd_iam_service_people_scope';
export const PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CASES_HR = 'people_payroll_rd_iam_lifecycle_cases_hr';
export const PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CASES_RESTRICTED = 'people_payroll_rd_iam_lifecycle_cases_restricted';
export const PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_PREPARATION = 'people_payroll_rd_iam_lifecycle_preparation';
export const PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_CLEARANCE_OWNERS = 'people_payroll_rd_iam_lifecycle_clearance_owners';
export const PEOPLE_PAYROLL_RD_IAM_LIFECYCLE_LINKED_ACCOUNTS = 'people_payroll_rd_iam_lifecycle_linked_accounts';
export const PEOPLE_PAYROLL_RD_EXEC_REPORT_ACCESS = 'people_payroll_rd_exec_report_access';
export const PEOPLE_PAYROLL_RD_EXEC_PREVIEW_ASSIGNMENT = 'people_payroll_rd_exec_preview_assignment';
export const PEOPLE_PAYROLL_RD_IAM_ACCESS_PACKAGE = 'people_payroll_rd_iam_access_package';
export const PEOPLE_PAYROLL_RD_IAM_ORG_POSITION = 'people_payroll_rd_iam_org_position';
export const PEOPLE_PAYROLL_RD_IAM_POSITION_PACKAGE = 'people_payroll_rd_iam_position_package';
export const PEOPLE_PAYROLL_RD_IAM_CASE_KIND_COMPANY = 'people_payroll_rd_iam_case_kind_company';
export const PEOPLE_PAYROLL_RD_IAM_CASE_KIND_ID = 'people_payroll_rd_iam_case_kind_id';
export const PEOPLE_PAYROLL_RD_IAM_ASSIGNMENT_ACTIVE = 'people_payroll_rd_iam_assignment_active';
export const PEOPLE_PAYROLL_RD_BENEFIT_ACTIVE_PERSON = 'people_payroll_rd_benefit_active_person';
export const PEOPLE_PAYROLL_RD_BENEFIT_SOURCE_WITNESS = 'people_payroll_rd_benefit_source_witness';
export const PEOPLE_PAYROLL_RD_BENEFIT_READ_IMAGE = 'people_payroll_rd_benefit_read_image';
export const PEOPLE_PAYROLL_RD_ATTACH_PERSON_BRANCH = 'people_payroll_rd_attach_person_branch';
export const PEOPLE_PAYROLL_RD_ATTACH_CASE_SCOPE = 'people_payroll_rd_attach_case_scope';
export const PEOPLE_PAYROLL_RD_ATTACH_TASK_SCOPE = 'people_payroll_rd_attach_task_scope';
export const PEOPLE_PAYROLL_RD_ATTACH_ADVANCE_SCOPE = 'people_payroll_rd_attach_advance_scope';
export const PEOPLE_PAYROLL_RD_ATTACH_FINAL_PAY_SCOPE = 'people_payroll_rd_attach_final_pay_scope';
export const PEOPLE_PAYROLL_RD_PERSON_LEGAL_NAME = 'people_payroll_rd_person_legal_name';
export const PEOPLE_PAYROLL_RD_PERSON_EMAIL_LINKED = 'people_payroll_rd_person_email_linked';
export const PEOPLE_PAYROLL_RD_HIRE_PAY_GROUP = 'people_payroll_rd_hire_pay_group';
export const PEOPLE_PAYROLL_RD_HIRE_PERSON = 'people_payroll_rd_hire_person';
export const PEOPLE_PAYROLL_RD_TECH_ACCESS_CUTOFF = 'people_payroll_rd_tech_access_cutoff';
export const PEOPLE_PAYROLL_RD_TECH_EFFECTIVE_CUTOFF = 'people_payroll_rd_tech_effective_cutoff';
export const PEOPLE_PAYROLL_RD_RETIREMENT_TASKS = 'people_payroll_rd_retirement_tasks';
export const PEOPLE_PAYROLL_RD_RETIREMENT_CASE_ROW = 'people_payroll_rd_retirement_case_row';
export const PEOPLE_PAYROLL_RD_RETIREMENT_CASE_TASKS = 'people_payroll_rd_retirement_case_tasks';
export const PEOPLE_PAYROLL_RD_RETIREMENT_FINAL_PAYS = 'people_payroll_rd_retirement_final_pays';
export const PEOPLE_PAYROLL_RD_RETIREMENT_FINAL_PAY_OPTIONS = 'people_payroll_rd_retirement_final_pay_options';
export const PEOPLE_PAYROLL_RD_RETIREMENT_ACCESS_ENDED = 'people_payroll_rd_retirement_access_ended';
export const PEOPLE_PAYROLL_RD_RETIREMENT_COUNTRY_PACKS = 'people_payroll_rd_retirement_country_packs';
export const PEOPLE_PAYROLL_RD_ORGANIZATION_DRAFT_LIFECYCLE_CASES = 'people_payroll_rd_organization_draft_lifecycle_cases';
export const PEOPLE_PAYROLL_RD_PLACEMENT_CURRENT_EMPLOYEES = 'people_payroll_rd_placement_current_employees';
export const PEOPLE_PAYROLL_RD_PEOPLE_ACCESS_PEOPLE = 'people_payroll_rd_people_access_people';

const unavailable = (): never => {
  throw new ApiError(503, 'PEOPLE_PAYROLL_NATIVE_READ_UNAVAILABLE', 'The native People Payroll read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_PEOPLE_PAYROLL_CONFIG;
  if (!raw) return unavailable();
  let value: unknown;
  try { value = JSON.parse(raw); } catch { return unavailable(); }
  if (!record(value) || typeof value.privateBaseUrl !== 'string' || !Array.isArray(value.holdings)) return unavailable();
  if (typeof value.timeoutMs !== 'number' || !Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 250 || value.timeoutMs > 30_000) return unavailable();
  let base: URL;
  try { base = new URL(value.privateBaseUrl); } catch { return unavailable(); }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname) || !base.port ||
    reservedPorts.has(port) || (port >= 3200 && port <= 3299) || base.username || base.password ||
    value.privateBaseUrl !== base.origin
  ) return unavailable();
  const holdings = value.holdings.map((item: unknown) => {
    if (!record(item) || typeof item.origin !== 'string' || typeof item.holdingSlug !== 'string' ||
        typeof item.holdingId !== 'string' || typeof item.companyId !== 'string') return unavailable();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return unavailable(); }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password ||
        !/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug)) return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId, companyId: item.companyId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

/** Execute an owner-authored plan on the caller's already-open unit. The SQL
 * text comes only from the owner plan route; this transport normalizes JSON
 * values for the caller driver. */
/** Plan an owner read in Rust and run it on the caller's open unit. Pure read:
 * the kind selects the SQL; only routing-scoped values cross the wire. */
export type NativePeoplePayrollReadPlan = { sql: string; values: unknown[] };

async function fetchReadPlans(kind: string, values: readonly unknown[]): Promise<NativePeoplePayrollReadPlan[] | null> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'pp-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/people-payroll/command-plan`, config.privateBaseUrl);
  let response: Response;
  try {
    response = await nativeRequest(url, {
      method: 'POST',
      headers: {
        host: new URL(holding.origin).host,
        origin: holding.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
        'x-erpx-context-company': holding.companyId,
      },
      body: JSON.stringify({ kind, values, now: Date.now() }),
    }, config.timeoutMs);
  } catch { return null; }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(response.status, err?.code ?? 'PEOPLE_PAYROLL_NATIVE_READ_FAILED', err?.message ?? 'The native People Payroll read was rejected.');
    }
    return null;
  }
  const payload = await response.json().catch((): unknown => null);
  const statements = record(payload) ? (payload as { data?: { statements?: unknown } }).data?.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1) return null;
  const planned: NativePeoplePayrollReadPlan[] = [];
  for (const statement of statements) {
    if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values)) return null;
    planned.push({ sql: statement.sql, values: statement.values });
  }
  return planned;
}

/** Fetch an owner-planned read without executing it. Callers that must preserve
 * a caller-unit placeholder style (for example `$n`) execute the plan on their
 * own client. */
export async function nativePeoplePayrollReadPlan(kind: string, values: readonly unknown[]): Promise<NativePeoplePayrollReadPlan | null> {
  return (await fetchReadPlans(kind, values))?.[0] ?? null;
}

export async function nativePeoplePayrollReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await fetchReadPlans(kind, values);
  if (!planned) return unavailable();
  const results = await executeNativePlan<T>(db, planned);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}
