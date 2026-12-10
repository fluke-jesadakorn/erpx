import 'server-only';
import { createHash } from 'node:crypto';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import { nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';

/**
 * Strict private transport for the identity_access Control read-plan port.
 *
 * The axum owner plans one registered statement; this bridge
 * never emits SQL, accepts no SQL from a caller and has no fallback. The
 * caller executes the returned statement on its own already-open Control unit,
 * so its lease and snapshot semantics are preserved. Missing configuration,
 * transport failure, wrong arity or an unexpected statement hash fails closed.
 */
export const PC_REVOKED_SESSION = 'pc_revoked_session';
export const PC_PLATFORM_ASSIGNMENTS = 'pc_platform_assignments';
export const PC_PLATFORM_SELF_ASSIGNMENTS = 'pc_platform_self_assignments';
export const PC_FINANCE_SETUP_CANDIDATES = 'pc_finance_setup_candidates';
export const PC_FINANCE_SETUP_INDEPENDENT = 'pc_finance_setup_independent';
export const PC_PEOPLE_ACCESS_IDENTITIES = 'pc_people_access_identities';
export const PC_APPROVAL_OVERRIDE_AUTHORITY = 'pc_approval_override_authority';
export const PC_APPROVAL_OVERRIDE_CURRENT = 'pc_approval_override_current';
export const PC_APPROVAL_SCOPED_ROLE = 'pc_approval_scoped_role';
export const PC_PEOPLE_ACCESS_HIERARCHIES = 'pc_people_access_hierarchies';
export const PC_PEOPLE_ACCESS_EXTERNAL_ORGS = 'pc_people_access_external_orgs';
export const PC_PEOPLE_ACCESS_EXTERNAL_TEAMS = 'pc_people_access_external_teams';
export const PC_PEOPLE_ACCESS_EXTERNAL_SUBJECTS = 'pc_people_access_external_subjects';
export const PC_PEOPLE_ACCESS_ROLES = 'pc_people_access_roles';
export const PC_PEOPLE_ACCESS_ASSIGNMENTS = 'pc_people_access_assignments';
export const PC_PEOPLE_ACCESS_PARENT_ASSIGNMENT = 'pc_people_access_parent_assignment';
export const PC_PEOPLE_ACCESS_MEMBERS = 'pc_people_access_members';
export const PC_PEOPLE_ACCESS_INTERNAL_SUBJECTS = 'pc_people_access_internal_subjects';
export const PC_LOCK_IAM_PERMISSIONS_SHARE = 'pc_lock_iam_permissions_share';
export const PC_ACCESS_DIAGNOSIS_NODE = 'pc_access_diagnosis_node';
export const PC_ACCESS_DIAGNOSIS_PARENT = 'pc_access_diagnosis_parent';
export const PC_PROFILE_ACCOUNT_USER = 'pc_profile_account_user';
export const PC_DIRECTORY_USER_NAME_EMAIL = 'pc_directory_user_name_email';
export const PC_PROJECT_CURRENT_AUTHORITY = 'pc_project_current_authority';
export const PC_PROJECT_CURRENT_WORK_AUTHORITY = 'pc_project_current_work_authority';
export const PC_LEGAL_EVIDENCE_SAME_PERSON = 'pc_legal_evidence_same_person';
export const PC_RECORDS_ASSIGNMENT_EXISTS = 'pc_records_assignment_exists';
export const PC_AGENT_ASSIGNMENT_PROBE = 'pc_agent_assignment_probe';
export const PC_PAYROLL_ACTIVE_GRANT = 'pc_payroll_active_grant';
export const PC_INBOX_AUDIENCE_RECIPIENTS = 'pc_inbox_audience_recipients';
export const PC_INBOX_ACTIVE_FANOUT = 'pc_inbox_active_fanout';
export const PC_COLLAB_TEXT_MENTION_ACCOUNTS = 'pc_collab_text_mention_accounts';
export const PC_MEMBER_DIRECTORY_MEMBER_IDS = 'pc_member_directory_member_ids';
export const PC_CAPTURE_JOB_ASSIGNMENT_VERSION = 'pc_capture_job_assignment_version';
export const PC_PRINCIPAL_SEARCH_PEOPLE = 'pc_principal_search_people';
export const PC_RETIREMENT_DIRECTORY_EVIDENCE = 'pc_retirement_directory_evidence';
export const PC_RETIREMENT_CLEARANCE_OWNERS = 'pc_retirement_clearance_owners';
export const PC_PMS_SOURCE_RECIPIENTS = 'pc_pms_source_recipients';
export const PC_LEGAL_PEOPLE_SOURCE = 'pc_legal_people_source';
export const PC_LOCK_MIGRATION_PERSON = 'pc_lock_migration_person';
export const PC_ATTACHMENT_WORKSPACE_LOCK = 'pc_attachment_workspace_lock';
export const PC_ATTACHMENT_ASSIGNMENT_SHARE = 'pc_attachment_assignment_share';
export const PC_EXECUTIVE_ACTIVE_GRANT = 'pc_executive_active_grant';
export const PC_FINANCE_DUE_ASSIGNMENT = 'pc_finance_due_assignment';
export const PC_PUSH_SESSION_GUARD = 'pc_push_session_guard';
export const PC_ACCOUNT_DIRECTORY_GATE = 'pc_account_directory_gate';
export const PC_PUSH_SESSION_EXISTS = 'pc_push_session_exists';
export const PC_FINANCE_DELEGATED_ASSIGNMENT = 'pc_finance_delegated_assignment';
export const PC_FINANCE_ATTACHMENT_REVIEW_VERSION = 'pc_finance_attachment_review_version';
export const PC_FINANCE_ATTACHMENT_MIGRATION_VERSION = 'pc_finance_attachment_migration_version';
export const PC_OPERATIONS_WORKSPACE_CANDIDATES = 'pc_operations_workspace_candidates';
export const PC_PAYROLL_ADVANCE_ALERT_TARGET = 'pc_payroll_advance_alert_target';
export const PC_PAYROLL_CORRECTION_ALERT_TARGET = 'pc_payroll_correction_alert_target';
export const PC_EXECUTIVE_CURRENT_AUTHORITY = 'pc_executive_current_authority';
export const PC_SSO_CENTRAL_BINDING = 'pc_sso_central_binding';
export const PC_SSO_PARENT_SESSION = 'pc_sso_parent_session';
export const PC_ATTACHMENT_REVIEW_IMAGE = 'pc_attachment_review_image';
export const PC_ATTACHMENT_MIGRATION_IMAGE = 'pc_attachment_migration_image';
export const PC_LEGACY_COMPANY_EXISTS = 'pc_legacy_company_exists';
export const PC_LEGACY_ASSIGNMENTS_ROWS = 'pc_legacy_assignments_rows';
export const PC_LEGACY_DIRECTORY_STALE = 'pc_legacy_directory_stale';
export const PC_LEGACY_WITNESS_VALID = 'pc_legacy_witness_valid';
export const PC_LEGACY_TRANSITION_DEADLINE = 'pc_legacy_transition_deadline';
export const PC_STAFF_COMPANY_AUTHORITY = 'pc_staff_company_authority';
export const PC_STAFF_PERSON_ASSIGNMENT_GUARD = 'pc_staff_person_assignment_guard';
export const PC_STAFF_COMPANY_AUTHORITY_GUARD = 'pc_staff_company_authority_guard';
export const PC_IAM_CURRENT_AUTHORITY_GUARD = 'pc_iam_current_authority_guard';
export const PC_HR_APPOINTMENT_GUARD = 'pc_hr_appointment_guard';
export const PC_OPERATIONS_EXCEPTIONS_GUARD = 'pc_operations_exceptions_guard';
export const PC_OPERATIONS_REVIEW_AUTHORITY_GUARD = 'pc_operations_review_authority_guard';
export const PC_ACTIVE_DECISION_ROLE_GUARD = 'pc_active_decision_role_guard';
export const PC_LOCK_QUEUED_AUTHORITY_SHARE = 'pc_lock_queued_authority_share';
export const PC_STAFF_REQUEST_ROUTE = 'pc_staff_request_route';
export const PC_LEGACY_LOCK_TIMEOUT = 'pc_legacy_lock_timeout';
export const PC_LEGACY_TABLE_LOCK = 'pc_legacy_table_lock';
export const PC_WORKER_STARTUP_JOB_AUTHORITY = 'pc_worker_startup_job_authority';
export const PC_EMPLOYEE_REQUEST_ACT_ON = 'pc_employee_request_act_on';
export const PC_MY_ACCESS_ASSIGNMENTS = 'pc_my_access_assignments';
export const PC_DIRECTORY_PERSON_ASSIGNMENTS = 'pc_directory_person_assignments';
export const PC_EXEC_RECIPIENT_PREVIEW_ASSIGNMENTS = 'pc_exec_recipient_preview_assignments';
export const PC_EXEC_RECIPIENT_ACTIVE_CONTEXTS = 'pc_exec_recipient_active_contexts';
export const PC_EXEC_RECIPIENT_CONTEXT = 'pc_exec_recipient_context';
export const PC_MANAGE_ERPX_GRANTS = 'pc_manage_erpx_grants';
export const PC_IAM_SERVICE_NODES = 'pc_iam_service_nodes';
export const PC_IAM_MAPPINGS_ALL = 'pc_iam_mappings_all';
export const PC_IAM_MAPPINGS_SCOPED = 'pc_iam_mappings_scoped';
export const PC_IAM_REVIEWS_SCOPED = 'pc_iam_reviews_scoped';
export const PC_IAM_REVIEWS_PLATFORM = 'pc_iam_reviews_platform';
export const PC_WORKFLOW_ROLE_POOLS = 'pc_workflow_role_pools';
export const PC_WORKFLOW_ROLE_USERS = 'pc_workflow_role_users';
export const PC_EMPLOYEE_REQUEST_LIST = 'pc_employee_request_list';
export const PC_IAM_AUTHORITY_PLATFORM = 'pc_iam_authority_platform';
export const PC_IAM_AUTHORITY_COMPANY = 'pc_iam_authority_company';
export const PC_IAM_ASSIGNMENTS_PLATFORM = 'pc_iam_assignments_platform';
export const PC_IAM_ASSIGNMENTS_COMPANY = 'pc_iam_assignments_company';
export const PC_IAM_ASSIGNMENTS_SCOPED = 'pc_iam_assignments_scoped';
export const PC_STAFF_ACTIVE_PERSON = 'pc_staff_active_person';
export const PC_ACCOUNT_AUTHORITY_SNAPSHOT = 'pc_account_authority_snapshot';
export const PC_EXEC_ACTIVE_EVIDENCE_HOLDING = 'pc_exec_active_holding';
export const PC_EXEC_ACTIVE_EVIDENCE_BRANCH = 'pc_exec_active_branch';
export const PC_EXEC_ACTIVE_EVIDENCE_DEPARTMENT = 'pc_exec_active_department';
export const PC_EXEC_PENDING_EVIDENCE_HOLDING = 'pc_exec_pending_holding';
export const PC_EXEC_PENDING_EVIDENCE_BRANCH = 'pc_exec_pending_branch';
export const PC_EXEC_PENDING_EVIDENCE_DEPARTMENT = 'pc_exec_pending_department';
export const PC_PAYROLL_CANCELLATION_GRANT = 'pc_payroll_cancellation_grant';
export const PC_PAYROLL_RECOVERY_GRANT = 'pc_payroll_recovery_grant';
export const PC_PAYROLL_RECOVERY_GRANT_GUARD = 'pc_payroll_recovery_grant_guard';
export const PC_PAYROLL_CANCELLATION_GRANT_GUARD = 'pc_payroll_cancellation_grant_guard';
export const PC_EXEC_REPORT_TARGET_GUARD = 'pc_exec_report_target_guard';
export const PC_WORKFLOW_CONTEXT_GUARD = 'pc_workflow_context_guard';
export const PC_WORKFLOW_ASSIGNMENT_VERSION_GUARD = 'pc_workflow_assignment_version_guard';
export const PC_WORKFLOW_ASSIGNMENT_GUARD = 'pc_workflow_assignment_guard';
export const PC_CALENDAR_ACTIVE_RECIPIENTS = 'pc_calendar_active_recipients';
export const PC_SYSTEM_EVIDENCE_LOCK_IAM_REVIEW = 'pc_system_evidence_lock_iam_review';
export const PC_SYSTEM_EVIDENCE_LOCK_IAM_MIGRATION = 'pc_system_evidence_lock_iam_migration';
export const PC_SYSTEM_EVIDENCE_LOCK_PEOPLE_PROVISION_OPERATION = 'pc_system_evidence_lock_people_provision_operation';
export const PC_SYSTEM_EVIDENCE_UPDATE_IAM_REVIEW = 'pc_system_evidence_update_iam_review';
export const PC_SYSTEM_EVIDENCE_UPDATE_IAM_MIGRATION = 'pc_system_evidence_update_iam_migration';
export const PC_SYSTEM_EVIDENCE_UPDATE_PEOPLE_PROVISION_OPERATION = 'pc_system_evidence_update_people_provision_operation';
export const PC_EXEC_ACTIVE_EVIDENCE_SEARCH = 'pc_exec_active_evidence_search';
export const PC_EXEC_PENDING_EVIDENCE_SEARCH = 'pc_exec_pending_evidence_search';
export const PC_BRANCH_COVERS_REVIEW = 'pc_branch_covers_review';
export const PC_UM_ATTACHMENT_COMPANIES = 'pc_um_attachment_companies';
export const PC_WORKER_STARTUP_SUBJECT_OPTIONS = 'pc_worker_startup_subject_options';
export const PC_FINANCE_ATTACHMENT_REVIEW_GUARD = 'pc_finance_attachment_review_guard';
export const PC_FINANCE_ATTACHMENT_MIGRATION_GUARD = 'pc_finance_attachment_migration_guard';
export const PC_PEOPLE_DIRECTORY_MEMBER_LINK_GUARD = 'pc_people_directory_member_link_guard';
export const PC_GRANT_SCOPE_NODE = 'pc_grant_scope_node';
export const PC_ADMIN_WORKSPACE_ACTOR_SCOPE = 'pc_admin_workspace_actor_scope';
export const PC_ADMIN_WORKSPACE_ACTOR_SCOPE_HR = 'pc_admin_workspace_actor_scope_hr';
export const PC_BETA_TEAM_INVITATION_ACTIVE = 'pc_beta_team_invitation_active';
export const PC_KNOWN_DIRECTORY_GROUP = 'pc_known_directory_group';
export const PC_QUEUED_PERMISSION_AUTHORITY = 'pc_queued_permission_authority';
export const PC_QUEUED_ACCOUNT_AUTHORITY = 'pc_queued_account_authority';
export const PC_QUEUED_ACCOUNT_AUTHORITY_CONTEXT = 'pc_queued_account_authority_context';
export const PC_QUEUED_ACCOUNT_HR = 'pc_queued_account_hr';
export const PC_QUEUED_ACCOUNT_CONTEXT_HR = 'pc_queued_account_context_hr';
export const PC_ATTACHMENT_REVIEW_VERSION_STEP = 'pc_attachment_review_version_step';
export const PC_ATTACHMENT_MIGRATION_VERSION_STEP = 'pc_attachment_migration_version_step';
export const PC_PMS_ASSIGNEE_SCOPE = 'pc_pms_assignee_scope';
export const PC_MESSAGING_PEOPLE = 'pc_messaging_people';
export const PC_MESSAGING_PEOPLE_TEAM = 'pc_messaging_people_team';
export const PC_DIRECTORY_USER_EMAIL = 'pc_directory_user_email';
export const PC_DIRECTORY_USER_ID_NAME_EMAIL = 'pc_directory_user_id_name_email';
export const PC_USER_IDS_NAME_EMAIL_JSON = 'pc_user_ids_name_email_json';
export const PC_PMS_COMMAND_RECIPIENTS = 'pc_pms_command_recipients';
export const PC_WORKER_STARTUP_SUBJECTS = 'pc_worker_startup_subjects';
export const PC_ATTACHMENT_READ_LOCKS = 'pc_attachment_read_locks';
export const PC_LEGAL_AI_ASSIGNMENT = 'pc_legal_ai_assignment';
export const PC_LEGAL_AI_CONTEXT = 'pc_legal_ai_context';
export const PC_LEGAL_AI_LEASE = 'pc_legal_ai_lease';
export const PC_LEGAL_AI_AFTER_GENERATION = 'pc_legal_ai_after_generation';
export const PC_CALENDAR_COMMAND_AUTHORITY = 'pc_calendar_command_authority';
export const PC_CALENDAR_SAME_PERSON = 'pc_calendar_same_person';
export const PC_ELIGIBLE_ROLE_USERS = 'pc_eligible_role_users';
export const PC_PLATFORM_REVOKED_SESSION = 'pc_platform_revoked_session';
export const PC_ACTIVE_HOLDING_PROFILE_MEMBER = 'pc_active_holding_profile_member';
export const PC_FLOW_ROUTING_MEMBERS = 'pc_flow_routing_members';
export const PC_BETA_ACCESS_POLICY = 'pc_beta_access_policy';
export const PC_COMMERCIAL_SEAT_CANDIDATES = 'pc_commercial_seat_candidates';
export const PC_ORGANIZATION_CHANGE_ASSIGNMENT_ACTIVE = 'pc_organization_change_assignment_active';
export const PC_LOCK_IAM_REVIEWS_SHARE = 'pc_lock_iam_reviews_share';
export const PC_CURRENT_ASSIGNMENT_POLICY = 'pc_current_assignment_policy';
export const PC_STAFF_TASK_CONFIGURE_GUARD = 'pc_staff_task_configure_guard';
export const PC_COLLABORATION_HOME_PERSON_GUARD = 'pc_collaboration_home_person_guard';
export const PC_DIRECTORY_ASSIGNMENT_FACTS = 'pc_directory_assignment_facts';
export const PC_ACCESS_REVIEW_ALERT_AUTHORITY = 'pc_access_review_alert_authority';
export const PC_INVITATION_REVIEW_STATUS = 'pc_invitation_review_status';
export const PC_DIRECTORY_FIELD_STATE = 'pc_directory_field_state';
export const PC_DIRECTORY_FIELD_IDENTITIES = 'pc_directory_field_identities';
export const PC_PROVIDER_CONTEXT = 'pc_provider_context';
export const PC_WORKSPACE_PREFERENCE = 'pc_workspace_preference';
export const PC_CONTEXT_RECEIPT = 'pc_context_receipt';
export const PC_CONNECTION_ROUTE = 'pc_connection_route';
export const PC_MFA_ENABLED = 'pc_mfa_enabled';
export const PC_INVITATION_WAITING = 'pc_invitation_waiting';
export const PC_DELIVERABLE_INVITATION = 'pc_deliverable_invitation';
export const PC_FRESH_MFA = 'pc_fresh_mfa';
export const PC_PREF_BINDING_PROBE = 'pc_pref_binding_probe';
export const PC_PREF_SESSION_SHARE = 'pc_pref_session_share';
export const PC_PREF_SESSION_IMAGE = 'pc_pref_session_image';
export const PC_PREF_BINDING_SHARE = 'pc_pref_binding_share';
export const PC_PREF_PARENT_BINDING_SHARE = 'pc_pref_parent_binding_share';
export const PC_WORKFLOW_ACTIVE_CONTEXT = 'pc_workflow_active_context';
export const PC_QUEUED_ASSIGNMENT_VERSION = 'pc_queued_assignment_version';
export const PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS = 'pc_diagnosis_platform_assignments';
export const PC_DIAGNOSIS_MEMBER_PROBE = 'pc_diagnosis_member_probe';
export const PC_DIAGNOSIS_ASSIGNMENTS = 'pc_diagnosis_assignments';
export const PC_WORKER_STARTUP_MEMBERS = 'pc_worker_startup_members';
export const PC_WORKER_STARTUP_LINKAGE = 'pc_worker_startup_linkage';
export const PC_WORKER_STARTUP_RETAINED = 'pc_worker_startup_retained';
export const PC_WORKER_STARTUP_EVIDENCE = 'pc_worker_startup_evidence';
export const PC_ASSIGNMENT_WORKFLOW_APPROVER = 'pc_assignment_workflow_approver';
export const PC_ASSIGNMENT_LIFECYCLE_CLEARANCE = 'pc_assignment_lifecycle_clearance';
export const PC_PAYROLL_MAPPING_REVIEW = 'pc_payroll_mapping_review';
export const PC_PAYROLL_RUN_REVIEW = 'pc_payroll_run_review';
export const PC_PAYROLL_BATCH_REVIEW = 'pc_payroll_batch_review';
export const PC_UM_GROUP_TECHNOLOGY = 'pc_um_group_technology';
export const PC_UM_GROUP_LIFECYCLE = 'pc_um_group_lifecycle';
export const PC_PROTECTED_PERSON_OWNER = 'pc_protected_person_owner';
export const PC_PROTECTED_PERSON_GUARD = 'pc_protected_person_guard';
export const PC_MIGRATION_BATCH_LOCK = 'pc_migration_batch_lock';
export const PC_FRESH_REVIEWED_CONNECTION = 'pc_fresh_reviewed_connection';
export const PC_RECOVERY_ADMINISTRATORS = 'pc_recovery_administrators';
export const PC_PLATFORM_IDENTITY_PROBE = 'pc_platform_identity_probe';
export const PC_LIFECYCLE_PREVIEW_ASSIGNMENTS = 'pc_lifecycle_preview_assignments';
export const PC_LIFECYCLE_WORK_REVIEWS = 'pc_lifecycle_work_reviews';
export const PC_LIFECYCLE_ROLE_REVISION = 'pc_lifecycle_role_revision';
export const PC_LIFECYCLE_CONNECTION_PROBE = 'pc_lifecycle_connection_probe';
export const PC_TECHNOLOGY_CONNECTION_INVENTORY = 'pc_technology_connection_inventory';
export const PC_TECHNOLOGY_DIRECTORY_MEMBERS = 'pc_technology_directory_members';
export const PC_TECHNOLOGY_OPERATOR_AUTHORITY = 'pc_technology_operator_authority';
export const PC_COMMERCIAL_SESSION_BINDING = 'pc_commercial_session_binding';
export const PC_COMMERCIAL_PROVIDER_SELECTION = 'pc_commercial_provider_selection';
export const PC_INDEPENDENT_REVIEW_LOCK = 'pc_independent_review_lock';
export const PC_ROLE_POLICY_LOCK = 'pc_role_policy_lock';
export const PC_ASSIGNMENT_ACTIVE_PROBE = 'pc_assignment_active_probe';
export const PC_DIRECTORY_STATE_LOCK = 'pc_directory_state_lock';
export const PC_DIRECTORY_STATE = 'pc_directory_state';
export const PC_MIGRATION_UNLINKED_IDENTITY = 'pc_migration_unlinked_identity';
export const PC_TECHNOLOGY_PARENT_EXPIRY = 'pc_technology_parent_expiry';
export const PC_TECHNOLOGY_MEMBERSHIP_SOURCES = 'pc_technology_membership_sources';
export const PC_TECHNOLOGY_DIRECTORY_CHILDREN = 'pc_technology_directory_children';
export const PC_COMMERCIAL_CURRENT_AUTHORITY = 'pc_commercial_current_authority';
export const PC_TRANSACTION_DIRECTORY_IDENTITY = 'pc_transaction_directory_identity';
export const PC_TRANSACTION_RECEIPT = 'pc_transaction_receipt';
export const PC_IAM_MIGRATIONS_PAGE = 'pc_iam_migrations_page';
export const PC_IAM_RECENT_AUDIT = 'pc_iam_recent_audit';
export const PC_LIFECYCLE_GPO_ACCOUNTS = 'pc_lifecycle_gpo_accounts';
export const PC_DIRECTORY_PREVIEW_CONNECTION = 'pc_directory_preview_connection';
export const PC_DIRECTORY_PREVIEW_LIFECYCLE = 'pc_directory_preview_lifecycle';
export const PC_DIRECTORY_PREVIEW_VERIFIED_ACCOUNT = 'pc_directory_preview_verified_account';
export const PC_DIRECTORY_PREVIEW_RELATED_CONNECTIONS = 'pc_directory_preview_related_connections';
export const PC_DIRECTORY_PREVIEW_PROTECTED_ACCOUNT = 'pc_directory_preview_protected_account';
export const PC_DIRECTORY_PREVIEW_COMPANIES = 'pc_directory_preview_companies';
export const PC_SAME_PERSON_QUERY = 'pc_same_person_query';
export const PC_MEMBER_FOR_SHARE = 'pc_member_for_share';
export const PC_ASSIGNMENT_ACTIVE_QUERY = 'pc_assignment_active_query';
export const PC_ROLE_ALLOWS_ALLOWED = 'pc_role_allows_allowed';
export const PC_ROLE_ALLOWS_OK = 'pc_role_allows_ok';
export const PC_EMERGENCY_MEMBER_PAIR = 'pc_emergency_member_pair';
export const PC_ROLE_LOCK = 'pc_role_lock';
export const PC_USER_ID_ATTRIBUTE = 'pc_user_id_attribute';
export const PC_REVOKED_SESSION_QUERY = 'pc_revoked_session_query';
export const PC_WORK_CONTEXT_LOCK = 'pc_work_context_lock';
export const PC_ACTIVE_IAM_ROLE_REVISION = 'pc_active_iam_role_revision';
export const PC_TECHNOLOGY_ADVISORY_LOCK = 'pc_technology_advisory_lock';
export const PC_CONNECTION_LOOKUP = 'pc_connection_lookup';
export const PC_LIFECYCLE_GROUP_PROBE = 'pc_lifecycle_group_probe';
export const PC_LIFECYCLE_REVIEW_CASE_PROBE = 'pc_lifecycle_review_case_probe';
export const PC_LIFECYCLE_WORKER_AUTHORITY = 'pc_lifecycle_worker_authority';
export const PC_RETIREMENT_CLEARANCE_OWNER = 'pc_retirement_clearance_owner';
export const PC_MIGRATION_MFA_PROBE = 'pc_migration_mfa_probe';
export const PC_PROTECTED_MIGRATION_IDENTITY = 'pc_protected_migration_identity';
export const PC_MIGRATION_IDENTITY_LOCK = 'pc_migration_identity_lock';
export const PC_MFA_ENABLED_PROBE = 'pc_mfa_enabled_probe';
export const PC_SESSION_EXISTS = 'pc_session_exists';
export const PC_POLICY_GRANT_REVIEW_PROBE = 'pc_policy_grant_review_probe';
export const PC_PENDING_INVITATION_PROBE = 'pc_pending_invitation_probe';
export const PC_SESSION_IDS_BY_USER = 'pc_session_ids_by_user';
export const PC_SUSPENDED_MEMBER_PROBE = 'pc_suspended_member_probe';
export const PC_MEMBER_LOCK = 'pc_member_lock';
export const PC_GRANT_PARENT_GRANTABLE = 'pc_grant_parent_grantable';
export const PC_GRANT_TARGET_MEMBER = 'pc_grant_target_member';
export const PC_PUBLISHED_ROLE_GRANT = 'pc_published_role_grant';
export const PC_GRANT_MODULE_PERMISSIONS = 'pc_grant_module_permissions';
export const PC_LIFECYCLE_DIRECTORY_GUARD = 'pc_lifecycle_directory_guard';
export const PC_BEGIN_SERIALIZABLE = 'pc_begin_serializable';
export const PC_BEGIN_REPEATABLE_READ_ONLY = 'pc_begin_repeatable_read_only';
export const PC_COMMIT = 'pc_commit';
export const PC_ROLLBACK = 'pc_rollback';
export const PC_ASSIGNMENT_LOCK_COMPANY = 'pc_assignment_lock_company';
export const PC_ASSIGNMENT_LOCK_PLATFORM = 'pc_assignment_lock_platform';
export const PC_RECOVERY_ADMIN_COMPANY = 'pc_recovery_admin_company';
export const PC_RECOVERY_ADMIN_PLATFORM = 'pc_recovery_admin_platform';
export const PC_ADMIN_LOCK_COMPANY = 'pc_admin_lock_company';
export const PC_ADMIN_LOCK_PLATFORM = 'pc_admin_lock_platform';
export const PC_REVOKE_ASSIGNMENT_COMPANY = 'pc_revoke_assignment_company';
export const PC_REVOKE_ASSIGNMENT_PLATFORM = 'pc_revoke_assignment_platform';
export const PC_PROPOSER_AUTHORITY_COMPANY = 'pc_proposer_authority_company';
export const PC_PROPOSER_AUTHORITY_PLATFORM = 'pc_proposer_authority_platform';
export const PC_REVIEWER_AFFECTED_COMPANY = 'pc_reviewer_affected_company';
export const PC_REVIEWER_AFFECTED_PLATFORM = 'pc_reviewer_affected_platform';
export const PC_INVALIDATE_ROLE_COMPANY = 'pc_invalidate_role_company';
export const PC_INVALIDATE_ROLE_PLATFORM = 'pc_invalidate_role_platform';
export const PC_TRANSACTION_ASSIGNMENT_COMPANY = 'pc_transaction_assignment_company';
export const PC_TRANSACTION_ASSIGNMENT_PLATFORM = 'pc_transaction_assignment_platform';
export const PC_RECOVERY_AUTHORITY_COMPANY = 'pc_recovery_authority_company';
export const PC_RECOVERY_AUTHORITY_PLATFORM = 'pc_recovery_authority_platform';
export const PC_RECOVERY_OWNER_COMPANY = 'pc_recovery_owner_company';
export const PC_RECOVERY_OWNER_PLATFORM = 'pc_recovery_owner_platform';
export const PC_GRANT_PARENT_LOCK_COMPANY = 'pc_grant_parent_lock_company';
export const PC_GRANT_PARENT_LOCK_PLATFORM = 'pc_grant_parent_lock_platform';
export const PC_GRANT_REVIEWER_EXPIRY_COMPANY = 'pc_grant_reviewer_expiry_company';
export const PC_GRANT_REVIEWER_EXPIRY_PLATFORM = 'pc_grant_reviewer_expiry_platform';
export const PC_API_USER_ASSIGNMENT_COMPANY = 'pc_api_user_assignment_company';
export const PC_API_USER_ASSIGNMENT_PLATFORM = 'pc_api_user_assignment_platform';
export const PC_API_USER_GRANT_LOCKS_COMPANY = 'pc_api_user_grant_locks_company';
export const PC_API_USER_GRANT_LOCKS_PLATFORM = 'pc_api_user_grant_locks_platform';
export const PC_DIRECTORY_REVOKE_COMPANY = 'pc_directory_revoke_company';
export const PC_DIRECTORY_REVOKE_PLATFORM = 'pc_directory_revoke_platform';
export const PC_IAM_AUDIT_FEED = 'pc_iam_audit_feed';
export const PC_REVIEW_CAMPAIGN_PAGE = 'pc_review_campaign_page';
export const PC_DIRECTORY_IDENTITY_LINKS = 'pc_directory_identity_links';
export const PC_DIRECTORY_AFFECTED_POSITIONS = 'pc_directory_affected_positions';
export const PC_DIRECTORY_COMPANY_NAMES = 'pc_directory_company_names';
export const PC_DIRECTORY_AFFECTED_PEOPLE = 'pc_directory_affected_people';
export const PC_DIRECTORY_MEMBERSHIP_CLAIMS = 'pc_directory_membership_claims';
export const PC_USER_ID_NAME_EMAIL_JSON = 'pc_user_id_name_email_json';
export const PC_USER_ID_NAME_JSON = 'pc_user_id_name_json';
export const PC_PRINCIPAL_DISPLAY_IDS = 'pc_principal_display_ids';
export const PC_USER_ID_NAME_EMAIL_NAMES = 'pc_user_id_name_email_names';
export const PC_ACTIVE_RECIPIENTS_JSON = 'pc_active_recipients_json';
export const PC_EXEC_ACTIVE_CONTEXT_ASSIGNMENTS_JSON = 'pc_exec_active_context_assignments_json';
export const PC_CAMPAIGN_ITEMS_JSON = 'pc_campaign_items_json';
export const PC_COMMERCIAL_SEAT_ACCOUNTS_JSON = 'pc_commercial_seat_accounts_json';
export const PC_SESSION_IDS_LOCK_JSON = 'pc_session_ids_lock_json';
export const PC_IAM_ROLES_JSON = 'pc_iam_roles_json';
export const PC_BETA_REVIEWED_ROLE_GUARD = 'pc_beta_reviewed_role_guard';
export const PC_SESSION_LOCAL_SHARE = 'pc_session_local_share';
export const PC_PLATFORM_ASSIGNMENT_SHARE = 'pc_platform_assignment_share';
export const PC_WORKFLOW_ACTIVE_CONTEXT_LOCK = 'pc_workflow_active_context_lock';
export const PC_ASSIGNMENT_SHARE = 'pc_assignment_share';
export const PC_WORKFLOW_ACTIVE_GRANT = 'pc_workflow_active_grant';
export const PC_DIRECTORY_REFRESH_MEMBER = 'pc_directory_refresh_member';
export const PC_PAYROLL_CANCELLATION_LOCK = 'pc_payroll_cancellation_lock';
export const PC_PRIVATE_START_SESSION_EMAIL = 'pc_private_start_session_email';
export const PC_PRIVATE_FILE_DENIAL_IMAGE = 'pc_private_file_denial_image';
export const PC_DEVICE_ACTIVE_SESSION = 'pc_device_active_session';
export const PC_IAM_AUTH_DIRECTORY_IDENTITY = 'pc_iam_auth_directory_identity';
export const PC_BEGIN_READ_COMMITTED = 'pc_begin_read_committed';
export const PC_SET_LOCK_TIMEOUT = 'pc_set_lock_timeout';
export const PC_LOCK_SESSION_EXCLUSIVE = 'pc_lock_session_exclusive';
export const PC_SAVEPOINT_PROVIDER_CONTEXT = 'pc_savepoint_provider_context';
export const PC_LOCK_PROVIDER_CONTEXTS = 'pc_lock_provider_contexts';
export const PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT = 'pc_release_savepoint_provider_context';
export const PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT = 'pc_rollback_to_savepoint_provider_context';
export const PC_LOCK_PLATFORM_COMMERCIAL_SHARE = 'pc_lock_platform_commercial_share';
export const PC_LOCK_SSO_BINDINGS_SHARE = 'pc_lock_sso_bindings_share';
export const PC_PLATFORM_CONTEXT_ASSIGNMENTS = 'pc_platform_context_assignments';
export const PC_INSPECTOR_MEMBER_PERSON = 'pc_inspector_member_person';
export const PC_INSPECTOR_MEMBER_ALIASES = 'pc_inspector_member_aliases';
export const PC_BETA_ACCEPTED_ASSIGNMENT = 'pc_beta_accepted_assignment';
export const PC_BETA_REVIEWED_INVITATION = 'pc_beta_reviewed_invitation';
export const PC_BETA_INVITER_GUARD = 'pc_beta_inviter_guard';
export const PC_BETA_REVIEWED_PARENT_GUARD = 'pc_beta_reviewed_parent_guard';
export const PC_SAME_PERSON_PROBE = 'pc_same_person_probe';
export const PC_ASSIGNMENT_VERSION_BY_COMPANY_USER = 'pc_assignment_version_by_company_user';
export const PC_EXECUTIVE_CONNECTION_SELECTED_GRANT = 'pc_executive_connection_selected_grant';
export const PC_USER_EXTENDED_NAME_EMAIL = 'pc_user_extended_name_email';
export const PC_ROLE_ALLOWS_QUERY = 'pc_role_allows_query';
export const PC_IAM_PUBLISHED_ROLE = 'pc_iam_published_role';
export const PC_DIRECTORY_MAPPING_PREVIEW = 'pc_directory_mapping_preview';
export const IA_WORKFORCE_ACTOR_SCOPE_BASE = 'identity_access_workforce_actor_scope_base';
export const IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY = 'identity_access_workforce_actor_scope_authority';
export const IA_WORKFORCE_ACTOR_SCOPE_HR = 'identity_access_workforce_actor_scope_hr';
export const IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR = 'identity_access_workforce_actor_scope_authority_hr';
export const PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING = 'pc_exec_active_metric_default_holding';
export const PC_EXEC_ACTIVE_METRIC_DEFAULT_BRANCH = 'pc_exec_active_metric_default_branch';
export const PC_EXEC_ACTIVE_METRIC_DEFAULT_DEPARTMENT = 'pc_exec_active_metric_default_department';
export const PC_EXEC_ACTIVE_METRIC_STATUS_HOLDING = 'pc_exec_active_metric_status_holding';
export const PC_EXEC_ACTIVE_METRIC_STATUS_BRANCH = 'pc_exec_active_metric_status_branch';
export const PC_EXEC_ACTIVE_METRIC_STATUS_DEPARTMENT = 'pc_exec_active_metric_status_department';
export const PC_EXEC_ACTIVE_METRIC_BRANCH_HOLDING = 'pc_exec_active_metric_branch_holding';
export const PC_EXEC_ACTIVE_METRIC_BRANCH_BRANCH = 'pc_exec_active_metric_branch_branch';
export const PC_EXEC_ACTIVE_METRIC_BRANCH_DEPARTMENT = 'pc_exec_active_metric_branch_department';
export const PC_EXEC_ACTIVE_METRIC_DEPARTMENT_HOLDING = 'pc_exec_active_metric_department_holding';
export const PC_EXEC_ACTIVE_METRIC_DEPARTMENT_BRANCH = 'pc_exec_active_metric_department_branch';
export const PC_EXEC_ACTIVE_METRIC_DEPARTMENT_DEPARTMENT = 'pc_exec_active_metric_department_department';
export const PC_EXEC_PENDING_METRIC_DEFAULT_HOLDING = 'pc_exec_pending_metric_default_holding';
export const PC_EXEC_PENDING_METRIC_DEFAULT_BRANCH = 'pc_exec_pending_metric_default_branch';
export const PC_EXEC_PENDING_METRIC_DEFAULT_DEPARTMENT = 'pc_exec_pending_metric_default_department';
export const PC_EXEC_PENDING_METRIC_STATUS_HOLDING = 'pc_exec_pending_metric_status_holding';
export const PC_EXEC_PENDING_METRIC_STATUS_BRANCH = 'pc_exec_pending_metric_status_branch';
export const PC_EXEC_PENDING_METRIC_STATUS_DEPARTMENT = 'pc_exec_pending_metric_status_department';
export const PC_EXEC_PENDING_METRIC_BRANCH_HOLDING = 'pc_exec_pending_metric_branch_holding';
export const PC_EXEC_PENDING_METRIC_BRANCH_BRANCH = 'pc_exec_pending_metric_branch_branch';
export const PC_EXEC_PENDING_METRIC_BRANCH_DEPARTMENT = 'pc_exec_pending_metric_branch_department';
export const PC_EXEC_PENDING_METRIC_DEPARTMENT_HOLDING = 'pc_exec_pending_metric_department_holding';
export const PC_EXEC_PENDING_METRIC_DEPARTMENT_BRANCH = 'pc_exec_pending_metric_department_branch';
export const PC_EXEC_PENDING_METRIC_DEPARTMENT_DEPARTMENT = 'pc_exec_pending_metric_department_department';

export type ControlReadPlan = Readonly<{
  sql: string;
  values: readonly (string | number | null)[];
}>;
type PlanReader = (
  kind: string,
  values: readonly (string | number | null)[],
) => Promise<ControlReadPlan>;
type Holding = Readonly<{ origin: string; host: string; holdingSlug: string }>;
type Config = Readonly<{ base: string; timeoutMs: number; holding: Holding }>;

const ENV = 'ERPX_NATIVE_IDENTITY_CONTROL_READ_CONFIG';
const RESERVED_PORTS = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);
type Bind = 'text' | 'int' | 'positive-int' | 'text-or-null' | 'int-or-null' | 'json';
const BINDS: Readonly<Record<string, readonly Bind[]>> = {
  [PC_REVOKED_SESSION]: ['text', 'text', 'text'],
  [PC_PLATFORM_ASSIGNMENTS]: ['text'],
  [PC_PROVIDER_CONTEXT]: ['text'],
  [PC_WORKSPACE_PREFERENCE]: ['text'],
  [PC_CONTEXT_RECEIPT]: ['text'],
  [PC_CONNECTION_ROUTE]: ['text'],
  [PC_MFA_ENABLED]: ['text'],
  [PC_INVITATION_WAITING]: ['text'],
  [PC_DELIVERABLE_INVITATION]: ['text'],
  [PC_FRESH_MFA]: ['text', 'text', 'positive-int', 'text'],
  [PC_PREF_BINDING_PROBE]: ['text'],
  [PC_PREF_SESSION_SHARE]: ['text'],
  [PC_PREF_SESSION_IMAGE]: ['text'],
  [PC_PREF_BINDING_SHARE]: ['text'],
  [PC_PREF_PARENT_BINDING_SHARE]: ['text'],
  [PC_WORKFLOW_ACTIVE_CONTEXT]: ['text', 'text'],
  [PC_QUEUED_ASSIGNMENT_VERSION]: ['text', 'text', 'text', 'text'],
  [PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS]: ['text'],
  [PC_DIAGNOSIS_MEMBER_PROBE]: ['text'],
  [PC_DIAGNOSIS_ASSIGNMENTS]: ['text'],
  [PC_WORKER_STARTUP_MEMBERS]: ['text', 'text'],
  [PC_WORKER_STARTUP_LINKAGE]: ['text', 'text'],
  [PC_WORKER_STARTUP_RETAINED]: ['text', 'text'],
  [PC_WORKER_STARTUP_EVIDENCE]: ['text', 'text'],
  [PC_ASSIGNMENT_WORKFLOW_APPROVER]: [
    'text', 'text', 'text', 'int', 'int', 'text-or-null', 'text-or-null',
  ],
  [PC_ASSIGNMENT_LIFECYCLE_CLEARANCE]: [
    'text', 'text', 'text-or-null', 'text-or-null', 'text',
  ],
  [PC_PAYROLL_MAPPING_REVIEW]: ['text', 'text', 'int', 'text'],
  [PC_PAYROLL_RUN_REVIEW]: ['text', 'text', 'int', 'text'],
  [PC_PAYROLL_BATCH_REVIEW]: ['text', 'text', 'int', 'text'],
  [PC_UM_GROUP_TECHNOLOGY]: ['text', 'text', 'text'],
  [PC_UM_GROUP_LIFECYCLE]: ['text', 'text'],
  [PC_PROTECTED_PERSON_OWNER]: ['text', 'text', 'text'],
  [PC_PROTECTED_PERSON_GUARD]: ['text', 'text', 'text', 'text', 'text', 'text'],
  [PC_MIGRATION_BATCH_LOCK]: ['text', 'text'],
  [PC_FRESH_REVIEWED_CONNECTION]: ['text', 'text', 'int'],
  [PC_RECOVERY_ADMINISTRATORS]: ['text', 'int'],
  [PC_PLATFORM_IDENTITY_PROBE]: ['text'],
  [PC_LIFECYCLE_PREVIEW_ASSIGNMENTS]: ['text', 'text', 'text'],
  [PC_LIFECYCLE_WORK_REVIEWS]: ['text'],
  [PC_LIFECYCLE_ROLE_REVISION]: ['text', 'text'],
  [PC_LIFECYCLE_CONNECTION_PROBE]: ['text', 'text', 'text'],
  [PC_TECHNOLOGY_CONNECTION_INVENTORY]: ['text', 'text'],
  [PC_TECHNOLOGY_DIRECTORY_MEMBERS]: ['text', 'text', 'text'],
  [PC_TECHNOLOGY_OPERATOR_AUTHORITY]: ['text', 'text', 'text', 'int'],
  [PC_COMMERCIAL_SESSION_BINDING]: ['text'],
  [PC_COMMERCIAL_PROVIDER_SELECTION]: ['text'],
  [PC_INDEPENDENT_REVIEW_LOCK]: ['text', 'text'],
  [PC_ROLE_POLICY_LOCK]: ['text', 'text'],
  [PC_ASSIGNMENT_ACTIVE_PROBE]: ['text', 'int'],
  [PC_DIRECTORY_STATE_LOCK]: ['text'],
  [PC_DIRECTORY_STATE]: ['text'],
  [PC_MIGRATION_UNLINKED_IDENTITY]: ['text', 'text', 'text'],
  [PC_TECHNOLOGY_PARENT_EXPIRY]: ['text'],
  [PC_TECHNOLOGY_MEMBERSHIP_SOURCES]: ['text'],
  [PC_TECHNOLOGY_DIRECTORY_CHILDREN]: ['text'],
  [PC_COMMERCIAL_CURRENT_AUTHORITY]: ['text', 'text', 'text', 'int'],
  [PC_TRANSACTION_DIRECTORY_IDENTITY]: ['text', 'text', 'text'],
  [PC_TRANSACTION_RECEIPT]: ['text'],
  [PC_IAM_MIGRATIONS_PAGE]: ['text'],
  [PC_IAM_RECENT_AUDIT]: ['text'],
  [PC_LIFECYCLE_GPO_ACCOUNTS]: ['text'],
  [PC_DIRECTORY_PREVIEW_CONNECTION]: ['text', 'text'],
  [PC_DIRECTORY_PREVIEW_LIFECYCLE]: ['text', 'text', 'int'],
  [PC_DIRECTORY_PREVIEW_VERIFIED_ACCOUNT]: ['text', 'text', 'text', 'text'],
  [PC_DIRECTORY_PREVIEW_RELATED_CONNECTIONS]: ['text'],
  [PC_DIRECTORY_PREVIEW_PROTECTED_ACCOUNT]: ['text', 'text', 'int', 'text'],
  [PC_DIRECTORY_PREVIEW_COMPANIES]: [],
  [PC_SAME_PERSON_QUERY]: ['text', 'text', 'text'],
  [PC_MEMBER_FOR_SHARE]: ['text', 'text'],
  [PC_ASSIGNMENT_ACTIVE_QUERY]: ['text', 'int'],
  [PC_ROLE_ALLOWS_ALLOWED]: ['text', 'text', 'text'],
  [PC_ROLE_ALLOWS_OK]: ['text', 'text', 'text'],
  [PC_EMERGENCY_MEMBER_PAIR]: ['text', 'text'],
  [PC_ROLE_LOCK]: ['text', 'text'],
  [PC_USER_ID_ATTRIBUTE]: ['text'],
  [PC_REVOKED_SESSION_QUERY]: ['text', 'text', 'text'],
  [PC_WORK_CONTEXT_LOCK]: ['text', 'text'],
  [PC_ACTIVE_IAM_ROLE_REVISION]: ['text', 'text', 'int'],
  [PC_TECHNOLOGY_ADVISORY_LOCK]: [],
  [PC_CONNECTION_LOOKUP]: ['text', 'text'],
  [PC_LIFECYCLE_GROUP_PROBE]: ['text', 'text'],
  [PC_LIFECYCLE_REVIEW_CASE_PROBE]: ['text', 'text'],
  [PC_LIFECYCLE_WORKER_AUTHORITY]: ['text', 'int'],
  [PC_RETIREMENT_CLEARANCE_OWNER]: ['text', 'text', 'int', 'text-or-null', 'text-or-null', 'text'],
  [PC_MIGRATION_MFA_PROBE]: ['text'],
  [PC_PROTECTED_MIGRATION_IDENTITY]: ['text', 'text'],
  [PC_MIGRATION_IDENTITY_LOCK]: ['text', 'text', 'text'],
  [PC_MFA_ENABLED_PROBE]: ['text'],
  [PC_SESSION_EXISTS]: ['text', 'text'],
  [PC_POLICY_GRANT_REVIEW_PROBE]: ['text', 'text'],
  [PC_PENDING_INVITATION_PROBE]: ['text', 'text', 'int'],
  [PC_SESSION_IDS_BY_USER]: ['text'],
  [PC_SUSPENDED_MEMBER_PROBE]: ['text', 'text', 'int'],
  [PC_MEMBER_LOCK]: ['text', 'text'],
  [PC_GRANT_PARENT_GRANTABLE]: ['text', 'text'],
  [PC_GRANT_TARGET_MEMBER]: ['text', 'text'],
  [PC_PUBLISHED_ROLE_GRANT]: ['text', 'text'],
  [PC_GRANT_MODULE_PERMISSIONS]: ['text', 'text'],
  [PC_LIFECYCLE_DIRECTORY_GUARD]: ['text-or-null', 'text', 'text'],
  [PC_BEGIN_SERIALIZABLE]: [],
  [PC_BEGIN_REPEATABLE_READ_ONLY]: [],
  [PC_COMMIT]: [],
  [PC_ROLLBACK]: [],
  [PC_ASSIGNMENT_LOCK_COMPANY]: ['text', 'text'],
  [PC_ASSIGNMENT_LOCK_PLATFORM]: ['text'],
  [PC_RECOVERY_ADMIN_COMPANY]: ['text', 'text', 'text', 'int'],
  [PC_RECOVERY_ADMIN_PLATFORM]: ['text', 'text', 'text', 'int'],
  [PC_ADMIN_LOCK_COMPANY]: ['text', 'text', 'int', 'text'],
  [PC_ADMIN_LOCK_PLATFORM]: ['text', 'text', 'int'],
  [PC_REVOKE_ASSIGNMENT_COMPANY]: ['int', 'text'],
  [PC_REVOKE_ASSIGNMENT_PLATFORM]: ['int', 'text'],
  [PC_PROPOSER_AUTHORITY_COMPANY]: ['text', 'text', 'text', 'int'],
  [PC_PROPOSER_AUTHORITY_PLATFORM]: ['text', 'text', 'text', 'int'],
  [PC_REVIEWER_AFFECTED_COMPANY]: ['text', 'int', 'text', 'text'],
  [PC_REVIEWER_AFFECTED_PLATFORM]: ['text', 'int', 'text', 'text'],
  [PC_INVALIDATE_ROLE_COMPANY]: ['text', 'text'],
  [PC_INVALIDATE_ROLE_PLATFORM]: ['text'],
  [PC_TRANSACTION_ASSIGNMENT_COMPANY]: ['text', 'text', 'text'],
  [PC_TRANSACTION_ASSIGNMENT_PLATFORM]: ['text', 'text'],
  [PC_RECOVERY_AUTHORITY_COMPANY]: ['text', 'text', 'int'],
  [PC_RECOVERY_AUTHORITY_PLATFORM]: ['text', 'text', 'int'],
  [PC_RECOVERY_OWNER_COMPANY]: ['text', 'text', 'int', 'text'],
  [PC_RECOVERY_OWNER_PLATFORM]: ['text', 'text', 'int'],
  [PC_GRANT_PARENT_LOCK_COMPANY]: ['text'],
  [PC_GRANT_PARENT_LOCK_PLATFORM]: ['text'],
  [PC_GRANT_REVIEWER_EXPIRY_COMPANY]: ['text'],
  [PC_GRANT_REVIEWER_EXPIRY_PLATFORM]: ['text'],
  [PC_API_USER_ASSIGNMENT_COMPANY]: ['text', 'text'],
  [PC_API_USER_ASSIGNMENT_PLATFORM]: ['text'],
  [PC_API_USER_GRANT_LOCKS_COMPANY]: ['text', 'text'],
  [PC_API_USER_GRANT_LOCKS_PLATFORM]: ['text'],
  [PC_DIRECTORY_REVOKE_COMPANY]: ['int', 'text'],
  [PC_DIRECTORY_REVOKE_PLATFORM]: ['int', 'text'],
  [PC_IAM_AUDIT_FEED]: ['text', 'text', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null'],
  [PC_REVIEW_CAMPAIGN_PAGE]: ['text'],
  [PC_DIRECTORY_IDENTITY_LINKS]: ['text', 'json'],
  [PC_DIRECTORY_AFFECTED_POSITIONS]: ['json', 'json'],
  [PC_DIRECTORY_COMPANY_NAMES]: ['json'],
  [PC_DIRECTORY_AFFECTED_PEOPLE]: ['json', 'json'],
  [PC_DIRECTORY_MEMBERSHIP_CLAIMS]: ['text', 'text', 'json'],
  [PC_USER_ID_NAME_EMAIL_JSON]: ['json'],
  [PC_USER_ID_NAME_JSON]: ['json'],
  [PC_PRINCIPAL_DISPLAY_IDS]: ['json'],
  [PC_USER_ID_NAME_EMAIL_NAMES]: ['json'],
  [PC_ACTIVE_RECIPIENTS_JSON]: ['text', 'json', 'int', 'int'],
  [PC_EXEC_ACTIVE_CONTEXT_ASSIGNMENTS_JSON]: ['text', 'int', 'json'],
  [PC_CAMPAIGN_ITEMS_JSON]: ['text', 'json'],
  [PC_COMMERCIAL_SEAT_ACCOUNTS_JSON]: ['json'],
  [PC_SESSION_IDS_LOCK_JSON]: ['json'],
  [PC_IAM_ROLES_JSON]: ['text', 'json'],
  [PC_BETA_REVIEWED_ROLE_GUARD]: ['text', 'text', 'int'],
  [PC_SESSION_LOCAL_SHARE]: ['text', 'text'],
  [PC_PLATFORM_ASSIGNMENT_SHARE]: ['text', 'text', 'text', 'int', 'int'],
  [PC_WORKFLOW_ACTIVE_CONTEXT_LOCK]: ['text', 'text'],
  [PC_ASSIGNMENT_SHARE]: ['text'],
  [PC_WORKFLOW_ACTIVE_GRANT]: ['text', 'text', 'text', 'text', 'text', 'text', 'int', 'int', 'int', 'int'],
  [PC_DIRECTORY_REFRESH_MEMBER]: ['text', 'text', 'int'],
  [PC_PAYROLL_CANCELLATION_LOCK]: ['text'],
  [PC_PRIVATE_START_SESSION_EMAIL]: ['text'],
  [PC_PRIVATE_FILE_DENIAL_IMAGE]: ['text', 'text', 'text', 'text', 'text-or-null'],
  [PC_DEVICE_ACTIVE_SESSION]: ['text'],
  [PC_IAM_AUTH_DIRECTORY_IDENTITY]: ['text', 'text', 'int'],
  [PC_BEGIN_READ_COMMITTED]: [],
  [PC_SET_LOCK_TIMEOUT]: [],
  [PC_LOCK_SESSION_EXCLUSIVE]: [],
  [PC_SAVEPOINT_PROVIDER_CONTEXT]: [],
  [PC_LOCK_PROVIDER_CONTEXTS]: [],
  [PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT]: [],
  [PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT]: [],
  [PC_LOCK_PLATFORM_COMMERCIAL_SHARE]: [],
  [PC_LOCK_SSO_BINDINGS_SHARE]: [],
  [PC_PLATFORM_CONTEXT_ASSIGNMENTS]: ['text', 'int', 'int'],
  [PC_INSPECTOR_MEMBER_PERSON]: ['text', 'text'],
  [PC_INSPECTOR_MEMBER_ALIASES]: ['text', 'text'],
  [PC_BETA_ACCEPTED_ASSIGNMENT]: ['text', 'text', 'int'],
  [PC_BETA_REVIEWED_INVITATION]: ['text', 'text'],
  [PC_BETA_INVITER_GUARD]: ['text', 'text', 'int', 'int'],
  [PC_BETA_REVIEWED_PARENT_GUARD]: ['text', 'int', 'text', 'text', 'int'],
  [PC_SAME_PERSON_PROBE]: ['text', 'text', 'text'],
  [PC_ASSIGNMENT_VERSION_BY_COMPANY_USER]: ['text', 'text', 'text'],
  [PC_USER_EXTENDED_NAME_EMAIL]: ['text'],
  [PC_ROLE_ALLOWS_QUERY]: ['text', 'text', 'text'],
  [PC_IAM_PUBLISHED_ROLE]: ['text', 'text'],
  [PC_DIRECTORY_MAPPING_PREVIEW]: ['text', 'text'],
  [IA_WORKFORCE_ACTOR_SCOPE_BASE]: [
    'text', 'text-or-null', 'text-or-null', 'text', 'text', 'text',
    'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null',
    'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null',
  ],
  [IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY]: [
    'text', 'text-or-null', 'text-or-null', 'text', 'text', 'text',
    'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null',
    'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null',
    'text', 'text', 'text', 'text', 'int', 'int',
  ],
  [IA_WORKFORCE_ACTOR_SCOPE_HR]: [
    'text', 'text-or-null', 'text-or-null', 'text', 'text', 'text',
    'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null',
    'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null',
    'text', 'text', 'int', 'text',
  ],
  [IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR]: [
    'text', 'text-or-null', 'text-or-null', 'text', 'text', 'text',
    'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null',
    'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null',
    'text', 'text', 'text', 'text', 'int', 'int',
    'text', 'text', 'int', 'text',
  ],
  [PC_EXECUTIVE_CONNECTION_SELECTED_GRANT]: ['text', 'text', 'text'],
  [PC_PLATFORM_SELF_ASSIGNMENTS]: ['int', 'text'],
  [PC_FINANCE_SETUP_CANDIDATES]: ['text', 'int', 'int', 'int', 'int'],
  [PC_FINANCE_SETUP_INDEPENDENT]: ['json', 'json', 'text'],
  [PC_PEOPLE_ACCESS_IDENTITIES]: ['text'],
  [PC_PEOPLE_ACCESS_HIERARCHIES]: ['text'],
  [PC_LOCK_IAM_PERMISSIONS_SHARE]: [],
  [PC_ACCESS_DIAGNOSIS_NODE]: ['text', 'text', 'text-or-null', 'text', 'text'],
  [PC_ACCESS_DIAGNOSIS_PARENT]: ['text', 'text'],
  [PC_PROFILE_ACCOUNT_USER]: ['text'],
  [PC_DIRECTORY_USER_NAME_EMAIL]: ['text'],
  [PC_PROJECT_CURRENT_AUTHORITY]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_PROJECT_CURRENT_WORK_AUTHORITY]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_LEGAL_EVIDENCE_SAME_PERSON]: ['text', 'text', 'text'],
  [PC_RECORDS_ASSIGNMENT_EXISTS]: ['text', 'int', 'int'],
  [PC_AGENT_ASSIGNMENT_PROBE]: ['text', 'text', 'text', 'text', 'int-or-null', 'int-or-null', 'int', 'int'],
  [PC_PAYROLL_ACTIVE_GRANT]: ['text', 'text', 'text', 'text', 'int', 'int', 'text', 'text-or-null', 'text-or-null'],
  [PC_INBOX_AUDIENCE_RECIPIENTS]: ['text', 'int', 'int', 'text', 'text', 'text', 'text', 'text', 'text', 'text'],
  [PC_INBOX_ACTIVE_FANOUT]: ['text', 'text', 'int', 'int'],
  [PC_COLLAB_TEXT_MENTION_ACCOUNTS]: ['text', 'int', 'int'],
  [PC_MEMBER_DIRECTORY_MEMBER_IDS]: ['text', 'int', 'int', 'int', 'text-or-null', 'text-or-null'],
  [PC_CAPTURE_JOB_ASSIGNMENT_VERSION]: ['text', 'text', 'text', 'int'],
  [PC_PRINCIPAL_SEARCH_PEOPLE]: ['text'],
  [PC_RETIREMENT_DIRECTORY_EVIDENCE]: ['text', 'text', 'text'],
  [PC_RETIREMENT_CLEARANCE_OWNERS]: ['text', 'int'],
  [PC_PMS_SOURCE_RECIPIENTS]: ['text', 'text', 'int', 'int', 'int', 'int', 'text-or-null', 'text-or-null'],
  [PC_LEGAL_PEOPLE_SOURCE]: ['text', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text', 'text', 'text-or-null', 'text', 'text-or-null'],
  [PC_LOCK_MIGRATION_PERSON]: ['text', 'text', 'text'],
  [PC_ATTACHMENT_WORKSPACE_LOCK]: ['text', 'text'],
  [PC_ATTACHMENT_ASSIGNMENT_SHARE]: ['text', 'int', 'text', 'text', 'text', 'text-or-null', 'text-or-null'],
  [PC_EXECUTIVE_ACTIVE_GRANT]: ['text', 'text', 'text', 'text', 'int', 'text', 'text-or-null', 'int', 'int', 'int', 'int'],
  [PC_FINANCE_DUE_ASSIGNMENT]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_PUSH_SESSION_GUARD]: ['text', 'text', 'text', 'int', 'int', 'int'],
  [PC_ACCOUNT_DIRECTORY_GATE]: ['text', 'text', 'text', 'text', 'text', 'int'],
  [PC_PUSH_SESSION_EXISTS]: ['text', 'text', 'text'],
  [PC_FINANCE_DELEGATED_ASSIGNMENT]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_FINANCE_ATTACHMENT_REVIEW_VERSION]: ['text', 'text'],
  [PC_FINANCE_ATTACHMENT_MIGRATION_VERSION]: ['text', 'text'],
  [PC_OPERATIONS_WORKSPACE_CANDIDATES]: ['text', 'int', 'int'],
  [PC_PAYROLL_ADVANCE_ALERT_TARGET]: ['text', 'text', 'text', 'text', 'int'],
  [PC_PAYROLL_CORRECTION_ALERT_TARGET]: ['text', 'text', 'text', 'int'],
  [PC_EXECUTIVE_CURRENT_AUTHORITY]: ['text', 'text', 'text', 'text', 'text-or-null', 'text-or-null', 'int', 'int', 'int-or-null', 'int-or-null', 'int', 'int', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'int', 'text-or-null', 'text-or-null', 'text-or-null', 'int-or-null', 'int'],
  [PC_SSO_CENTRAL_BINDING]: ['text'],
  [PC_SSO_PARENT_SESSION]: ['text'],
  [PC_ATTACHMENT_REVIEW_IMAGE]: ['text', 'text'],
  [PC_ATTACHMENT_MIGRATION_IMAGE]: ['text', 'text'],
  [PC_LEGACY_COMPANY_EXISTS]: ['text'],
  [PC_LEGACY_ASSIGNMENTS_ROWS]: ['text'],
  [PC_LEGACY_DIRECTORY_STALE]: ['text', 'int', 'int', 'int'],
  [PC_LEGACY_WITNESS_VALID]: ['int', 'json', 'text'],
  [PC_LEGACY_TRANSITION_DEADLINE]: ['text', 'text', 'text', 'text', 'text', 'int'],
  [PC_STAFF_COMPANY_AUTHORITY]: ['text', 'text', 'text', 'int', 'int'],
  [PC_STAFF_PERSON_ASSIGNMENT_GUARD]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_STAFF_COMPANY_AUTHORITY_GUARD]: ['text', 'text', 'text', 'int', 'int'],
  [PC_IAM_CURRENT_AUTHORITY_GUARD]: ['text-or-null', 'text', 'text', 'int-or-null', 'text', 'int-or-null', 'text', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null'],
  [PC_HR_APPOINTMENT_GUARD]: ['text', 'text', 'int', 'text'],
  [PC_OPERATIONS_EXCEPTIONS_GUARD]: ['text', 'text', 'text', 'text-or-null', 'text-or-null'],
  [PC_OPERATIONS_REVIEW_AUTHORITY_GUARD]: ['text', 'text', 'text'],
  [PC_ACTIVE_DECISION_ROLE_GUARD]: ['text', 'text'],
  [PC_LOCK_QUEUED_AUTHORITY_SHARE]: [],
  [PC_STAFF_REQUEST_ROUTE]: ['text', 'text', 'int', 'int', 'int', 'text-or-null', 'text-or-null'],
  [PC_LEGACY_LOCK_TIMEOUT]: [],
  [PC_LEGACY_TABLE_LOCK]: [],
  [PC_WORKER_STARTUP_JOB_AUTHORITY]: ['text', 'text', 'text', 'text', 'int-or-null', 'text-or-null'],
  [PC_EMPLOYEE_REQUEST_ACT_ON]: ['text'],
  [PC_MY_ACCESS_ASSIGNMENTS]: ['int', 'text'],
  [PC_DIRECTORY_PERSON_ASSIGNMENTS]: ['text', 'text'],
  [PC_EXEC_RECIPIENT_PREVIEW_ASSIGNMENTS]: ['text', 'text', 'int', 'int', 'int', 'int'],
  [PC_EXEC_RECIPIENT_ACTIVE_CONTEXTS]: ['text', 'text', 'int'],
  [PC_EXEC_RECIPIENT_CONTEXT]: ['text', 'text', 'text', 'int'],
  [PC_MANAGE_ERPX_GRANTS]: ['text', 'int', 'int', 'int', 'int'],
  [PC_IAM_SERVICE_NODES]: ['text', 'int', 'text-or-null', 'text-or-null'],
  [PC_IAM_MAPPINGS_ALL]: ['text'],
  [PC_IAM_MAPPINGS_SCOPED]: ['text', 'text-or-null', 'text-or-null', 'text'],
  [PC_IAM_REVIEWS_SCOPED]: ['text', 'int', 'text', 'int', 'text-or-null', 'text', 'text-or-null'],
  [PC_IAM_REVIEWS_PLATFORM]: ['text', 'int', 'text', 'int', 'text-or-null', 'text', 'text-or-null'],
  [PC_WORKFLOW_ROLE_POOLS]: ['text', 'int', 'int', 'text', 'int', 'int', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null'],
  [PC_WORKFLOW_ROLE_USERS]: ['text', 'int', 'int', 'text', 'text', 'text', 'int', 'int', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null'],
  [PC_EMPLOYEE_REQUEST_LIST]: ['text', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'int', 'text', 'text', 'text', 'text', 'text', 'text'],
  [PC_IAM_AUTHORITY_PLATFORM]: ['text', 'text', 'text', 'text-or-null', 'int'],
  [PC_IAM_AUTHORITY_COMPANY]: ['text', 'text', 'text', 'text-or-null', 'int'],
  [PC_IAM_ASSIGNMENTS_PLATFORM]: ['text', 'text-or-null', 'text-or-null'],
  [PC_IAM_ASSIGNMENTS_COMPANY]: ['text', 'text', 'text-or-null', 'text-or-null'],
  [PC_IAM_ASSIGNMENTS_SCOPED]: ['text', 'text', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text'],
  [PC_STAFF_ACTIVE_PERSON]: ['text', 'int', 'int', 'text'],
  [PC_ACCOUNT_AUTHORITY_SNAPSHOT]: ['text', 'text', 'int', 'text-or-null', 'int'],
  [PC_EXEC_ACTIVE_EVIDENCE_HOLDING]: ['text', 'int', 'int', 'int', 'text'],
  [PC_EXEC_ACTIVE_EVIDENCE_BRANCH]: ['text', 'int', 'int', 'int', 'text-or-null', 'text-or-null', 'text'],
  [PC_EXEC_ACTIVE_EVIDENCE_DEPARTMENT]: ['text', 'int', 'int', 'int', 'text-or-null', 'text-or-null', 'text'],
  [PC_EXEC_PENDING_EVIDENCE_HOLDING]: ['text', 'text'],
  [PC_EXEC_PENDING_EVIDENCE_BRANCH]: ['text', 'text-or-null', 'text-or-null', 'text'],
  [PC_EXEC_PENDING_EVIDENCE_DEPARTMENT]: ['text', 'text-or-null', 'text-or-null', 'text'],
  [PC_PAYROLL_CANCELLATION_GRANT]: ['text', 'text', 'text', 'text'],
  [PC_PAYROLL_RECOVERY_GRANT]: ['text', 'text', 'text', 'text', 'text'],
  [PC_PAYROLL_RECOVERY_GRANT_GUARD]: ['text', 'text', 'text', 'text', 'text'],
  [PC_PAYROLL_CANCELLATION_GRANT_GUARD]: ['text', 'text', 'text', 'text'],
  [PC_EXEC_REPORT_TARGET_GUARD]: ['text', 'text', 'text', 'text', 'int', 'text', 'text-or-null', 'int', 'int', 'int', 'int', 'int', 'int', 'text'],
  [PC_WORKFLOW_CONTEXT_GUARD]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_WORKFLOW_ASSIGNMENT_VERSION_GUARD]: ['text', 'int', 'text', 'text', 'text', 'text-or-null', 'text-or-null'],
  [PC_WORKFLOW_ASSIGNMENT_GUARD]: ['text', 'text', 'text', 'text', 'text-or-null', 'text-or-null'],
  [PC_CALENDAR_ACTIVE_RECIPIENTS]: ['text', 'text', 'int', 'int'],
  [PC_SYSTEM_EVIDENCE_LOCK_IAM_REVIEW]: ['text', 'text'],
  [PC_SYSTEM_EVIDENCE_LOCK_IAM_MIGRATION]: ['text', 'text'],
  [PC_SYSTEM_EVIDENCE_LOCK_PEOPLE_PROVISION_OPERATION]: ['text', 'text'],
  [PC_SYSTEM_EVIDENCE_UPDATE_IAM_REVIEW]: ['text', 'text'],
  [PC_SYSTEM_EVIDENCE_UPDATE_IAM_MIGRATION]: ['text', 'text'],
  [PC_SYSTEM_EVIDENCE_UPDATE_PEOPLE_PROVISION_OPERATION]: ['text', 'text', 'int'],
  [PC_EXEC_ACTIVE_EVIDENCE_SEARCH]: ['text', 'int', 'int', 'int', 'int', 'int', 'text-or-null', 'text-or-null', 'int', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'int'],
  [PC_EXEC_PENDING_EVIDENCE_SEARCH]: ['text', 'int', 'int', 'text-or-null', 'text-or-null', 'int', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null', 'int'],
  [PC_BRANCH_COVERS_REVIEW]: ['text', 'text', 'text'],
  [PC_UM_ATTACHMENT_COMPANIES]: [],
  [PC_WORKER_STARTUP_SUBJECT_OPTIONS]: ['text', 'text', 'text'],
  [PC_FINANCE_ATTACHMENT_REVIEW_GUARD]: ['text', 'text', 'int'],
  [PC_FINANCE_ATTACHMENT_MIGRATION_GUARD]: ['text', 'text', 'int'],
  [PC_PEOPLE_DIRECTORY_MEMBER_LINK_GUARD]: ['text', 'text', 'int', 'int', 'text', 'text', 'text'],
  [PC_GRANT_SCOPE_NODE]: ['text', 'text', 'text'],
  [PC_ADMIN_WORKSPACE_ACTOR_SCOPE]: ['text','text-or-null','text-or-null','text','text','text','int-or-null','int-or-null','int-or-null','int-or-null','text-or-null','text','text','int-or-null','text','text','int-or-null','int-or-null','int-or-null','text','text','int'],
  [PC_ADMIN_WORKSPACE_ACTOR_SCOPE_HR]: ['text','text-or-null','text-or-null','text','text','text','int-or-null','int-or-null','int-or-null','int-or-null','text-or-null','text','text','int-or-null','text','text','int-or-null','int-or-null','int-or-null','text','text','int','text','text','text','int'],
  [PC_BETA_ACCESS_POLICY]: ['text'],
  [PC_BETA_TEAM_INVITATION_ACTIVE]: ['text', 'text', 'int'],
  [PC_KNOWN_DIRECTORY_GROUP]: ['text', 'text', 'text'],
  [PC_QUEUED_PERMISSION_AUTHORITY]: ['text', 'text', 'text', 'text', 'text', 'text-or-null', 'int-or-null', 'text', 'int-or-null', 'text', 'text-or-null', 'text-or-null'],
  [PC_QUEUED_ACCOUNT_AUTHORITY]: ['text', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null', 'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'text', 'text-or-null', 'int-or-null', 'text', 'int-or-null', 'text', 'text-or-null', 'text-or-null'],
  [PC_QUEUED_ACCOUNT_AUTHORITY_CONTEXT]: ['text', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null', 'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'text', 'text', 'text', 'text', 'int', 'int', 'text', 'text-or-null', 'int-or-null', 'text', 'int-or-null', 'text', 'text-or-null', 'text-or-null'],
  [PC_QUEUED_ACCOUNT_HR]: ['text', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null', 'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'text', 'text', 'int', 'text', 'text', 'text-or-null', 'int-or-null', 'text', 'int-or-null', 'text', 'text-or-null', 'text-or-null'],
  [PC_QUEUED_ACCOUNT_CONTEXT_HR]: ['text', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'int-or-null', 'text-or-null', 'text', 'text', 'int-or-null', 'text', 'text', 'int-or-null', 'int-or-null', 'int-or-null', 'text', 'text', 'text', 'text', 'int', 'int', 'text', 'text', 'int', 'text', 'text', 'text-or-null', 'int-or-null', 'text', 'int-or-null', 'text', 'text-or-null', 'text-or-null'],
  [PC_ATTACHMENT_REVIEW_VERSION_STEP]: ['text', 'int'],
  [PC_ATTACHMENT_MIGRATION_VERSION_STEP]: ['text', 'int'],
  [PC_PMS_ASSIGNEE_SCOPE]: ['text', 'text', 'int', 'int', 'text-or-null'],
  [PC_MESSAGING_PEOPLE]: ['text', 'int', 'int'],
  [PC_MESSAGING_PEOPLE_TEAM]: ['text', 'int', 'int', 'text'],
  [PC_DIRECTORY_USER_EMAIL]: ['text'],
  [PC_DIRECTORY_USER_ID_NAME_EMAIL]: ['text'],
  [PC_USER_IDS_NAME_EMAIL_JSON]: ['text'],
  [PC_PMS_COMMAND_RECIPIENTS]: ['text', 'int', 'int', 'text-or-null'],
  [PC_WORKER_STARTUP_SUBJECTS]: ['text'],
  [PC_ATTACHMENT_READ_LOCKS]: [],
  [PC_LEGAL_AI_ASSIGNMENT]: ['text', 'text', 'text', 'text', 'int-or-null', 'int-or-null', 'text-or-null', 'text-or-null', 'int', 'int'],
  [PC_LEGAL_AI_CONTEXT]: ['text', 'text', 'text', 'text', 'int', 'int', 'int', 'text', 'text', 'text'],
  [PC_LEGAL_AI_LEASE]: ['text', 'text', 'int', 'int'],
  [PC_LEGAL_AI_AFTER_GENERATION]: ['text', 'text', 'text', 'text', 'int', 'int'],
  [PC_CALENDAR_COMMAND_AUTHORITY]: ['text', 'text', 'int'],
  [PC_CALENDAR_SAME_PERSON]: ['text-or-null', 'text', 'text'],
  [PC_ELIGIBLE_ROLE_USERS]: ['text', 'text', 'int', 'int', 'text', 'text-or-null', 'text-or-null'],
  [PC_PLATFORM_REVOKED_SESSION]: ['text', 'text'],
  [PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING]: ['text', 'int', 'int', 'int'],
  [PC_EXEC_ACTIVE_METRIC_DEFAULT_BRANCH]: ['text', 'int', 'int', 'int', 'text', 'text'],
  [PC_EXEC_ACTIVE_METRIC_DEFAULT_DEPARTMENT]: ['text', 'int', 'int', 'int', 'text-or-null', 'text'],
  [PC_EXEC_ACTIVE_METRIC_STATUS_HOLDING]: ['text', 'int', 'int', 'int'],
  [PC_EXEC_ACTIVE_METRIC_STATUS_BRANCH]: ['text', 'int', 'int', 'int', 'text', 'text'],
  [PC_EXEC_ACTIVE_METRIC_STATUS_DEPARTMENT]: ['text', 'int', 'int', 'int', 'text-or-null', 'text'],
  [PC_EXEC_ACTIVE_METRIC_BRANCH_HOLDING]: ['text', 'int', 'int', 'int'],
  [PC_EXEC_ACTIVE_METRIC_BRANCH_BRANCH]: ['text', 'int', 'int', 'int', 'text', 'text'],
  [PC_EXEC_ACTIVE_METRIC_BRANCH_DEPARTMENT]: ['text', 'int', 'int', 'int', 'text-or-null', 'text'],
  [PC_EXEC_ACTIVE_METRIC_DEPARTMENT_HOLDING]: ['text', 'int', 'int', 'int'],
  [PC_EXEC_ACTIVE_METRIC_DEPARTMENT_BRANCH]: ['text', 'int', 'int', 'int', 'text', 'text'],
  [PC_EXEC_ACTIVE_METRIC_DEPARTMENT_DEPARTMENT]: ['text', 'int', 'int', 'int', 'text-or-null', 'text'],
  [PC_EXEC_PENDING_METRIC_DEFAULT_HOLDING]: ['text'],
  [PC_EXEC_PENDING_METRIC_DEFAULT_BRANCH]: ['text', 'text', 'text'],
  [PC_EXEC_PENDING_METRIC_DEFAULT_DEPARTMENT]: ['text', 'text-or-null', 'text'],
  [PC_EXEC_PENDING_METRIC_STATUS_HOLDING]: ['text'],
  [PC_EXEC_PENDING_METRIC_STATUS_BRANCH]: ['text', 'text', 'text'],
  [PC_EXEC_PENDING_METRIC_STATUS_DEPARTMENT]: ['text', 'text-or-null', 'text'],
  [PC_EXEC_PENDING_METRIC_BRANCH_HOLDING]: ['text'],
  [PC_EXEC_PENDING_METRIC_BRANCH_BRANCH]: ['text', 'text', 'text'],
  [PC_EXEC_PENDING_METRIC_BRANCH_DEPARTMENT]: ['text', 'text-or-null', 'text'],
  [PC_EXEC_PENDING_METRIC_DEPARTMENT_HOLDING]: ['text'],
  [PC_EXEC_PENDING_METRIC_DEPARTMENT_BRANCH]: ['text', 'text', 'text'],
  [PC_EXEC_PENDING_METRIC_DEPARTMENT_DEPARTMENT]: ['text', 'text-or-null', 'text'],
  [PC_ACCESS_REVIEW_ALERT_AUTHORITY]: ['text', 'text', 'text', 'int'],
  [PC_ACTIVE_HOLDING_PROFILE_MEMBER]: ['text', 'int', 'int', 'int', 'int'],
  [PC_APPROVAL_OVERRIDE_AUTHORITY]: ['text', 'text', 'text', 'text-or-null', 'text-or-null'],
  [PC_APPROVAL_OVERRIDE_CURRENT]: ['text', 'text', 'text', 'text-or-null', 'text-or-null'],
  [PC_APPROVAL_SCOPED_ROLE]: ['text', 'text', 'text', 'int', 'int', 'text', 'text-or-null', 'text-or-null'],
  [PC_COLLABORATION_HOME_PERSON_GUARD]: ['text', 'text', 'int', 'int', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null', 'text-or-null'],
  [PC_COMMERCIAL_SEAT_CANDIDATES]: ['int', 'int'],
  [PC_CURRENT_ASSIGNMENT_POLICY]: ['text', 'text', 'text', 'text', 'int', 'int', 'text-or-null', 'text-or-null'],
  [PC_DIRECTORY_ASSIGNMENT_FACTS]: ['text', 'text', 'text', 'text', 'text', 'int', 'int'],
  [PC_DIRECTORY_FIELD_IDENTITIES]: ['text', 'text', 'text'],
  [PC_DIRECTORY_FIELD_STATE]: ['text', 'text'],
  [PC_FLOW_ROUTING_MEMBERS]: ['text', 'int', 'int'],
  [PC_INVITATION_REVIEW_STATUS]: ['text'],
  [PC_LOCK_IAM_REVIEWS_SHARE]: [],
  [PC_ORGANIZATION_CHANGE_ASSIGNMENT_ACTIVE]: ['text', 'text', 'text', 'text'],
  [PC_PEOPLE_ACCESS_ASSIGNMENTS]: ['int', 'text'],
  [PC_PEOPLE_ACCESS_EXTERNAL_ORGS]: ['text'],
  [PC_PEOPLE_ACCESS_EXTERNAL_SUBJECTS]: ['text'],
  [PC_PEOPLE_ACCESS_EXTERNAL_TEAMS]: ['text'],
  [PC_PEOPLE_ACCESS_INTERNAL_SUBJECTS]: ['text'],
  [PC_PEOPLE_ACCESS_MEMBERS]: ['text'],
  [PC_PEOPLE_ACCESS_PARENT_ASSIGNMENT]: ['text', 'text'],
  [PC_PEOPLE_ACCESS_ROLES]: ['text'],
  [PC_STAFF_TASK_CONFIGURE_GUARD]: ['text', 'text', 'text', 'text'],
};
/** Byte-oracle SHA-256 of each owner statement: a plan with unexpected bytes is rejected. */
const PLAN_SHAS: Readonly<Record<string, string>> = {
  [PC_REVOKED_SESSION]: 'c8272d0c84cece485749ed6740f81e378d3bca686ff75f3cdc63f71d55e2c628',
  [PC_PLATFORM_ASSIGNMENTS]: '0ac70d35203729f01794acb9d25fb03fa72c36056cfdfce0d965b09301ee38d9',
  [PC_PROVIDER_CONTEXT]: '187ae3a29228e8f2216facd5ee409aca9f7f1035d5ee554c17e412929ea0ff1d',
  [PC_WORKSPACE_PREFERENCE]: 'f14064c0ee3a3034aa871d0594e0e63ca6f889601efef5b37b65ac9009ac5469',
  [PC_CONTEXT_RECEIPT]: 'def58961eb1edadfd240c2b97b615f7421df74e86d1da5bc2bc5f49742298949',
  [PC_CONNECTION_ROUTE]: 'e5b27b09f6631e02ba985c0f48972ac6e38a345bc71f6796d3dc19a93be61001',
  [PC_MFA_ENABLED]: 'ed5645df6420b56f0f1338173e9ae53e3fcc203a3d7fbe165619f396255c5dea',
  [PC_INVITATION_WAITING]: 'c5c89be91182d5cf9ee647729eb1cd2a03c9f4f72bceb7e6ce2a9b5ffadfd0e0',
  [PC_DELIVERABLE_INVITATION]: '5ee384b180a89fa15fe0f47f624cac2d15d84bdc76802e8b48d0df897ece6686',
  [PC_FRESH_MFA]: '65e69ea7d903ef4a7f3d8e622254c9b874cfb825cfd8ca1c29e0ba7577125132',
  [PC_PREF_BINDING_PROBE]: '5893b16f5a1267558051991fecbbd67645fbbee1b6c3e779fcb2ba4141130504',
  [PC_PREF_SESSION_SHARE]: 'be9e3354fe8e8adb7357c1d18e264b4c8d8983ca45951716731a6c42be770be0',
  [PC_PREF_SESSION_IMAGE]: '8ee55872698acd8f8db05e131432e221353aa71e8665b94c8205e012a52bf8af',
  [PC_PREF_BINDING_SHARE]: 'd9ee53a4666438071f1e233fbcb7754912d6f08251b3f69652b2792d9e8a3789',
  [PC_PREF_PARENT_BINDING_SHARE]: '242a5de65756ffa03457eca0a59a03466d074e34c95877f57022dce9b717cce9',
  [PC_WORKFLOW_ACTIVE_CONTEXT]: '98fb96e432fdd1d620164254660524abf2a902e5327498963620cea9d88b94b7',
  [PC_QUEUED_ASSIGNMENT_VERSION]: '3a336e6778cfae07ea33cc8d5d45430ab26fceb78271cd87a68e5fb885f78fc9',
  [PC_DIAGNOSIS_PLATFORM_ASSIGNMENTS]: 'b7c983288f3c6cf06570336190a5b8a2d51623bcbfcaa1889eabae82aa124306',
  [PC_DIAGNOSIS_MEMBER_PROBE]: 'de943279962f366dbf7a96ff64802a8adfcf31237d3e629acbb0daca3b22b813',
  [PC_DIAGNOSIS_ASSIGNMENTS]: '9725070043e9c2c53adf3b00a903855ecb8ae3285087503d28b3fd9ff5e647b0',
  [PC_WORKER_STARTUP_MEMBERS]: '92c4f60bca00bc3bfa07fe04c84eae276bddd36d816c9aa82ae16fc71d62e9be',
  [PC_WORKER_STARTUP_LINKAGE]: '8374c1e99c38d57a54078409425d49e0321913ddaac3dbf5749f8fadded59e61',
  [PC_WORKER_STARTUP_RETAINED]: '8cde328363f32f8325a6540cc7449545a6f10c38aa1f5e0fbf1b4ca4514b2fb2',
  [PC_WORKER_STARTUP_EVIDENCE]: 'aba09605d11c4a2f912d280cba795b15dfe703d7dd903eca39374419ca2d3ce9',
  [PC_ASSIGNMENT_WORKFLOW_APPROVER]: '7b7b0364da7cd7b43005f1ce9274a928c26e8412245c50bfc8ce22e6a6c3675f',
  [PC_ASSIGNMENT_LIFECYCLE_CLEARANCE]: 'a3ef513eb1fa247a06be04efeb0cab2f7a744c04b97d746468e73aafa8dd566a',
  [PC_PAYROLL_MAPPING_REVIEW]: '7d313454da115da1e1d794e39f1561778ad90d54931679a07314b6a8f4d16925',
  [PC_PAYROLL_RUN_REVIEW]: '80a7f4d51d6d582ea2e22074d0c91f7e57701d498db70d6e5d66782e8f1577f3',
  [PC_PAYROLL_BATCH_REVIEW]: '7df74b1d378254c5695b230ebdbbea0e3c2a588fc124304d919e25006f8b29a4',
  [PC_UM_GROUP_TECHNOLOGY]: '0488a1b0bdf6f608191463b89ffcd78c9fcc7a7ca8e59ecb4b84c3703e149a6b',
  [PC_UM_GROUP_LIFECYCLE]: 'caf1101d48a7b15908e6fc706acf815585c3477d81b9c74933a906476ebedbdf',
  [PC_PROTECTED_PERSON_OWNER]: '50de49d86ab300dc9769862ceff5001cc2e0ce0fd5626ecbd31ba391c1e0e686',
  [PC_PROTECTED_PERSON_GUARD]: 'ff34c1412456bb4aa76755ed3964bf7494ff6e044127c1e304fca9466394bd9b',
  [PC_MIGRATION_BATCH_LOCK]: 'a0414accd1b8a42eccee0b9ba3a06b037fdd838e4a105ce0b9998232c38f6bf2',
  [PC_FRESH_REVIEWED_CONNECTION]: '93e7bc88907b840fb0dbb075374f607d8e91bcda71cce9f554abebc73aea0127',
  [PC_RECOVERY_ADMINISTRATORS]: '76a7a1d2e4a681b8ba2a2acad68be1dcefc8f928279660bcad70f8f541e2d11f',
  [PC_PLATFORM_IDENTITY_PROBE]: '984b3ce47bf79410da53d6e882db1ab1189aeada5b57e64dff3cecb23a6afc19',
  [PC_LIFECYCLE_PREVIEW_ASSIGNMENTS]: '220c8c27d5a86a4a690787ec30eb5460057a4ed8326a63640e734934527db096',
  [PC_LIFECYCLE_WORK_REVIEWS]: '6ad410202dddecb7d8ef06b4184221f2f4cf7f7a415dee4bc15e24201f5fb6c3',
  [PC_LIFECYCLE_ROLE_REVISION]: '0048fb7bc1378f1356ce9be12b91dc1547e298c14832f0516bee761f298837d6',
  [PC_LIFECYCLE_CONNECTION_PROBE]: 'b5f2c2ecf18c4049b95241f22db79b4188e176e0f9b7ce00ea4973ea90f14f25',
  [PC_TECHNOLOGY_CONNECTION_INVENTORY]: '5f87dc5971f14c23e1045176ac27220cc2c7ff825c5ab2339f085c71eac13b17',
  [PC_TECHNOLOGY_DIRECTORY_MEMBERS]: 'fce0910fc81edc7eb183bd3bb5564d1077f4cb7a2aad62a4828a4f8dd431295e',
  [PC_TECHNOLOGY_OPERATOR_AUTHORITY]: 'bd9482bde739ade7ea47e0561e67a48dc78b90b61337b9c9eb4dad854f0e899e',
  [PC_COMMERCIAL_SESSION_BINDING]: '96f5de947e868414b29a4a002f5669a6cd823df7fe10100ac83e2e2fb53daf5a',
  [PC_COMMERCIAL_PROVIDER_SELECTION]: '48eab09f8f6214bedd24a969c459ef37b51d3fd5935819f1d606fd2427c5cb15',
  [PC_INDEPENDENT_REVIEW_LOCK]: '1d8bd4fa1c7e322c81d0d927a6c4ae83f4d58d966645f4b8348cb7b974f6a314',
  [PC_ROLE_POLICY_LOCK]: 'a2e376c239c2ac91cfd7937229d3fb9d7dd9e12292530f98d11f5ac7f4f2d846',
  [PC_ASSIGNMENT_ACTIVE_PROBE]: '43c9f0f092c2e8aa2ce77cd327ab6fe42bed08fbf95ef59f85da0156b048c928',
  [PC_DIRECTORY_STATE_LOCK]: '40deb5c35c1f85426f951640b94355c28c16f5b80345c4558938f99566335be2',
  [PC_DIRECTORY_STATE]: 'f87ecb09e25ad9d4115de4b5d817f25fb0de5ba7f5b891103fa62438951187bc',
  [PC_MIGRATION_UNLINKED_IDENTITY]: '9c20bd39b28b5950a216f120f005d248d20377e12d3f7ceba7437f759741bc3e',
  [PC_TECHNOLOGY_PARENT_EXPIRY]: '1c3ddebf7db112d9b1a4e15e3446ca292fd7ecefea1e630e6cfe5c3d5c0d3b50',
  [PC_TECHNOLOGY_MEMBERSHIP_SOURCES]: 'fdf3f0600dadc3937054766a81316fb5c144e4cc27650e615cc1b03b61cc1302',
  [PC_TECHNOLOGY_DIRECTORY_CHILDREN]: '7f64f2514d1a480a7dd20b82c7cf3ffaac20d7e25e9632d7567421c4fb6c3cb1',
  [PC_COMMERCIAL_CURRENT_AUTHORITY]: '1f9d08d8ebb43e81c29d5a7bc65709337de9eff09653409f6469da3b832ce482',
  [PC_TRANSACTION_DIRECTORY_IDENTITY]: '50ff3d4b889e639000ea25b9b525a3a5a9ac3fa4c522198ed5e636e038ddb773',
  [PC_TRANSACTION_RECEIPT]: '1baf3e0883ffca6dce3248b96406f3d0d2431690add6c76926881e568ff22503',
  [PC_IAM_MIGRATIONS_PAGE]: '5291eb2e9a9673c139b511b406be1aab4f82c27fb12837ebbcd916da0a9700b6',
  [PC_IAM_RECENT_AUDIT]: '6f92344ae58bd5b874d1dce6e114ac1b7d00f2730c634ee1ec1a039d13ad85c0',
  [PC_LIFECYCLE_GPO_ACCOUNTS]: '89060f826ab83d55156db18f14d1a0f491b74828ff599ab65c55c0967d708d93',
  [PC_DIRECTORY_PREVIEW_CONNECTION]: 'ee6f5caec2bf3e40bf5d091bab04ee428acddcd4791c3f062f78549c7b2f8e99',
  [PC_DIRECTORY_PREVIEW_LIFECYCLE]: '9e0a5fd759560cb927de8e11401be11d8885ebb6e79ac1fe5257a088e9569caf',
  [PC_DIRECTORY_PREVIEW_VERIFIED_ACCOUNT]: '3053fd0ab695eafa83c151904f8f1cfc99f2798ccc7f26c795ec2c23506db6b7',
  [PC_DIRECTORY_PREVIEW_RELATED_CONNECTIONS]: '1776fd05bbec1fb37bbc427442cce4fc45177621da68cc36fefe84f9ebdf6108',
  [PC_DIRECTORY_PREVIEW_PROTECTED_ACCOUNT]: 'e9a781430e612e9aebf2f68a29abc0ee305cfb1efb8352dfcaa260bdae0c86b0',
  [PC_DIRECTORY_PREVIEW_COMPANIES]: 'fd6cfb7c8157e34ea284862e22ad5bb0baaed9e97c0c89d20f5846e48924f6e8',
  [PC_SAME_PERSON_QUERY]: '7a43586e956bd2c8945dd0d328ee77058c104ad7b905e4e5ba1f2f65ed81e822',
  [PC_MEMBER_FOR_SHARE]: '61da4aa437e1973be52b4e357c45c340526f9bcd17377960aab1865f79636669',
  [PC_ASSIGNMENT_ACTIVE_QUERY]: '2c9e3daad02826f504bbe0c5b82e7a410cdf6e751f3bb2b5dde86be3946ccef6',
  [PC_ROLE_ALLOWS_ALLOWED]: '3f90049c4c4dc7ada1a935e208e9640ea358f305da8a877c603f24d308a06522',
  [PC_ROLE_ALLOWS_OK]: '4a8322af0c1c1ce4e86104e043a0ac019be1c06567adb19efa1d5a539431575e',
  [PC_EMERGENCY_MEMBER_PAIR]: '910a2dff7bdaf20b71f55f6b503007f473bb215e0c16986da6a19f92edfdeefc',
  [PC_ROLE_LOCK]: 'c17ee2b76c65318f659af7a9533bb7a70cf591ec9861ccc4aaf776298668722e',
  [PC_USER_ID_ATTRIBUTE]: '2dd3c12b7f5ff5f3748eacc9fa1e5bb59bbccd19b34b627d1cdfb8e7ea8ea760',
  [PC_REVOKED_SESSION_QUERY]: '1140c036e1318a239ebf7db703456eb28045256c4d640a6fb25dda931cbff1bc',
  [PC_WORK_CONTEXT_LOCK]: 'db149b1f6073438d25dbdf746f3fba0f3201d0f6621880f2874e8178488f90db',
  [PC_ACTIVE_IAM_ROLE_REVISION]: '09ba7216fb88f85eafa654ed85a0758206ac04590e90b4635db129ea424166ee',
  [PC_TECHNOLOGY_ADVISORY_LOCK]: 'b2b646b99ceca955132f809b489eaf2900175fbe7419f0d0f15543def6138dec',
  [PC_CONNECTION_LOOKUP]: '210a7bb7e7d18cd1d93d7c7e7a16fe88350e63638cfe0ae1505b7b63ab38e40e',
  [PC_LIFECYCLE_GROUP_PROBE]: 'b46119670127b7e8832cb58d90ec33e00865484b4229e2489b453efaaff36dea',
  [PC_LIFECYCLE_REVIEW_CASE_PROBE]: '6878234e709e880015d80c16a55537b11531dcbd2a61c5e21d2b4fc3dd118e2a',
  [PC_LIFECYCLE_WORKER_AUTHORITY]: 'd97405f3c3ba0f6c985017b887c1a4ac1ce7931709eb8665e6faf77d867fb8d8',
  [PC_RETIREMENT_CLEARANCE_OWNER]: '9bec920598c59661839f07a6fbf40989edff55a3c05a18ee94fe5f61aa0b19b9',
  [PC_MIGRATION_MFA_PROBE]: 'c66babbb0dc5eb554a0848d516e2347fa1f570193aa827c2e2c67454e93e03a7',
  [PC_PROTECTED_MIGRATION_IDENTITY]: '501ad8aadc675fbefce4bdb07c22f69aa08155a3804f7ff3e360d9bfd4d35321',
  [PC_MIGRATION_IDENTITY_LOCK]: '462ec7fabee2fb35eb4bc93387e58147b1554d98256e51e4d527f669838002c4',
  [PC_MFA_ENABLED_PROBE]: 'c65bf0f98d83374e2cac42701839eef3d441895353c7f7954136237f98900fdc',
  [PC_SESSION_EXISTS]: '2da4a779305de0f3cdf1c478b0b18b5eced4fcd0631c43868c4709a6b899a6da',
  [PC_POLICY_GRANT_REVIEW_PROBE]: '60840570c737065cf476dccc504ff30c634a3c0bfc8ba7b6dfd1b09389057b2a',
  [PC_PENDING_INVITATION_PROBE]: 'b7d4733ee240815b5d67d1ccb886504b2e3012fc84588d457c957aee65d4e48c',
  [PC_SESSION_IDS_BY_USER]: '026b05ce519fec09062aae73227434c171e9cea808117fb4effce6d4b6889bff',
  [PC_SUSPENDED_MEMBER_PROBE]: 'ed421f1353cebdc68da9af2d66787775888d5af0882cbb236dbd741054edfda2',
  [PC_MEMBER_LOCK]: '9640b17f62b46a8ca46a5de9545be7206d06f8e561439e809e029deb5bd8a229',
  [PC_GRANT_PARENT_GRANTABLE]: '0202f1e6fed5ae2454d35d1e191d3bebbe5e2b22ae9e221a4ecea8e8f988b0d4',
  [PC_GRANT_TARGET_MEMBER]: 'bd316a61f217cf38b091cba49ff552d3d48ff9ce125730f5a9d639dd14da0798',
  [PC_PUBLISHED_ROLE_GRANT]: 'a06707e21fddf429836e1cfa25337206f5b0e728fbdc031542577f2f3743b105',
  [PC_GRANT_MODULE_PERMISSIONS]: '0d41646a5e1c999d77ebf9d4fd3bc55440cc5e7a12b5cda0dc2e6dafa49c8a04',
  [PC_LIFECYCLE_DIRECTORY_GUARD]: 'd866f9af3de008ab2852aa1fdf544df6233e603fb4ec1482c1061b5aa146b7f4',
  [PC_BEGIN_SERIALIZABLE]: '547004d6c33e887b6fe478e1d23004ef14c3fa1c8c4756ec52aea4a3933e7fb0',
  [PC_BEGIN_REPEATABLE_READ_ONLY]: '884b307eaf68c26c0ee2c95bfebc014c633d0d00e03a5e60391e7b2efc4dcd48',
  [PC_COMMIT]: '79663c1d3b43ceaf9ee728e501c64b57ae2e4d6cb36ff5c65eddcda1de27342f',
  [PC_ROLLBACK]: '587fa628a9fe4642ac0e22825a97e81d388af674f7251a9fb699f96901dcb710',
  [PC_ASSIGNMENT_LOCK_COMPANY]: '338a8139e998a1b4485ba0a9187f3d6b639e6e8a63770c1482c80541b5e9880c',
  [PC_ASSIGNMENT_LOCK_PLATFORM]: 'ff868f1aca4481679480922d226dba1dc292680d50147e83ee1a2b185d451eec',
  [PC_RECOVERY_ADMIN_COMPANY]: '4f7daaa880a583b29e76b488c1052593d9e126b9b064c422216397112436a7e7',
  [PC_RECOVERY_ADMIN_PLATFORM]: 'ed82a1e530327ff22cc9aead33b224eb7f8997c0ee54c48cd0004b97d84dc7eb',
  [PC_ADMIN_LOCK_COMPANY]: 'b442d6a476aa4d36f315f2d5ce1bf4aff548d23a221efc752e38dadf0d916655',
  [PC_ADMIN_LOCK_PLATFORM]: '2a6bf966863855caedad4aab9b626b300c439379a0db8d2f326c9eaf8d1f85ec',
  [PC_REVOKE_ASSIGNMENT_COMPANY]: 'ce2e5f7862965c45b965408fa9190b6ae5fcadad2cff7522073f3e02eabea100',
  [PC_REVOKE_ASSIGNMENT_PLATFORM]: '7bb63510240374a155edb7f67143897bc535b7e2cb0c5d26bbba992d0e94c69d',
  [PC_PROPOSER_AUTHORITY_COMPANY]: 'c2eaaf9b606bdb446f88781b43abfdc369118ec103a35a4124b90e10487f5b16',
  [PC_PROPOSER_AUTHORITY_PLATFORM]: 'a181a40ba36a9565aba485ebd350d220e64baf7b40690dd287a03ffe20a11c02',
  [PC_REVIEWER_AFFECTED_COMPANY]: '29ae9ff9b266c380bceb91fdb8f18a7b28b18a82cd21d3a3dacc329f2636b531',
  [PC_REVIEWER_AFFECTED_PLATFORM]: '6c16bec280d69d8c03f91395f640de04fa6b9c295dc50789887969ff313066c6',
  [PC_INVALIDATE_ROLE_COMPANY]: 'ea7a6fa5ec3fd7e5bbfa8a6fb93aae5d42b36742444fc6bc6887dbf713eb37fb',
  [PC_INVALIDATE_ROLE_PLATFORM]: 'f2f913dfbf1698423b510792bd212d8100a2d529dd6c9e9a16bf137e05caac62',
  [PC_TRANSACTION_ASSIGNMENT_COMPANY]: '897a6f60220e84f5e307dc8fe3570a2c8516db6cfa40cd5523f8e2ca5e4b2a41',
  [PC_TRANSACTION_ASSIGNMENT_PLATFORM]: '2cba491b27a7358a0165660d1d62a23079d8c197763b1e1de534e3d37704fcae',
  [PC_RECOVERY_AUTHORITY_COMPANY]: '38abe1f9ae596d2b47922d28ec1ae41d08d7c9a088d4fbd3dd79e823a9d53aec',
  [PC_RECOVERY_AUTHORITY_PLATFORM]: '87e5003723daea1b1139ed639f8f308a1acf2daf54ad4bc216a567ac5575f6da',
  [PC_RECOVERY_OWNER_COMPANY]: '03f0239c07cc665202b95526d6f682976c8884b92d765f95f41c159c37bb5511',
  [PC_RECOVERY_OWNER_PLATFORM]: 'f6cfb94f9295b20d10b4956e5002377e719e97bc8a977b35e2dfb45dbc18ba28',
  [PC_GRANT_PARENT_LOCK_COMPANY]: 'e87d1ac3ca1d72148366829911119dac79f2c35baab99a02a156e16721886501',
  [PC_GRANT_PARENT_LOCK_PLATFORM]: '62ad02a1292d0de38259ac1625dd7e20ac753c007b2f075396b9819727880305',
  [PC_GRANT_REVIEWER_EXPIRY_COMPANY]: '1c3ddebf7db112d9b1a4e15e3446ca292fd7ecefea1e630e6cfe5c3d5c0d3b50',
  [PC_GRANT_REVIEWER_EXPIRY_PLATFORM]: '672c53168cbac2f5ff86ef9f1907ec3a16ec6874eb67269aa3096f0658f06f6c',
  [PC_API_USER_ASSIGNMENT_COMPANY]: '83d2cc2ec1aa8336270392fb46075cbc9efb7af812d8cdd2208a4ca4bf19071f',
  [PC_API_USER_ASSIGNMENT_PLATFORM]: 'c815e04400c4c74002b041fb944cce67b845dda9c32f15bfb376d3d2d23977ef',
  [PC_API_USER_GRANT_LOCKS_COMPANY]: 'cb8cca6e2f47f43ef37ed11bb0d8f8c08dfef3e5e9eaacbcd1bb3f80c92af644',
  [PC_API_USER_GRANT_LOCKS_PLATFORM]: 'b40785563f6a0fdc418b994d4c8bdef50d128decb1698a12f0b6836b85bfd2e9',
  [PC_DIRECTORY_REVOKE_COMPANY]: '68b46ee97f2f7758ebf0a51ff19effe42621c477208e13f8ce904ff457a26f0f',
  [PC_DIRECTORY_REVOKE_PLATFORM]: 'f398ce93bb3f46cd3cd3b3b184eed966bae2b7c260ab4d8489c85aca2b8fc497',
  [PC_IAM_AUDIT_FEED]: 'd503a182879a4410bf8ee55ddd7f15f408e3df894b1627b78bc92e20908f1c31',
  [PC_REVIEW_CAMPAIGN_PAGE]: '4c8248ffdfd9c2c6344347da8ab5d78816f4b163c1a3f4987a1da0b0c32e25b9',
  [PC_DIRECTORY_IDENTITY_LINKS]: '3fcf05de647373bdf1b0a7b5fde3314f5ee05a6d33da83eef8a40f670e5f1653',
  [PC_DIRECTORY_AFFECTED_POSITIONS]: 'b6510d7b2c9e96d9f871b1ebe112ee61305079b9693d2a56a22bb60c13054d68',
  [PC_DIRECTORY_COMPANY_NAMES]: '747ece9f4e6ab8667c884e128b40287f962bd489188ed96f8ddf4f6cdcc9071d',
  [PC_DIRECTORY_AFFECTED_PEOPLE]: '11ab149ef969d309c7fa51aa29a4f32c4ddb835e7b9bae0d138d611f8a0ae83b',
  [PC_DIRECTORY_MEMBERSHIP_CLAIMS]: '61df44280a30f13a640acfe8384f8a9ff53727450fb16046a84e65866a5da44a',
  [PC_USER_ID_NAME_EMAIL_JSON]: 'a2399ab2ce9f61a2213ccbd57319190eb2efa6fec3e5d3063d7b863467115015',
  [PC_USER_ID_NAME_JSON]: 'e6b94dc3757282350ebe558c96ab246bdf04e6e03809aa034d7b1bfc21b146f4',
  [PC_PRINCIPAL_DISPLAY_IDS]: '3f7da67bec016b63e3698c94b2ee2e58f038debbf5de9ca248722bc623c26d7b',
  [PC_USER_ID_NAME_EMAIL_NAMES]: 'f360b07cfb7ce09af411940f537097f203ed148d7fe03e5207cae62b82217c0e',
  [PC_ACTIVE_RECIPIENTS_JSON]: 'a91d6322c5b5b7bf7bd53a6d6b0752bfe946583467d6ca0a84e35276b33f93fd',
  [PC_EXEC_ACTIVE_CONTEXT_ASSIGNMENTS_JSON]: 'b5449858f29f15315946597e004f2da6a09f31dde773a0cca3bd253f97bde534',
  [PC_CAMPAIGN_ITEMS_JSON]: '02c7dc68f8eef52563cd9d66edc6e6000d607c71780094ed51328ae9566293ba',
  [PC_COMMERCIAL_SEAT_ACCOUNTS_JSON]: '8b57e6d8e50dc5edc4307e3282f698a934ae11ae66652efb19b686f80094e845',
  [PC_SESSION_IDS_LOCK_JSON]: '1e3cc5d0d18afd9578ffade5e9079f541dd86cdd6f864489c6b0fa621ac8f87e',
  [PC_IAM_ROLES_JSON]: '7a96a33b66c2320551829863dcb91770199842995dadf04a366925b985163f48',
  [PC_BETA_REVIEWED_ROLE_GUARD]: '9d4d40b57218ef3a73b7def5c72683ab67e782de1e51cec48e9f37b6ddbf36a7',
  [PC_SESSION_LOCAL_SHARE]: 'aec825e4ae8111b436adf70f652c762b1a677c6c7f509d0039013af55b05ed5f',
  [PC_PLATFORM_ASSIGNMENT_SHARE]: '441abd571a11cdf78cb6f44a4d01af79b3afb873da4d35616318a700ba626928',
  [PC_WORKFLOW_ACTIVE_CONTEXT_LOCK]: '110682d96fa584f98966f96470615146387eb414cddfa136e7579ccf17caed08',
  [PC_ASSIGNMENT_SHARE]: '4080f2070f9053b79931b0d5aa52e504ab07af4f4eaf5d3052d60e7e3f6e0140',
  [PC_WORKFLOW_ACTIVE_GRANT]: '1375b17fb64a6bcdd1974a4bd894764c33b6ccbf94a95706a41a639c310ef7ca',
  [PC_DIRECTORY_REFRESH_MEMBER]: 'dd2aeb8ecfe6edf36c5c692b239f6f0176e498019752fa5de424440234c37280',
  [PC_PAYROLL_CANCELLATION_LOCK]: '4080f2070f9053b79931b0d5aa52e504ab07af4f4eaf5d3052d60e7e3f6e0140',
  [PC_PRIVATE_START_SESSION_EMAIL]: '585a6bf9592f8020c28b97116a22af768a206ca917b61994a5a41b99400a17a7',
  [PC_PRIVATE_FILE_DENIAL_IMAGE]: 'f0bb05a8f4cd91e0c2e1ff6a5fcaff5001044e25a5651e484ea26066b26cac7a',
  [PC_DEVICE_ACTIVE_SESSION]: '46240ed5f75f0a2c3c49b1ec7904e85b7a43ba44452218ce8704434da3c113a2',
  [PC_IAM_AUTH_DIRECTORY_IDENTITY]: '17db07d096727167133c17d25ef0576a8619a41fa0d2f1f2fddfc68d13f5c62d',
  [PC_BEGIN_READ_COMMITTED]: '7fb4b5a7dca2722fffe493de75ebb4273e8edfc3aeb099770827ce15a1eec517',
  [PC_SET_LOCK_TIMEOUT]: '7596f02d47ffbe91c986fc1c3b0e2032254efa50443bebcf654842bc902a1957',
  [PC_LOCK_SESSION_EXCLUSIVE]: 'a4b8a2c4af1ec1ad9fd415cb427a205921a67ac9035acae1a8cfd6345d478230',
  [PC_SAVEPOINT_PROVIDER_CONTEXT]: '3a65e77eb876bd92e2ae124a7a239c6475aae152181ad54b6af5868d9f3851d7',
  [PC_LOCK_PROVIDER_CONTEXTS]: '2ed5712a0a57f5a0d770fd91fabac40ff973a545418ca54bde856bb9fe489f19',
  [PC_RELEASE_SAVEPOINT_PROVIDER_CONTEXT]: '6db5edb9b96185e2e2bccb0a4f0d44886fd7828d20184adfaed22cbb81063140',
  [PC_ROLLBACK_TO_SAVEPOINT_PROVIDER_CONTEXT]: 'f3dea36b6a9b6a74837af7ec894cbb3c035218d8c69c71557e4ff1d2763761d5',
  [PC_LOCK_PLATFORM_COMMERCIAL_SHARE]: 'f21e005dbea7eed808f5747b55fb656992a6fae65b073af120a394ffe3442b9c',
  [PC_LOCK_SSO_BINDINGS_SHARE]: '1721fb2cf82b2bd06d651e5d63c4714893fef0ba3dc8b3322b727bc046d097f7',
  [PC_PLATFORM_CONTEXT_ASSIGNMENTS]: '62f68336df820856249f60c30ed816cb814c8870162291fc93a039f2550f484d',
  [PC_INSPECTOR_MEMBER_PERSON]: 'db743b927786c639963b388444195f72dca8924e9f14303d50051e34dd29e999',
  [PC_INSPECTOR_MEMBER_ALIASES]: '567828eb4c50dcf468f1312042cc9801f59b912f65caf72ef845b5927d4eb298',
  [PC_BETA_ACCEPTED_ASSIGNMENT]: 'ae5dc14bb1dd32167e26b70b57a5b9b29e6960a3d47b8c0f1c1b4b3a70868fef',
  [PC_BETA_REVIEWED_INVITATION]: 'c4e5bf2576ef2a6a897286f43fbc852d359992d856b62fcdf3017b74762e3caa',
  [PC_BETA_INVITER_GUARD]: '8af0075cb62a9daeb605d15bc6a360702ed24aeac1c20c700d70d17daae1660d',
  [PC_BETA_REVIEWED_PARENT_GUARD]: 'fed6b50435d46dea1650eb384dcb5c4ad85e960ecdeda9458e948ba867b9a240',
  [PC_SAME_PERSON_PROBE]: '89d25802d187f38145e4d5f333b8c38a937a9f8db32e3236028dcb52bfb2361e',
  [PC_ASSIGNMENT_VERSION_BY_COMPANY_USER]: '79779c97d2fc6af808b3a726b504e12d476c6f05bab79ee40fe64d54f9df2ea0',
  [PC_USER_EXTENDED_NAME_EMAIL]: '241f9abf2f77e4f1def61de1873f28c116a671c4bb4a7f68768d53c9b46d4d7e',
  [PC_ROLE_ALLOWS_QUERY]: 'f4de70c4a3d50b089a5b0cda86402a521c0af0986c1cefbebf97577e1a7e3b55',
  [PC_IAM_PUBLISHED_ROLE]: 'aee8e70c4f14551dfe728a88768ec3ca7bbfdde9d8fe5ddb2d958955b48d5115',
  [PC_DIRECTORY_MAPPING_PREVIEW]: 'a89f04cef3a8becc61558f86fd0ee937ef4d872290c3ff7298c3acf059ed5f48',
  [IA_WORKFORCE_ACTOR_SCOPE_BASE]: '16f054a1c0db37ea50c4c715ba46a251787b26e2117013213363c2b56bb3fedb',
  [IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY]: '044ee8ff82d257d4f002404f5109ea827d842747a4b5b41dcee1d14423097291',
  [IA_WORKFORCE_ACTOR_SCOPE_HR]: '0c383ccf8c99b7d313f8d825d52b1e3eadf52122ead5f488a7cabd366a03dfb8',
  [IA_WORKFORCE_ACTOR_SCOPE_AUTHORITY_HR]: '5eb5a14399822e0f2639ff17ed809b9265852538abc01d3dd9dc2dc0ec478149',
  [PC_EXECUTIVE_CONNECTION_SELECTED_GRANT]: '678ee0c4c5c7249e70894b2e09d82d3f393ef1029a9acb778f844f85a6ed8153',
  [PC_PLATFORM_SELF_ASSIGNMENTS]: '006f5098db772945684b3f17d6c1ab169c87abd6d73e11afda6be1a107b65d0c',
  [PC_FINANCE_SETUP_CANDIDATES]: '5b2a17e74ce1f5f1faf2247465c3515336d5b0b536cee7dd3ddf168e05355f67',
  [PC_FINANCE_SETUP_INDEPENDENT]: '309c6329eb4c3d34e22b8005a3d50a127867a184b6a77be5ade339b0d1b98002',
  [PC_PEOPLE_ACCESS_IDENTITIES]: '51c7579aeea80460a039b6bf0471cf64ac0fcfa021e0c4e30f70c9fc89a96eba',
  [PC_PEOPLE_ACCESS_HIERARCHIES]: '88c5d6195c190914dc14513d3e3a299a4e49cff672aaa6ba02f37fcc08236cb5',
  [PC_LOCK_IAM_PERMISSIONS_SHARE]: '90eb76dace61b1ff11e6def0b1a4551985c3dbc852db4f90eaed20de6cc72383',  [PC_ACCESS_DIAGNOSIS_NODE]: '9188105b65e163495da3f20ab01ca80360a837cb774de4093e8683f93fa8d354',
  [PC_ACCESS_DIAGNOSIS_PARENT]: '47e287868a56d41c7eab99c251c8e1b25332ca86920c02f98d77580fa3eef25e',
  [PC_PROFILE_ACCOUNT_USER]: 'be99eebc235f7b1a8e13725db2389aa011eb99decbac70d8127c47c00a51b16f',
  [PC_DIRECTORY_USER_NAME_EMAIL]: 'f58850391f6b95f7136bdb8efa880c36593d2ba0b7d916ef61cb27b962f25524',
  [PC_PROJECT_CURRENT_AUTHORITY]: 'a30f71535b39252916f7f91d1625d2e8043dc7b183bac0f82c7b35ada8367094',
  [PC_PROJECT_CURRENT_WORK_AUTHORITY]: '7ff186351f08dadff93119e861a7ef5d56cacb64f7ababcc75c62a3be36f3599',
  [PC_LEGAL_EVIDENCE_SAME_PERSON]: '90460b5ee1e2bb08047feeaf525a5bee3fa5f6c20629143ba6da6a3201602d77',
  [PC_RECORDS_ASSIGNMENT_EXISTS]: '1d79c9a95205458d56351cefccfdbe43674a81771864b66d79f65fdf5d609869',
  [PC_AGENT_ASSIGNMENT_PROBE]: 'f16ec583a906653769a58f02e643701c5126056318ca56c818272c310a63f352',
  [PC_PAYROLL_ACTIVE_GRANT]: '167d30d9f5dce4e989b547b80e66ecde097551a7d7e568ff3cd420331200c0fe',
  [PC_INBOX_AUDIENCE_RECIPIENTS]: '8e24a221df86428f098a1922226241fc3e29bcb1fd8bf090203e4500b03e15e0',
  [PC_INBOX_ACTIVE_FANOUT]: 'c902c006ed6f594e4d36e9932f43990582335b13be200f4f752d02e5f0cab24f',
  [PC_COLLAB_TEXT_MENTION_ACCOUNTS]: 'a26d70c72e39ab35221112b801da9f15703d100322a475a37162704776726a54',
  [PC_MEMBER_DIRECTORY_MEMBER_IDS]: '069e181e9d8189de4a363a4041d65caec994cce8b1709a8acdc01ae9e9c368ec',
  [PC_CAPTURE_JOB_ASSIGNMENT_VERSION]: 'f465737f38974be91f9d0884e3fea0a5df190aa076c5e11d651a7afd87c11460',
  [PC_PRINCIPAL_SEARCH_PEOPLE]: 'ddf43117a5ca530bb975e7c7815a6373151f7de246842996e97014d8689e056e',
  [PC_RETIREMENT_DIRECTORY_EVIDENCE]: 'f1ecd65f7d6cf3f6826b09425b0868d8b0c9ae3ac9987185ca515fdff40d0d2f',
  [PC_RETIREMENT_CLEARANCE_OWNERS]: '30e2fe8e046e683671be14cec3a6f82522731d141774e206d7d2fe3c1228bebb',
  [PC_PMS_SOURCE_RECIPIENTS]: '0d047841514e7e177590f958985f0e1ecb12c6b24bbc5624521a13ca0b571a60',
  [PC_LEGAL_PEOPLE_SOURCE]: '64dc9a93389a9deacad72ea3bf361f79eb47944592031b5ff784f8b39d5fb43a',
  [PC_LOCK_MIGRATION_PERSON]: '74bae88d96d19b8b34fd309540eac1634db1bb1456ab89d6a1a2143c480ad59b',
  [PC_ATTACHMENT_WORKSPACE_LOCK]: 'b56f0dc573bbf9bfece932f41d93a35ae6500e9caa778ce62e99c4ec500baa5a',
  [PC_ATTACHMENT_ASSIGNMENT_SHARE]: '7d5f97de1e349dc86d07354f667332ffb2f5a0e3fd064822e3c85bd631fed233',
  [PC_EXECUTIVE_ACTIVE_GRANT]: 'a21ef98126617257ff278fc4cba73b295461121dcc5cfa50e9e8c0e9f27f9ef3',
  [PC_FINANCE_DUE_ASSIGNMENT]: '3d083226df23f1dfff54e79684fbf6c5be8d1b8d69fb546dc65a1fd957bcef23',
  [PC_PUSH_SESSION_GUARD]: '413c7bedc8b874c6e79c2aa36fabfbacab6dea628273b3c7f33a6322bc803b8c',
  [PC_ACCOUNT_DIRECTORY_GATE]: '4d7414ed15c1ba34632ea60a611e59f697737c9361cd4502723ca30223e715ac',
  [PC_PUSH_SESSION_EXISTS]: '5606aeeb75f5e13b46a4a9d79dfb143d63bee0fd1a5547b4bede0814b4d27637',
  [PC_FINANCE_DELEGATED_ASSIGNMENT]: '1c913e1af805a949b846532f6f0f6cbec3c930d221f25839b392ff17d877b47b',
  [PC_FINANCE_ATTACHMENT_REVIEW_VERSION]: 'cac170c0d675702236498073d8347f0cb186539ec64f8e03a42d966977b30ed1',
  [PC_FINANCE_ATTACHMENT_MIGRATION_VERSION]: '33b64d49823da237d7c07b7ad181d7a7443640e62dfa1dcf80b1cfe74d6a72b8',
  [PC_OPERATIONS_WORKSPACE_CANDIDATES]: '300daa443f83d70cc30323f1a3deefff407bb29592699ce1e15ab09cced73999',
  [PC_PAYROLL_ADVANCE_ALERT_TARGET]: '977f8864e43b387ca54bd0b4628b25465c9a64b4016c7c76ded889978b049342',
  [PC_PAYROLL_CORRECTION_ALERT_TARGET]: 'afe55161db05e127479a4a50236642c55e5b35df8373fc5d0be8ba9957398e20',
  [PC_EXECUTIVE_CURRENT_AUTHORITY]: 'ece6c2e38f63a907b2e0a1835fed3e4306568d054a4f6053afd0118f6f1c18a8',
  [PC_SSO_CENTRAL_BINDING]: 'ca4c78a4d06668a312f17e86c0b2c909734ab601c9f3c04f6d7c4f03a1da8c97',
  [PC_SSO_PARENT_SESSION]: 'b79301992b013b7521edcebf6f0387f58225cf55b1901a350b4f307e1a1290c7',
  [PC_ATTACHMENT_REVIEW_IMAGE]: 'fb1ccd5e1203edd431aeef5ad9054dd655f1ea08a965bd519e5452da01269f64',
  [PC_ATTACHMENT_MIGRATION_IMAGE]: '34a76a9f4d46c9eb7979afbc21f16168141efa16d81b40445d316bc90be76ca3',
  [PC_LEGACY_COMPANY_EXISTS]: '0ee25cf802e54d2432828c3f67cff16e89d92656b424ca395fb75c764077053a',
  [PC_LEGACY_ASSIGNMENTS_ROWS]: 'e24faa572e68daa8651c162610e2682ea43cbfa9b19e8f76da0ebdb2f87a5446',
  [PC_LEGACY_DIRECTORY_STALE]: '76de0a81e757f94d047229567e8ceeab5520d4466492818f008e6959c786319b',
  [PC_LEGACY_WITNESS_VALID]: '47c95ec99441f70580cdda26b59c9aac0d624f6d723f1f5f62535f0d845b3f36',
  [PC_LEGACY_TRANSITION_DEADLINE]: '93f5bb85c5df1083685f1f2d78d73ffce7489be8f362bb669b57844112d8477a',
  [PC_STAFF_COMPANY_AUTHORITY]: 'e4185f3f5f1e87a3c31a13578351b3d9336493022df39ab27d3f94ab8569d522',
  [PC_STAFF_PERSON_ASSIGNMENT_GUARD]: 'd5414674831275d080e180c5eaf298a56b8adfe61fbf0d0ee3bb1a4dcbac6848',
  [PC_STAFF_COMPANY_AUTHORITY_GUARD]: '19c3653539adc5d52b6ce0ab7d87882032c3d7ec48570b4bd91fa15c78445ccd',
  [PC_IAM_CURRENT_AUTHORITY_GUARD]: 'f89c859622dcafe1bfea89a642da2c828f36743e02c387c9b927e0be0d596a75',
  [PC_HR_APPOINTMENT_GUARD]: 'd42d3da5070f141e8fd9ead4978cec662db2a795da78cd85054f84b8b0535944',
  [PC_OPERATIONS_EXCEPTIONS_GUARD]: '5d6b262a29e7ca05e33356ebc9ea0218cf3481bb460f4a847bc9a9e1ade2f1a3',
  [PC_OPERATIONS_REVIEW_AUTHORITY_GUARD]: '76581775378567aaf7fde94fcfc5922df466e462d3ce097611b7f04a2aea22a2',
  [PC_ACTIVE_DECISION_ROLE_GUARD]: '006b6dff4b9e3d2ee561dd7492af8da535c5129140386c1967dba19f59e99523',
  [PC_LOCK_QUEUED_AUTHORITY_SHARE]: '98e7ab5751eadfed07fd5c9ea532a34634c06cfd95d1c2d78f9a25af66951a3c',
  [PC_STAFF_REQUEST_ROUTE]: '5ee74052a4a01e8f49bb6263174e6dc203f96e20077fdd070118931bdb112360',
  [PC_LEGACY_LOCK_TIMEOUT]: '7596f02d47ffbe91c986fc1c3b0e2032254efa50443bebcf654842bc902a1957',
  [PC_LEGACY_TABLE_LOCK]: 'cc6ce2a3ee46366abd40a652fc51cb1bfed3f1a5f5d2db144b00df81a03e7cb4',
  [PC_WORKER_STARTUP_JOB_AUTHORITY]: 'ada97a983da4e866439be1dd6ce7d542612f8c7b7918cfd96303f042a0de4465',
  [PC_EMPLOYEE_REQUEST_ACT_ON]: '59e96a023670988376277c39e2e3ca0b53973fcd51db11f2053662a98143b7ce',
  [PC_MY_ACCESS_ASSIGNMENTS]: '2290daf61e96b54b2d4ef998fd7ac43c577048fc8ec0cabda1d020fef2fdf17b',
  [PC_DIRECTORY_PERSON_ASSIGNMENTS]: '863c672f71513566c36ed626b4c6ab6d26d861d1b1a746f4fedae0fd25fc98aa',
  [PC_EXEC_RECIPIENT_PREVIEW_ASSIGNMENTS]: '75d8308af0b9a64161d82e0c17b159442b4f3da71a19091d6457ee93953823d5',
  [PC_EXEC_RECIPIENT_ACTIVE_CONTEXTS]: '6e5f486de4f6e6dcfd51d090c09f38cf54d44f593d98646401e75da303dbb88f',
  [PC_EXEC_RECIPIENT_CONTEXT]: 'ca5b1a5fc7163585e5663ab159be0ee77c8ac3fb3b642a7262cca1579f7aab0f',
  [PC_MANAGE_ERPX_GRANTS]: '2edd269c19e4f978da6711336fa5a6b86820b2a5bacb62597b12526c90463762',
  [PC_IAM_SERVICE_NODES]: '81cd00858ac5f636a7052c6e623e18d0de74cefff77fe51776bee3f03c76957c',
  [PC_IAM_MAPPINGS_ALL]: 'c50e8ab4b6ea31f1ab33ee78175db2e907781d3933e7de457f76ba553aeeae40',
  [PC_IAM_MAPPINGS_SCOPED]: 'ab8da42bf1c8a6376bcd6d7b41db75dbe26007c179864c0a4348c3c3349d646a',
  [PC_IAM_REVIEWS_SCOPED]: '01473921d9c024e1ddd615b3d087ccee07ee5b7a3bbda0387c4af7dacc0aeb32',
  [PC_IAM_REVIEWS_PLATFORM]: '0b0fad78a66a0558cea11719aa7031391858eb1a713564f1737850c852b7903f',
  [PC_WORKFLOW_ROLE_POOLS]: '2cf73d8ce8ab85db4379d142792edb2fa9bf86899655770a0b82a2f13b04786f',
  [PC_WORKFLOW_ROLE_USERS]: 'ecb7bfda63ad589b6fbf08e3b676b3da757bcedc2f90b75593adf4f7b071c256',
  [PC_EMPLOYEE_REQUEST_LIST]: 'e959271c43777d99b3e2202f2a8e3f7ad06893885d4cada6b0c488d281f8ef18',
  [PC_IAM_AUTHORITY_PLATFORM]: '91008dd02408cb3cfb573e8f7f4518f699c97a6f461b55828b1abac7a81fdad5',
  [PC_IAM_AUTHORITY_COMPANY]: 'd0543f98be1ad5b837efdbecbc5a8a46b8762000b18d88a1544fed09598a328e',
  [PC_IAM_ASSIGNMENTS_PLATFORM]: '03c61faf5f6bc6880c2e21b707d3a09fe15233808e74a38d913ea328f8a2566c',
  [PC_IAM_ASSIGNMENTS_COMPANY]: 'ac59efdcf877602675f27bd97ec7b39a8f0f0762dd83efb90203b098d52918e5',
  [PC_IAM_ASSIGNMENTS_SCOPED]: 'b37c888be6c5141c7dc32d0fd2f68894a533b338e97303f3d25df8ca2d4ef086',
  [PC_STAFF_ACTIVE_PERSON]: '39757d519e9c49abb828a82f105344abc7261d7eefe69fa38225dc0465c2c3f7',
  [PC_ACCOUNT_AUTHORITY_SNAPSHOT]: '37cfbee8af1e009500d0af42eb0510c085ca6c04ed7f6c3194c8b231d8fbabb3',
  [PC_EXEC_ACTIVE_EVIDENCE_HOLDING]: '0cffbd726fc4d1eec2a1b1e1424c1db09fa224095b86b2a1d2b2b53bcd95fc36',
  [PC_EXEC_ACTIVE_EVIDENCE_BRANCH]: '1ef70fda6fc41f77af15a8df83636d9aea460220708b73dce99d74c5a7ec8fc0',
  [PC_EXEC_ACTIVE_EVIDENCE_DEPARTMENT]: '8ee25058b1b2070176013bd1cbc161df579beb084656ee919be170b9c0f111e5',
  [PC_EXEC_PENDING_EVIDENCE_HOLDING]: '72f56208386e6f7c67c0ef866b902a9e1d71b6386c4b5542ec7d84e6a6de380f',
  [PC_EXEC_PENDING_EVIDENCE_BRANCH]: '8d84276787070a38ea9e2a81a343c41d81a789e0d398790de79e4ba355cb61b5',
  [PC_EXEC_PENDING_EVIDENCE_DEPARTMENT]: 'f88487ddd5446798c902efa50b87874860f7e8d21a9b53a94a9166a495412f9b',
  [PC_PAYROLL_CANCELLATION_GRANT]: 'bdc2c5a6172091809a704874c5097282a63994e5d76743aa7c29fb5a4eaebbc1',
  [PC_PAYROLL_RECOVERY_GRANT]: '8d8c3c2695deb1794f7a92e1f99f2d90e06c958c327e680ccd8ba35e067fccfe',
  [PC_PAYROLL_RECOVERY_GRANT_GUARD]: 'e13522a9a29714f3426ea3972a2f1644ed78b328ac257675fbc5625c5d3e1fe4',
  [PC_PAYROLL_CANCELLATION_GRANT_GUARD]: '40d9a97e5ac6bc8875dc6910a2dd1f56e7f2b9ec67e552d188484686551dc802',
  [PC_EXEC_REPORT_TARGET_GUARD]: '54d48ff72ad7ca4397f63b196f5e16a0f43429b3ca05f46c0874849a3fe3033e',
  [PC_WORKFLOW_CONTEXT_GUARD]: 'a16491f19581c09f922861a5fca304fc9a5445ad9bb4c87ba4e2e606eae4adb9',
  [PC_WORKFLOW_ASSIGNMENT_VERSION_GUARD]: '42cd0da86c36cddf59f2244094b5217c3df429282abb1f5bff29686863c48f8c',
  [PC_WORKFLOW_ASSIGNMENT_GUARD]: 'f0d11866b4361d03b84df61b3f41354658eae4c276fbbaac0772ef005b426f03',
  [PC_CALENDAR_ACTIVE_RECIPIENTS]: '4676d5c456e539988b915a5deaa7790e62e14d67fe52006e27ea69717b251efa',
  [PC_SYSTEM_EVIDENCE_LOCK_IAM_REVIEW]: 'dab61da6b6e31797ad766f450133a09c4a6cdd7c95ffe48b03abee5791c2426c',
  [PC_SYSTEM_EVIDENCE_LOCK_IAM_MIGRATION]: '02d21f732470f5ede5bc05107b1e30f24f66fa79f9a57398b693540cba1974a6',
  [PC_SYSTEM_EVIDENCE_LOCK_PEOPLE_PROVISION_OPERATION]: '50feceac93140c09dc7ff15664318d87982eef29865865f0045480a422233bda',
  [PC_SYSTEM_EVIDENCE_UPDATE_IAM_REVIEW]: '79338b7e02df618cde2c96d64ad463ac7fb6262eaf57c763dfed6ed1cca19d33',
  [PC_SYSTEM_EVIDENCE_UPDATE_IAM_MIGRATION]: 'de0598a902a0a6af3923580f02d5ad259baca5d3300bec2961638daa410f3c24',
  [PC_SYSTEM_EVIDENCE_UPDATE_PEOPLE_PROVISION_OPERATION]: '3f8fe1ecedf70a82f6dab0287bd2d49c8267fc47cf2454243aa8204575c9cd85',
  [PC_EXEC_ACTIVE_EVIDENCE_SEARCH]: '67941da5d9ca73b0f8a3a559494d79d3ba1af912fa27083f8112395be009c2c7',
  [PC_EXEC_PENDING_EVIDENCE_SEARCH]: 'b9857eb26f1bd7a50370ef78670e33474403918eafc63f521f09af943809d8fe',
  [PC_BRANCH_COVERS_REVIEW]: '4500602e9462b8d511d5dc7544d8dc493b2d3d08d6d0a9c0492cf0cb51514d18',
  [PC_UM_ATTACHMENT_COMPANIES]: '65983cb6ee5c2734ee29a4090a91d6d33d6e8a67c7d7528df08f93307b00355d',
  [PC_WORKER_STARTUP_SUBJECT_OPTIONS]: 'e314b85003b5f25fabd880272ddb070535650b0cff1ad53d364eec308aa62063',
  [PC_FINANCE_ATTACHMENT_REVIEW_GUARD]: 'fbd108733a6c537f23a6e5d834a4596c71d4b2267a79ac12ae32aa707622bd32',
  [PC_FINANCE_ATTACHMENT_MIGRATION_GUARD]: 'ad252408d6f2e54ffc290b8e798594586718554b9b7f9b4f1c47baea8c4350fd',
  [PC_PEOPLE_DIRECTORY_MEMBER_LINK_GUARD]: '381e3265c06f92ae3120b995f4319cd786b82faf43d044c6809d0b75f1a5c62f',
  [PC_GRANT_SCOPE_NODE]: 'b28f88b4e3072633caadb83422d4c63404e9100f7cf88dde515749ce94451ee6',
  [PC_ADMIN_WORKSPACE_ACTOR_SCOPE]: '090077de35175483e6a14e7eff25d2a81885d4c611f65c01f7d01855798b585c',
  [PC_ADMIN_WORKSPACE_ACTOR_SCOPE_HR]: 'bebafc56ec2b7a9e17c107767c5f328a86b7f57451837d52db5ab5e524a6c0ae',
  [PC_BETA_ACCESS_POLICY]: '89bce931976c67ba8e75b177b5bcbd390559e01ef31400fc9f7ef9a9e4d57404',
  [PC_BETA_TEAM_INVITATION_ACTIVE]: '57c266c631a97fd28a8d3b0ddb9ef8b0be4178c7fd7da9faa565c68a5ab49d3e',
  [PC_KNOWN_DIRECTORY_GROUP]: 'b97b69d490be997d2199a586967330d4965c628dec210d224d7d13967a19f00c',
  [PC_QUEUED_PERMISSION_AUTHORITY]: '49b5edd508eb66a6d1f6367787a5699edac457bc954fe738e5d467c9536d741d',
  [PC_QUEUED_ACCOUNT_AUTHORITY]: 'c646584e87d269f844fbdc0604ac47e151406862216b588f745405bab2771982',
  [PC_QUEUED_ACCOUNT_AUTHORITY_CONTEXT]: '68fb8757aac494d72e3fa1ad26d48f8c500fe1540fcee2b994a74be371226e16',
  [PC_QUEUED_ACCOUNT_HR]: 'f49c12884ad9a3acfa72587521cf4477d86b4ba8288ee7d015992018b5b0fe4a',
  [PC_QUEUED_ACCOUNT_CONTEXT_HR]: '0d69cffd44eacd8dcade348e0c513524d9c52e24afe5c77ab42ced9f63064fb0',
  [PC_ATTACHMENT_REVIEW_VERSION_STEP]: '7b2e2affe939f6318b8068e24c9f1f7f51e4956c6ef82bbb78f78fe1e79f1967',
  [PC_ATTACHMENT_MIGRATION_VERSION_STEP]: '63663220c634e9616a069bfdf6dc08760a289085161eeca86fad4c2c602c760b',
  [PC_PMS_ASSIGNEE_SCOPE]: 'e58479f2bf8d662fca7f25f0f45b1a9b3517cb413361b21e97a5cc94fa663806',
  [PC_MESSAGING_PEOPLE]: '4ccf9f1afc552d78f20722a82b511b2f478a75bab5fef1caad274a4cede43562',
  [PC_MESSAGING_PEOPLE_TEAM]: '4bcb91f2f612a281a69fd9b51040adf493e974159045645dce7eb5f5520fd0bb',
  [PC_DIRECTORY_USER_EMAIL]: '0186a46536d5aea13ef2ccfed0c8e5b1d1bf40043c9f81b28f261b71cb192dc2',
  [PC_DIRECTORY_USER_ID_NAME_EMAIL]: 'b57a8f5b814d9c140b84fa0b94945357db5f2d53c0a4a92698f33e0a4a9d05e7',
  [PC_USER_IDS_NAME_EMAIL_JSON]: 'f360b07cfb7ce09af411940f537097f203ed148d7fe03e5207cae62b82217c0e',
  [PC_PMS_COMMAND_RECIPIENTS]: '8298570d0d599a20f63dbf6ca2cfd5f257ec16ce58291e636f24c39af5ec0aac',
  [PC_WORKER_STARTUP_SUBJECTS]: '584edeb24c9bfd9808d6948221277c418dc7dde92879329cabbfd6563717b152',
  [PC_ATTACHMENT_READ_LOCKS]: '55ab577e24162ca37c0a21865a008c1a04a822cc29f8f56cb6ee88d01103f4ee',
  [PC_LEGAL_AI_ASSIGNMENT]: 'b3c16915d690c870058985300a2abcda831681d997e0eff84f12b231ecd19a1e',
  [PC_LEGAL_AI_CONTEXT]: '93d84313c0d66406fb95786c9d37ffe4c2f31399cd2c7fedf70837d05437b423',
  [PC_LEGAL_AI_LEASE]: '950baff101022d2ca4286a29f84aa14a9ae360d0c1ec8dcb6029db61d78244f5',
  [PC_LEGAL_AI_AFTER_GENERATION]: 'd0f83adc6ff04b366f4686baa70df60d8ef04cb60654ce1963a61ed936eb2827',
  [PC_CALENDAR_COMMAND_AUTHORITY]: '4a029421155e5b1c8624cb215879555e29dd6d7c4a7fac1bfc4b98b9448562e0',
  [PC_CALENDAR_SAME_PERSON]: '90460b5ee1e2bb08047feeaf525a5bee3fa5f6c20629143ba6da6a3201602d77',
  [PC_ELIGIBLE_ROLE_USERS]: 'fcfbf5904b6cc93cd64c89fc8d38dd3341ceddebfb6c712899d3a5931d36070d',
  [PC_PLATFORM_REVOKED_SESSION]: 'bdc7017f774b8e9825460a254dfa6127a335cfef97046cf9325419573df4d83d',
  [PC_EXEC_ACTIVE_METRIC_DEFAULT_HOLDING]: 'ba382a2d1e18413d7dc215349eb69969b005a782a2110226f2cc63f4c998488b',
  [PC_EXEC_ACTIVE_METRIC_DEFAULT_BRANCH]: '402156d1b94c9bb32f35ce36e9d89c56a0006e4b7b45299de1e867d0dddcce51',
  [PC_EXEC_ACTIVE_METRIC_DEFAULT_DEPARTMENT]: '822de1ac2ec4d57a41f5a2caf8a88975f75de44a0e0f57531f8a20a7297452f7',
  [PC_EXEC_ACTIVE_METRIC_STATUS_HOLDING]: '3a12f576a72cef2ffbeb3c2f3c584f5a5f32991ba6519ba15c3e8a09a526db17',
  [PC_EXEC_ACTIVE_METRIC_STATUS_BRANCH]: 'b48abbd49c614cfffc0b59cff62265f57e5466c9c071843f5619801ea54c78c4',
  [PC_EXEC_ACTIVE_METRIC_STATUS_DEPARTMENT]: 'cef30e3be0a250381a8672bc4a750942e0b1d355f9ec05ef6ac2ab691c105e06',
  [PC_EXEC_ACTIVE_METRIC_BRANCH_HOLDING]: 'e6bdda737f78e0d444055a145c4a36c65d0be8c25350585f893ade0ff373aaaa',
  [PC_EXEC_ACTIVE_METRIC_BRANCH_BRANCH]: '953771424709dcf3aad70e651114ceb35c8df17a45a833cc9687cae20119cd30',
  [PC_EXEC_ACTIVE_METRIC_BRANCH_DEPARTMENT]: '072136c46a47e07f779a7e545723e674cd3ce201ed2752f8673d4b34c5e1ea91',
  [PC_EXEC_ACTIVE_METRIC_DEPARTMENT_HOLDING]: 'fe407773c47beae392e829c8bb76052cc9825fa54db704508c22151b9b7d0a91',
  [PC_EXEC_ACTIVE_METRIC_DEPARTMENT_BRANCH]: '4aae3c4509a8165e6fb2866b2309f1033613b51e17eb57d518105720cb48bcfb',
  [PC_EXEC_ACTIVE_METRIC_DEPARTMENT_DEPARTMENT]: '120a87b4b2a0ad0a436f5861336ec5ba759b3e63c139c05da2ff949d1b92ed05',
  [PC_EXEC_PENDING_METRIC_DEFAULT_HOLDING]: '4c5440893a544977e9df49a70ee9907a7b976336ba4a775e6bd4841b1121b102',
  [PC_EXEC_PENDING_METRIC_DEFAULT_BRANCH]: '112c35db25728ada4bc52d6ce63a99fd53d471925751a55940ef0f8fa77791db',
  [PC_EXEC_PENDING_METRIC_DEFAULT_DEPARTMENT]: '8441532f057e7e6dad56bb7ed054cda84db6755240b94a384e7f27044c80a027',
  [PC_EXEC_PENDING_METRIC_STATUS_HOLDING]: '965b53eab974fb0c7c475a71b38e6a82e0cb151030ccfe940bec8950925a510c',
  [PC_EXEC_PENDING_METRIC_STATUS_BRANCH]: '5b2cb21c9e1be21eac7b1e835cb9782e67022de2710c4c2059e595269f0f3839',
  [PC_EXEC_PENDING_METRIC_STATUS_DEPARTMENT]: '906d118e8b0b62f1924fc65034fac4bc9458eb189ef19a8378276201787578b3',
  [PC_EXEC_PENDING_METRIC_BRANCH_HOLDING]: '933036de65ffb87812a93435e4d3fbd4485c23ea0573cb2dbc2cc19f2d25ea8c',
  [PC_EXEC_PENDING_METRIC_BRANCH_BRANCH]: 'b63e0b6e54eae93077cbd493aea5552b459be8b5d234a00f9b7c3c46409d149b',
  [PC_EXEC_PENDING_METRIC_BRANCH_DEPARTMENT]: '02f14370ce1d5d4dfad6a75e1eee2e53a59a5d15cedda92a1861d69505032718',
  [PC_EXEC_PENDING_METRIC_DEPARTMENT_HOLDING]: '852a9674d53d75f1bc3fc1476371498d67b302b3a1b4b9bf0c03968dd381345c',
  [PC_EXEC_PENDING_METRIC_DEPARTMENT_BRANCH]: '7784a56de5e346393866b5c9e93dd0670a70ea703b91337a4401ab40866cb8bd',
  [PC_EXEC_PENDING_METRIC_DEPARTMENT_DEPARTMENT]: '8bf5ddbdafbd1f4dbe48bdb22bc8b61937c29c30ebde0a4187c2df7fdb84a348',
  [PC_ACCESS_REVIEW_ALERT_AUTHORITY]: 'af09bd8a207b4d8ec821e76eaf947c71d1986f1793930d0fa9d971fcf9d32b85',
  [PC_ACTIVE_HOLDING_PROFILE_MEMBER]: '35746b16acd18504b015f5c77d7bed4729f0c30296721c3b56ce46bf2b412e1a',
  [PC_APPROVAL_OVERRIDE_AUTHORITY]: '2c25519aeadbc58af6653df9e28fd682e4759c60278fd6b543b065ab048243eb',
  [PC_APPROVAL_OVERRIDE_CURRENT]: '1377166cc37d4bb5166f4d99fbe532d3defe467cf5916849f5b14913a2849d68',
  [PC_APPROVAL_SCOPED_ROLE]: 'a69e99042703bf86fbf2587cbe47adb08029ddc5695393a7d42275629adb465d',
  [PC_COLLABORATION_HOME_PERSON_GUARD]: '257680a25cc907a2a0943d003636db93b9963fd74de3961c79df0b7782022a75',
  [PC_COMMERCIAL_SEAT_CANDIDATES]: '5dfcfc3708aa67ab3e9607829dd8fcb1c48ec1a86036dc80668a00d80fc9f068',
  [PC_CURRENT_ASSIGNMENT_POLICY]: '5c7cf6dd3f1966e497788dc8659685b21f49b48aa7ee091abd3e2d49e9d16641',
  [PC_DIRECTORY_ASSIGNMENT_FACTS]: '5c68d181ad4db1db85b9fa46acada58d635487c18e33f1b0e95115f412ccc387',
  [PC_DIRECTORY_FIELD_IDENTITIES]: 'b7f2f8a167649585955b7093405a405e7939b871ab381e26f32e2c4932c4de2d',
  [PC_DIRECTORY_FIELD_STATE]: 'c6d2db3111c7b727a83a26a052daeeb69b229d054a253d37ea8340972fe64906',
  [PC_FLOW_ROUTING_MEMBERS]: 'bd18992560edf8d6b9405a7ad95550418826f2deb221bc84ad0f6ba7cf9afed5',
  [PC_INVITATION_REVIEW_STATUS]: '919ebcbebc4726fbb27747043e5662ba6e6908f493c040eac01a294091dffd8e',
  [PC_LOCK_IAM_REVIEWS_SHARE]: '7f785e337b9a6fe07f9356e02d25174b894ecab83ef360324d3486f4f7b6565e',
  [PC_ORGANIZATION_CHANGE_ASSIGNMENT_ACTIVE]: '9ebae0d69a1c8f34ab7fe197e68024f9371c9f2179b871716d60426232490ad4',
  [PC_PEOPLE_ACCESS_ASSIGNMENTS]: '9577142cdc268655fca4cc0034e4026864bbf6fd2c5b73375d7edb31715336ae',
  [PC_PEOPLE_ACCESS_EXTERNAL_ORGS]: 'fd35fd6677c94a4a6b639ba216a33b68de94e68fea06b56fc169a24b89ebc1b0',
  [PC_PEOPLE_ACCESS_EXTERNAL_SUBJECTS]: '99dd618cecc131c194756842b0b311325f7d8d4f3f3ef820be793dba1f93938c',
  [PC_PEOPLE_ACCESS_EXTERNAL_TEAMS]: '4ecfca98c8908e0332c4d026cce05e75e4ca960003ae23f52200166fee240ede',
  [PC_PEOPLE_ACCESS_INTERNAL_SUBJECTS]: '231bc6cdb2919ebc306fb90b7013348c8b999dfc047cb824c1b0258f583f9796',
  [PC_PEOPLE_ACCESS_MEMBERS]: '7771610120fe1164728b497fb2e54a6816ae453ea9f0ef06557ecd7b26c9f1c0',
  [PC_PEOPLE_ACCESS_PARENT_ASSIGNMENT]: '247bf0768ba7249df91a7b1abaae53d1e59e93bc659d8d617ccf466bd15541e2',
  [PC_PEOPLE_ACCESS_ROLES]: '8e565a0b73ba07a17f7b9ff793c42a0f6df7d029eed05fac5f1c02ca14ec9d39',
  [PC_STAFF_TASK_CONFIGURE_GUARD]: '447d43c6ba8e5558744217c297bfcf8585e43a5dec38e1d6ff9e0646c779f0e1',
};

const unavailable = (code = 'IDENTITY_CONTROL_READ_UNAVAILABLE', status = 503): never => {
  throw new ApiError(status, code, 'The native identity Control read service is unavailable.');
};
const object = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, max = 512): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= max;
const slug = (value: unknown): value is string =>
  text(value, 128) && /^[a-z0-9_-]{1,128}$/.test(value);
const sha256 = (value: string) => createHash('sha256').update(value).digest('hex');

export function parseIdentityControlReadConfig(raw: string | undefined): Config {
  if (raw === undefined || raw === '')
    return unavailable('IDENTITY_CONTROL_READ_CONFIG_REQUIRED');
  let value: Record<string, unknown>;
  try {
    const parsed: unknown = JSON.parse(raw);
    if (!object(parsed)) return unavailable('IDENTITY_CONTROL_READ_CONFIG_INVALID');
    value = parsed;
  } catch {
    return unavailable('IDENTITY_CONTROL_READ_CONFIG_INVALID');
  }
  let base: URL, origin: URL;
  try {
    base = new URL(String(value.privateBaseUrl));
    origin = new URL(String(value.origin));
  } catch {
    return unavailable('IDENTITY_CONTROL_READ_CONFIG_INVALID');
  }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    !base.port ||
    RESERVED_PORTS.has(port) ||
    (port >= 3200 && port <= 3299) ||
    base.username ||
    base.password ||
    base.origin !== String(value.privateBaseUrl) ||
    origin.protocol !== 'https:' ||
    origin.origin !== String(value.origin) ||
    origin.username ||
    origin.password ||
    !Number.isSafeInteger(value.timeoutMs) ||
    (value.timeoutMs as number) < 250 ||
    (value.timeoutMs as number) > 30_000 ||
    !Array.isArray(value.holdings) ||
    value.holdings.length < 1 ||
    value.holdings.length > 64
  )
    return unavailable('IDENTITY_CONTROL_READ_CONFIG_INVALID');
  const item = value.holdings[0];
  if (!object(item) || !slug(item.holdingSlug)) return unavailable('IDENTITY_CONTROL_READ_CONFIG_INVALID');
  return {
    base: base.origin,
    timeoutMs: value.timeoutMs as number,
    holding: { origin: origin.origin, host: origin.host, holdingSlug: item.holdingSlug },
  };
}

/** Test seam for the native plan oracle. Production always calls the router. */
let testReader: PlanReader | undefined;
export function setIdentityControlReadForTest(reader?: PlanReader) {
  testReader = reader;
}

const validText = (value: unknown): value is string => text(value) && value.length > 0;
const validInt = (value: unknown, positive = false): value is number =>
  Number.isSafeInteger(value) &&
  (value as number) >= (positive ? 1 : 0) &&
  (value as number) <= 9_000_000_000_000_000;
const validBind = (bind: Bind, value: unknown): boolean => {
  if (bind === 'text') return validText(value);
  if (bind === 'int') return validInt(value);
  if (bind === 'positive-int') return validInt(value, true);
  if (bind === 'json') return typeof value === 'string' && value.length > 0 && new TextEncoder().encode(value).length <= 4096;
  if (bind === 'int-or-null') return value === null || validInt(value);
  return value === null || validText(value);
};
const validBinds = (binds: readonly Bind[], values: readonly unknown[]) =>
  values.length === binds.length && values.every((value, index) => validBind(binds[index]!, value));

function check(kind: string, values: readonly unknown[]): readonly (string | number | null)[] {
  const binds = BINDS[kind];
  if (!binds || !validBinds(binds, values))
    return unavailable('IDENTITY_CONTROL_READ_INVALID', 422);
  return values as readonly (string | number | null)[];
}

function verified(plan: unknown, kind: string): ControlReadPlan {
  if (!object(plan) || typeof plan.sql !== 'string' || !Array.isArray(plan.values))
    return unavailable('IDENTITY_CONTROL_READ_RESPONSE_INVALID');
  if (new TextEncoder().encode(plan.sql).length > 1_048_576)
    return unavailable('IDENTITY_CONTROL_READ_RESPONSE_INVALID');
  // The PLAN_SHAS sha256 pin is the integrity boundary (exact registry text
  // is required regardless of this regex); the first-token check is
  // defense-in-depth classification. iam_assignment_active( is admitted for
  // the single pinned guard-fragment kind pc_beta_reviewed_parent_guard
  // (live via beta-invitation-sources -> planIdentityGuard); other
  // function-call prefixes remain rejected.
  if (!/^\s*(?:SELECT\s|WITH\s+(?:RECURSIVE\s+)?|UPDATE\s|SET\s+LOCAL\s|LOCK\s+TABLE\s|EXISTS\(|\(SELECT\s|NOT |BEGIN\s|SAVEPOINT\s|RELEASE\s+SAVEPOINT\s|COMMIT$|ROLLBACK(?:\s+TO\s+SAVEPOINT\s|$)|iam_assignment_active\(|\?::text\s+IS\s+NULL\s+OR\s+EXISTS\()/.test(plan.sql) || sha256(plan.sql) !== PLAN_SHAS[kind])
    return unavailable('IDENTITY_CONTROL_READ_RESPONSE_INVALID');
  const binds = BINDS[kind];
  if (!binds || !validBinds(binds, plan.values))
    return unavailable('IDENTITY_CONTROL_READ_RESPONSE_INVALID');
  return {
    sql: plan.sql,
    values: plan.values as readonly (string | number | null)[],
  };
}

/** Plan one registered Control read; execute the reply on the caller's unit. */
export async function planIdentityControlRead(
  kind: string,
  values: readonly unknown[] = [],
  environment: Readonly<Record<string, string | undefined>> = process.env,
): Promise<ControlReadPlan> {
  const bound = check(kind, values);
  if (testReader) return verified(await testReader(kind, bound), kind);
  const config = parseIdentityControlReadConfig(environment[ENV]);
  const body = JSON.stringify({ kind, values: bound });
  if (new TextEncoder().encode(body).length > 8 * 1024)
    return unavailable('IDENTITY_CONTROL_READ_INVALID', 422);
  let response: Response;
  try {
    response = await nativeRequest(
      new URL(
        `/api/v1/holdings/${encodeURIComponent(config.holding.holdingSlug)}/identity-access/control-read-plan`,
        config.base,
      ),
      {
        method: 'POST',
        headers: {
          host: config.holding.host,
          origin: config.holding.origin,
          accept: 'application/json',
          'content-type': 'application/json',
          'cache-control': 'no-cache',
        },
        body,
      },
      config.timeoutMs,
    );
  } catch {
    return unavailable();
  }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    return unavailable('IDENTITY_CONTROL_READ_FAILED');
  }
  const payload: unknown = await response.json().catch(() => null);
  return verified(object(payload) ? payload.data : undefined, kind);
}

/**
 * Plan one registered owner guard and hand it to the unchanged Workflow
 * assertion writer. The descriptor stays a `SqlStatement`, so existing command
 * effect contracts are unchanged; planning and the assertion both run when the
 * caller's unit reaches this effect.
 */
export function planIdentityGuard(
  database: SqlDatabase,
  companyId: string,
  key: string,
  step: string,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await planIdentityControlRead(kind, bound);
    return assertionPlan(database, key, step, plan)
      .withContext({ db: database, companyId, key, now: Date.now() })
      .run();
  };
  const statement: SqlStatement = {
    bind(...extra: unknown[]) {
      bound.push(...extra);
      return statement;
    },
    async run<T = Record<string, unknown>>() {
      return (await execute()) as SqlResult<T>;
    },
    async first<T = Record<string, unknown>>() {
      await execute();
      return null as T | null;
    },
    async all<T = Record<string, unknown>>() {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>() {
      return [] as T[];
    },
  };
  return statement;
}

/** Plan one registered lock/read lazily and hand the caller a normal statement
 * descriptor. The plan and the statement both run on the caller's open unit.
 * Caller-unit flushes supply `{companyId, db, key, now}` through withContext;
 * forward it to the Workflow assertion so it executes on that unit instead of
 * the separate holding wave3-execute transaction. Without a caller context
 * the inner descriptor is left untouched and keeps that fallback, including
 * its error mapping. */
export function planIdentityAssertion(
  database: SqlDatabase,
  key: string,
  step: string,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  let context: { holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number } | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await planIdentityControlRead(kind, bound);
    const guard = assertionPlan(context?.db ?? database, context?.key ?? key, step, plan);
    if (!context) return guard.run();
    return guard.withContext({
      ...context,
      db: context.db ?? database,
      key: context.key ?? key,
      now: context.now ?? Date.now(),
    }).run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    values: bound,
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    withContext(next: { holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number }) { context = { ...context, ...next }; return descriptor; },
    run() { return execute(); },
    async first() { await execute(); return null; },
    async all() { return execute() as unknown as SqlResult; },
    async raw() { return [] as unknown[]; },
  };
  return descriptor as unknown as SqlStatement;
}
export function planIdentityStatement(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  const bound = [...values];
  const statement = async () =>
    nativeStatement(database, await planIdentityControlRead(kind, bound));
  const sql: SqlStatement = {
    bind(...extra: unknown[]) {
      bound.push(...extra);
      return sql;
    },
    async run<T = Record<string, unknown>>() {
      return (await statement()).run<T>();
    },
    async first<T = Record<string, unknown>>(column?: string) {
      return (await statement()).first<T>(column);
    },
    async all<T = Record<string, unknown>>() {
      return (await statement()).all<T>();
    },
    async raw<T = unknown[]>() {
      return (await statement()).raw<T>();
    },
  };
  return sql;
}

/** True when the native Control read transport is configured. */
export function identityControlReadConfigured(
  environment: Readonly<Record<string, string | undefined>> = process.env,
): boolean {
  return environment[ENV] !== undefined;
}
