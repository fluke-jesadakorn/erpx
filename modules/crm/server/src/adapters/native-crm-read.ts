import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeBatch, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the native CRM `command-plan` read route.
 *
 * The axum owner plans the exact statement for a registered read or guard kind;
 * this bridge emits no SQL, accepts no SQL from a caller, and executes the
 * returned statement on the caller's already-open unit so the read observes
 * uncommitted effects in the caller's serializable transaction. Read kinds
 * carry no receipt/audit/outbox ledger. Missing configuration or any configured
 * failure fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

/** Read-kind ids shared with the Rust read registries in `native_read_sql.rs`,
 * `native_read_lead_sql.rs`, `native_read_access_sql.rs` and
 * `native_read_workspace_sql.rs`. */
export const CRM_RD_COLLAB_NOTIFICATION_LEAD = 'crm_rd_collab_notification_lead';
export const CRM_RD_ACTIVE_CUSTOMER_PARTIES = 'crm_rd_active_customer_parties';
export const CRM_RD_OPPORTUNITY_LEAD = 'crm_rd_opportunity_lead';
export const CRM_RD_PURCHASE_OPPORTUNITY_EXISTS = 'crm_rd_purchase_opportunity_exists';
export const CRM_RD_PURCHASE_OPPORTUNITY_WITNESS = 'crm_rd_purchase_opportunity_witness';
export const CRM_RD_MARKETING_ASSIGNMENT_ALLOWED = 'crm_rd_marketing_assignment_allowed';
export const CRM_RD_MARKETING_CANDIDATE_SCOPED = 'crm_rd_marketing_candidate_scoped';
export const CRM_RD_CASE_EVENT_CREATE_SNAPSHOT = 'crm_rd_case_event_create_snapshot';
export const CRM_RD_MARKETING_CANDIDATE = 'crm_rd_marketing_candidate';
export const CRM_RD_MARKETING_CAMPAIGN_EXISTS = 'crm_rd_marketing_campaign_exists';
export const CRM_RD_ATTACHMENT_ACCOUNT_IMAGE = 'crm_rd_attachment_account_image';
export const CRM_RD_ATTACHMENT_OPPORTUNITY_IMAGE = 'crm_rd_attachment_opportunity_image';
export const CRM_RD_ATTACHMENT_ACCOUNT_SOURCE = 'crm_rd_attachment_account_source';
export const CRM_RD_ATTACHMENT_OPPORTUNITY_SOURCE = 'crm_rd_attachment_opportunity_source';
export const CRM_RD_ANALYTICS_PROPERTY_OPTIONS = 'crm_rd_analytics_property_options';
export const CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED = 'crm_rd_analytics_property_options_scoped';
export const CRM_RD_ANALYTICS_OWNER_OPTIONS = 'crm_rd_analytics_owner_options';
export const CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED = 'crm_rd_analytics_owner_options_scoped';
export const CRM_RD_ANALYTICS_EVENTS = 'crm_rd_analytics_events';
export const CRM_RD_ANALYTICS_EVENTS_SCOPED = 'crm_rd_analytics_events_scoped';
export const CRM_RD_ANALYTICS_OVERDUE = 'crm_rd_analytics_overdue';
export const CRM_RD_ANALYTICS_OVERDUE_SCOPED = 'crm_rd_analytics_overdue_scoped';
export const CRM_RD_ANALYTICS_QUALIFICATION_EVENTS = 'crm_rd_analytics_qualification_events';
export const CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED = 'crm_rd_analytics_qualification_events_scoped';
export const CRM_RD_NATIVE_IDENTITY_EXISTS = 'crm_rd_native_identity_exists';
export const CRM_RD_ATTACHMENT_ACCOUNT_POLICY = 'crm_rd_attachment_account_policy';
export const CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY = 'crm_rd_attachment_opportunity_policy';
export const CRM_RD_COMMAND_RECEIPT_EXISTS = 'crm_rd_command_receipt_exists';
export const CRM_RD_OPPORTUNITY_LEAD_EXISTS = 'crm_rd_opportunity_lead_exists';
export const CRM_RD_PURCHASE_SOURCE_LEAD = 'crm_rd_purchase_source_lead';
export const CRM_RD_PURCHASE_SOURCE_ACTIVITY = 'crm_rd_purchase_source_activity';
export const CRM_RD_PURCHASE_SOURCE_ACCOUNT = 'crm_rd_purchase_source_account';
export const CRM_RD_PURCHASE_SOURCE_CONTACT = 'crm_rd_purchase_source_contact';
export const CRM_RD_PURCHASE_SOURCE_GUEST_LINK = 'crm_rd_purchase_source_guest_link';
export const CRM_RD_LEAD_ELIGIBLE_OWNER = 'crm_rd_lead_eligible_owner';
export const CRM_RD_LEAD_ACTIVITY_ELIGIBLE_OWNER = 'crm_rd_lead_activity_eligible_owner';
export const CRM_RD_HOTEL_RESERVATION_EXISTS = 'crm_rd_hotel_reservation_exists';
export const CRM_RD_OPPORTUNITY_SALES_SOURCE = 'crm_rd_opportunity_sales_source';
export const CRM_RD_OPPORTUNITY_RESERVATION_SOURCE = 'crm_rd_opportunity_reservation_source';
export const CRM_RD_WORKSPACE_RECORD_SOURCE = 'crm_rd_workspace_record_source';
export const CRM_RD_ANALYTICS_BRANCH_OPTIONS = 'crm_rd_analytics_branch_options';
export const CRM_RD_LEAD_OPPORTUNITY_EVIDENCE = 'crm_rd_lead_opportunity_evidence';
export const CRM_RD_METRIC_SCOPE_ALLOWED = 'crm_rd_metric_scope_allowed';
export const CRM_RD_ANALYTICS_CURRENT_COMMERCE_READ = 'crm_rd_analytics_current_commerce_read';
export const CRM_RD_ANALYTICS_CURRENT_RECORDS_MARKETING = 'crm_rd_analytics_current_records_marketing';
export const CRM_RD_ANALYTICS_CURRENT_PMS_READ = 'crm_rd_analytics_current_pms_read';
export const CRM_RD_ANALYTICS_CURRENT_FINANCE_READ = 'crm_rd_analytics_current_finance_read';
export const CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_READ = 'crm_rd_assignment_allowed_commerce_read';
export const CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_SALES = 'crm_rd_assignment_allowed_commerce_sales';
export const CRM_RD_ASSIGNMENT_ALLOWED_RECORDS_READ = 'crm_rd_assignment_allowed_records_read';
export const CRM_RD_ASSIGNMENT_ALLOWED_RECORDS_WRITE = 'crm_rd_assignment_allowed_records_write';
export const CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_APPROVE = 'crm_rd_assignment_allowed_commerce_approve';
export const CRM_RD_ASSIGNMENT_ALLOWED_PMS_READ = 'crm_rd_assignment_allowed_pms_read';
export const CRM_RD_REFERENCE_ALLOWED_COMMERCE_READ = 'crm_rd_reference_allowed_commerce_read';
export const CRM_RD_REFERENCE_ALLOWED_RECORDS_READ = 'crm_rd_reference_allowed_records_read';
export const CRM_RD_REFERENCE_ALLOWED_PMS_READ = 'crm_rd_reference_allowed_pms_read';
export const CRM_RD_MARKETING_CANDIDATE_EXISTS = 'crm_rd_marketing_candidate_exists';
export const CRM_RD_IDENTITY_ACCOUNTS = 'crm_rd_identity_accounts';
export const CRM_RD_IDENTITY_ACCOUNTS_FILTERED = 'crm_rd_identity_accounts_filtered';
export const CRM_RD_IDENTITY_CONTACTS = 'crm_rd_identity_contacts';
export const CRM_RD_IDENTITY_CONTACTS_FILTERED = 'crm_rd_identity_contacts_filtered';
export const CRM_RD_IDENTITY_GUEST_LINKS = 'crm_rd_identity_guest_links';
export const CRM_RD_IDENTITY_GUEST_LINKS_FILTERED = 'crm_rd_identity_guest_links_filtered';
export const CRM_RD_LEAD_RECORDS = 'crm_rd_lead_records';
export const CRM_RD_LEAD_RECORDS_FILTERED = 'crm_rd_lead_records_filtered';
export const CRM_RD_SALES_OPEN_OPPORTUNITIES = 'crm_rd_sales_open_opportunities';
export const CRM_RD_SALES_OPEN_OPPORTUNITIES_SCOPED = 'crm_rd_sales_open_opportunities_scoped';
export const CRM_RD_SALES_OPEN_OPPORTUNITIES_DENIED = 'crm_rd_sales_open_opportunities_denied';
export const CRM_RD_CALENDAR_LEAD_FACTS = 'crm_rd_calendar_lead_facts';
export const CRM_RD_CALENDAR_LEAD_FACTS_SCOPED = 'crm_rd_calendar_lead_facts_scoped';
export const CRM_RD_CALENDAR_LEAD_FACTS_DENIED = 'crm_rd_calendar_lead_facts_denied';
export const CRM_RD_MARKETING_PACKAGE_OBLIGATIONS = 'crm_rd_marketing_package_obligations';
export const CRM_RD_SALES_PACKAGE_OBLIGATIONS = 'crm_rd_sales_package_obligations';
export const CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS = 'crm_rd_analytics_campaign_options';
export const CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS_ENFORCED = 'crm_rd_analytics_campaign_options_enforced';
export const CRM_RD_ANALYTICS_REVENUE = 'crm_rd_analytics_revenue';
export const CRM_RD_ANALYTICS_REVENUE_SHADOW_HOTEL_DENIED = 'crm_rd_analytics_revenue_shadow_hotel_denied';
export const CRM_RD_ANALYTICS_REVENUE_SHADOW = 'crm_rd_analytics_revenue_shadow';
export const CRM_RD_ANALYTICS_REVENUE_SCOPED_SALES_DENIED_HOTEL_DENIED = 'crm_rd_analytics_revenue_scoped_sales_denied_hotel_denied';
export const CRM_RD_ANALYTICS_REVENUE_SCOPED_HOTEL_DENIED = 'crm_rd_analytics_revenue_scoped_hotel_denied';
export const CRM_RD_ANALYTICS_REVENUE_SCOPED_SALES_DENIED = 'crm_rd_analytics_revenue_scoped_sales_denied';
export const CRM_RD_ANALYTICS_REVENUE_SCOPED = 'crm_rd_analytics_revenue_scoped';
export const CRM_RD_ANALYTICS_CANDIDATES = 'crm_rd_analytics_candidates';
export const CRM_RD_ANALYTICS_CANDIDATES_ENFORCED = 'crm_rd_analytics_candidates_enforced';
export const CRM_RD_ANALYTICS_TOUCHES = 'crm_rd_analytics_touches';
export const CRM_RD_ANALYTICS_TOUCHES_ENFORCED = 'crm_rd_analytics_touches_enforced';
export const CRM_RD_ANALYTICS_TOUCHES_ENFORCED_PMS_DENIED = 'crm_rd_analytics_touches_enforced_pms_denied';
export const CRM_RD_ANALYTICS_COSTS = 'crm_rd_analytics_costs';
export const CRM_RD_ANALYTICS_COSTS_SHADOW = 'crm_rd_analytics_costs_shadow';
export const CRM_RD_ANALYTICS_COSTS_ENFORCED = 'crm_rd_analytics_costs_enforced';
export const CRM_RD_ANALYTICS_BASE_ROWS = 'crm_rd_analytics_base_rows';
export const CRM_RD_ANALYTICS_BASE_ROWS_SHADOW_HOTEL_DENIED = 'crm_rd_analytics_base_rows_shadow_hotel_denied';
export const CRM_RD_ANALYTICS_BASE_ROWS_SHADOW = 'crm_rd_analytics_base_rows_shadow';
export const CRM_RD_ANALYTICS_BASE_ROWS_SCOPED_RECORDS_DENIED_PMS_DENIED = 'crm_rd_analytics_base_rows_scoped_records_denied_pms_denied';
export const CRM_RD_ANALYTICS_BASE_ROWS_SCOPED_PMS_DENIED = 'crm_rd_analytics_base_rows_scoped_pms_denied';
export const CRM_RD_ANALYTICS_BASE_ROWS_SCOPED_RECORDS_DENIED_HOTEL_DENIED = 'crm_rd_analytics_base_rows_scoped_records_denied_hotel_denied';
export const CRM_RD_ANALYTICS_BASE_ROWS_SCOPED_HOTEL_DENIED = 'crm_rd_analytics_base_rows_scoped_hotel_denied';
export const CRM_RD_ANALYTICS_BASE_ROWS_SCOPED_RECORDS_DENIED = 'crm_rd_analytics_base_rows_scoped_records_denied';
export const CRM_RD_ANALYTICS_BASE_ROWS_SCOPED = 'crm_rd_analytics_base_rows_scoped';
export const CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE = 'crm_rd_analytics_metric_opportunity_pipeline';
export const CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_MONTH = 'crm_rd_analytics_metric_opportunity_pipeline_month';
export const CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_BRANCH = 'crm_rd_analytics_metric_opportunity_pipeline_branch';
export const CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED = 'crm_rd_analytics_metric_opportunity_pipeline_enforced';
export const CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED_MONTH = 'crm_rd_analytics_metric_opportunity_pipeline_enforced_month';
export const CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED_BRANCH = 'crm_rd_analytics_metric_opportunity_pipeline_enforced_branch';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_OPEN_DEFAULT = 'crm_rd_exec_evidence_opportunity_pipeline_open_default';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_OPEN_QUERY = 'crm_rd_exec_evidence_opportunity_pipeline_open_query';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_OPEN_CURSOR = 'crm_rd_exec_evidence_opportunity_pipeline_open_cursor';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_OPEN_QUERY_CURSOR = 'crm_rd_exec_evidence_opportunity_pipeline_open_query_cursor';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_ENFORCED_DEFAULT = 'crm_rd_exec_evidence_opportunity_pipeline_enforced_default';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_ENFORCED_QUERY = 'crm_rd_exec_evidence_opportunity_pipeline_enforced_query';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_ENFORCED_CURSOR = 'crm_rd_exec_evidence_opportunity_pipeline_enforced_cursor';
export const CRM_RD_EXEC_EVIDENCE_OPPORTUNITY_PIPELINE_ENFORCED_QUERY_CURSOR = 'crm_rd_exec_evidence_opportunity_pipeline_enforced_query_cursor';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS = 'crm_rd_analytics_metric_overdue_followups';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_MONTH = 'crm_rd_analytics_metric_overdue_followups_month';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_STATUS = 'crm_rd_analytics_metric_overdue_followups_status';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_BRANCH = 'crm_rd_analytics_metric_overdue_followups_branch';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_DEPARTMENT = 'crm_rd_analytics_metric_overdue_followups_department';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED = 'crm_rd_analytics_metric_overdue_followups_enforced';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_MONTH = 'crm_rd_analytics_metric_overdue_followups_enforced_month';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_STATUS = 'crm_rd_analytics_metric_overdue_followups_enforced_status';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_BRANCH = 'crm_rd_analytics_metric_overdue_followups_enforced_branch';
export const CRM_RD_ANALYTICS_METRIC_OVERDUE_FOLLOWUPS_ENFORCED_DEPARTMENT = 'crm_rd_analytics_metric_overdue_followups_enforced_department';
export const CRM_RD_ANALYTICS_WORK_FILTER = 'crm_rd_analytics_work_filter';
export const CRM_RD_ANALYTICS_WORK_FILTER_PMS_DENIED = 'crm_rd_analytics_work_filter_pms_denied';
export const CRM_RD_ANALYTICS_WORK_FILTER_READ_DENIED = 'crm_rd_analytics_work_filter_read_denied';
export const CRM_RD_ANALYTICS_WORK_FILTER_READ_DENIED_PMS_DENIED = 'crm_rd_analytics_work_filter_read_denied_pms_denied';
export const CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED = 'crm_rd_analytics_work_filter_sales_denied';
export const CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_PMS_DENIED = 'crm_rd_analytics_work_filter_sales_denied_pms_denied';
export const CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED = 'crm_rd_analytics_work_filter_sales_denied_read_denied';
export const CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED_READ_DENIED_PMS_DENIED = 'crm_rd_analytics_work_filter_sales_denied_read_denied_pms_denied';
export const CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS = 'crm_rd_analytics_sales_opportunity_counts';
export const CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_SCOPED = 'crm_rd_analytics_sales_opportunity_counts_scoped';
export const CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_DENIED = 'crm_rd_analytics_sales_opportunity_counts_denied';

/** Lock-kind ids shared with the Rust lock registry in `native_lock_sql.rs`. */
export const CRM_LOCK_PURCHASE_SOURCES = 'crm_lock_purchase_sources';
export const CRM_LOCK_MARKETING_PACKAGE_OBLIGATIONS = 'crm_lock_marketing_package_obligations';
export const CRM_LOCK_SALES_PACKAGE_OBLIGATIONS = 'crm_lock_sales_package_obligations';

/** Guard-kind ids shared with the Rust guard registry in `native_guard_sql.rs`. */
export const CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION = 'crm_guard_attachment_account_version';
export const CRM_GUARD_ATTACHMENT_OPPORTUNITY_VERSION = 'crm_guard_attachment_opportunity_version';
export const CRM_GUARD_ATTACHMENT_FILE_AUTHORITY = 'crm_guard_attachment_file_authority';
export const CRM_GUARD_ATTACHMENT_FILE_ACCOUNT_SOURCE = 'crm_guard_attachment_file_account_source';
export const CRM_GUARD_ATTACHMENT_FILE_OPPORTUNITY_SOURCE = 'crm_guard_attachment_file_opportunity_source';

const unavailable = (): never => {
  throw new ApiError(503, 'CRM_NATIVE_READ_UNAVAILABLE', 'The native CRM read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const identifier = (v: unknown): v is string => typeof v === 'string' && v.length > 0 && new TextEncoder().encode(v).length <= 200;
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_CRM_CONFIG;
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

/** Plan an owner statement (read, guard condition or lock) in Rust. Only the
 * kind and routing-scoped values cross the wire; no caller SQL is accepted. */
async function plan(kind: string, values: readonly unknown[], route: 'command-plan' | 'lock-plan' = 'command-plan'): Promise<Readonly<{ sql: string; values: readonly unknown[] }>> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = (route === 'lock-plan' ? 'crm-lock-' : 'crm-read-') + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/crm/${route}`, config.privateBaseUrl);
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
      body: JSON.stringify({ kind, values, now: Date.now() }),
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
      throw new ApiError(response.status, err?.code ?? 'CRM_NATIVE_READ_FAILED', err?.message ?? 'The native CRM read was rejected.');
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
export async function nativeCrmReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await plan(kind, values);
  const results = await executeNativeBatch<T>(db, [planned]);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Run a single-row owner read and return its first row (or null). */
export async function nativeCrmReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeCrmReadAll<T>(kind, values, db);
  return result.results[0] ?? null;
}

/** Plan a fixed caller-unit lock in Rust and prepare it for the caller's open
 * unit. The caller batches the returned statement, preserving lock order. */
export async function nativeCrmLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlStatement[]> {
  if (!/^crm_lock_[a-z0-9_]{1,100}$/.test(kind) || values.length !== 0) return unavailable();
  return [nativeStatement(db, await plan(kind, values, 'lock-plan'))];
}

/**
 * Plan one owner guard condition and hand it to the unchanged Workflow
 * assertion path on the caller's open unit. The condition is selected by the
 * Rust allow-list; this bridge accepts no SQL from a caller.
 */
export function nativeCrmGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId: string,
): SqlStatement {
  const bound = [...values];
  const context: { companyId?: string; now?: number } = {};
  const run = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await plan(kind, bound);
    const effect = assertionPlan(db, key, step, planned);
    return effect
      .withContext({ db, companyId: context.companyId ?? companyId, key, now: context.now ?? Date.now() })
      .run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    withContext(next: { companyId?: string; now?: number }) {
      Object.assign(context, next);
      return descriptor;
    },
    bind(...extra: unknown[]) {
      bound.push(...extra);
      return descriptor;
    },
    async run() { return run(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await run(); return null; },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      const result = await run();
      return result as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}

/** Plan an owner read in Rust without executing it. The caller runs the
 * planned statement on its own open unit and may hand the planned SQL text
 * and values to a contract that re-derives a drilldown from the same text
 * (executive metric sources); no caller SQL is accepted. */
export async function nativeCrmReadPlan(
  kind: string,
  values: readonly unknown[],
): Promise<Readonly<{ sql: string; values: readonly unknown[] }>> {
  return plan(kind, values);
}

/** Attachment version-step write kinds shared with the Rust write registry
 * in `native_read_sql.rs`. */
export const CRM_WRITE_ATTACHMENT_ACCOUNT_VERSION_STEP = 'crm_write_attachment_account_version_step';
export const CRM_WRITE_ATTACHMENT_OPPORTUNITY_VERSION_STEP = 'crm_write_attachment_opportunity_version_step';

/** Attachment-read current-assignment probe kinds shared with the Rust read
 * registry in `native_read_access_sql.rs`. The four variants are the
 * authority-context and HR-appointment combinations of
 * `currentAssignmentReadScope` (no permission argument at this caller). */
export const CRM_RD_ATTACHMENT_CURRENT_PLAIN = 'crm_rd_attachment_current_plain';
export const CRM_RD_ATTACHMENT_CURRENT_HR = 'crm_rd_attachment_current_hr';
export const CRM_RD_ATTACHMENT_CURRENT_AUTHORITY = 'crm_rd_attachment_current_authority';
export const CRM_RD_ATTACHMENT_CURRENT_AUTHORITY_HR = 'crm_rd_attachment_current_authority_hr';

/** One owner-planned caller-unit write descriptor. Planning happens at
 * execution time (through the route's write branch) so a retained synchronous
 * attachment contract can still hand the descriptor to its native effect
 * runner on the caller's open unit; no SQL is composed here and row counts
 * stay unchecked exactly as the retired literal's batch semantics. */
export function nativeCrmWriteStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!/^crm_write_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  let context: { db?: SqlDatabase; key?: string; companyId?: string; now?: number } | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await plan(kind, bound);
    const results = await executeNativeBatch<Record<string, unknown>>(context?.db ?? db, [planned]);
    return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    withContext(next: { db?: SqlDatabase; key?: string; companyId?: string; now?: number }) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      return ((await execute()).results[0] as T | undefined) ?? null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}
