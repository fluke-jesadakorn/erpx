import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import { executeNativeBatch } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the native Operations `command-plan` read route.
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

/** Read-kind ids shared with the Rust read registry in `native_operations_read_sql.rs`. */
export const OPERATIONS_RD_APP_UPLOAD_TASK_STATE = 'operations_rd_app_upload_task_state';
export const OPERATIONS_RD_FLOW_DEFINITIONS_DELEGATION = 'operations_rd_flow_definitions_delegation';
export const OPERATIONS_RD_BETA_MANAGEMENT_TASK_COMPANY = 'operations_rd_beta_management_task_company';
export const OPERATIONS_RD_BETA_MANAGEMENT_TASK_FILE_OWNER = 'operations_rd_beta_management_task_file_owner';
export const OPERATIONS_RD_ROUTINE_TEMPLATE_SCHEDULES = 'operations_rd_routine_template_schedules';
export const OPERATIONS_RD_FIELD_EXCEPTION = 'operations_rd_field_exception';
export const OPERATIONS_RD_FIELD_POLICY = 'operations_rd_field_policy';
export const OPERATIONS_RD_LEGACY_ROUTINE_TEMPLATES = 'operations_rd_legacy_routine_templates';
export const OPERATIONS_RD_OPERATIONS_QUEUE_POLICIES = 'operations_rd_operations_queue_policies';
export const OPERATIONS_RD_OPERATIONS_EXCEPTION_EVENTS = 'operations_rd_operations_exception_events';
export const OPERATIONS_RD_RECORD_TASK_PROJECT = 'operations_rd_record_task_project';
export const OPERATIONS_RD_WORK_TASK_SOURCE = 'operations_rd_work_task_source';
export const OPERATIONS_RD_TASK_ATTACHMENT_ASSIGNEE = 'operations_rd_task_attachment_assignee';
export const OPERATIONS_RD_WORK_TASK_ALERT_SOURCE = 'operations_rd_work_task_alert_source';
export const OPERATIONS_RD_WORK_TASK_IMAGE = 'operations_rd_work_task_image';
export const OPERATIONS_RD_WORK_TASK_ALERT_IMAGE = 'operations_rd_work_task_alert_image';
export const OPERATIONS_RD_HANDOVER_RECOVERY_RECEIPT = 'operations_rd_handover_recovery_receipt';
export const OPERATIONS_RD_WORKFLOW_DOCUMENT_DETAIL = 'operations_rd_workflow_document_detail';
export const OPERATIONS_RD_WORKFLOW_DOCUMENT_PAGE = 'operations_rd_workflow_document_page';
export const OPERATIONS_RD_WORK_TASK_REPLAY_RECEIPT = 'operations_rd_work_task_replay_receipt';
export const OPERATIONS_RD_ATTACHMENT_OWNER_SCOPE = 'operations_rd_attachment_owner_scope';
export const OPERATIONS_RD_TASK_DETAIL_ATTACHMENTS = 'operations_rd_task_detail_attachments';
export const OPERATIONS_RD_TASK_ATTACHMENT_PURCHASE_WITNESS = 'operations_rd_task_attachment_purchase_witness';
export const OPERATIONS_RD_TASK_ATTACHMENT_PURCHASE_WITNESS_OWNED = 'operations_rd_task_attachment_purchase_witness_owned';
export const OPERATIONS_RD_WORK_OPERATIONS_PACKAGE_OBLIGATIONS = 'operations_rd_work_operations_package_obligations';
export const OPERATIONS_RD_STAFF_PEOPLE = 'operations_rd_staff_people';
export const OPERATIONS_RD_ROSTER_STAFF_PEOPLE = 'operations_rd_roster_staff_people';
export const OPERATIONS_RD_PROJECT_STRUCTURE_TASKS = 'operations_rd_project_structure_tasks';
export const OPERATIONS_RD_PUBLISH_HANDOVER_ACCESSIBLE = 'operations_rd_publish_handover_accessible';
export const OPERATIONS_RD_TASK_ATTACHMENT_IMAGE = 'operations_rd_task_attachment_image';
export const OPERATIONS_RD_WORK_TASK_REFERENCES_IMAGE = 'operations_rd_work_task_references_image';
export const OPERATIONS_RD_GUARD_STAFF_TASK_VERSION = 'operations_rd_guard_staff_task_version';
export const OPERATIONS_RD_GUARD_POLICY_VERSION = 'operations_rd_guard_policy_version';
export const OPERATIONS_RD_GUARD_POLICY_VERSION_DRAFT = 'operations_rd_guard_policy_version_draft';
export const OPERATIONS_RD_GUARD_TASK_SOURCE_READ = 'operations_rd_guard_task_source_read';
export const OPERATIONS_RD_GUARD_TASK_VERSION_STATES_DRAFT = 'operations_rd_guard_task_version_states_draft';
export const OPERATIONS_RD_GUARD_TASK_VERSION_STATES_REVISION = 'operations_rd_guard_task_version_states_revision';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_BASE = 'operations_rd_workforce_actor_scope_base';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY = 'operations_rd_workforce_actor_scope_authority';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_HR = 'operations_rd_workforce_actor_scope_hr';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR = 'operations_rd_workforce_actor_scope_authority_hr';
export const OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_BASE = 'operations_rd_guard_workforce_actor_scope_base';
export const OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY = 'operations_rd_guard_workforce_actor_scope_authority';
export const OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_HR = 'operations_rd_guard_workforce_actor_scope_hr';
export const OPERATIONS_RD_GUARD_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR = 'operations_rd_guard_workforce_actor_scope_authority_hr';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_BASE = 'operations_rd_workforce_actor_scope_feature_base';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY = 'operations_rd_workforce_actor_scope_feature_authority';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_HR = 'operations_rd_workforce_actor_scope_feature_hr';
export const OPERATIONS_RD_WORKFORCE_ACTOR_SCOPE_FEATURE_AUTHORITY_HR = 'operations_rd_workforce_actor_scope_feature_authority_hr';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_TRUE = 'operations_rd_metric_routine_project_probe_true';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH = 'operations_rd_metric_routine_project_probe_work_auth';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_AUTH_HR = 'operations_rd_metric_routine_project_probe_work_auth_hr';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH = 'operations_rd_metric_routine_project_probe_project_auth';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_AUTH_HR = 'operations_rd_metric_routine_project_probe_project_auth_hr';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH = 'operations_rd_metric_routine_project_probe_work_project_auth';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_AUTH_HR = 'operations_rd_metric_routine_project_probe_work_project_auth_hr';
export const OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_AUTH = 'operations_rd_record_work_probe_notask_auth';
export const OPERATIONS_RD_RECORD_WORK_PROBE_NOTASK_AUTH_HR = 'operations_rd_record_work_probe_notask_auth_hr';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P0M0 = 'operations_rd_record_work_probe_task_auth_p0m0';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P0M0 = 'operations_rd_record_work_probe_task_auth_hr_p0m0';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P0M1 = 'operations_rd_record_work_probe_task_auth_p0m1';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P0M1 = 'operations_rd_record_work_probe_task_auth_hr_p0m1';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P1M0 = 'operations_rd_record_work_probe_task_auth_p1m0';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P1M0 = 'operations_rd_record_work_probe_task_auth_hr_p1m0';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_P1M1 = 'operations_rd_record_work_probe_task_auth_p1m1';
export const OPERATIONS_RD_RECORD_WORK_PROBE_TASK_AUTH_HR_P1M1 = 'operations_rd_record_work_probe_task_auth_hr_p1m1';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH = 'operations_rd_metric_task_project_probe_wnot_p0_m0_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P0_M0_AUTH_HR = 'operations_rd_metric_task_project_probe_wnot_p0_m0_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH = 'operations_rd_metric_task_project_probe_wdis_pshadow_m1_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WDIS_PSHADOW_M1_AUTH_HR = 'operations_rd_metric_task_project_probe_wdis_pshadow_m1_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH = 'operations_rd_metric_task_project_probe_wnot_p1_m0_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M0_AUTH_HR = 'operations_rd_metric_task_project_probe_wnot_p1_m0_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH = 'operations_rd_metric_task_project_probe_wnot_p1_m1_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WNOT_P1_M1_AUTH_HR = 'operations_rd_metric_task_project_probe_wnot_p1_m1_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH = 'operations_rd_metric_task_project_probe_wshadow_p0_m1_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WSHADOW_P0_M1_AUTH_HR = 'operations_rd_metric_task_project_probe_wshadow_p0_m1_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH = 'operations_rd_metric_task_project_probe_wenf_p0_m0_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M0_AUTH_HR = 'operations_rd_metric_task_project_probe_wenf_p0_m0_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH = 'operations_rd_metric_task_project_probe_wenf_p0_m1_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P0_M1_AUTH_HR = 'operations_rd_metric_task_project_probe_wenf_p0_m1_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH = 'operations_rd_metric_task_project_probe_wenf_p1_m0_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M0_AUTH_HR = 'operations_rd_metric_task_project_probe_wenf_p1_m0_auth_hr';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH = 'operations_rd_metric_task_project_probe_wenf_p1_m1_auth';
export const OPERATIONS_RD_METRIC_TASK_PROJECT_PROBE_WENF_P1_M1_AUTH_HR = 'operations_rd_metric_task_project_probe_wenf_p1_m1_auth_hr';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_BASE = 'operations_rd_metric_routine_project_probe_work_base';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_HR = 'operations_rd_metric_routine_project_probe_work_hr';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_BASE = 'operations_rd_metric_routine_project_probe_project_base';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_PROJECT_HR = 'operations_rd_metric_routine_project_probe_project_hr';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_BASE = 'operations_rd_metric_routine_project_probe_work_project_base';
export const OPERATIONS_RD_METRIC_ROUTINE_PROJECT_PROBE_WORK_PROJECT_HR = 'operations_rd_metric_routine_project_probe_work_project_hr';
export const OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT = 'operations_rd_work_task_alert_recipient';
export const OPERATIONS_RD_WORK_TASK_ALERT_RECIPIENT_PROJECT = 'operations_rd_work_task_alert_recipient_project';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_CREATOR_BASE = 'operations_rd_task_attachment_file_source_creator_base';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_CREATOR_HR = 'operations_rd_task_attachment_file_source_creator_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_CREATOR_AUTHORITY = 'operations_rd_task_attachment_file_source_creator_authority';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_CREATOR_AUTHORITY_HR = 'operations_rd_task_attachment_file_source_creator_authority_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_ASSIGNEE_BASE = 'operations_rd_task_attachment_file_source_assignee_base';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_ASSIGNEE_HR = 'operations_rd_task_attachment_file_source_assignee_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_ASSIGNEE_AUTHORITY = 'operations_rd_task_attachment_file_source_assignee_authority';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_ASSIGNEE_AUTHORITY_HR = 'operations_rd_task_attachment_file_source_assignee_authority_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_DELEGATE_BASE = 'operations_rd_task_attachment_file_source_delegate_base';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_DELEGATE_HR = 'operations_rd_task_attachment_file_source_delegate_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_DELEGATE_AUTHORITY = 'operations_rd_task_attachment_file_source_delegate_authority';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_DELEGATE_AUTHORITY_HR = 'operations_rd_task_attachment_file_source_delegate_authority_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_CREATOR_BASE = 'operations_rd_task_attachment_file_source_owned_creator_base';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_CREATOR_HR = 'operations_rd_task_attachment_file_source_owned_creator_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_CREATOR_AUTHORITY = 'operations_rd_task_attachment_file_source_owned_creator_authority';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_CREATOR_AUTHORITY_HR = 'operations_rd_task_attachment_file_source_owned_creator_authority_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_ASSIGNEE_BASE = 'operations_rd_task_attachment_file_source_owned_assignee_base';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_ASSIGNEE_HR = 'operations_rd_task_attachment_file_source_owned_assignee_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_ASSIGNEE_AUTHORITY = 'operations_rd_task_attachment_file_source_owned_assignee_authority';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_ASSIGNEE_AUTHORITY_HR = 'operations_rd_task_attachment_file_source_owned_assignee_authority_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_DELEGATE_BASE = 'operations_rd_task_attachment_file_source_owned_delegate_base';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_DELEGATE_HR = 'operations_rd_task_attachment_file_source_owned_delegate_hr';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_DELEGATE_AUTHORITY = 'operations_rd_task_attachment_file_source_owned_delegate_authority';
export const OPERATIONS_RD_TASK_ATTACHMENT_FILE_SOURCE_OWNED_DELEGATE_AUTHORITY_HR = 'operations_rd_task_attachment_file_source_owned_delegate_authority_hr';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_TRUE_TRUE = 'operations_rd_people_evaluation_task_image_true_true';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_NONE = 'operations_rd_people_evaluation_task_image_wnot_penf_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_RECORDS = 'operations_rd_people_evaluation_task_image_wnot_penf_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WNOT_PENF_BOTH = 'operations_rd_people_evaluation_task_image_wnot_penf_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTH_M0 = 'operations_rd_people_evaluation_task_image_wenf_pnot_auth_m0';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTH_M1 = 'operations_rd_people_evaluation_task_image_wenf_pnot_auth_m1';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTHHR_M0 = 'operations_rd_people_evaluation_task_image_wenf_pnot_authhr_m0';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PNOT_AUTHHR_M1 = 'operations_rd_people_evaluation_task_image_wenf_pnot_authhr_m1';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_NONE = 'operations_rd_people_evaluation_task_image_wenf_penf_auth_m0_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_RECORDS = 'operations_rd_people_evaluation_task_image_wenf_penf_auth_m0_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M0_BOTH = 'operations_rd_people_evaluation_task_image_wenf_penf_auth_m0_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_NONE = 'operations_rd_people_evaluation_task_image_wenf_penf_auth_m1_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_RECORDS = 'operations_rd_people_evaluation_task_image_wenf_penf_auth_m1_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTH_M1_BOTH = 'operations_rd_people_evaluation_task_image_wenf_penf_auth_m1_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_NONE = 'operations_rd_people_evaluation_task_image_wenf_penf_authhr_m0_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_RECORDS = 'operations_rd_people_evaluation_task_image_wenf_penf_authhr_m0_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M0_BOTH = 'operations_rd_people_evaluation_task_image_wenf_penf_authhr_m0_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_NONE = 'operations_rd_people_evaluation_task_image_wenf_penf_authhr_m1_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_RECORDS = 'operations_rd_people_evaluation_task_image_wenf_penf_authhr_m1_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_IMAGE_WENF_PENF_AUTHHR_M1_BOTH = 'operations_rd_people_evaluation_task_image_wenf_penf_authhr_m1_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_TRUE_TRUE = 'operations_rd_people_evaluation_task_rows_true_true';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_NONE = 'operations_rd_people_evaluation_task_rows_wnot_penf_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_RECORDS = 'operations_rd_people_evaluation_task_rows_wnot_penf_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WNOT_PENF_BOTH = 'operations_rd_people_evaluation_task_rows_wnot_penf_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTH_M0 = 'operations_rd_people_evaluation_task_rows_wenf_pnot_auth_m0';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTH_M1 = 'operations_rd_people_evaluation_task_rows_wenf_pnot_auth_m1';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTHHR_M0 = 'operations_rd_people_evaluation_task_rows_wenf_pnot_authhr_m0';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PNOT_AUTHHR_M1 = 'operations_rd_people_evaluation_task_rows_wenf_pnot_authhr_m1';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_NONE = 'operations_rd_people_evaluation_task_rows_wenf_penf_auth_m0_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_RECORDS = 'operations_rd_people_evaluation_task_rows_wenf_penf_auth_m0_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M0_BOTH = 'operations_rd_people_evaluation_task_rows_wenf_penf_auth_m0_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_NONE = 'operations_rd_people_evaluation_task_rows_wenf_penf_auth_m1_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_RECORDS = 'operations_rd_people_evaluation_task_rows_wenf_penf_auth_m1_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTH_M1_BOTH = 'operations_rd_people_evaluation_task_rows_wenf_penf_auth_m1_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_NONE = 'operations_rd_people_evaluation_task_rows_wenf_penf_authhr_m0_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_RECORDS = 'operations_rd_people_evaluation_task_rows_wenf_penf_authhr_m0_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M0_BOTH = 'operations_rd_people_evaluation_task_rows_wenf_penf_authhr_m0_both';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_NONE = 'operations_rd_people_evaluation_task_rows_wenf_penf_authhr_m1_none';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_RECORDS = 'operations_rd_people_evaluation_task_rows_wenf_penf_authhr_m1_records';
export const OPERATIONS_RD_PEOPLE_EVALUATION_TASK_ROWS_WENF_PENF_AUTHHR_M1_BOTH = 'operations_rd_people_evaluation_task_rows_wenf_penf_authhr_m1_both';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C0 = 'operations_rd_exec_main_evidence_search_dept_open_q0c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q0C1 = 'operations_rd_exec_main_evidence_search_dept_open_q0c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C0 = 'operations_rd_exec_main_evidence_search_dept_open_q1c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_OPEN_Q1C1 = 'operations_rd_exec_main_evidence_search_dept_open_q1c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C0 = 'operations_rd_exec_main_evidence_search_dept_rtime_q0c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q0C1 = 'operations_rd_exec_main_evidence_search_dept_rtime_q0c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C0 = 'operations_rd_exec_main_evidence_search_dept_rtime_q1c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_RTIME_Q1C1 = 'operations_rd_exec_main_evidence_search_dept_rtime_q1c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C0 = 'operations_rd_exec_main_evidence_search_dept_esc_q0c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q0C1 = 'operations_rd_exec_main_evidence_search_dept_esc_q0c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C0 = 'operations_rd_exec_main_evidence_search_dept_esc_q1c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_DEPT_ESC_Q1C1 = 'operations_rd_exec_main_evidence_search_dept_esc_q1c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C0 = 'operations_rd_exec_main_evidence_search_branch_open_q0c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q0C1 = 'operations_rd_exec_main_evidence_search_branch_open_q0c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C0 = 'operations_rd_exec_main_evidence_search_branch_open_q1c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_OPEN_Q1C1 = 'operations_rd_exec_main_evidence_search_branch_open_q1c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C0 = 'operations_rd_exec_main_evidence_search_branch_rtime_q0c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q0C1 = 'operations_rd_exec_main_evidence_search_branch_rtime_q0c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C0 = 'operations_rd_exec_main_evidence_search_branch_rtime_q1c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_RTIME_Q1C1 = 'operations_rd_exec_main_evidence_search_branch_rtime_q1c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C0 = 'operations_rd_exec_main_evidence_search_branch_esc_q0c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q0C1 = 'operations_rd_exec_main_evidence_search_branch_esc_q0c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C0 = 'operations_rd_exec_main_evidence_search_branch_esc_q1c0';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_SEARCH_BRANCH_ESC_Q1C1 = 'operations_rd_exec_main_evidence_search_branch_esc_q1c1';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_OPEN = 'operations_rd_exec_main_evidence_read_dept_open';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_RTIME = 'operations_rd_exec_main_evidence_read_dept_rtime';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_DEPT_ESC = 'operations_rd_exec_main_evidence_read_dept_esc';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_OPEN = 'operations_rd_exec_main_evidence_read_branch_open';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_RTIME = 'operations_rd_exec_main_evidence_read_branch_rtime';
export const OPERATIONS_RD_EXEC_MAIN_EVIDENCE_READ_BRANCH_ESC = 'operations_rd_exec_main_evidence_read_branch_esc';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH = 'operations_rd_exec_metric_my_tasks_wnot_p0_m0_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P0_M0_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wnot_p0_m0_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH = 'operations_rd_exec_metric_my_tasks_wdis_pshadow_m1_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WDIS_PSHADOW_M1_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wdis_pshadow_m1_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH = 'operations_rd_exec_metric_my_tasks_wnot_p1_m0_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M0_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wnot_p1_m0_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH = 'operations_rd_exec_metric_my_tasks_wnot_p1_m1_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WNOT_P1_M1_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wnot_p1_m1_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH = 'operations_rd_exec_metric_my_tasks_wshadow_p0_m1_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WSHADOW_P0_M1_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wshadow_p0_m1_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH = 'operations_rd_exec_metric_my_tasks_wenf_p0_m0_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M0_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wenf_p0_m0_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH = 'operations_rd_exec_metric_my_tasks_wenf_p0_m1_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P0_M1_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wenf_p0_m1_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH = 'operations_rd_exec_metric_my_tasks_wenf_p1_m0_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M0_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wenf_p1_m0_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH = 'operations_rd_exec_metric_my_tasks_wenf_p1_m1_auth';
export const OPERATIONS_RD_EXEC_METRIC_MY_TASKS_WENF_P1_M1_AUTH_HR = 'operations_rd_exec_metric_my_tasks_wenf_p1_m1_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH = 'operations_rd_exec_metric_routines_wenf_auth';
export const OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_AUTH_HR = 'operations_rd_exec_metric_routines_wenf_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH = 'operations_rd_exec_metric_routines_penf_auth';
export const OPERATIONS_RD_EXEC_METRIC_ROUTINES_PENF_AUTH_HR = 'operations_rd_exec_metric_routines_penf_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH = 'operations_rd_exec_metric_routines_wenf_penf_auth';
export const OPERATIONS_RD_EXEC_METRIC_ROUTINES_WENF_PENF_AUTH_HR = 'operations_rd_exec_metric_routines_wenf_penf_auth_hr';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG = 'operations_rd_exec_metric_exception_resolution_time_month_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG = 'operations_rd_exec_metric_exception_resolution_time_month_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG = 'operations_rd_exec_metric_exception_resolution_time_default_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG = 'operations_rd_exec_metric_exception_resolution_time_default_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_status_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_status_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_branch_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_branch_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_department_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_department_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_default_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG = 'operations_rd_exec_metric_open_operations_exceptions_default_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_status_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_status_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_branch_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_branch_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_department_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_department_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_default_bscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG = 'operations_rd_exec_metric_operations_escalations_default_dscope_frag';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_exception_resolution_time_month_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_MONTH_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_exception_resolution_time_month_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_exception_resolution_time_default_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_EXCEPTION_RESOLUTION_TIME_DEFAULT_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_exception_resolution_time_default_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_status_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_STATUS_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_status_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_branch_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_BRANCH_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_branch_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_department_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEPARTMENT_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_department_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_default_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPEN_OPERATIONS_EXCEPTIONS_DEFAULT_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_open_operations_exceptions_default_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_status_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_STATUS_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_status_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_branch_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_BRANCH_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_branch_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_department_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEPARTMENT_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_department_dscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_BSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_default_bscope_frag_na';
export const OPERATIONS_RD_EXEC_METRIC_OPERATIONS_ESCALATIONS_DEFAULT_DSCOPE_FRAG_NA = 'operations_rd_exec_metric_operations_escalations_default_dscope_frag_na';

const unavailable = (): never => {
  throw new ApiError(503, 'OPERATIONS_NATIVE_READ_UNAVAILABLE', 'The native Operations read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const identifier = (v: unknown): v is string => typeof v === 'string' && v.length > 0 && new TextEncoder().encode(v).length <= 200;
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_OPERATIONS_READ_CONFIG;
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
        !identifier(item.companyId) || !/^[a-z0-9_-]+$/.test(item.holdingSlug)) return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId, companyId: item.companyId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

type Planned = { sql: string; values: unknown[] };

/** Ask the owner to plan one read; only the typed kind and routing values cross
 * the wire. The reply is validated to carry exactly one owner statement. */
async function plan(kind: string, values: readonly unknown[], runtimePredicate?: string): Promise<Planned> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'ops-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).update('\u0000').update(runtimePredicate ?? '').digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/operations/command-plan`, config.privateBaseUrl);
  let response: Response;
  try {
    response = await fetch(url, {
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
      body: JSON.stringify({ kind, values, now: Date.now(), ...(runtimePredicate !== undefined ? { runtimePredicate } : {}) }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch { return unavailable(); }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(response.status, err?.code ?? 'OPERATIONS_NATIVE_READ_FAILED', err?.message ?? 'The native Operations read was rejected.');
    }
    return unavailable();
  }
  const payload = await response.json().catch((): unknown => null);
  const statements = record(payload) ? (payload as { data?: { statements?: unknown } }).data?.statements : undefined;
  if (!Array.isArray(statements) || statements.length !== 1) return unavailable();
  const statement = statements[0];
  if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values)) return unavailable();
  return { sql: statement.sql, values: statement.values };
}

/** Plan an owner read in Rust and run it on the caller's open unit. Pure read:
 * the kind selects the SQL; only routing-scoped values cross the wire. */
export async function nativeOperationsReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await plan(kind, values);
  const results = await executeNativeBatch<T>(db, [planned]);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Return the owner-planned SQL text for a trusted server caller to compose into
 * its own statement. Used only for correlated fragments that cannot execute
 * standalone; the SQL is selected by the Rust allow-list, never by the caller. */
export async function nativeOperationsReadSql(
  kind: string,
  values: readonly unknown[] = [],
): Promise<Planned> {
  return plan(kind, values);
}

/** Plan a fragment read: the Rust owner splices the validated runtime
 * predicate (an already-computed owner where clause) into its fixed
 * template at the registered marker. Guards mirror the Collaboration
 * notification planner — the fragment must be non-empty and carry no `;` —
 * and the owner revalidates before splicing; binds stay in caller order
 * (template binds, then fragment binds). */
export async function nativeOperationsFragmentReadSql(
  kind: string,
  values: readonly unknown[],
  runtimePredicate: string,
): Promise<Planned> {
  if (!runtimePredicate || runtimePredicate.includes(';')) return unavailable();
  return plan(kind, values, runtimePredicate);
}

/** Run a single-row owner read and return its first row (or null). The retired
 * TypeScript `.first()` ran the same statement on the caller's unit and took
 * the first row; the native plan is executed the same way. */
export async function nativeOperationsReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeOperationsReadAll<T>(kind, values, db);
  return result.results[0] ?? null;
}

type GuardContext = Readonly<{ companyId?: string; db?: SqlDatabase; now?: number; key?: string }>;

/** Plan one allow-listed Operations guard and hand it to the Workflow
 * assertion writer on the caller's open unit. Planning is deferred until the
 * descriptor runs so retained synchronous owner guard ports keep their shape;
 * no guard SQL is composed in TypeScript. */
export function nativeOperationsGuard(
  db: SqlDatabase,
  key: string,
  step: string,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  let context: GuardContext | undefined;
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const statement = await plan(kind, values);
    const guard = assertionPlan(db, key, step, { sql: statement.sql, values: statement.values });
    return (context ? guard.withContext(context) : guard).run();
  };
  const descriptor = {
    __nativeWrite: true,
    kind,
    values,
    withContext(next: GuardContext) {
      context = next;
      return descriptor;
    },
    bind() {
      return descriptor;
    },
    run() {
      return execute();
    },
    async first<T>() {
      await execute();
      return null as T | null;
    },
    async all<T>() {
      await execute();
      return { results: [] as T[], success: true, meta: { changes: 0, duration: 0 } } as SqlResult<T>;
    },
    async raw<T>() {
      return [] as T[];
    },
  };
  return descriptor as unknown as SqlStatement;
}
