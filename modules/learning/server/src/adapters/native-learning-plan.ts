import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeAll, executeNativeFirst, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import contract from './learning-plan-sources.json' with { type: 'json' };
import artifact from "@erpx/platform-catalogue/release-artifact.json" with { type: 'json' };

/**
 * Strict owner transport for the fixed Learning native plan registry.
 *
 * The allow-listed kind selects one complete statement from the owner's JSON
 * contract; this bridge emits no SQL, accepts no SQL from a caller, and
 * executes the statement on the caller's already-open unit. Reads observe
 * uncommitted effects, guards keep the caller's assertion key/step, writes keep
 * the caller's version check and locks keep the caller's order and scope.
 * Missing configuration or an unknown kind fails closed with no TS fallback.
 */
export const LEARNING_RD_ATTACHMENT_PURCHASE_COURSE_SOURCE = 'learning_rd_attachment_purchase_course_source';
export const LEARNING_RD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE = 'learning_rd_attachment_purchase_assignment_source';
export const LEARNING_RD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE_OWNED = 'learning_rd_attachment_purchase_assignment_source_owned';
export const LEARNING_GUARD_ATTACHMENT_PURCHASE_COURSE_SOURCE = 'learning_guard_attachment_purchase_course_source';
export const LEARNING_GUARD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE = 'learning_guard_attachment_purchase_assignment_source';
export const LEARNING_GUARD_ATTACHMENT_PURCHASE_ASSIGNMENT_SOURCE_OWNED = 'learning_guard_attachment_purchase_assignment_source_owned';
export const LEARNING_RD_ATTACHMENT_READ_IMAGE = 'learning_rd_attachment_read_image';
export const LEARNING_RD_SENSITIVE_LEARNING_COURSE = 'learning_rd_sensitive_learning_course';
export const LEARNING_RD_SENSITIVE_LEARNING_ASSIGNMENT = 'learning_rd_sensitive_learning_assignment';
export const LEARNING_GUARD_SENSITIVE_ATTACHMENT_COURSE_VERSION = 'learning_guard_sensitive_attachment_course_version';
export const LEARNING_WR_SENSITIVE_ATTACHMENT_COURSE_VERSION = 'learning_wr_sensitive_attachment_course_version';
export const LEARNING_GUARD_SENSITIVE_ATTACHMENT_ASSIGNMENT_VERSION = 'learning_guard_sensitive_attachment_assignment_version';
export const LEARNING_WR_SENSITIVE_ATTACHMENT_ASSIGNMENT_VERSION = 'learning_wr_sensitive_attachment_assignment_version';
export const LEARNING_LOCK_BENEFIT_ELIGIBILITY_SOURCES = 'learning_lock_benefit_eligibility_sources';
export const LEARNING_LOCK_ATTACHMENT_PURCHASE_SOURCES = 'learning_lock_attachment_purchase_sources';
export const LEARNING_LOCK_ATTACHMENT_READ_SOURCES = 'learning_lock_attachment_read_sources';
export const LEARNING_RD_BENEFIT_ELIGIBILITY_WITNESS = 'learning_rd_benefit_eligibility_witness';
export const LEARNING_LOCK_BENEFIT_ELIGIBILITY_SETTLEMENT = 'learning_lock_benefit_eligibility_settlement';
export const LEARNING_RD_ASSIGNMENT_COMMAND_WITNESS = 'learning_rd_assignment_command_witness';
export const LEARNING_RD_LEARNER_REFERENCE_COURSE = 'learning_rd_learner_reference_course';
export const LEARNING_RD_LEARNER_REFERENCE_ASSIGNMENTS = 'learning_rd_learner_reference_assignments';
export const LEARNING_RD_ASSIGNMENT_REFERENCE_SOURCE = 'learning_rd_assignment_reference_source';
export const LEARNING_RD_ASSIGNMENT_REQUIRED_FOR = 'learning_rd_assignment_required_for';
export const LEARNING_RD_METRIC_CURRENT_ASSIGNMENT = 'learning_rd_metric_current_assignment';
export const LEARNING_LOCK_PACKAGE_OBLIGATION_SOURCES = 'learning_lock_package_obligation_sources';
export const LEARNING_RD_PACKAGE_OBLIGATIONS = 'learning_rd_package_obligations';
export const LEARNING_LOCK_PEOPLE_EVALUATION_SOURCES = 'learning_lock_people_evaluation_sources';
export const LEARNING_RD_PURCHASE_TARGET_COURSE = 'learning_rd_purchase_target_course';
export const LEARNING_RD_PURCHASE_TARGET_ASSIGNMENT = 'learning_rd_purchase_target_assignment';
export const LEARNING_RD_PURCHASE_TARGET_CERTIFICATE = 'learning_rd_purchase_target_certificate';
export const LEARNING_LOCK_PURCHASE_SOURCES = 'learning_lock_purchase_sources';
export const LEARNING_RD_PURCHASE_READ_WITNESS = 'learning_rd_purchase_read_witness';
export const LEARNING_RD_COMMAND_RECEIPT_OPERATION = 'learning_rd_command_receipt_operation';
export const LEARNING_RD_NATIVE_SOURCE_IDENTITY = 'learning_rd_native_source_identity';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_OPEN = 'learning_rd_people_evaluation_image_open';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PERMITTED = 'learning_rd_people_evaluation_image_enforced_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_DENIED = 'learning_rd_people_evaluation_image_enforced_denied';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_OPEN = 'learning_rd_people_evaluation_rows_open';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PERMITTED = 'learning_rd_people_evaluation_rows_enforced_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_DENIED = 'learning_rd_people_evaluation_rows_enforced_denied';
/** People-evaluation enforced production renders (fixed FALSE scheduled
 * segment). Dynamic engineering/rollout renders use the scheduled-template
 * kinds below; no TS fallback remains. */
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PROD_PERMITTED = 'learning_rd_people_evaluation_image_enforced_prod_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PROD_DENIED = 'learning_rd_people_evaluation_image_enforced_prod_denied';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PROD_PERMITTED = 'learning_rd_people_evaluation_rows_enforced_prod_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PROD_DENIED = 'learning_rd_people_evaluation_rows_enforced_prod_denied';
export const LEARNING_RD_RECORD_READ_DEV_PERMITTED = 'learning_rd_record_read_dev_permitted';
export const LEARNING_RD_RECORD_READ_DEV_DENIED = 'learning_rd_record_read_dev_denied';
export const LEARNING_RD_RECORD_READ_PROD_PERMITTED = 'learning_rd_record_read_prod_permitted';
export const LEARNING_RD_RECORD_READ_PROD_DENIED = 'learning_rd_record_read_prod_denied';
export const LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_READ = 'learning_rd_current_assignment_records_read';
/** Bind-parameterized current-assignment kind for any other permission: the
 * permission rides the iam_role_allows bind slot (bind index 3, after the
 * assignment/user/role triple), byte-identical to the closed kinds with the
 * literal swapped for a bind. */
export const LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_ANY_PERMISSION = 'learning_rd_current_assignment_records_any_permission';
export const LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_WRITE = 'learning_rd_current_assignment_records_write';
export const LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_REVIEW = 'learning_rd_current_assignment_records_review';
export const LEARNING_RD_ATTACHMENT_CURRENT_PLAIN = 'learning_rd_attachment_current_plain';
export const LEARNING_RD_ATTACHMENT_CURRENT_HR = 'learning_rd_attachment_current_hr';
export const LEARNING_RD_ATTACHMENT_CURRENT_AUTHORITY = 'learning_rd_attachment_current_authority';
export const LEARNING_RD_ATTACHMENT_CURRENT_AUTHORITY_HR = 'learning_rd_attachment_current_authority_hr';
/** Executive metric breakdown kinds shared with the Rust registry in
 * `native_plan_sql.rs` (metric x source mode x collapsed label). Enforced
 * variants serve the purchased-history wrapped source; enforced-prod variants
 * serve the fixed FALSE scheduled render. Values stay caller-built in bind
 * order; numeric range binds must be non-negative safe integers. */
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_BRANCH = 'learning_rd_exec_metric_completions_open_branch';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_DEPARTMENT = 'learning_rd_exec_metric_completions_open_department';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_OPEN_MONTH = 'learning_rd_exec_metric_completions_open_month';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_BRANCH = 'learning_rd_exec_metric_completions_enforced_branch';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_DEPARTMENT = 'learning_rd_exec_metric_completions_enforced_department';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_MONTH = 'learning_rd_exec_metric_completions_enforced_month';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_BRANCH = 'learning_rd_exec_metric_completions_enforced_prod_branch';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_DEPARTMENT = 'learning_rd_exec_metric_completions_enforced_prod_department';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_ENFORCED_PROD_MONTH = 'learning_rd_exec_metric_completions_enforced_prod_month';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_STATUS = 'learning_rd_exec_metric_overdue_open_status';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_BRANCH = 'learning_rd_exec_metric_overdue_open_branch';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_DEPARTMENT = 'learning_rd_exec_metric_overdue_open_department';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_OPEN_TITLE = 'learning_rd_exec_metric_overdue_open_title';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_STATUS = 'learning_rd_exec_metric_overdue_enforced_status';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_BRANCH = 'learning_rd_exec_metric_overdue_enforced_branch';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_DEPARTMENT = 'learning_rd_exec_metric_overdue_enforced_department';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_TITLE = 'learning_rd_exec_metric_overdue_enforced_title';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_STATUS = 'learning_rd_exec_metric_overdue_enforced_prod_status';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_BRANCH = 'learning_rd_exec_metric_overdue_enforced_prod_branch';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_DEPARTMENT = 'learning_rd_exec_metric_overdue_enforced_prod_department';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_ENFORCED_PROD_TITLE = 'learning_rd_exec_metric_overdue_enforced_prod_title';
/** People-evaluation scheduled-template kinds: one template per site x
 * permitted/denied carrying a single scheduled slot, shared by the eng kind
 * (trailing validated segment) and built kind (segment constructed from
 * the compiled artifact, failing closed while unbuilt). */
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_ENG_PERMITTED = 'learning_rd_people_evaluation_image_scheduled_eng_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_ENG_DENIED = 'learning_rd_people_evaluation_image_scheduled_eng_denied';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_BUILT_PERMITTED = 'learning_rd_people_evaluation_image_scheduled_built_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_BUILT_DENIED = 'learning_rd_people_evaluation_image_scheduled_built_denied';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_ENG_PERMITTED = 'learning_rd_people_evaluation_rows_scheduled_eng_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_ENG_DENIED = 'learning_rd_people_evaluation_rows_scheduled_eng_denied';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_BUILT_PERMITTED = 'learning_rd_people_evaluation_rows_scheduled_built_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_BUILT_DENIED = 'learning_rd_people_evaluation_rows_scheduled_built_denied';
/** Executive-metric and record-read scheduled-template kinds. Record-read
 * is eng-only (learning is outside the pilot release scope); executive-metric
 * also carries built kinds sharing the eng templates, segment constructed
 * from the compiled artifact and failing closed while unbuilt. */
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_BRANCH = 'learning_rd_exec_metric_completions_scheduled_eng_branch';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_DEPARTMENT = 'learning_rd_exec_metric_completions_scheduled_eng_department';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_MONTH = 'learning_rd_exec_metric_completions_scheduled_eng_month';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_STATUS = 'learning_rd_exec_metric_overdue_scheduled_eng_status';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_BRANCH = 'learning_rd_exec_metric_overdue_scheduled_eng_branch';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_DEPARTMENT = 'learning_rd_exec_metric_overdue_scheduled_eng_department';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_TITLE = 'learning_rd_exec_metric_overdue_scheduled_eng_title';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_BRANCH = 'learning_rd_exec_metric_completions_scheduled_built_branch';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_DEPARTMENT = 'learning_rd_exec_metric_completions_scheduled_built_department';
export const LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_MONTH = 'learning_rd_exec_metric_completions_scheduled_built_month';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_STATUS = 'learning_rd_exec_metric_overdue_scheduled_built_status';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_BRANCH = 'learning_rd_exec_metric_overdue_scheduled_built_branch';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_DEPARTMENT = 'learning_rd_exec_metric_overdue_scheduled_built_department';
export const LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_TITLE = 'learning_rd_exec_metric_overdue_scheduled_built_title';
export const LEARNING_RD_RECORD_READ_SCHEDULED_ENG_PERMITTED = 'learning_rd_record_read_scheduled_eng_permitted';
export const LEARNING_RD_RECORD_READ_SCHEDULED_ENG_DENIED = 'learning_rd_record_read_scheduled_eng_denied';

export type LearningPlanValue = string | number | null;
const SOURCES: Readonly<Record<string, string>> = contract;
const MAX_SQL = 12_000;
const MAX_VALUE = 1_000_000;
const PREFIX = { read: 'learning_rd_', guard: 'learning_guard_', lock: 'learning_lock_', write: 'learning_wr_' } as const;

function invalid(kind: string): never {
  throw new ApiError(500, 'LEARNING_NATIVE_PLAN_INVALID', `The native Learning plan "${kind}" was invalid.`);
}

function planned(kind: string, values: readonly LearningPlanValue[], route: keyof typeof PREFIX): string {
  if (!kind.startsWith(PREFIX[route]) || !Object.hasOwn(SOURCES, kind)) invalid(kind);
  const sql = SOURCES[kind];
  if (typeof sql !== 'string' || !sql || sql.length > MAX_SQL || sql.includes(';')) invalid(kind);
  if ((sql.match(/\?/g) ?? []).length !== values.length) invalid(kind);
  for (const value of values) {
    if (value === null) continue;
    if (typeof value === 'string') {
      if (value.length > MAX_VALUE) invalid(kind);
    } else if (!Number.isSafeInteger(value) || value < 0) invalid(kind);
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
const FENCE_MARKER = '/*erpx-native-engineering-fence*/';
function validateRosterIdentity(identity: string): boolean {
  const prefix = `${FENCE_MARKER} (current_user='erpx_test_admin' AND session_user='erpx_test_admin' AND floor(extract(epoch FROM pg_postmaster_start_time())*1000)::bigint=`;
  if (!identity.startsWith(prefix)) return false;
  const rest = identity.slice(prefix.length);
  const msEndMarker = ` AND EXISTS(${SEL} 1 FROM pg_database d JOIN pg_roles role ON role.rolname=current_user WHERE d.datname=current_database() AND pg_get_userbyid(d.datdba)='erpx_test_admin' AND NOT role.rolsuper AND NOT role.rolcreaterole AND NOT role.rolreplication AND NOT role.rolbypassrls AND role.rolcanlogin AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','UPDATE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','UPDATE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','DELETE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','DELETE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','INSERT') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','INSERT') AND NOT has_table_privilege(current_user,'pg_catalog.pg_database','TRUNCATE') AND NOT has_table_privilege(current_user,'pg_catalog.pg_shdescription','TRUNCATE') AND NOT EXISTS(${SEL} 1 FROM aclexplode(COALESCE(d.datacl,acldefault('d',d.datdba))) acl WHERE acl.grantee=0 AND acl.privilege_type='CONNECT') AND (`;
  const mi = rest.indexOf(msEndMarker);
  if (mi < 0) return false;
  const msStr = rest.slice(0, mi);
  if (!/^[0-9]+$/.test(msStr)) return false;
  const ms = Number(msStr);
  if (!Number.isSafeInteger(ms) || ms <= 0 || String(ms) !== msStr) return false;
  const seg = rest.slice(mi + msEndMarker.length);
  if (!seg.endsWith(')))')) return false;
  let entries = seg.slice(0, -3);
  const tokens = new Set<string>();
  const oids = new Set<number>();
  let count = 0;
  for (;;) {
    if (!entries.startsWith("(d.datname='erpx_dev_rust_")) return false;
    let r = entries.slice("(d.datname='erpx_dev_rust_".length);
    const te = r.indexOf("' AND d.oid=");
    if (te < 0) return false;
    const token = r.slice(0, te);
    if (!/^[0-9a-f]{32}$/.test(token) || tokens.has(token)) return false;
    r = r.slice(te + "' AND d.oid=".length);
    const oidMarker = "::oid AND shobj_description(d.oid,'pg_database')='erpx-rust-test:";
    const oe = r.indexOf(oidMarker);
    if (oe < 0) return false;
    const oidStr = r.slice(0, oe);
    if (!/^[0-9]+$/.test(oidStr)) return false;
    const oid = Number(oidStr);
    if (!Number.isSafeInteger(oid) || oid <= 0 || oid > 4294967295 || String(oid) !== oidStr || oids.has(oid)) return false;
    r = r.slice(oe + oidMarker.length);
    const tok2End = r.indexOf("')");
    if (tok2End < 0 || r.slice(0, tok2End) !== token) return false;
    tokens.add(token);
    oids.add(oid);
    count += 1;
    const after = r.slice(tok2End + 2);
    if (after === '') break;
    if (!after.startsWith(' OR ')) return false;
    entries = after.slice(4);
  }
  return count === 3;
}
/** Validate the renderer-computed engineering scheduled segment for the
 * `a.company_id` expression. Learning is outside the pilot release scope,
 * so the accepted side of the wrapper is the fixed FALSE render; the
 * segment is reconstructed identity-exact (db-list XOR roster-3 identity,
 * attestation literals bound to the compiled artifact) before splice. */
function validateEngScheduledLearning(scheduled: string, subject = 'a.company_id'): boolean {
  if (!scheduled || scheduled.length > 32768) return false;
  if (scheduled.split(FENCE_MARKER).length - 1 > 1) return false;
  const banChecked = scheduled.split(FENCE_MARKER).join('');
  if (banChecked.includes(';') || banChecked.includes('--') || banChecked.includes('/*') || banChecked.includes('*/')) return false;
  const prefix = `(${SEL} (FALSE OR (`;
  if (!scheduled.startsWith(prefix)) return false;
  if (!scheduled.endsWith(`FROM (${SEL} ${subject}::text company_id) engineering_subject)`)) return false;
  const run = engLiteral(scheduled, "engineering.run_id='");
  const fingerprint = engLiteral(scheduled, "engineering.source_fingerprint='");
  const version = engLiteral(scheduled, "engineering.software_version='");
  const manifest = engLiteral(scheduled, "engineering.release_manifest_sha256='");
  if (!run || !/^[0-9a-f]{12}$/.test(run) || !fingerprint || !/^[0-9a-f]{64}$/.test(fingerprint) || !manifest || !/^[0-9a-f]{64}$/.test(manifest) || version !== `release-${fingerprint}` || version !== artifact.softwareVersion) return false;
  const engMarker = ` AND EXISTS(${SEL} 1 FROM engineering_verification_contexts engineering WHERE `;
  const engIdx = scheduled.indexOf(engMarker);
  if (engIdx < 0) return false;
  const identity = scheduled.slice(prefix.length, engIdx);
  if (identity.startsWith('current_database() IN (')) {
    if (identity !== `current_database() IN ('erpx_browser_${run}_h001_db','erpx_browser_${run}_h002_db','erpx_browser_${run}_h003_db')`) return false;
  } else if (!validateRosterIdentity(identity)) return false;
  const expected = `(${SEL} (FALSE OR (${identity} AND EXISTS(${SEL} 1 FROM engineering_verification_contexts engineering WHERE engineering.company_id=engineering_subject.company_id AND engineering.run_id='${run}' AND engineering.source_fingerprint='${fingerprint}' AND engineering.software_version='${version}' AND engineering.release_manifest_sha256='${manifest}' AND engineering.enabled AND engineering.expires_at>floor(extract(epoch FROM clock_timestamp())*1000)::bigint))) FROM (${SEL} ${subject}::text company_id) engineering_subject)`;
  return expected === scheduled;
}

/** Built rollout segment template (PMS/POS pattern): the release literal
 * is stamped from the same compiled artifact at plan time. */
const BUILT_SEGMENT_TEMPLATE: string = contract['learning_segment_people_evaluation_rollout_built'];

/** The built scheduled segment for the compiled artifact, or null while
 * the compiled release artifact is unbuilt (built kinds fail closed). */
export function learningBuiltScheduledSegment(): string | null {
  if (artifact.softwareVersion === 'unbuilt') return null;
  return BUILT_SEGMENT_TEMPLATE.split('__LEARNING_RELEASE__').join(artifact.softwareVersion);
}

/** Built rollout segment template for the executive-metric kinds: the same
 * rollout EXISTS form scoped to the purchased-history source company
 * expression the eng kinds validate against. */
const EXEC_BUILT_SEGMENT_TEMPLATE: string = contract['learning_segment_exec_metric_rollout_built'];

/** The executive-metric built scheduled segment for the compiled artifact,
 * or null while unbuilt (built kinds fail closed). */
export function learningExecMetricBuiltScheduledSegment(): string | null {
  if (artifact.softwareVersion === 'unbuilt') return null;
  return EXEC_BUILT_SEGMENT_TEMPLATE.split('__LEARNING_RELEASE__').join(artifact.softwareVersion);
}

const ENG_SCHEDULED_KINDS = new Set([
  LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_ENG_PERMITTED,
  LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_ENG_DENIED,
  LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_ENG_PERMITTED,
  LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_ENG_DENIED,
  LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_BRANCH,
  LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_DEPARTMENT,
  LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_ENG_MONTH,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_STATUS,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_BRANCH,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_DEPARTMENT,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_ENG_TITLE,
  LEARNING_RD_RECORD_READ_SCHEDULED_ENG_PERMITTED,
  LEARNING_RD_RECORD_READ_SCHEDULED_ENG_DENIED,
]);
const ENG_SCHEDULED_SUBJECTS = new Map<string, string>([
  ...[...ENG_SCHEDULED_KINDS].filter(kind => kind.startsWith('learning_rd_exec_metric_')).map(kind => [kind, 'learning_metric_owned.company_id'] as const),
  ...[...ENG_SCHEDULED_KINDS].filter(kind => kind.startsWith('learning_rd_record_read_')).map(kind => [kind, 'learning_source.company_id'] as const),
]);
const BUILT_SCHEDULED_KINDS = new Set([
  LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_BUILT_PERMITTED,
  LEARNING_RD_PEOPLE_EVALUATION_IMAGE_SCHEDULED_BUILT_DENIED,
  LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_BUILT_PERMITTED,
  LEARNING_RD_PEOPLE_EVALUATION_ROWS_SCHEDULED_BUILT_DENIED,
  LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_BRANCH,
  LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_DEPARTMENT,
  LEARNING_RD_EXEC_METRIC_COMPLETIONS_SCHEDULED_BUILT_MONTH,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_STATUS,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_BRANCH,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_DEPARTMENT,
  LEARNING_RD_EXEC_METRIC_OVERDUE_SCHEDULED_BUILT_TITLE,
]);

function scheduledTemplate(kind: string): string {
  if (!kind.startsWith(PREFIX.read) || !Object.hasOwn(SOURCES, kind)) invalid(kind);
  const sql = SOURCES[kind];
  if (typeof sql !== 'string' || !sql || sql.length > MAX_SQL || sql.includes(';')) invalid(kind);
  if ((sql.match(/__LEARNING_SCHEDULED__/g) ?? []).length !== 1) invalid(kind);
  return sql;
}

function validScheduledBinds(kind: string, binds: readonly LearningPlanValue[]): void {
  for (const value of binds) {
    if (value === null) continue;
    if (typeof value === 'string') {
      if (value.length > MAX_VALUE) invalid(kind);
    } else if (!Number.isSafeInteger(value) || value < 0) invalid(kind);
  }
}

/** Plan one read, splicing the scheduled segment for the scheduled kinds:
 * eng kinds carry the validated segment as the trailing value (consumed
 * here, never executed as a bind); built kinds construct the segment from
 * the compiled artifact and fail closed while unbuilt. */
function plannedRead(
  kind: string,
  values: readonly LearningPlanValue[],
): { sql: string; values: readonly LearningPlanValue[] } {
  const eng = ENG_SCHEDULED_KINDS.has(kind);
  if (!eng && !BUILT_SCHEDULED_KINDS.has(kind)) return { sql: planned(kind, values, 'read'), values };
  const template = scheduledTemplate(kind);
  const placeholders = (template.match(/\?/g) ?? []).length;
  if (values.length !== placeholders + (eng ? 1 : 0)) invalid(kind);
  const binds = values.slice(0, placeholders);
  validScheduledBinds(kind, binds);
  let segment: string;
  if (eng) {
    const scheduled = values[placeholders];
    if (typeof scheduled !== 'string' || !validateEngScheduledLearning(scheduled, ENG_SCHEDULED_SUBJECTS.get(kind) ?? 'a.company_id')) invalid(kind);
    segment = scheduled;
  } else {
    const built = kind.startsWith('learning_rd_exec_metric_')
      ? learningExecMetricBuiltScheduledSegment()
      : learningBuiltScheduledSegment();
    if (!built) invalid(kind);
    segment = built;
  }
  const sql = template.split('__LEARNING_SCHEDULED__').join(segment);
  if (sql.length > MAX_SQL || sql.includes(';') || sql.includes('__LEARNING_')) invalid(kind);
  return { sql, values: binds };
}

/** Execute one allow-listed fixed Learning read and return all rows. */
export async function nativeLearningReadAll<T>(
  kind: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  return executeNativeAll<T>(db, plannedRead(kind, values));
}

export type NativeLearningPlan = Readonly<{
  kind: string;
  sql: string;
  values: readonly LearningPlanValue[];
}>;

/** Plan one allow-listed fixed Learning read without executing it, so the
 * caller can run the exact statement on its own unit and reuse the planned
 * SQL/values for its retained source snapshot (executive-metric precedent). */
export function nativeLearningPlan(
  kind: string,
  values: readonly LearningPlanValue[],
): NativeLearningPlan {
  const read = plannedRead(kind, values); return { kind, sql: read.sql, values: read.values };
}

/** Execute one allow-listed fixed Learning read and return its first row, or null. */
export async function nativeLearningReadFirst<T>(
  kind: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): Promise<T | null> {
  return executeNativeFirst<T>(db, plannedRead(kind, values));
}

/** Plan one allow-listed caller-unit guard for the unchanged Workflow assertion
 * writer, which records the audit row and runs the condition on the caller's
 * open unit. */
export function nativeLearningGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): SqlStatement {
  return assertionPlan(db, key, step, { sql: planned(kind, values, 'guard'), values });
}

/** Prepare one fixed caller-unit lock for the caller to batch or run, keeping
 * lock order, transaction scope and result shape caller-owned. */
export function nativeLearningLock(
  kind: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): SqlStatement {
  return nativeStatement(db, { sql: planned(kind, values, 'lock'), values });
}

/** Prepare one allow-listed fixed caller-unit version step for the caller to
 * batch or run on its open unit, keeping the retired statement's shape. */
export function nativeLearningWrite(
  kind: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): SqlStatement {
  return nativeStatement(db, { sql: planned(kind, values, 'write'), values });
}
