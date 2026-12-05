import 'server-only';
import { createHash } from 'node:crypto';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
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
type Bind = 'text' | 'int' | 'positive-int' | 'text-or-null';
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
  if (!/^(?:SELECT\s|EXISTS\(|NOT |BEGIN\s|COMMIT$|ROLLBACK$|\?::text\s+IS\s+NULL\s+OR\s+EXISTS\()/.test(plan.sql) || sha256(plan.sql) !== PLAN_SHAS[kind])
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

/** True when the native Control read transport is configured. */
export function identityControlReadConfigured(
  environment: Readonly<Record<string, string | undefined>> = process.env,
): boolean {
  return environment[ENV] !== undefined;
}
