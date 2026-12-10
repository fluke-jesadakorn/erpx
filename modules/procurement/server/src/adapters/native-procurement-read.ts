import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeBatch, executeNativeRun, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import lockContract from './lock-plan-sources.json' with { type: 'json' };

/**
 * Strict owner transport for the native Procurement `command-plan` read route.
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
export const PROCUREMENT_RD_INVOICE_MATCH_FOR_FINANCE = 'procurement_rd_invoice_match_finance';
export const PROCUREMENT_RD_REQUEST_QUOTATION = 'procurement_rd_request_quotation';
export const PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_MATCH = 'procurement_rd_operational_attachment_bill_match';
export const PROCUREMENT_RD_DOCUMENT_POSTING_MATCHED_BILL = 'procurement_rd_document_posting_matched_bill';
export const PROCUREMENT_RD_BILL_MATCH_RECEIPTS = 'procurement_rd_bill_match_receipts';
export const PROCUREMENT_RD_ACTIVE_QUOTATION_COUNT = 'procurement_rd_active_quotation_count';
export const PROCUREMENT_RD_REQUEST_ALLOCATIONS = 'procurement_rd_request_allocations';
export const PROCUREMENT_RD_REQUEST_ORDER_LINK = 'procurement_rd_request_order_link';
export const PROCUREMENT_RD_BILL_MATCH_VARIANCE = 'procurement_rd_bill_match_variance';
export const PROCUREMENT_RD_BILL_MATCH_RECEIPT_HISTORY = 'procurement_rd_bill_match_receipt_history';
export const PROCUREMENT_RD_INVOICE_POLICY_MATCHING_REQUIRED = 'procurement_rd_invoice_policy_matching_required';
export const PROCUREMENT_RD_RECORD_BILL_MATCH_EXISTS = 'procurement_rd_record_bill_match_exists';
export const PROCUREMENT_RD_RECORD_RFQ_EXISTS = 'procurement_rd_record_rfq_exists';
export const PROCUREMENT_RD_BILL_MATCH_EVENTS = 'procurement_rd_bill_match_events';
export const PROCUREMENT_RD_BILL_MATCH_LINES_FOR_INVOICE = 'procurement_rd_bill_match_lines_for_invoice';
export const PROCUREMENT_RD_POSTED_BILL_MATCH_FOR_INVOICE = 'procurement_rd_posted_bill_match_for_invoice';
export const PROCUREMENT_RD_EMPLOYEE_REQUEST_ORDERED_QUOTATION = 'procurement_rd_employee_request_ordered_quotation';
export const PROCUREMENT_RD_HANDOFF_APPROVED_QUOTATION = 'procurement_rd_handoff_approved_quotation';
export const PROCUREMENT_RD_PROGRESS_REQUEST_RFQS = 'procurement_rd_progress_request_rfqs';
export const PROCUREMENT_RD_RFQ_BY_ORDER = 'procurement_rd_rfq_by_order';
export const PROCUREMENT_RD_BILL_BY_INVOICE = 'procurement_rd_bill_by_invoice';
export const PROCUREMENT_RD_LATEST_BILL_BY_FULFILLMENT = 'procurement_rd_latest_bill_by_fulfillment';
export const PROCUREMENT_RD_PROMISE_HISTORY_BY_ORDER = 'procurement_rd_promise_history_by_order';
export const PROCUREMENT_RD_PROMISE_SCHEDULE_BY_ORDER = 'procurement_rd_promise_schedule_by_order';
export const PROCUREMENT_RD_OPEN_PROMISE_LINES_BY_ORDER = 'procurement_rd_open_promise_lines_by_order';
export const PROCUREMENT_RD_RFQ_OFFER_LINES = 'procurement_rd_rfq_offer_lines';
export const PROCUREMENT_RD_RFQ_SCOPED_DETAIL = 'procurement_rd_rfq_scoped_detail';
export const PROCUREMENT_RD_RFQ_SCOPED_LIST = 'procurement_rd_rfq_scoped_list';
export const PROCUREMENT_RD_ATTACHMENT_RFQ_SOURCE_IMAGE = 'procurement_rd_attachment_rfq_source_image';
export const PROCUREMENT_RD_ATTACHMENT_BILL_SOURCE_IMAGE = 'procurement_rd_attachment_bill_source_image';
export const PROCUREMENT_RD_RFQ_DETAIL_LINES = 'procurement_rd_rfq_detail_lines';
export const PROCUREMENT_RD_RFQ_DETAIL_EVENTS = 'procurement_rd_rfq_detail_events';
export const PROCUREMENT_RD_ATTACHMENT_POLICY_RFQ_DESCRIPTOR = 'procurement_rd_attachment_policy_rfq_descriptor';
export const PROCUREMENT_RD_RFQ_OFFERS = 'procurement_rd_rfq_offers';
export const PROCUREMENT_RD_RFQ_ACTIVE_PRODUCTS = 'procurement_rd_rfq_active_products';
export const PROCUREMENT_RD_RFQ_ACTIVE_WAREHOUSES = 'procurement_rd_rfq_active_warehouses';
export const PROCUREMENT_RD_RFQ_ACTIVE_SUPPLIERS = 'procurement_rd_rfq_active_suppliers';
export const PROCUREMENT_RD_RFQ_CURRENCY = 'procurement_rd_rfq_currency';
export const PROCUREMENT_RD_RFQ_WAREHOUSE = 'procurement_rd_rfq_warehouse';
export const PROCUREMENT_RD_RFQ_PRODUCT = 'procurement_rd_rfq_product';
export const PROCUREMENT_RD_RFQ_SUPPLIER = 'procurement_rd_rfq_supplier';
export const PROCUREMENT_RD_SUPPLIER_BILL_SETTINGS = 'procurement_rd_supplier_bill_settings';
export const PROCUREMENT_RD_SUPPLIER_BILL_POSTINGS = 'procurement_rd_supplier_bill_postings';
export const PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_ACCOUNT = 'procurement_rd_supplier_bill_variance_account';
export const PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_RECEIPTS = 'procurement_rd_supplier_bill_detail_receipts';
export const PROCUREMENT_RD_PROGRESS_ORDERS = 'procurement_rd_progress_orders';
export const PROCUREMENT_RD_PROGRESS_QUANTITIES = 'procurement_rd_progress_quantities';
export const PROCUREMENT_RD_PROGRESS_RECEIPTS = 'procurement_rd_progress_receipts';
export const PROCUREMENT_RD_SUPPLIER_BILL_HANDOFF_GUARD = 'procurement_rd_supplier_bill_handoff_guard';
export const PROCUREMENT_RD_SUPPLIER_BILL_POST_GUARD = 'procurement_rd_supplier_bill_post_guard';
export const PROCUREMENT_RD_SUPPLIER_BILL_REVIEW_GUARD = 'procurement_rd_supplier_bill_review_guard';
export const PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_GUARD = 'procurement_rd_supplier_bill_receipt_guard';
export const PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_GUARD = 'procurement_rd_supplier_bill_capture_guard';
export const PROCUREMENT_RD_SUPPLIER_BILL_VARIANCE_GUARD = 'procurement_rd_supplier_bill_variance_guard';
export const PROCUREMENT_RD_RFQ_VERSION_GUARD = 'procurement_rd_rfq_version_guard';
export const PROCUREMENT_RD_RFQ_CURRENCY_GUARD = 'procurement_rd_rfq_currency_guard';
export const PROCUREMENT_RD_RFQ_WAREHOUSE_GUARD = 'procurement_rd_rfq_warehouse_guard';
export const PROCUREMENT_RD_RFQ_PRODUCT_GUARD = 'procurement_rd_rfq_product_guard';
export const PROCUREMENT_RD_RFQ_SUPPLIER_GUARD = 'procurement_rd_rfq_supplier_guard';
export const PROCUREMENT_RD_RFQ_HANDOFF_SOURCE_GUARD = 'procurement_rd_rfq_handoff_source_guard';
export const PROCUREMENT_RD_SOURCE_RFQ = 'procurement_rd_source_rfq';
export const PROCUREMENT_RD_SOURCE_PURCHASE = 'procurement_rd_source_purchase';
export const PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_WITNESS = 'procurement_rd_attachment_purchase_rfq_witness';
export const PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_WITNESS = 'procurement_rd_attachment_purchase_bill_witness';
export const PROCUREMENT_RD_SUPPLIER_BILL_PURCHASE_IMAGE = 'procurement_rd_supplier_bill_purchase_image';
export const PROCUREMENT_RD_SOURCE_FENCE_RFQ = 'procurement_rd_source_fence_rfq';
export const PROCUREMENT_RD_SOURCE_FENCE_PURCHASE = 'procurement_rd_source_fence_purchase';
export const PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_OWNER = 'procurement_rd_attachment_purchase_rfq_owner';
export const PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_OWNER = 'procurement_rd_attachment_purchase_bill_owner';

export const PROCUREMENT_RD_ATTACHMENT_PURCHASE_RFQ_AUTHORITY_GUARD = 'procurement_rd_attachment_purchase_rfq_authority_guard';
export const PROCUREMENT_RD_ATTACHMENT_PURCHASE_BILL_AUTHORITY_GUARD = 'procurement_rd_attachment_purchase_bill_authority_guard';
export const PROCUREMENT_RD_OPERATIONAL_ATTACHMENT_BILL_VERSION_GUARD = 'procurement_rd_operational_attachment_bill_version_guard';
export const PROCUREMENT_RD_ATTACHMENT_SERVICE_RFQ_VERSION_GUARD = 'procurement_rd_attachment_service_rfq_version_guard';
export const PROCUREMENT_RD_RFQ_HANDOFF_REQUEST_EVIDENCE_GUARD = 'procurement_rd_rfq_handoff_request_evidence_guard';
export const PROCUREMENT_RD_RFQ_REQUEST_APPROVAL_GUARD = 'procurement_rd_rfq_request_approval_guard';
export const PROCUREMENT_RD_COMMAND_RECEIPT_REPLAY = 'procurement_rd_command_receipt_replay';
export const PROCUREMENT_RD_RFQ_SOURCE_STATE = 'procurement_rd_rfq_source_state';
export const PROCUREMENT_RD_RFQ_WORK_ROWS = 'procurement_rd_rfq_work_rows';
export const PROCUREMENT_RD_PROGRESS_BILLS = 'procurement_rd_progress_bills';
export const PROCUREMENT_RD_PROGRESS_PAYMENTS = 'procurement_rd_progress_payments';
export const PROCUREMENT_RD_SUPPLIER_BILL_POINT = 'procurement_rd_supplier_bill_point';
export const PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT_LINES = 'procurement_rd_supplier_bill_receipt_lines';
export const PROCUREMENT_RD_SUPPLIER_BILL_WORKSPACE = 'procurement_rd_supplier_bill_workspace';
export const PROCUREMENT_RD_SUPPLIER_BILL_CAPTURE_OPTIONS = 'procurement_rd_supplier_bill_capture_options';
export const PROCUREMENT_RD_SUPPLIER_BILL_DETAIL_LINES = 'procurement_rd_supplier_bill_detail_lines';
export const PROCUREMENT_RD_SUPPLIER_BILL_EXPENSE_ACCOUNTS = 'procurement_rd_supplier_bill_expense_accounts';
export const PROCUREMENT_RD_SUPPLIER_BILL_RECEIPT = 'procurement_rd_supplier_bill_receipt';
export const PROCUREMENT_RD_SUPPLIER_BILL_WORK_ELIGIBLE = 'procurement_rd_supplier_bill_work_eligible';
export const PROCUREMENT_RD_PROMISE_ORDER = 'procurement_rd_promise_order';
export const PROCUREMENT_RD_PROMISE_DETAIL_LINES = 'procurement_rd_promise_detail_lines';
export const PROCUREMENT_RD_PROMISE_WORK_ROWS = 'procurement_rd_promise_work_rows';
export const PROCUREMENT_RD_RECORD_RFQ_SCOPED = 'procurement_rd_record_rfq_scoped';
export const PROCUREMENT_RD_RECORD_RFQ_DENIED = 'procurement_rd_record_rfq_denied';
export const PROCUREMENT_RD_RECORD_BILL_SCOPED = 'procurement_rd_record_bill_scoped';
export const PROCUREMENT_RD_RECORD_BILL_DENIED = 'procurement_rd_record_bill_denied';
export const PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_READ = 'procurement_rd_purchase_scope_commerce_read';
export const PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_PURCHASE = 'procurement_rd_purchase_scope_commerce_purchase';
export const PROCUREMENT_RD_PURCHASE_SCOPE_COMMERCE_APPROVE = 'procurement_rd_purchase_scope_commerce_approve';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DISABLED = 'procurement_rd_calendar_supplier_promises_disabled';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_DENIED = 'procurement_rd_calendar_supplier_promises_denied';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_SHADOW = 'procurement_rd_calendar_supplier_promises_shadow';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_PROMISES_ENFORCED = 'procurement_rd_calendar_supplier_promises_enforced';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DISABLED = 'procurement_rd_calendar_supplier_bills_disabled';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_DENIED = 'procurement_rd_calendar_supplier_bills_denied';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_SHADOW = 'procurement_rd_calendar_supplier_bills_shadow';
export const PROCUREMENT_RD_CALENDAR_SUPPLIER_BILLS_ENFORCED = 'procurement_rd_calendar_supplier_bills_enforced';
export const PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DISABLED = 'procurement_rd_calendar_procurement_rfqs_disabled';
export const PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_DENIED = 'procurement_rd_calendar_procurement_rfqs_denied';
export const PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_SHADOW = 'procurement_rd_calendar_procurement_rfqs_shadow';
export const PROCUREMENT_RD_CALENDAR_PROCUREMENT_RFQS_ENFORCED = 'procurement_rd_calendar_procurement_rfqs_enforced';
export const PROCUREMENT_RD_SUPPLY_PACKAGE_OBLIGATIONS = 'procurement_rd_supply_package_obligations';
export const PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_DEFAULT = 'procurement_rd_exec_metric_invoice_match_exceptions_default';
export const PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_MONTH = 'procurement_rd_exec_metric_invoice_match_exceptions_month';
export const PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_STATUS = 'procurement_rd_exec_metric_invoice_match_exceptions_status';
export const PROCUREMENT_RD_EXEC_METRIC_INVOICE_MATCH_EXCEPTIONS_BRANCH = 'procurement_rd_exec_metric_invoice_match_exceptions_branch';
export const PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_BASE = 'procurement_rd_exec_evidence_supplier_bill_base';
export const PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_CURSOR = 'procurement_rd_exec_evidence_supplier_bill_cursor';
export const PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY = 'procurement_rd_exec_evidence_supplier_bill_query';
export const PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_QUERY_CURSOR = 'procurement_rd_exec_evidence_supplier_bill_query_cursor';
export const PROCUREMENT_RD_EXEC_EVIDENCE_SUPPLIER_BILL_RECORD = 'procurement_rd_exec_evidence_supplier_bill_record';
export const PROCUREMENT_RD_BILL_SCOPE_COMMERCE_READ = 'procurement_rd_bill_scope_commerce_read';
export const PROCUREMENT_RD_BILL_SCOPE_FINANCE_READ = 'procurement_rd_bill_scope_finance_read';
export const PROCUREMENT_RD_BILL_SCOPE_FINANCE_WRITE = 'procurement_rd_bill_scope_finance_write';
export const PROCUREMENT_RD_BILL_SCOPE_FINANCE_APPROVE = 'procurement_rd_bill_scope_finance_approve';
export const PROCUREMENT_RD_ATTACHMENT_CURRENT_BASE = 'procurement_rd_attachment_current_base';
export const PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY = 'procurement_rd_attachment_current_authority';
export const PROCUREMENT_RD_ATTACHMENT_CURRENT_HR = 'procurement_rd_attachment_current_hr';
export const PROCUREMENT_RD_ATTACHMENT_CURRENT_AUTHORITY_HR = 'procurement_rd_attachment_current_authority_hr';

/** Caller-unit planned-write kinds shared with the Rust planned-write registry in `native_command_sql.rs` (separate from the read registry and from the ledger command statements). */
export const PROCUREMENT_WRITE_ATTACHMENT_VERSION_RFQ = 'procurement_write_attachment_version_rfq';
export const PROCUREMENT_WRITE_ATTACHMENT_VERSION_BILL = 'procurement_write_attachment_version_bill';

/** Lock kinds shared with `native_lock_plan.rs` and `lock-plan-sources.json`. */
export const PROCUREMENT_LOCK_ATTACHMENT_SOURCE_READ = 'procurement_lock_attachment_source_read';
export const PROCUREMENT_LOCK_SUPPLIER_BILL_SOURCE_READ = 'procurement_lock_supplier_bill_source_read';
export const PROCUREMENT_LOCK_COMMERCE_SOURCE_READ = 'procurement_lock_commerce_source_read';
export const PROCUREMENT_LOCK_PACKAGE_OBLIGATION_SOURCES = 'procurement_lock_package_obligation_sources';
export const PROCUREMENT_LOCK_ATTACHMENT_RFQ_ROW = 'procurement_lock_attachment_rfq_row';
export const PROCUREMENT_LOCK_ATTACHMENT_BILL_ROW = 'procurement_lock_attachment_bill_row';
export const PROCUREMENT_LOCK_ASSIGNMENT_ROW = 'procurement_lock_assignment_row';
export const PROCUREMENT_LOCK_PURCHASE_RECEIPT_ROW = 'procurement_lock_purchase_receipt_row';
export const PROCUREMENT_LOCK_SOURCE_RFQ = 'procurement_lock_source_rfq';
export const PROCUREMENT_LOCK_SOURCE_PURCHASE = 'procurement_lock_source_purchase';

const unavailable = (): never => {
  throw new ApiError(503, 'PROCUREMENT_NATIVE_READ_UNAVAILABLE', 'The native Procurement read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const identifier = (v: unknown): v is string => typeof v === 'string' && v.length > 0 && new TextEncoder().encode(v).length <= 200;
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_PROCUREMENT_CONFIG;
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

/** Plan one owner statement route in Rust without executing it. The kind
 * selects the SQL; only routing-scoped values cross the wire. */
async function planStatement(
  route: 'command-plan' | 'lock-plan',
  kind: string,
  values: readonly unknown[],
): Promise<{ sql: string; values: unknown[] }> {
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'procurement-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/procurement/${route}`, config.privateBaseUrl);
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
      throw new ApiError(response.status, err?.code ?? 'PROCUREMENT_NATIVE_READ_FAILED', err?.message ?? 'The native Procurement read was rejected.');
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

/** Plan an owner read in Rust without executing it. Pure read: the kind selects
 * the SQL; only routing-scoped values cross the wire. */
export async function nativeProcurementReadPlan(
  kind: string,
  values: readonly unknown[],
): Promise<{ sql: string; values: unknown[] }> {
  return planStatement('command-plan', kind, values);
}

/** Plan a fixed caller-unit lock in Rust and prepare it for the caller's open
 * unit. The caller batches the returned statement, preserving lock order. */
export async function nativeProcurementLock(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlStatement> {
  if (!/^procurement_lock_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  return nativeStatement(db, await planStatement('lock-plan', kind, values));
}

const LOCKS = lockContract as Readonly<Record<string, string>>;

/** Prepare one allow-listed lock from the owner JSON contract. Used only by
 * synchronous owner lock chains that cannot await the lock-plan route; the
 * same contract is bound into Rust by `native_lock_plan.rs`. */
export function nativeProcurementLockStatement(
  database: SqlDatabase,
  kind: string,
  values: readonly unknown[] = [],
): SqlStatement {
  if (!Object.hasOwn(LOCKS, kind)) return unavailable();
  const sql = LOCKS[kind]!;
  if ((sql.match(/\?/g) ?? []).length !== values.length) return unavailable();
  return nativeStatement(database, { sql, values });
}

/** Plan an owner read in Rust and run it on the caller's open unit. Pure read:
 * the kind selects the SQL; only routing-scoped values cross the wire. */
export async function nativeProcurementReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await nativeProcurementReadPlan(kind, values);
  const results = await executeNativeBatch<T>(db, [planned]);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

/** Run a single-row owner read and return its first row (or null). */
export async function nativeProcurementReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeProcurementReadAll<T>(kind, values, db);
  return result.results[0] ?? null;
}

type GuardContext = Readonly<{ holdingId?: string; companyId?: string; db?: SqlDatabase; key?: string; now?: number }>;

/** Plan one allow-listed Procurement guard and hand it to the Workflow
 * assertion writer on the caller's open unit. Planning is deferred until the
 * descriptor runs so retained synchronous guard lists keep their shape; no
 * guard SQL is composed in TypeScript. Caller-unit flushes supply
 * `{holdingId, companyId, db, key, now}` through withContext; forward it
 * merged with the creation defaults to the Workflow assertion so it executes
 * on that unit. Without a caller context the inner descriptor is left
 * untouched, preserving the prior fallback exactly. */
export function nativeProcurementGuard(
  db: SqlDatabase,
  key: string,
  step: string,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  let context: GuardContext | undefined;
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const statement = await nativeProcurementReadPlan(kind, values);
    const guard = assertionPlan(context?.db ?? db, context?.key ?? key, step, { sql: statement.sql, values: statement.values });
    if (!context) return guard.run();
    return guard.withContext({
      ...context,
      db: context.db ?? db,
      key: context.key ?? key,
      now: context.now ?? Date.now(),
    }).run();
  };
  const descriptor = {
    __nativeWrite: true,
    kind,
    values,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind() { return descriptor; },
    run() { return execute(); },
    async first<T>() { await execute(); return null as T | null; },
    async all<T>() { await execute(); return { results: [] as T[], success: true, meta: { changes: 0, duration: 0 } } as SqlResult<T>; },
    async raw<T>() { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}

/** One owner-planned caller-unit write descriptor. Planning happens at
 * execution time (through the command-plan route's planned-write branch) so
 * a retained synchronous repository contract can still hand the descriptor
 * to its native effect runner on the caller's open unit; no SQL is composed
 * here and row counts stay unchecked exactly as the retired literal's batch
 * semantics. Unknown or mismatched kinds fail closed at creation. Caller-unit
 * flushes supply their context through withContext (spread-merged); the write
 * executes on `context.db` when supplied, else the creation db. */
export function nativeProcurementWriteStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): SqlStatement {
  if (!/^procurement_write_[a-z0-9_]{1,100}$/.test(kind)) return unavailable();
  let context: GuardContext | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await nativeProcurementReadPlan(kind, bound);
    return executeNativeRun<Record<string, unknown>>(context?.db ?? db, planned);
  };
  const descriptor = {
    __nativeWrite: true as const,
    kind,
    values: bound,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> {
      return ((await execute()).results[0] as T | undefined) ?? null;
    },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> {
      return (await execute()) as unknown as SqlResult<T>;
    },
    async raw<T = unknown[]>(): Promise<T[]> { return []; },
  };
  return descriptor as unknown as SqlStatement;
}
