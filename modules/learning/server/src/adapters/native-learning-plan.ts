import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeAll, executeNativeFirst, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import contract from './learning-plan-sources.json' with { type: 'json' };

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
 * segment). Dynamic engineering/rollout renders keep the retained fallback. */
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PROD_PERMITTED = 'learning_rd_people_evaluation_image_enforced_prod_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_IMAGE_ENFORCED_PROD_DENIED = 'learning_rd_people_evaluation_image_enforced_prod_denied';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PROD_PERMITTED = 'learning_rd_people_evaluation_rows_enforced_prod_permitted';
export const LEARNING_RD_PEOPLE_EVALUATION_ROWS_ENFORCED_PROD_DENIED = 'learning_rd_people_evaluation_rows_enforced_prod_denied';
export const LEARNING_RD_RECORD_READ_DEV_PERMITTED = 'learning_rd_record_read_dev_permitted';
export const LEARNING_RD_RECORD_READ_DEV_DENIED = 'learning_rd_record_read_dev_denied';
export const LEARNING_RD_RECORD_READ_PROD_PERMITTED = 'learning_rd_record_read_prod_permitted';
export const LEARNING_RD_RECORD_READ_PROD_DENIED = 'learning_rd_record_read_prod_denied';
export const LEARNING_RD_CURRENT_ASSIGNMENT_RECORDS_READ = 'learning_rd_current_assignment_records_read';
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

/** Execute one allow-listed fixed Learning read and return all rows. */
export async function nativeLearningReadAll<T>(
  kind: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  return executeNativeAll<T>(db, { sql: planned(kind, values, 'read'), values });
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
  return { kind, sql: planned(kind, values, 'read'), values };
}

/** Execute one allow-listed fixed Learning read and return its first row, or null. */
export async function nativeLearningReadFirst<T>(
  kind: string,
  values: readonly LearningPlanValue[],
  db: SqlDatabase,
): Promise<T | null> {
  return executeNativeFirst<T>(db, { sql: planned(kind, values, 'read'), values });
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
