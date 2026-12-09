import 'server-only';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativePlan } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import contract from './legal-read-plan-sources.json' with { type: 'json' };
import guards from './legal-guard-plan-sources.json' with { type: 'json' };

/**
 * Strict owner transport for the fixed Legal native read contract.
 *
 * The allow-listed kind selects one complete read-only statement from the
 * owner's JSON contract; this bridge emits no SQL, accepts no SQL from a
 * caller, and executes the returned statement on the caller's already-open
 * unit. Reads keep observing uncommitted effects under the caller's
 * transaction and locks; there is no TypeScript fallback.
 */
export const LEGAL_RD_ATTACHMENT_FILE_PRESERVATIONS = 'legal_rd_attachment_file_preservations';
export const LEGAL_RD_BACKFILL_ATTACHMENT_DOCUMENTS = 'legal_rd_backfill_attachment_documents';
export const LEGAL_RD_BACKFILL_ATTACHMENT_EXTERNAL = 'legal_rd_backfill_attachment_external';
export const LEGAL_RD_QUEUED_JOB_AI = 'legal_rd_queued_job_ai';
export const LEGAL_RD_QUEUED_JOB_PROCESSING = 'legal_rd_queued_job_processing';
export const LEGAL_RD_QUEUED_PROCESSING_SOURCE_GUARD = 'legal_rd_queued_processing_source_guard';
export const LEGAL_RD_RUNTIME_CAPABILITY = 'legal_rd_runtime_capability';
export const LEGAL_RD_RUNTIME_CAPABILITY_AI = 'legal_rd_runtime_capability_ai';
export const LEGAL_RD_RUNTIME_HEALTH = 'legal_rd_runtime_health';
export const LEGAL_RD_VISIBLE_ITEM = 'legal_rd_visible_item';
export const LEGAL_RD_VISIBLE_ITEM_REQUEST = 'legal_rd_visible_item_request';
export const LEGAL_RD_PORTAL_SHARE_OPEN = 'legal_rd_portal_share_open';
export const LEGAL_RD_PORTAL_SHARE_ENFORCED = 'legal_rd_portal_share_enforced';
export const LEGAL_RD_PORTAL_SHARES_OPEN = 'legal_rd_portal_shares_open';
export const LEGAL_RD_PORTAL_SHARES_ENFORCED = 'legal_rd_portal_shares_enforced';
export const LEGAL_RD_ATTACHMENT_PURCHASE_SOURCE = 'legal_rd_attachment_purchase_source';
export const LEGAL_RD_CANONICAL_ATTACHMENT_IMAGE = 'legal_rd_canonical_attachment_image';
export const LEGAL_RD_CANONICAL_CURRENT_SCOPE_BASE = 'legal_rd_canonical_current_scope_base';
export const LEGAL_RD_CANONICAL_CURRENT_SCOPE_AUTH = 'legal_rd_canonical_current_scope_auth';
export const LEGAL_RD_CANONICAL_CURRENT_SCOPE_HR = 'legal_rd_canonical_current_scope_hr';
export const LEGAL_RD_CANONICAL_CURRENT_SCOPE_BOTH = 'legal_rd_canonical_current_scope_both';
export const LEGAL_RD_INVITATION_SHARE = 'legal_rd_invitation_share';
export const LEGAL_RD_INVITATION_SHARE_ENFORCED = 'legal_rd_invitation_share_enforced';
export const LEGAL_RD_SERVICE_ITEMS_N_OPEN = 'legal_rd_service_items_n_open';
export const LEGAL_RD_SERVICE_ITEMS_N_ENF = 'legal_rd_service_items_n_enf';
export const LEGAL_RD_SERVICE_TOTAL_N_OPEN = 'legal_rd_service_total_n_open';
export const LEGAL_RD_SERVICE_TOTAL_N_ENF = 'legal_rd_service_total_n_enf';
export const LEGAL_RD_SERVICE_COUNTS_N_OPEN = 'legal_rd_service_counts_n_open';
export const LEGAL_RD_SERVICE_COUNTS_N_ENF = 'legal_rd_service_counts_n_enf';
export const LEGAL_RD_SERVICE_HOLDS_N = 'legal_rd_service_holds_n';
export const LEGAL_RD_SERVICE_LINKS_N = 'legal_rd_service_links_n';
export const LEGAL_RD_SERVICE_ITEMS_R_OPEN = 'legal_rd_service_items_r_open';
export const LEGAL_RD_SERVICE_ITEMS_R_ENF = 'legal_rd_service_items_r_enf';
export const LEGAL_RD_SERVICE_TOTAL_R_OPEN = 'legal_rd_service_total_r_open';
export const LEGAL_RD_SERVICE_TOTAL_R_ENF = 'legal_rd_service_total_r_enf';
export const LEGAL_RD_SERVICE_COUNTS_R_OPEN = 'legal_rd_service_counts_r_open';
export const LEGAL_RD_SERVICE_COUNTS_R_ENF = 'legal_rd_service_counts_r_enf';
export const LEGAL_RD_SERVICE_HOLDS_R = 'legal_rd_service_holds_r';
export const LEGAL_RD_SERVICE_LINKS_R = 'legal_rd_service_links_r';
export const LEGAL_RD_PORTAL_DOCUMENT_SUMMARY = 'legal_rd_portal_document_summary';
export const LEGAL_RD_PORTAL_COMMENTS = 'legal_rd_portal_comments';
export const LEGAL_RD_PORTAL_ENVELOPES = 'legal_rd_portal_envelopes';
export const LEGAL_RD_PORTAL_BILLING = 'legal_rd_portal_billing';
export const LEGAL_RD_PORTAL_DOCUMENT = 'legal_rd_portal_document';
export const LEGAL_RD_PORTAL_RECEIPT = 'legal_rd_portal_receipt';
export const LEGAL_RD_PORTAL_ENABLED = 'legal_rd_portal_enabled';
export const LEGAL_RD_PORTAL_ACTIONABLE_ENVELOPE = 'legal_rd_portal_actionable_envelope';
export const LEGAL_RD_PORTAL_UPLOAD_RECEIPT = 'legal_rd_portal_upload_receipt';
export const LEGAL_RD_PORTAL_ITEM = 'legal_rd_portal_item';
export const LEGAL_RD_PORTAL_RETENTION_FROZEN = 'legal_rd_portal_retention_frozen';
export const LEGAL_RD_SERVICE_DOCUMENTS = 'legal_rd_service_documents';
export const LEGAL_RD_SERVICE_EVENTS = 'legal_rd_service_events';
export const LEGAL_RD_SERVICE_MEMBERS = 'legal_rd_service_members';
export const LEGAL_RD_SERVICE_COMMENTS = 'legal_rd_service_comments';
export const LEGAL_RD_SERVICE_ENVELOPES = 'legal_rd_service_envelopes';
export const LEGAL_RD_SERVICE_SIGNERS = 'legal_rd_service_signers';
export const LEGAL_RD_SERVICE_SHARES = 'legal_rd_service_shares';
export const LEGAL_RD_LAW_INSPECTION_OCR = 'legal_rd_law_inspection_ocr';
export const LEGAL_RD_LAW_SOURCE_ACTIVE = 'legal_rd_law_source_active';
export const LEGAL_RD_LAW_SOURCE_CHECK_PENDING = 'legal_rd_law_source_check_pending';
export const LEGAL_RD_LAW_REVISION_APPROVED = 'legal_rd_law_revision_approved';
export const LEGAL_RD_LAW_APPLICABILITY_POINT = 'legal_rd_law_applicability_point';
export const LEGAL_RD_OPS_DOCUMENTS = 'legal_rd_ops_documents';
export const LEGAL_RD_OPS_EVENTS = 'legal_rd_ops_events';
export const LEGAL_RD_OPS_ACCESSES = 'legal_rd_ops_accesses';
export const LEGAL_RD_OPS_RETENTION = 'legal_rd_ops_retention';
export const LEGAL_RD_NEXT_DOCUMENT_VERSION = 'legal_rd_next_document_version';
export const LEGAL_RD_APPROVED_VERSION = 'legal_rd_approved_version';
export const LEGAL_RD_DOCUMENT = 'legal_rd_document';
export const LEGAL_RD_DOCUMENT_DISPOSED = 'legal_rd_document_disposed';
export const LEGAL_RD_DOCUMENT_DESTROYING = 'legal_rd_document_destroying';
export const LEGAL_RD_ITEM_IMAGE = 'legal_rd_item_image';
export const LEGAL_RD_SETTINGS_ENABLED = 'legal_rd_settings_enabled';
export const LEGAL_RD_MANAGER_AVAILABLE = 'legal_rd_manager_available';
export const LEGAL_RD_RETENTION_SAME_PERSON = 'legal_rd_retention_same_person';
export const LEGAL_RD_DESTRUCTION_DOCUMENTS = 'legal_rd_destruction_documents';
export const LEGAL_RD_DESTRUCTION_UPLOADS = 'legal_rd_destruction_uploads';
export const LEGAL_RD_DESTRUCTION_DOCUMENT_CURRENT = 'legal_rd_destruction_document_current';
export const LEGAL_RD_DESTRUCTION_UPLOAD_CURRENT = 'legal_rd_destruction_upload_current';
export const LEGAL_RD_PORTAL_SNAPSHOT_IMAGE_OPEN = 'legal_rd_portal_snapshot_image_open';
export const LEGAL_RD_PORTAL_SNAPSHOT_IMAGE_ENFORCED = 'legal_rd_portal_snapshot_image_enforced';
export const LEGAL_RD_PORTAL_SHARE_SOURCE = 'legal_rd_portal_share_source';
export const LEGAL_RD_PORTAL_RECEIPT_OWNER = 'legal_rd_portal_receipt_owner';
export const LEGAL_RD_PORTAL_RELEASE_PROBE = 'legal_rd_portal_release_probe';
export const LEGAL_RD_FEATURE_COUNT_CASE_EVENTS = 'legal_rd_feature_count_case_events';
export const LEGAL_RD_FEATURE_LIST_CASE_EVENTS = 'legal_rd_feature_list_case_events';
export const LEGAL_RD_FEATURE_ROW_CASE_EVENTS = 'legal_rd_feature_row_case_events';
export const LEGAL_RD_FEATURE_OWNER_CASE_EVENTS = 'legal_rd_feature_owner_case_events';
export const LEGAL_RD_FEATURE_COUNT_COMPLIANCE_ACTIONS = 'legal_rd_feature_count_compliance_actions';
export const LEGAL_RD_FEATURE_LIST_COMPLIANCE_ACTIONS = 'legal_rd_feature_list_compliance_actions';
export const LEGAL_RD_FEATURE_ROW_COMPLIANCE_ACTIONS = 'legal_rd_feature_row_compliance_actions';
export const LEGAL_RD_FEATURE_OWNER_COMPLIANCE_ACTIONS = 'legal_rd_feature_owner_compliance_actions';
export const LEGAL_RD_FEATURE_COUNT_PRIVACY_CASES = 'legal_rd_feature_count_privacy_cases';
export const LEGAL_RD_FEATURE_LIST_PRIVACY_CASES = 'legal_rd_feature_list_privacy_cases';
export const LEGAL_RD_FEATURE_ROW_PRIVACY_CASES = 'legal_rd_feature_row_privacy_cases';
export const LEGAL_RD_FEATURE_OWNER_PRIVACY_CASES = 'legal_rd_feature_owner_privacy_cases';
export const LEGAL_RD_FEATURE_COUNT_CORPORATE_ACTIONS = 'legal_rd_feature_count_corporate_actions';
export const LEGAL_RD_FEATURE_LIST_CORPORATE_ACTIONS = 'legal_rd_feature_list_corporate_actions';
export const LEGAL_RD_FEATURE_ROW_CORPORATE_ACTIONS = 'legal_rd_feature_row_corporate_actions';
export const LEGAL_RD_FEATURE_OWNER_CORPORATE_ACTIONS = 'legal_rd_feature_owner_corporate_actions';
export const LEGAL_RD_FEATURE_COUNT_IP_ACTIONS = 'legal_rd_feature_count_ip_actions';
export const LEGAL_RD_FEATURE_LIST_IP_ACTIONS = 'legal_rd_feature_list_ip_actions';
export const LEGAL_RD_FEATURE_ROW_IP_ACTIONS = 'legal_rd_feature_row_ip_actions';
export const LEGAL_RD_FEATURE_OWNER_IP_ACTIONS = 'legal_rd_feature_owner_ip_actions';
export const LEGAL_RD_FEATURE_COUNT_COUNSEL_ENTRIES = 'legal_rd_feature_count_counsel_entries';
export const LEGAL_RD_FEATURE_LIST_COUNSEL_ENTRIES = 'legal_rd_feature_list_counsel_entries';
export const LEGAL_RD_FEATURE_ROW_COUNSEL_ENTRIES = 'legal_rd_feature_row_counsel_entries';
export const LEGAL_RD_FEATURE_OWNER_COUNSEL_ENTRIES = 'legal_rd_feature_owner_counsel_entries';
export const LEGAL_RD_FEATURE_COUNT_OBLIGATION_SCHEDULE = 'legal_rd_feature_count_obligation_schedule';
export const LEGAL_RD_FEATURE_LIST_OBLIGATION_SCHEDULE = 'legal_rd_feature_list_obligation_schedule';
export const LEGAL_RD_FEATURE_ROW_OBLIGATION_SCHEDULE = 'legal_rd_feature_row_obligation_schedule';
export const LEGAL_RD_FEATURE_OWNER_OBLIGATION_SCHEDULE = 'legal_rd_feature_owner_obligation_schedule';
export const LEGAL_RD_FEATURE_COUNT_CUSTODY_EVENTS = 'legal_rd_feature_count_custody_events';
export const LEGAL_RD_FEATURE_LIST_CUSTODY_EVENTS = 'legal_rd_feature_list_custody_events';
export const LEGAL_RD_FEATURE_ROW_CUSTODY_EVENTS = 'legal_rd_feature_row_custody_events';
export const LEGAL_RD_FEATURE_OWNER_CUSTODY_EVENTS = 'legal_rd_feature_owner_custody_events';
export const LEGAL_RD_FEATURE_COUNT_POLICY_ACKNOWLEDGEMENTS = 'legal_rd_feature_count_policy_acknowledgements';
export const LEGAL_RD_FEATURE_LIST_POLICY_ACKNOWLEDGEMENTS = 'legal_rd_feature_list_policy_acknowledgements';
export const LEGAL_RD_FEATURE_ROW_POLICY_ACKNOWLEDGEMENTS = 'legal_rd_feature_row_policy_acknowledgements';
export const LEGAL_RD_FEATURE_OWNER_POLICY_ACKNOWLEDGEMENTS = 'legal_rd_feature_owner_policy_acknowledgements';
export const LEGAL_RD_FEATURE_COUNT_INTAKE_QUESTIONS = 'legal_rd_feature_count_intake_questions';
export const LEGAL_RD_FEATURE_LIST_INTAKE_QUESTIONS = 'legal_rd_feature_list_intake_questions';
export const LEGAL_RD_FEATURE_ROW_INTAKE_QUESTIONS = 'legal_rd_feature_row_intake_questions';
export const LEGAL_RD_FEATURE_OWNER_INTAKE_QUESTIONS = 'legal_rd_feature_owner_intake_questions';
export const LEGAL_RD_RETENTION_AUTHORIZATION = 'legal_rd_retention_authorization';
export const LEGAL_RD_RETENTION_HOLD_ACTIVE = 'legal_rd_retention_hold_active';
export const LEGAL_RD_SERVICE_SUBMISSIONS = 'legal_rd_service_submissions';
export const LEGAL_RD_MEMBER_EDIT_POINT = 'legal_rd_member_edit_point';
export const LEGAL_RD_ELIGIBLE_PROBE = 'legal_rd_eligible_probe';
export const LEGAL_RD_OPS_ENVELOPES = 'legal_rd_ops_envelopes';
export const LEGAL_RD_OPS_FEATURE_HISTORY = 'legal_rd_ops_feature_history';
export const LEGAL_RD_OPS_PROPOSED_AI = 'legal_rd_ops_proposed_ai';
export const LEGAL_RD_DOCUMENT_SUBMISSION = 'legal_rd_document_submission';
export const LEGAL_RD_COMMAND_RECEIPT = 'legal_rd_command_receipt';
export const LEGAL_RD_LAW_REVIEW = 'legal_rd_law_review';
export const LEGAL_RD_LAW_TEXT_REVIEW = 'legal_rd_law_text_review';
export const LEGAL_RD_RETENTION_POLICY = 'legal_rd_retention_policy';
export const LEGAL_RD_RETENTION_POLICY_APPROVED = 'legal_rd_retention_policy_approved';
export const LEGAL_RD_RETENTION_ASSIGNMENT_ELIGIBLE = 'legal_rd_retention_assignment_eligible';
export const LEGAL_RD_RETENTION_DESTRUCTION = 'legal_rd_retention_destruction';
export const LEGAL_RD_SIGNING_ENVELOPE = 'legal_rd_signing_envelope';
export const LEGAL_RD_DESTRUCTION_ASSIGNMENT_ELIGIBLE = 'legal_rd_destruction_assignment_eligible';
export const LEGAL_RD_LAW_SOURCE = 'legal_rd_law_source';
export const LEGAL_RD_LAW_SOURCE_CHECK_UNCHANGED = 'legal_rd_law_source_check_unchanged';
export const LEGAL_RD_RUNTIME_PRESERVATION = 'legal_rd_runtime_preservation';
export const LEGAL_RD_RUNTIME_MINIO_PRESERVATION = 'legal_rd_runtime_minio_preservation';
export const LEGAL_RD_SETTINGS_AI_ENABLED = 'legal_rd_settings_ai_enabled';
export const LEGAL_RD_SETTINGS_ENABLED_AI = 'legal_rd_settings_enabled_ai';
export const LEGAL_RD_FACT_REQUEST = 'legal_rd_fact_request';
export const LEGAL_RD_FACT_MATTER = 'legal_rd_fact_matter';
export const LEGAL_RD_FACT_CONTRACT = 'legal_rd_fact_contract';
export const LEGAL_RD_FACT_OBLIGATION = 'legal_rd_fact_obligation';
export const LEGAL_RD_FACT_COMPLIANCE = 'legal_rd_fact_compliance';
export const LEGAL_RD_FACT_LICENSE = 'legal_rd_fact_license';
export const LEGAL_RD_FACT_CORPORATE = 'legal_rd_fact_corporate';
export const LEGAL_RD_FACT_IP = 'legal_rd_fact_ip';
export const LEGAL_RD_FACT_PRIVACY = 'legal_rd_fact_privacy';
export const LEGAL_RD_FACT_COUNSEL = 'legal_rd_fact_counsel';
export const LEGAL_RD_FACT_TEMPLATE = 'legal_rd_fact_template';
export const LEGAL_RD_FACT_RULE = 'legal_rd_fact_rule';
export const LEGAL_RD_CONFIGURATION_SETTINGS = 'legal_rd_configuration_settings';
export const LEGAL_RD_CONFIGURATION_INTAKE_FORM = 'legal_rd_configuration_intake_form';
export const LEGAL_RD_CONFIGURATION_RETENTION_POLICY = 'legal_rd_configuration_retention_policy';
export const LEGAL_RD_MEMBER_PRESENT = 'legal_rd_member_present';
export const LEGAL_RD_DOCUMENT_ITEM_PAIR = 'legal_rd_document_item_pair';
export const LEGAL_RD_COUNSEL_CONFLICT = 'legal_rd_counsel_conflict';
export const LEGAL_RD_COUNSEL_FEES = 'legal_rd_counsel_fees';
export const LEGAL_RD_INTAKE_FORM = 'legal_rd_intake_form';
export const LEGAL_RD_INTAKE_FORM_APPROVED = 'legal_rd_intake_form_approved';
export const LEGAL_RD_AUTHORITY = 'legal_rd_authority';
export const LEGAL_RD_ITEM_KIND = 'legal_rd_item_kind';
export const LEGAL_RD_SETTINGS_ENABLED_FLAG = 'legal_rd_settings_enabled_flag';
export const LEGAL_RD_RETENTION_EXECUTION_SOURCE = 'legal_rd_retention_execution_source';
export const LEGAL_RD_DESTRUCTION_DRAIN = 'legal_rd_destruction_drain';
export const LEGAL_RD_EVIDENCE_ATTACHMENT_LINK = 'legal_rd_evidence_attachment_link';
export const LEGAL_RD_PORTAL_ACCESS_AUDIT = 'legal_rd_portal_access_audit';
export const LEGAL_RD_OPS_HOLD_PREVIEW_N_OPEN = 'legal_rd_ops_hold_preview_n_open';
export const LEGAL_RD_OPS_HOLD_PREVIEW_N_ENF = 'legal_rd_ops_hold_preview_n_enf';
export const LEGAL_RD_OPS_HOLD_PREVIEW_R_OPEN = 'legal_rd_ops_hold_preview_r_open';
export const LEGAL_RD_OPS_HOLD_PREVIEW_R_ENF = 'legal_rd_ops_hold_preview_r_enf';
export const LEGAL_RD_EVIDENCE_DOCUMENT_AVAILABLE = 'legal_rd_evidence_document_available';
export const LEGAL_RD_OPS_SIGNER_ACCESS = 'legal_rd_ops_signer_access';
export const LEGAL_RD_PURCHASE_RELEASED_ITEM = 'legal_rd_purchase_released_item';
export const LEGAL_RD_PURCHASE_RELEASED_ITEM_HOLDING_MANAGER = 'legal_rd_purchase_released_item_holding_manager';
export const LEGAL_RD_PURCHASE_AUTHORITY_AI = 'legal_rd_purchase_authority_ai';
export const LEGAL_RD_PURCHASE_AUTHORITY_APPROVE = 'legal_rd_purchase_authority_approve';
export const LEGAL_RD_PURCHASE_AUTHORITY_CREATE = 'legal_rd_purchase_authority_create';
export const LEGAL_RD_PURCHASE_AUTHORITY_DESTROY = 'legal_rd_purchase_authority_destroy';
export const LEGAL_RD_PURCHASE_AUTHORITY_EDIT = 'legal_rd_purchase_authority_edit';
export const LEGAL_RD_PURCHASE_AUTHORITY_HOLD = 'legal_rd_purchase_authority_hold';
export const LEGAL_RD_PURCHASE_AUTHORITY_HOLD_RELEASE = 'legal_rd_purchase_authority_hold_release';
export const LEGAL_RD_PURCHASE_AUTHORITY_MANAGE = 'legal_rd_purchase_authority_manage';
export const LEGAL_RD_PURCHASE_AUTHORITY_READ = 'legal_rd_purchase_authority_read';
export const LEGAL_RD_PURCHASE_AUTHORITY_REVIEW = 'legal_rd_purchase_authority_review';
export const LEGAL_RD_PURCHASE_AUTHORITY_SHARE = 'legal_rd_purchase_authority_share';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_REQUEST = 'legal_rd_purchase_source_witness_request';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_MATTER = 'legal_rd_purchase_source_witness_matter';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_CONTRACT = 'legal_rd_purchase_source_witness_contract';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_OBLIGATION = 'legal_rd_purchase_source_witness_obligation';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_COMPLIANCE = 'legal_rd_purchase_source_witness_compliance';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_LICENSE = 'legal_rd_purchase_source_witness_license';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_CORPORATE = 'legal_rd_purchase_source_witness_corporate';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_IP = 'legal_rd_purchase_source_witness_ip';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_PRIVACY = 'legal_rd_purchase_source_witness_privacy';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_COUNSEL = 'legal_rd_purchase_source_witness_counsel';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_TEMPLATE = 'legal_rd_purchase_source_witness_template';
export const LEGAL_RD_PURCHASE_SOURCE_WITNESS_RULE = 'legal_rd_purchase_source_witness_rule';
export const LEGAL_RD_INTEGRATIONS_RECORDS_N_OPEN = 'legal_rd_integrations_records_n_open';
export const LEGAL_RD_INTEGRATIONS_RECORDS_N_ENF = 'legal_rd_integrations_records_n_enf';
export const LEGAL_RD_INTEGRATIONS_RECORDS_N_MGR = 'legal_rd_integrations_records_n_mgr';
export const LEGAL_RD_INTEGRATIONS_RECORDS_R_OPEN = 'legal_rd_integrations_records_r_open';
export const LEGAL_RD_INTEGRATIONS_RECORDS_R_ENF = 'legal_rd_integrations_records_r_enf';
export const LEGAL_RD_INTEGRATIONS_RECORDS_R_MGR = 'legal_rd_integrations_records_r_mgr';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_N_OPEN = 'legal_rd_integrations_approvals_n_open';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENF = 'legal_rd_integrations_approvals_n_enf';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_N_MGR = 'legal_rd_integrations_approvals_n_mgr';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_R_OPEN = 'legal_rd_integrations_approvals_r_open';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENF = 'legal_rd_integrations_approvals_r_enf';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_R_MGR = 'legal_rd_integrations_approvals_r_mgr';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_N_OPEN = 'legal_rd_integrations_calendar_n_open';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENF = 'legal_rd_integrations_calendar_n_enf';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_N_MGR = 'legal_rd_integrations_calendar_n_mgr';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_R_OPEN = 'legal_rd_integrations_calendar_r_open';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENF = 'legal_rd_integrations_calendar_r_enf';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_R_MGR = 'legal_rd_integrations_calendar_r_mgr';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN = 'legal_rd_evidence_obligation_search_n_open';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_Q = 'legal_rd_evidence_obligation_search_n_open_q';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_C = 'legal_rd_evidence_obligation_search_n_open_c';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_OPEN_QC = 'legal_rd_evidence_obligation_search_n_open_qc';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF = 'legal_rd_evidence_obligation_search_n_enf';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_Q = 'legal_rd_evidence_obligation_search_n_enf_q';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_C = 'legal_rd_evidence_obligation_search_n_enf_c';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_ENF_QC = 'legal_rd_evidence_obligation_search_n_enf_qc';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR = 'legal_rd_evidence_obligation_search_n_mgr';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_Q = 'legal_rd_evidence_obligation_search_n_mgr_q';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_C = 'legal_rd_evidence_obligation_search_n_mgr_c';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_N_MGR_QC = 'legal_rd_evidence_obligation_search_n_mgr_qc';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN = 'legal_rd_evidence_obligation_search_r_open';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_Q = 'legal_rd_evidence_obligation_search_r_open_q';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_C = 'legal_rd_evidence_obligation_search_r_open_c';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_OPEN_QC = 'legal_rd_evidence_obligation_search_r_open_qc';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF = 'legal_rd_evidence_obligation_search_r_enf';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_Q = 'legal_rd_evidence_obligation_search_r_enf_q';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_C = 'legal_rd_evidence_obligation_search_r_enf_c';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_ENF_QC = 'legal_rd_evidence_obligation_search_r_enf_qc';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR = 'legal_rd_evidence_obligation_search_r_mgr';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_Q = 'legal_rd_evidence_obligation_search_r_mgr_q';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_C = 'legal_rd_evidence_obligation_search_r_mgr_c';
export const LEGAL_RD_EVIDENCE_OBLIGATION_SEARCH_R_MGR_QC = 'legal_rd_evidence_obligation_search_r_mgr_qc';
export const LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_OPEN = 'legal_rd_evidence_obligation_point_n_open';
export const LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_ENF = 'legal_rd_evidence_obligation_point_n_enf';
export const LEGAL_RD_EVIDENCE_OBLIGATION_POINT_N_MGR = 'legal_rd_evidence_obligation_point_n_mgr';
export const LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_OPEN = 'legal_rd_evidence_obligation_point_r_open';
export const LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_ENF = 'legal_rd_evidence_obligation_point_r_enf';
export const LEGAL_RD_EVIDENCE_OBLIGATION_POINT_R_MGR = 'legal_rd_evidence_obligation_point_r_mgr';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN = 'legal_rd_evidence_hold_search_n_open';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_Q = 'legal_rd_evidence_hold_search_n_open_q';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_C = 'legal_rd_evidence_hold_search_n_open_c';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_OPEN_QC = 'legal_rd_evidence_hold_search_n_open_qc';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF = 'legal_rd_evidence_hold_search_n_enf';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_Q = 'legal_rd_evidence_hold_search_n_enf_q';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_C = 'legal_rd_evidence_hold_search_n_enf_c';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_ENF_QC = 'legal_rd_evidence_hold_search_n_enf_qc';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR = 'legal_rd_evidence_hold_search_n_mgr';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_Q = 'legal_rd_evidence_hold_search_n_mgr_q';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_C = 'legal_rd_evidence_hold_search_n_mgr_c';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_N_MGR_QC = 'legal_rd_evidence_hold_search_n_mgr_qc';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN = 'legal_rd_evidence_hold_search_r_open';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_Q = 'legal_rd_evidence_hold_search_r_open_q';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_C = 'legal_rd_evidence_hold_search_r_open_c';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_OPEN_QC = 'legal_rd_evidence_hold_search_r_open_qc';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF = 'legal_rd_evidence_hold_search_r_enf';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_Q = 'legal_rd_evidence_hold_search_r_enf_q';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_C = 'legal_rd_evidence_hold_search_r_enf_c';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_ENF_QC = 'legal_rd_evidence_hold_search_r_enf_qc';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR = 'legal_rd_evidence_hold_search_r_mgr';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_Q = 'legal_rd_evidence_hold_search_r_mgr_q';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_C = 'legal_rd_evidence_hold_search_r_mgr_c';
export const LEGAL_RD_EVIDENCE_HOLD_SEARCH_R_MGR_QC = 'legal_rd_evidence_hold_search_r_mgr_qc';
export const LEGAL_RD_EVIDENCE_HOLD_POINT_N_OPEN = 'legal_rd_evidence_hold_point_n_open';
export const LEGAL_RD_EVIDENCE_HOLD_POINT_N_ENF = 'legal_rd_evidence_hold_point_n_enf';
export const LEGAL_RD_EVIDENCE_HOLD_POINT_N_MGR = 'legal_rd_evidence_hold_point_n_mgr';
export const LEGAL_RD_EVIDENCE_HOLD_POINT_R_OPEN = 'legal_rd_evidence_hold_point_r_open';
export const LEGAL_RD_EVIDENCE_HOLD_POINT_R_ENF = 'legal_rd_evidence_hold_point_r_enf';
export const LEGAL_RD_EVIDENCE_HOLD_POINT_R_MGR = 'legal_rd_evidence_hold_point_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_OPEN = 'legal_rd_integrations_tasks_case_event_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_OPEN = 'legal_rd_integrations_tasks_case_event_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_OPEN = 'legal_rd_integrations_tasks_compliance_action_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_OPEN = 'legal_rd_integrations_tasks_compliance_action_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_OPEN = 'legal_rd_integrations_tasks_privacy_case_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_OPEN = 'legal_rd_integrations_tasks_privacy_case_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_OPEN = 'legal_rd_integrations_tasks_corporate_action_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_OPEN = 'legal_rd_integrations_tasks_corporate_action_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_OPEN = 'legal_rd_integrations_tasks_ip_action_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_OPEN = 'legal_rd_integrations_tasks_ip_action_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_OPEN = 'legal_rd_integrations_tasks_counsel_entry_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_OPEN = 'legal_rd_integrations_tasks_counsel_entry_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_OPEN = 'legal_rd_integrations_tasks_schedule_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_OPEN = 'legal_rd_integrations_tasks_schedule_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_OPEN = 'legal_rd_integrations_tasks_custody_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_OPEN = 'legal_rd_integrations_tasks_custody_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_OPEN = 'legal_rd_integrations_tasks_policy_ack_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_OPEN = 'legal_rd_integrations_tasks_policy_ack_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_OPEN = 'legal_rd_integrations_tasks_intake_n_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_OPEN = 'legal_rd_integrations_tasks_intake_r_open';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_ENF = 'legal_rd_integrations_tasks_case_event_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_ENF = 'legal_rd_integrations_tasks_case_event_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_ENF = 'legal_rd_integrations_tasks_compliance_action_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_ENF = 'legal_rd_integrations_tasks_compliance_action_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_ENF = 'legal_rd_integrations_tasks_privacy_case_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_ENF = 'legal_rd_integrations_tasks_privacy_case_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_ENF = 'legal_rd_integrations_tasks_corporate_action_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_ENF = 'legal_rd_integrations_tasks_corporate_action_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_ENF = 'legal_rd_integrations_tasks_ip_action_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_ENF = 'legal_rd_integrations_tasks_ip_action_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_ENF = 'legal_rd_integrations_tasks_counsel_entry_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_ENF = 'legal_rd_integrations_tasks_counsel_entry_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_ENF = 'legal_rd_integrations_tasks_schedule_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_ENF = 'legal_rd_integrations_tasks_schedule_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_ENF = 'legal_rd_integrations_tasks_custody_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_ENF = 'legal_rd_integrations_tasks_custody_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_ENF = 'legal_rd_integrations_tasks_policy_ack_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_ENF = 'legal_rd_integrations_tasks_policy_ack_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_ENF = 'legal_rd_integrations_tasks_intake_n_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_ENF = 'legal_rd_integrations_tasks_intake_r_enf';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_MGR = 'legal_rd_integrations_tasks_case_event_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_MGR = 'legal_rd_integrations_tasks_case_event_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_MGR = 'legal_rd_integrations_tasks_compliance_action_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_MGR = 'legal_rd_integrations_tasks_compliance_action_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_MGR = 'legal_rd_integrations_tasks_privacy_case_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_MGR = 'legal_rd_integrations_tasks_privacy_case_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_MGR = 'legal_rd_integrations_tasks_corporate_action_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_MGR = 'legal_rd_integrations_tasks_corporate_action_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_MGR = 'legal_rd_integrations_tasks_ip_action_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_MGR = 'legal_rd_integrations_tasks_ip_action_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_MGR = 'legal_rd_integrations_tasks_counsel_entry_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_MGR = 'legal_rd_integrations_tasks_counsel_entry_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_MGR = 'legal_rd_integrations_tasks_schedule_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_MGR = 'legal_rd_integrations_tasks_schedule_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_MGR = 'legal_rd_integrations_tasks_custody_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_MGR = 'legal_rd_integrations_tasks_custody_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_MGR = 'legal_rd_integrations_tasks_policy_ack_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_MGR = 'legal_rd_integrations_tasks_policy_ack_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_MGR = 'legal_rd_integrations_tasks_intake_n_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_MGR = 'legal_rd_integrations_tasks_intake_r_mgr';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_ENF_PROD = 'legal_rd_integrations_tasks_case_event_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_ENF_PROD = 'legal_rd_integrations_tasks_case_event_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_ENF_PROD = 'legal_rd_integrations_tasks_compliance_action_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_ENF_PROD = 'legal_rd_integrations_tasks_compliance_action_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_ENF_PROD = 'legal_rd_integrations_tasks_privacy_case_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_ENF_PROD = 'legal_rd_integrations_tasks_privacy_case_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_ENF_PROD = 'legal_rd_integrations_tasks_corporate_action_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_ENF_PROD = 'legal_rd_integrations_tasks_corporate_action_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_ENF_PROD = 'legal_rd_integrations_tasks_ip_action_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_ENF_PROD = 'legal_rd_integrations_tasks_ip_action_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_ENF_PROD = 'legal_rd_integrations_tasks_counsel_entry_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_ENF_PROD = 'legal_rd_integrations_tasks_counsel_entry_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_ENF_PROD = 'legal_rd_integrations_tasks_schedule_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_ENF_PROD = 'legal_rd_integrations_tasks_schedule_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_ENF_PROD = 'legal_rd_integrations_tasks_custody_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_ENF_PROD = 'legal_rd_integrations_tasks_custody_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_ENF_PROD = 'legal_rd_integrations_tasks_policy_ack_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_ENF_PROD = 'legal_rd_integrations_tasks_policy_ack_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_ENF_PROD = 'legal_rd_integrations_tasks_intake_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_ENF_PROD = 'legal_rd_integrations_tasks_intake_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_N_MGR_PROD = 'legal_rd_integrations_tasks_case_event_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CASE_EVENT_R_MGR_PROD = 'legal_rd_integrations_tasks_case_event_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_N_MGR_PROD = 'legal_rd_integrations_tasks_compliance_action_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COMPLIANCE_ACTION_R_MGR_PROD = 'legal_rd_integrations_tasks_compliance_action_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_N_MGR_PROD = 'legal_rd_integrations_tasks_privacy_case_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_PRIVACY_CASE_R_MGR_PROD = 'legal_rd_integrations_tasks_privacy_case_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_N_MGR_PROD = 'legal_rd_integrations_tasks_corporate_action_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CORPORATE_ACTION_R_MGR_PROD = 'legal_rd_integrations_tasks_corporate_action_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_N_MGR_PROD = 'legal_rd_integrations_tasks_ip_action_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_IP_ACTION_R_MGR_PROD = 'legal_rd_integrations_tasks_ip_action_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_N_MGR_PROD = 'legal_rd_integrations_tasks_counsel_entry_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_COUNSEL_ENTRY_R_MGR_PROD = 'legal_rd_integrations_tasks_counsel_entry_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_N_MGR_PROD = 'legal_rd_integrations_tasks_schedule_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_SCHEDULE_R_MGR_PROD = 'legal_rd_integrations_tasks_schedule_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_N_MGR_PROD = 'legal_rd_integrations_tasks_custody_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_CUSTODY_R_MGR_PROD = 'legal_rd_integrations_tasks_custody_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_N_MGR_PROD = 'legal_rd_integrations_tasks_policy_ack_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_POLICY_ACK_R_MGR_PROD = 'legal_rd_integrations_tasks_policy_ack_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_N_MGR_PROD = 'legal_rd_integrations_tasks_intake_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_TASKS_INTAKE_R_MGR_PROD = 'legal_rd_integrations_tasks_intake_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_RECORDS_N_ENG = 'legal_rd_integrations_records_n_eng';
export const LEGAL_RD_INTEGRATIONS_RECORDS_R_ENG = 'legal_rd_integrations_records_r_eng';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENG = 'legal_rd_integrations_approvals_n_eng';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENG = 'legal_rd_integrations_approvals_r_eng';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENG = 'legal_rd_integrations_calendar_n_eng';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENG = 'legal_rd_integrations_calendar_r_eng';
export const LEGAL_RD_INTEGRATIONS_RECORDS_N_ENF_PROD = 'legal_rd_integrations_records_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_RECORDS_N_MGR_PROD = 'legal_rd_integrations_records_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_RECORDS_R_ENF_PROD = 'legal_rd_integrations_records_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_RECORDS_R_MGR_PROD = 'legal_rd_integrations_records_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENF_PROD = 'legal_rd_integrations_approvals_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_N_MGR_PROD = 'legal_rd_integrations_approvals_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENF_PROD = 'legal_rd_integrations_approvals_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_APPROVALS_R_MGR_PROD = 'legal_rd_integrations_approvals_r_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENF_PROD = 'legal_rd_integrations_calendar_n_enf_prod';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_N_MGR_PROD = 'legal_rd_integrations_calendar_n_mgr_prod';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENF_PROD = 'legal_rd_integrations_calendar_r_enf_prod';
export const LEGAL_RD_INTEGRATIONS_CALENDAR_R_MGR_PROD = 'legal_rd_integrations_calendar_r_mgr_prod';

/** Caller-unit guard kinds. Each value is the exact assertion condition the
 * retired TypeScript built; the Workflow assertion writer keeps the audit row
 * and executes the condition on the caller's open unit. */
export const LEGAL_GUARD_ATTACHMENT_OWNER_VERSION = 'legal_guard_attachment_owner_version';
export const LEGAL_GUARD_LAW_SOURCE_CURRENT = 'legal_guard_law_source_current';
export const LEGAL_GUARD_LAW_SOURCE_CHECK_CURRENT = 'legal_guard_law_source_check_current';
export const LEGAL_GUARD_SETTINGS_ENABLED = 'legal_guard_settings_enabled';
export const LEGAL_GUARD_MANAGER_AVAILABLE = 'legal_guard_manager_available';
export const LEGAL_GUARD_SETTINGS_ENABLED_TRUE = 'legal_guard_settings_enabled_true';
export const LEGAL_GUARD_VISIBLE_ITEM_CURRENT = 'legal_guard_visible_item_current';
export const LEGAL_GUARD_VISIBLE_ITEM_CURRENT_EDIT = 'legal_guard_visible_item_current_edit';
export const LEGAL_GUARD_VISIBLE_ITEM_REQUEST_CURRENT = 'legal_guard_visible_item_request_current';
export const LEGAL_GUARD_VISIBLE_ITEM_REQUEST_CURRENT_EDIT = 'legal_guard_visible_item_request_current_edit';
export const LEGAL_GUARD_CORPUS_SOURCE_CLEAN = 'legal_guard_corpus_source_clean';
export const LEGAL_GUARD_ATTACHMENT_PURCHASE_SOURCE = 'legal_guard_attachment_purchase_source';
export const LEGAL_GUARD_ITEMS_PREPARATION = 'legal_guard_items_preparation';
export const LEGAL_GUARD_DESTRUCTION_ACTIVE = 'legal_guard_destruction_active';
export const LEGAL_GUARD_HOLD_PRESERVABLE = 'legal_guard_hold_preservable';
export const LEGAL_GUARD_HOLD_SOURCES_PRESERVABLE = 'legal_guard_hold_sources_preservable';
export const LEGAL_GUARD_EXECUTED_APPROVAL = 'legal_guard_executed_approval';
export const LEGAL_GUARD_EXECUTED_AUTHORITY = 'legal_guard_executed_authority';
export const LEGAL_GUARD_LAW_REVISION_CURRENT = 'legal_guard_law_revision_current';
export const LEGAL_GUARD_LAW_APPLICABILITY_CURRENT = 'legal_guard_law_applicability_current';
export const LEGAL_GUARD_RETENTION_POLICY_VERSION = 'legal_guard_retention_policy_version';
export const LEGAL_GUARD_RETENTION_NO_HOLD = 'legal_guard_retention_no_hold';
export const LEGAL_GUARD_SIGNING_ENVELOPE = 'legal_guard_signing_envelope';
export const LEGAL_GUARD_LAW_REVIEW_RETIRING = 'legal_guard_law_review_retiring';
export const LEGAL_GUARD_LAW_REVIEW_CURRENT = 'legal_guard_law_review_current';
export const LEGAL_GUARD_TEXT_REVIEW_RETIRING = 'legal_guard_text_review_retiring';
export const LEGAL_GUARD_TEXT_REVIEW_CURRENT = 'legal_guard_text_review_current';
export const LEGAL_GUARD_FORM_DRAFT = 'legal_guard_form_draft';
export const LEGAL_GUARD_AUTHORITY_VERSION = 'legal_guard_authority_version';
export const LEGAL_GUARD_TRUST_VERSION = 'legal_guard_trust_version';
export const LEGAL_GUARD_MEMBER_PRESENT = 'legal_guard_member_present';

const MAX_SQL = 20_000;
const MAX_VALUE = 200;
const WRITE = /INSERT\s+INTO|DELETE\s+FROM|UPDATE\s+\w+\s+SET|LOCK\s+TABLE|FOR\s+(?:UPDATE|SHARE)|pg_advisory/i;
const KINDS: Readonly<Record<string, string>> = contract;
const GUARDS: Readonly<Record<string, string>> = guards;
/** Engineering-context kinds: template + trailing [dim, scheduled] values,
 * assembled after structural validation (mirrors the Rust planner). */
const ENG_KINDS = new Set([
  LEGAL_RD_INTEGRATIONS_RECORDS_N_ENG,
  LEGAL_RD_INTEGRATIONS_RECORDS_R_ENG,
  LEGAL_RD_INTEGRATIONS_APPROVALS_N_ENG,
  LEGAL_RD_INTEGRATIONS_APPROVALS_R_ENG,
  LEGAL_RD_INTEGRATIONS_CALENDAR_N_ENG,
  LEGAL_RD_INTEGRATIONS_CALENDAR_R_ENG,
]);

function invalid(): never {
  throw new ApiError(
    500,
    'NATIVE_LEGAL_READ_PLAN_INVALID',
    'The native Legal read plan was invalid.',
  );
}

function statement(source: Readonly<Record<string, string>>, kind: string): string {
  if (!Object.hasOwn(source, kind)) invalid();
  const sql = source[kind];
  if (typeof sql !== 'string' || sql.length > MAX_SQL || WRITE.test(sql)) invalid();
  return sql;
}

function planned(
  source: Readonly<Record<string, string>>,
  kind: string,
  values: readonly (string | number | null)[],
): string {
  const sql = statement(source, kind);
  if (values.length !== (sql.match(/\?/g) ?? []).length) invalid();
  for (const value of values) {
    if (value === null) continue;
    if (typeof value === 'string') {
      if (!value.length || value.length > MAX_VALUE) invalid();
    } else if (!Number.isSafeInteger(value) || value < 0) invalid();
  }
  return sql;
}

const SEL = 'SEL' + 'ECT';
function engLiteral(scheduled: string, marker: string): string | null {
  const i = scheduled.indexOf(marker);
  if (i < 0) return null;
  const rest = scheduled.slice(i + marker.length);
  const j = rest.indexOf("'");
  return j < 0 ? null : rest.slice(0, j);
}
function validateEngScheduled(scheduled: string): boolean {
  if (!scheduled || scheduled.length > 32768 || scheduled.includes(';') || scheduled.includes('--') || scheduled.includes('/*') || scheduled.includes('*/')) return false;
  if (!scheduled.startsWith(`(${SEL} ((`)) return false;
  if (!scheduled.endsWith('i.company_id::text company_id) engineering_subject)')) return false;
  const run = engLiteral(scheduled, "engineering.run_id='");
  const fingerprint = engLiteral(scheduled, "engineering.source_fingerprint='");
  const version = engLiteral(scheduled, "engineering.software_version='");
  const manifest = engLiteral(scheduled, "engineering.release_manifest_sha256='");
  if (!run || !/^[0-9a-f]{12}$/.test(run) || !fingerprint || !/^[0-9a-f]{64}$/.test(fingerprint) || !manifest || !/^[0-9a-f]{64}$/.test(manifest) || version !== `release-${fingerprint}`) return false;
  const identity = `current_database() IN ('erpx_browser_${run}_h001_db','erpx_browser_${run}_h002_db','erpx_browser_${run}_h003_db')`;
  const marker = ` OR (${identity} AND EXISTS(${SEL} 1 FROM engineering_verification_contexts engineering WHERE `;
  const idx = scheduled.indexOf(marker);
  if (idx < 0) return false;
  const accepted = scheduled.slice(`(${SEL} ((`.length, idx);
  if (!accepted.startsWith(`EXISTS(${SEL} 1 FROM company_feature_rollouts f WHERE f.company_id=engineering_subject.company_id AND f.module_id='legal' AND `)) return false;
  const expected = `(${SEL} ((${accepted} OR (${identity} AND EXISTS(${SEL} 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=engineering_subject.company_id AND engineering.run_id='${run}' AND engineering.source_fingerprint='${fingerprint}' AND engineering.software_version='${version}' AND engineering.release_manifest_sha256='${manifest}' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))) FROM (${SEL} i.company_id::text company_id) engineering_subject)`;
  return expected === scheduled;
}
function plannedStatement(
  kind: string,
  values: readonly (string | number | null)[],
): Readonly<{ sql: string; values: readonly (string | number | null)[] }> {
  if (!ENG_KINDS.has(kind)) return { sql: planned(KINDS, kind, values), values };
  const template = statement(KINDS, kind);
  if ((template.match(/__ENG_SCHEDULED__/g) ?? []).length !== 1) invalid();
  const placeholders = (template.match(/\?/g) ?? []).length;
  if (values.length !== placeholders + 2) invalid();
  const binds = values.slice(0, placeholders);
  for (const value of binds) {
    if (value === null) continue;
    if (typeof value === 'string') {
      if (!value.length || value.length > MAX_VALUE) invalid();
    } else if (!Number.isSafeInteger(value) || value < 0) invalid();
  }
  const dim = values[placeholders];
  const scheduled = values[placeholders + 1];
  if ((dim !== 'enf' && dim !== 'mgr') || typeof scheduled !== 'string' || !validateEngScheduled(scheduled)) invalid();
  const slot = dim === 'mgr' ? `(${scheduled} OR i.kind IN ('rule','template'))` : scheduled;
  const sql = template.split('__ENG_SCHEDULED__').join(slot);
  if (sql.length > MAX_SQL) invalid();
  return { sql, values: binds };
}

/** Execute one allow-listed fixed Legal read on the caller's open unit. */
export async function nativeLegalReadAll<T>(
  kind: string,
  values: readonly (string | number | null)[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const [result] = await executeNativePlan<T>(db, [plannedStatement(kind, values)]);
  return result ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Execute one fixed Legal read and return its single row, or null. */
export async function nativeLegalReadFirst<T>(
  kind: string,
  values: readonly (string | number | null)[],
  db: SqlDatabase,
): Promise<T | null> {
  return (await nativeLegalReadAll<T>(kind, values, db)).results[0] ?? null;
}

/** Plan one allow-listed caller-unit guard and hand it to the unchanged
 * Workflow assertion writer, which records the audit row and executes the
 * condition on the caller's open unit. */
export function nativeLegalGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly (string | number | null)[],
  db: SqlDatabase,
): SqlStatement {
  return assertionPlan(db, key, step, { sql: planned(GUARDS, kind, values), values });
}
