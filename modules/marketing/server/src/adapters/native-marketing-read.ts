import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeBatch, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the native Marketing `read-plan` route.
 *
 * The axum owner resolves a closed owner read kind and bounded caller scope
 * against its frozen read registry and returns one exact static statement. This
 * bridge emits no query text, accepts none from a caller, and runs the returned
 * statement on the caller's already-open unit so the read observes uncommitted
 * effects in the caller's serializable transaction. Missing configuration or
 * any configured failure fails closed with no TypeScript fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId?: string }>;
type Settings = Readonly<{ base: string; timeoutMs: number; holdings: readonly Holding[] }>;

export const MARKETING_RD_ASSET_POINT = 'marketing-asset-point';
export const MARKETING_RD_ASSET_LIST = 'marketing-asset-list';
export const MARKETING_RD_FORM_SOURCE = 'active-form-source';
export const MARKETING_RD_FORM_CONTENT_EXISTS = 'form-content-exists';
export const MARKETING_RD_FORM_CONTENT_ROW = 'form-content-row';
export const MARKETING_RD_FORM_LOCK = 'form-asset-lock';
export const MARKETING_RD_FORM_LOCK_VERSIONED = 'form-asset-lock-versioned';
export const MARKETING_RD_CAMPAIGN_EXISTS = 'campaign-exists';
export const MARKETING_RD_CAMPAIGN_WITNESS = 'campaign-witness';
export const MARKETING_RD_CAMPAIGN_COST_WITNESS = 'campaign-cost-witness';
export const MARKETING_RD_PACKAGE_OBLIGATIONS = 'marketing-package-obligations';
export const MARKETING_RD_COMMAND_RECEIPT_PRIOR = 'command-receipt-prior';
export const MARKETING_RD_FORM_ASSET_ROW = 'form-asset-row';
export const MARKETING_RD_CANDIDATE_POINT = 'marketing-candidate-point';
export const MARKETING_RD_ATTACHMENT_SOURCE_ASSET = 'marketing-attachment-source-asset';
export const MARKETING_RD_ATTACHMENT_SOURCE_CAMPAIGN = 'marketing-attachment-source-campaign';
export const MARKETING_RD_SOURCE_EXISTS = 'marketing-source-exists';
export const MARKETING_RD_PUBLIC_SUBMISSION_RECEIPT_WITNESS = 'marketing-public-submission-receipt-witness';
export const MARKETING_RD_FORM_IMAGE_FORM = 'public-form-image-form';
export const MARKETING_RD_FORM_IMAGE_CONTENT = 'public-form-image-content';
export const MARKETING_RD_FORM_IMAGE_RECEIPT = 'public-form-image-receipt';
export const MARKETING_RD_ATTACHMENT_IMAGE_ASSET = 'marketing-attachment-image-asset';
export const MARKETING_RD_ATTACHMENT_IMAGE_CAMPAIGN = 'marketing-attachment-image-campaign';
export const MARKETING_RD_ATTACHMENT_FACT_ASSET = 'marketing-attachment-fact-asset';
export const MARKETING_RD_ATTACHMENT_FACT_CAMPAIGN = 'marketing-attachment-fact-campaign';
export const MARKETING_RD_MODULE_MEMBER_ALLOWED = 'marketing-module-member-allowed';
export const MARKETING_RD_BRANCHES = 'marketing-branches';
export const MARKETING_RD_PURCHASE_SOURCE_ASSET = 'marketing-purchase-source-asset';
export const MARKETING_RD_PURCHASE_SOURCE_CANDIDATE = 'marketing-purchase-source-candidate';
export const MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN = 'marketing-purchase-source-campaign';
export const MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN_COST = 'marketing-purchase-source-campaign-cost';
export const MARKETING_RD_RECORD_POINT = 'marketing-record-point';
export const MARKETING_RD_ATTACHMENT_REVIEWER = 'marketing-attachment-reviewer';
export const MARKETING_RD_METRIC_SCOPE = 'marketing-metric-scope';
export const MARKETING_RD_SCOPE_RECORDS_READ = 'marketing-scope-records-read';
export const MARKETING_RD_SCOPE_RECORDS_WRITE = 'marketing-scope-records-write';
export const MARKETING_RD_SCOPE_FINANCE_READ = 'marketing-scope-finance-read';
export const MARKETING_RD_SCOPE_HANDOFF_COMMERCE_READ = 'marketing-scope-handoff-commerce-read';
export const MARKETING_RD_SCOPE_HANDOFF_COMMERCE_SALES = 'marketing-scope-handoff-commerce-sales';
export const MARKETING_RD_WORK_PENDING = 'marketing-work-pending';
export const MARKETING_RD_WORK_PENDING_PURCHASED = 'marketing-work-pending-purchased';
export const MARKETING_RD_EVIDENCE_CANDIDATE = 'marketing-evidence-candidate';
export const MARKETING_RD_EVIDENCE_EVENT = 'marketing-evidence-event';
export const MARKETING_RD_WORK_FILTER_TRUE_TRUE = 'marketing-work-filter-true-true';
export const MARKETING_RD_WORK_FILTER_TRUE_FALSE = 'marketing-work-filter-true-false';
export const MARKETING_RD_WORK_FILTER_FALSE_TRUE = 'marketing-work-filter-false-true';
export const MARKETING_RD_WORK_FILTER_FALSE_FALSE = 'marketing-work-filter-false-false';

/** Executive-evidence searchRows0 kinds shared with the Rust registry in
 * `native_read.rs`. Open variants serve the disabled/shadow source; enforced
 * variants serve the purchased-history wrapped source. Scope slots ride the
 * closed channels in bind order (query on assetId, event range/cursor epoch
 * as decimal text on commandId/operation/actorId, cursor name on campaignId,
 * cursor id on recordId, limit+1 on version). */
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_DEFAULT = 'marketing-evidence-search-candidate-open-default';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_CURSOR = 'marketing-evidence-search-candidate-open-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY = 'marketing-evidence-search-candidate-open-query';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY_CURSOR = 'marketing-evidence-search-candidate-open-query-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_DEFAULT = 'marketing-evidence-search-candidate-enforced-default';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_CURSOR = 'marketing-evidence-search-candidate-enforced-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY = 'marketing-evidence-search-candidate-enforced-query';
export const MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY_CURSOR = 'marketing-evidence-search-candidate-enforced-query-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_DEFAULT = 'marketing-evidence-search-event-open-default';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_CURSOR = 'marketing-evidence-search-event-open-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY = 'marketing-evidence-search-event-open-query';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY_CURSOR = 'marketing-evidence-search-event-open-query-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_DEFAULT = 'marketing-evidence-search-event-enforced-default';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_CURSOR = 'marketing-evidence-search-event-enforced-cursor';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY = 'marketing-evidence-search-event-enforced-query';
export const MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY_CURSOR = 'marketing-evidence-search-event-enforced-query-cursor';

/** Executive metric breakdown kinds shared with the Rust registry in
 * `native_read.rs` (mode x metric x collapsed label). Open variants serve the
 * plain candidate source; enforced variants serve the purchased-history
 * wrapped source. Engagement range bounds ride the honest fromMs/toMs
 * epoch-millisecond channels in bind order after the scope binds. */
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_STATUS = 'marketing-exec-metric-candidate-open-status';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_MONTH = 'marketing-exec-metric-candidate-open-month';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_BRANCH = 'marketing-exec-metric-candidate-open-branch';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_DEPARTMENT = 'marketing-exec-metric-candidate-open-department';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_STATUS = 'marketing-exec-metric-candidate-enforced-status';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_MONTH = 'marketing-exec-metric-candidate-enforced-month';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_BRANCH = 'marketing-exec-metric-candidate-enforced-branch';
export const MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_DEPARTMENT = 'marketing-exec-metric-candidate-enforced-department';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_STATUS = 'marketing-exec-metric-engagement-open-status';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_MONTH = 'marketing-exec-metric-engagement-open-month';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_BRANCH = 'marketing-exec-metric-engagement-open-branch';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_DEPARTMENT = 'marketing-exec-metric-engagement-open-department';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_STATUS = 'marketing-exec-metric-engagement-enforced-status';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_MONTH = 'marketing-exec-metric-engagement-enforced-month';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_BRANCH = 'marketing-exec-metric-engagement-enforced-branch';
export const MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_DEPARTMENT = 'marketing-exec-metric-engagement-enforced-department';

/** Fixed caller-unit lock kinds shared with the Rust lock registry. */
export const MARKETING_LK_ATTACHMENT_READ = 'marketing-lock-attachment-read';
export const MARKETING_LK_PACKAGE_OBLIGATION = 'marketing-lock-package-obligation';
export const MARKETING_LK_PUBLIC_FORM_READ = 'marketing-lock-public-form-read';
export const MARKETING_LK_PURCHASE = 'marketing-lock-purchase';
export const MARKETING_LK_FORM_CONTENT = 'marketing-lock-form-content';
export const MARKETING_LK_FORM_VERSIONED = 'marketing-lock-form-versioned';
export const MARKETING_LK_CRM_PURCHASE_SOURCE_READ = 'marketing-lock-crm-purchase-source-read';

/** Fixed owner guard kinds; the owner returns the exact boolean condition. */
export const MARKETING_GUARD_ATTACHMENT_ASSET_VERSION = 'marketing_guard_attachment_asset_version';
export const MARKETING_GUARD_ATTACHMENT_CAMPAIGN_VERSION = 'marketing_guard_attachment_campaign_version';
export const MARKETING_GUARD_FORM_CONTENT_EXISTS = 'marketing_guard_form_content_exists';
export const MARKETING_GUARD_MODULE_MEMBER_EXISTS = 'marketing_guard_module_member_exists';
export const MARKETING_GUARD_ATTACHMENT_REVIEWER = 'marketing_guard_attachment_reviewer';
export const MARKETING_GUARD_FILE_AUTHORITY = 'marketing_guard_file_authority';

/** Wire order mirrors the owner `BindField` registry. */
export type NativeMarketingReadScope = Readonly<{
  assetId?: string;
  companyId?: string;
  version?: number;
  campaignId?: string;
  commandId?: string;
  operation?: string;
  recordId?: string;
  actorId?: string;
  submissionKey?: string;
  assignmentId?: string;
  userId?: string;
  role?: string;
  /** Nullable scope node; null binds a PG `NULL`. */
  branchId?: string | null;
  /** Nullable scope node; null binds a PG `NULL`. */
  departmentId?: string | null;
  /** Purchased-work candidate ids as a JSON text array; non-empty by caller guard. */
  workIds?: string;
  /** Executive engagement range lower bound, epoch milliseconds. */
  fromMs?: number;
  /** Executive engagement range upper bound (exclusive), epoch milliseconds. */
  toMs?: number;
}>;

export type NativeMarketingPlan = Readonly<{
  kind: string;
  caller: string;
  sql: string;
  values: readonly (string | null)[];
}>;

const KINDS = new Set<string>([
  MARKETING_RD_ASSET_POINT,
  MARKETING_RD_ASSET_LIST,
  MARKETING_RD_FORM_SOURCE,
  MARKETING_RD_FORM_CONTENT_EXISTS,
  MARKETING_RD_FORM_CONTENT_ROW,
  MARKETING_RD_FORM_LOCK,
  MARKETING_RD_FORM_LOCK_VERSIONED,
  MARKETING_RD_CAMPAIGN_EXISTS,
  MARKETING_RD_CAMPAIGN_WITNESS,
  MARKETING_RD_CAMPAIGN_COST_WITNESS,
  MARKETING_RD_PACKAGE_OBLIGATIONS,
  MARKETING_RD_COMMAND_RECEIPT_PRIOR,
  MARKETING_RD_FORM_ASSET_ROW,
  MARKETING_RD_CANDIDATE_POINT,
  MARKETING_RD_ATTACHMENT_SOURCE_ASSET,
  MARKETING_RD_ATTACHMENT_SOURCE_CAMPAIGN,
  MARKETING_RD_SOURCE_EXISTS,
  MARKETING_RD_PUBLIC_SUBMISSION_RECEIPT_WITNESS,
  MARKETING_RD_FORM_IMAGE_FORM,
  MARKETING_RD_FORM_IMAGE_CONTENT,
  MARKETING_RD_FORM_IMAGE_RECEIPT,
  MARKETING_RD_ATTACHMENT_IMAGE_ASSET,
  MARKETING_RD_ATTACHMENT_IMAGE_CAMPAIGN,
  MARKETING_RD_ATTACHMENT_FACT_ASSET,
  MARKETING_RD_ATTACHMENT_FACT_CAMPAIGN,
  MARKETING_RD_MODULE_MEMBER_ALLOWED,
  MARKETING_RD_BRANCHES,
  MARKETING_RD_PURCHASE_SOURCE_ASSET,
  MARKETING_RD_PURCHASE_SOURCE_CANDIDATE,
  MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN,
  MARKETING_RD_PURCHASE_SOURCE_CAMPAIGN_COST,
  MARKETING_RD_RECORD_POINT,
  MARKETING_RD_ATTACHMENT_REVIEWER,
  MARKETING_RD_METRIC_SCOPE,
  MARKETING_RD_SCOPE_RECORDS_READ,
  MARKETING_RD_SCOPE_RECORDS_WRITE,
  MARKETING_RD_SCOPE_FINANCE_READ,
  MARKETING_RD_SCOPE_HANDOFF_COMMERCE_READ,
  MARKETING_RD_SCOPE_HANDOFF_COMMERCE_SALES,
  MARKETING_RD_WORK_PENDING,
  MARKETING_RD_WORK_PENDING_PURCHASED,
  MARKETING_RD_EVIDENCE_CANDIDATE,
  MARKETING_RD_EVIDENCE_EVENT,
  MARKETING_RD_WORK_FILTER_TRUE_TRUE,
  MARKETING_RD_WORK_FILTER_TRUE_FALSE,
  MARKETING_RD_WORK_FILTER_FALSE_TRUE,
  MARKETING_RD_WORK_FILTER_FALSE_FALSE,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_DEFAULT,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_OPEN_QUERY_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_DEFAULT,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY,
  MARKETING_RD_EVIDENCE_SEARCH_CANDIDATE_ENFORCED_QUERY_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_DEFAULT,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_OPEN_QUERY_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_DEFAULT,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_CURSOR,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY,
  MARKETING_RD_EVIDENCE_SEARCH_EVENT_ENFORCED_QUERY_CURSOR,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_STATUS,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_MONTH,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_BRANCH,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_OPEN_DEPARTMENT,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_STATUS,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_MONTH,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_BRANCH,
  MARKETING_RD_EXEC_METRIC_CANDIDATE_ENFORCED_DEPARTMENT,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_STATUS,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_MONTH,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_BRANCH,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_OPEN_DEPARTMENT,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_STATUS,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_MONTH,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_BRANCH,
  MARKETING_RD_EXEC_METRIC_ENGAGEMENT_ENFORCED_DEPARTMENT,
]);

const LOCK_KINDS = new Set<string>([
  MARKETING_LK_ATTACHMENT_READ,
  MARKETING_LK_PACKAGE_OBLIGATION,
  MARKETING_LK_PUBLIC_FORM_READ,
  MARKETING_LK_PURCHASE,
  MARKETING_LK_FORM_CONTENT,
  MARKETING_LK_FORM_VERSIONED,
  MARKETING_LK_CRM_PURCHASE_SOURCE_READ,
]);

const unavailable = (): never => {
  throw new ApiError(503, 'MARKETING_NATIVE_READ_UNAVAILABLE', 'The native Marketing read service is unavailable.');
};
const invalid = (): never => {
  throw new ApiError(503, 'MARKETING_NATIVE_READ_CONFIG_INVALID', 'The native Marketing read transport is misconfigured.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

/** Selector presence only; an absent configuration never probes the service. */
export function nativeMarketingReadConfigured(): boolean {
  return process.env.ERPX_NATIVE_MARKETING_READ_CONFIG !== undefined
    || process.env.ERPX_NATIVE_MARKETING_CONFIG !== undefined;
}

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_MARKETING_READ_CONFIG ?? process.env.ERPX_NATIVE_MARKETING_CONFIG;
  if (raw === undefined) return unavailable();
  let value: unknown;
  try { value = JSON.parse(raw); } catch { return invalid(); }
  if (!record(value) || typeof value.privateBaseUrl !== 'string' || !Array.isArray(value.holdings)) return invalid();
  if (typeof value.timeoutMs !== 'number' || !Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 250 || value.timeoutMs > 30_000) return invalid();
  let base: URL;
  try { base = new URL(value.privateBaseUrl); } catch { return invalid(); }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname) || !base.port ||
    reservedPorts.has(port) || (port >= 3200 && port <= 3299) || base.username || base.password ||
    value.privateBaseUrl !== base.origin
  ) return invalid();
  const holdings = value.holdings.map((item: unknown): Holding => {
    if (!record(item) || typeof item.origin !== 'string' || typeof item.holdingSlug !== 'string') return invalid();
    if (item.holdingId !== undefined && typeof item.holdingId !== 'string') return invalid();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return invalid(); }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password ||
        !/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug)) return invalid();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId as string | undefined };
  });
  if (holdings.length < 1 || holdings.length > 64) return invalid();
  return { base: base.origin, timeoutMs: value.timeoutMs, holdings };
}

/** Ask the owner to plan one exact registered read on the selected Holding. */
export async function nativeMarketingPlan(
  kind: string,
  scope: NativeMarketingReadScope = {},
): Promise<NativeMarketingPlan> {
  if (!KINDS.has(kind) && !LOCK_KINDS.has(kind)) {
    throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
  }
  if (scope.version !== undefined && !Number.isSafeInteger(scope.version)) {
    throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
  }
  if ((scope.fromMs !== undefined && !Number.isSafeInteger(scope.fromMs)) ||
      (scope.toMs !== undefined && !Number.isSafeInteger(scope.toMs))) {
    throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
  }
  for (const value of [scope.assetId, scope.companyId, scope.campaignId, scope.commandId, scope.operation, scope.recordId, scope.actorId, scope.submissionKey, scope.assignmentId, scope.userId, scope.role]) {
    if (value !== undefined && (value.length === 0 || value.length > 200)) {
      throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
    }
  }
  if (scope.workIds !== undefined && (scope.workIds.length === 0 || scope.workIds.length > 6000)) {
    throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
  }
  for (const value of [scope.branchId, scope.departmentId]) {
    if (value !== undefined && value !== null && (value.length === 0 || value.length > 200)) {
      throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
    }
  }
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'mkt-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(scope)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/marketing/read-plan`, config.base);
  let response: Response;
  try {
    const headers = new Headers({
      host: new URL(holding.origin).host,
      origin: holding.origin,
      'content-type': 'application/json',
      accept: 'application/json',
      'cache-control': 'no-cache',
      'idempotency-key': key,
    });
    if (scope.companyId) headers.set('x-erpx-context-company', scope.companyId);
    response = await fetch(url, {
      method: 'POST',
      headers,
      body: JSON.stringify({ kind, scope }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch { return unavailable(); }
  if (response.status !== 200) {
    const payload: unknown = await response.json().catch((): unknown => null);
    const err = record(payload) && record(payload.error) ? payload.error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(
        response.status,
        typeof err?.code === 'string' ? err.code : 'MARKETING_NATIVE_READ_FAILED',
        typeof err?.message === 'string' ? err.message : 'The native Marketing read was rejected.',
      );
    }
    return unavailable();
  }
  const payload: unknown = await response.json().catch((): unknown => null);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  if (!data || typeof data.kind !== 'string' || typeof data.caller !== 'string') return unavailable();
  const statement = record(data.statement) ? data.statement : undefined;
  if (!statement || typeof statement.sql !== 'string') return unavailable();
  const sql = statement.sql;
  // Guard the response without embedding owner query text in this transport.
  const shape = LOCK_KINDS.has(kind)
    ? /^\s*(?:[Ss][Ee][Ll][Ee][Cc][Tt]|[Ll][Oo][Cc][Kk]\s+[Tt][Aa][Bb][Ll][Ee])\s/
    : /^\s*[Ss][Ee][Ll][Ee][Cc][Tt]\s/;
  if (!shape.test(sql) || sql.length > 64 * 1024) return unavailable();
  const values = statement.values;
  if (!Array.isArray(values) || values.length !== sql.split('?').length - 1) return unavailable();
  if (!values.every((v) => v === null || typeof v === 'string')) return unavailable();
  return {
    kind: data.kind,
    caller: data.caller,
    sql,
    values: values as readonly (string | null)[],
  };
}

export type NativeMarketingGuardPlan = Readonly<{
  kind: string;
  caller: string;
  condition: string;
  binds: number;
}>;

const GUARD_KINDS = new Set<string>([
  MARKETING_GUARD_ATTACHMENT_ASSET_VERSION,
  MARKETING_GUARD_ATTACHMENT_CAMPAIGN_VERSION,
  MARKETING_GUARD_FORM_CONTENT_EXISTS,
  MARKETING_GUARD_MODULE_MEMBER_EXISTS,
  MARKETING_GUARD_ATTACHMENT_REVIEWER,
  MARKETING_GUARD_FILE_AUTHORITY,
]);

/** Ask the owner for one fixed guard condition and validate its shape. */
export async function nativeMarketingGuardPlan(kind: string): Promise<NativeMarketingGuardPlan> {
  if (!GUARD_KINDS.has(kind)) {
    throw new ApiError(503, 'MARKETING_GUARD_PLAN_INVALID', 'Review the Marketing owner guard plan.');
  }
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'mkt-guard-' + createHash('sha256').update(kind).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/marketing/read-plan`, config.base);
  let response: Response;
  try {
    response = await fetch(url, {
      method: 'POST',
      headers: new Headers({
        host: new URL(holding.origin).host,
        origin: holding.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
      }),
      body: JSON.stringify({ kind }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch { return unavailable(); }
  if (response.status !== 200) {
    const payload: unknown = await response.json().catch((): unknown => null);
    const err = record(payload) && record(payload.error) ? payload.error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(
        response.status,
        typeof err?.code === 'string' ? err.code : 'MARKETING_NATIVE_GUARD_FAILED',
        typeof err?.message === 'string' ? err.message : 'The native Marketing guard was rejected.',
      );
    }
    return unavailable();
  }
  const payload: unknown = await response.json().catch((): unknown => null);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  if (!data || typeof data.kind !== 'string' || typeof data.caller !== 'string') return unavailable();
  const condition = data.condition;
  if (
    typeof condition !== 'string' ||
    !/^\s*(?:NOT\s+)?(?:EXISTS\s*\(|\()/.test(condition) ||
    condition.length > 64 * 1024 ||
    typeof data.binds !== 'number' ||
    !Number.isSafeInteger(data.binds) ||
    data.binds !== condition.split('?').length - 1
  ) return unavailable();
  return { kind: data.kind, caller: data.caller, condition, binds: data.binds };
}

/** Plan one fixed owner lock and bind it to the caller's open unit. */
export async function nativeMarketingLock(
  kind: string,
  scope: NativeMarketingReadScope,
  db: SqlDatabase,
): Promise<SqlStatement> {
  if (!LOCK_KINDS.has(kind)) {
    throw new ApiError(503, 'MARKETING_READ_PLAN_INVALID', 'Review the Marketing owner read plan.');
  }
  const planned = await nativeMarketingPlan(kind, scope);
  return nativeStatement(db, planned);
}

/** Plan on the owner, then execute on the caller's open unit. */
export async function nativeMarketingReadAll<T>(
  kind: string,
  scope: NativeMarketingReadScope,
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await nativeMarketingPlan(kind, scope);
  const results = await executeNativeBatch<T>(db, [planned]);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

export async function nativeMarketingReadFirst<T>(
  kind: string,
  scope: NativeMarketingReadScope,
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeMarketingReadAll<T>(kind, scope, db);
  return result.results[0] ?? null;
}

/** Fixed owner caller-unit write statement kinds; the owner returns the exact
 * statement and its bind count, and the caller runs it on its own open unit
 * only when its deferred batch boundary executes the returned descriptor. */
export const MARKETING_ATTACHMENT_ASSET_VERSION_STEP = 'marketing_attachment_asset_version_step';
export const MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP = 'marketing_attachment_campaign_version_step';

const STATEMENT_KINDS = new Set<string>([
  MARKETING_ATTACHMENT_ASSET_VERSION_STEP,
  MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP,
]);

export type NativeMarketingStatementPlan = Readonly<{
  kind: string;
  caller: string;
  sql: string;
  binds: number;
}>;

/** Ask the owner for one fixed write statement and validate its shape. */
export async function nativeMarketingStatementPlan(kind: string): Promise<NativeMarketingStatementPlan> {
  if (!STATEMENT_KINDS.has(kind)) {
    throw new ApiError(503, 'MARKETING_STATEMENT_PLAN_INVALID', 'Review the Marketing owner statement plan.');
  }
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = 'mkt-stmt-' + createHash('sha256').update(kind).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/marketing/read-plan`, config.base);
  let response: Response;
  try {
    response = await fetch(url, {
      method: 'POST',
      headers: new Headers({
        host: new URL(holding.origin).host,
        origin: holding.origin,
        'content-type': 'application/json',
        accept: 'application/json',
        'cache-control': 'no-cache',
        'idempotency-key': key,
      }),
      body: JSON.stringify({ kind }),
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch { return unavailable(); }
  if (response.status !== 200) {
    const payload: unknown = await response.json().catch((): unknown => null);
    const err = record(payload) && record(payload.error) ? payload.error : undefined;
    if (response.status >= 400 && response.status < 500) {
      throw new ApiError(
        response.status,
        typeof err?.code === 'string' ? err.code : 'MARKETING_NATIVE_STATEMENT_FAILED',
        typeof err?.message === 'string' ? err.message : 'The native Marketing statement was rejected.',
      );
    }
    return unavailable();
  }
  const payload: unknown = await response.json().catch((): unknown => null);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  if (!data || data.kind !== kind || typeof data.caller !== 'string') return unavailable();
  const sql = data.sql;
  if (
    typeof sql !== 'string' ||
    !/^\s*[Uu][Pp][Dd][Aa][Tt][Ee]\s+\w+\s+[Ss][Ee][Tt]\s/.test(sql) ||
    sql.includes(';') ||
    sql.length > 64 * 1024 ||
    typeof data.binds !== 'number' ||
    !Number.isSafeInteger(data.binds) ||
    data.binds !== sql.split('?').length - 1
  ) return unavailable();
  return { kind: data.kind, caller: data.caller, sql, binds: data.binds };
}

export type NativeMarketingStatementContext = Readonly<{
  holdingId?: string;
  db?: SqlDatabase;
  companyId?: string;
  key?: string;
  now?: number;
}>;

export type NativeMarketingStatement = SqlStatement & {
  readonly __nativeWrite: true;
  withContext(context: NativeMarketingStatementContext): NativeMarketingStatement;
};

/**
 * One fixed owner-planned caller-unit write, returned synchronously like the
 * native guard descriptor: no plan fetch and no execution happen until the
 * caller's batch boundary runs the descriptor on its open unit.
 */
export function nativeMarketingStatement(
  db: SqlDatabase,
  kind: string,
  values: readonly unknown[],
): NativeMarketingStatement {
  const bound = [...values];
  let context: NativeMarketingStatementContext = {};
  const run = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const plan = await nativeMarketingStatementPlan(kind);
    if (plan.binds !== bound.length) {
      throw new ApiError(503, 'MARKETING_NATIVE_STATEMENT_INVALID', 'The native Marketing statement plan is invalid.');
    }
    return nativeStatement(context.db ?? db, { sql: plan.sql, values: bound }).run();
  };
  const statement: NativeMarketingStatement = {
    __nativeWrite: true,
    withContext(next) { context = { ...context, ...next }; return statement; },
    bind(...extra) { bound.push(...extra); return statement; },
    async first<T = Record<string, unknown>>() { await run(); return null as T | null; },
    async all<T = Record<string, unknown>>() {
      const result = await run();
      return { results: result.results as T[], success: true, meta: result.meta };
    },
    async run<T = Record<string, unknown>>() { return await run() as SqlResult<T>; },
    async raw<T = unknown[]>() { await run(); return [] as T[]; },
  };
  return statement;
}
