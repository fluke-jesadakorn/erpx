import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { assertionPlan } from '@erpx/workflow-server/public/command-assertions';
import { nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the mounted Customer Authority `command-plan`
 * read route on the customer-access router. The owner plans the exact fixed
 * statement for a registered read kind; this bridge emits no SQL, accepts no
 * SQL from a caller, and executes the returned statement on the caller's
 * already-open unit. Read kinds carry no receipt/audit/outbox ledger. Missing
 * configuration or any configured failure fails closed with no TS fallback.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[]; portalHoldingSlug?: string }>;

export const CA_RD_SALES_REVIEW_COUNTS = 'customer_authority_rd_sales_review_counts';
export const CA_RD_IDENTITY_CHANGE_HISTORY = 'customer_authority_rd_identity_change_history';
export const CA_RD_DUPLICATE_REVIEW_HISTORY = 'customer_authority_rd_duplicate_review_history';
export const CA_RD_ACCESS_EVENTS = 'customer_authority_rd_access_events';
export const CA_RD_ACCESS_READS = 'customer_authority_rd_access_reads';
export const CA_RD_ACCESS_IDENTITIES = 'customer_authority_rd_access_identities';
export const CA_RD_DUPLICATE_REVIEWS_PENDING = 'customer_authority_rd_duplicate_reviews_pending';
export const CA_RD_IDENTITY_CHANGE_EVENTS_MONTH = 'customer_authority_rd_identity_change_events_month';
export const CA_RD_IDENTITY_CHANGE_EVENTS_ACTION = 'customer_authority_rd_identity_change_events_action';
export const CA_RD_ACCESS_SOURCES = 'customer_authority_rd_access_sources';
export const CA_RD_ACCESS_BINDING = 'customer_authority_rd_access_binding';
export const CA_RD_ACCESS_ROWS = 'customer_authority_rd_access_rows';
export const CA_RD_IDENTITY_CHANGE_ROWS = 'customer_authority_rd_identity_change_rows';
export const CA_RD_DUPLICATE_REVIEW_ROWS = 'customer_authority_rd_duplicate_review_rows';
export const CA_RD_PACKAGE_OBLIGATION_FACTS = 'customer_authority_rd_package_obligation_facts';

/** Registered executive evidence reads. Optional query/cursor values are SQL
 * NULLs in the fixed owner statements, so callers pass them positionally. */
export const CA_RD_EXEC_DUPLICATE_SEARCH = 'customer_authority_rd_exec_duplicate_search';
export const CA_RD_EXEC_DUPLICATE_READ = 'customer_authority_rd_exec_duplicate_read';
export const CA_RD_EXEC_IDENTITY_SEARCH = 'customer_authority_rd_exec_identity_search';
export const CA_RD_EXEC_IDENTITY_READ = 'customer_authority_rd_exec_identity_read';

/** Registered portal release/projection reads. The projection core binds the
 * caller's email, user id and installed-support flag. */
export const CA_RD_PORTAL_RELEASE_ALLOWED = 'customer_authority_rd_portal_release_allowed';
export const CA_RD_PORTAL_PROJECTION_CORE = 'customer_authority_rd_portal_projection_core';
export const CA_RD_PORTAL_PROJECTION_CURRENT = 'customer_authority_rd_portal_projection_current';

/** Registered portal support/binding read kinds. The owner Rust registry owns
 * their SQL; the `customer-access/command-plan` route plans them for the caller
 * to execute on its own open unit. No TypeScript SQL mirror is kept. */
export const CA_RD_PORTAL_INSTALLED = 'portal-support.installed';
export const CA_RD_PORTAL_LATEST_RESPONSE = 'portal-support.latest-response';
export const CA_RD_PORTAL_REQUEST_SOURCE = 'portal-support.request-source';
export const CA_RD_PORTAL_THREADS = 'portal-support.threads';
export const CA_RD_PORTAL_REQUEST_ID = 'portal-support.request-id';
export const CA_RD_PORTAL_STAFF_BINDING = 'portal-support.staff-binding';
export const CA_RD_PORTAL_BINDING_LOCK = 'portal-binding.lock';
export const CA_RD_PORTAL_IDENTITY_EXISTS = 'portal-binding.identity-exists';

/** Registered portal purchase/binding read kinds. Their fixed SQL lives in the
 * owner Rust registry; callers pass only a kind and positional values. */
export const CA_RD_PORTAL_PURCHASE_WITNESS_STAFF = 'customer_authority_rd_portal_purchase_witness_staff';
export const CA_RD_PORTAL_PURCHASE_WITNESS_EXTERNAL = 'customer_authority_rd_portal_purchase_witness_external';
export const CA_RD_PORTAL_ATTACHMENT_WITNESS = 'customer_authority_rd_portal_attachment_witness';
export const CA_RD_PORTAL_ATTACHMENT_STAFF_AUTHORITY = 'customer_authority_rd_portal_attachment_staff_authority';
export const CA_RD_PORTAL_PURCHASE_SOURCE = 'customer_authority_rd_portal_purchase_source';
export const CA_RD_PORTAL_BINDING_SCOPE = 'customer_authority_rd_portal_binding_scope';
export const CA_RD_PORTAL_BINDING_FACTS_STAFF = 'customer_authority_rd_portal_binding_facts_staff';
export const CA_RD_PORTAL_BINDING_FACTS_EXTERNAL = 'customer_authority_rd_portal_binding_facts_external';
export const CA_RD_PORTAL_IDENTITY_CURRENT = 'customer_authority_rd_portal_identity_current';
export const CA_RD_PORTAL_PURCHASE_HISTORY = 'customer_authority_rd_portal_purchase_history';
export const CA_RD_PORTAL_PURCHASE_SETTLE_EXISTING = 'customer_authority_rd_portal_purchase_settle_existing';
export const CA_RD_PORTAL_PURCHASE_NEW_WORK = 'customer_authority_rd_portal_purchase_new_work';
export const CA_RD_PORTAL_WITHDRAW_LINK = 'customer_authority_rd_portal_withdraw_link';

/** Registered portal file command guards. The owner plans the fixed scalar
 * condition; the caller passes it to the unchanged Workflow assertion path on
 * its own open unit. No guard SQL is composed in TypeScript. */
export const CA_GD_PORTAL_FILE_SOURCE_STAFF = 'customer_authority_gd_portal_file_source_staff';
export const CA_GD_PORTAL_FILE_SOURCE_EXTERNAL = 'customer_authority_gd_portal_file_source_external';
export const CA_GD_PORTAL_FILE_STAFF_AUTHORITY = 'customer_authority_gd_portal_file_staff_authority';
export const CA_GD_PORTAL_FILE_RELEASE = 'customer_authority_gd_portal_file_release';
export const CA_GD_PORTAL_BINDING_VERSION = 'customer_authority_gd_portal_binding_version';

/** An exact owner-planned statement: native SQL and its positional values. */
export type OwnerReadStatement = Readonly<{ sql: string; values: readonly unknown[] }>;

const unavailable = (): never => {
  throw new ApiError(503, 'CUSTOMER_AUTHORITY_NATIVE_READ_UNAVAILABLE', 'The native Customer Authority read service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_CUSTOMER_AUTHORITY_READ_CONFIG;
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
        typeof item.companyId !== 'string') return unavailable();
    let origin: URL;
    try { origin = new URL(item.origin); } catch { return unavailable(); }
    if (origin.protocol !== 'https:' || origin.username || origin.password || item.origin !== origin.origin) return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, companyId: item.companyId };
  });
  let portalHoldingSlug: string | undefined;
  if (value.portalHoldingSlug !== undefined) {
    if (
      typeof value.portalHoldingSlug !== 'string' ||
      !/^[a-z0-9][a-z0-9_-]{0,127}$/.test(value.portalHoldingSlug) ||
      !holdings.some(h => h.holdingSlug === value.portalHoldingSlug)
    ) return unavailable();
    portalHoldingSlug = value.portalHoldingSlug;
  }
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings, portalHoldingSlug };
}

/** Plan one owner read without executing it. The returned statement is the
 * exact native literal and its positional values; the caller prepares and
 * executes it on its own already-open unit. Consumers that also need the SQL
 * text (for example executive source drill-down) use this instead of keeping
 * a TypeScript mirror. */
async function plan(
  kind: string,
  values: readonly unknown[],
  config: Settings,
  holding: Holding,
): Promise<OwnerReadStatement> {
  const key = 'ca-read-' + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(values)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/customer-access/command-plan`, config.privateBaseUrl);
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
      throw new ApiError(response.status, err?.code ?? 'CUSTOMER_AUTHORITY_NATIVE_READ_FAILED', err?.message ?? 'The native Customer Authority read was rejected.');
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

/** Plan one owner read for a caller's holding slug. */
export async function nativeOwnerReadStatement(
  kind: string,
  values: readonly unknown[],
  holdingSlug: string,
): Promise<OwnerReadStatement> {
  const config = configuration();
  const holding = config.holdings.find(h => h.holdingSlug === holdingSlug);
  if (!holding) return unavailable();
  return plan(kind, values, config, holding);
}

/** Plan one owner read for a caller that carries only its Company (package
 * settlement and other non-WorkContext units). Ambiguous or unknown Company
 * configuration fails closed; the caller never chooses a holding or SQL. */
export async function nativeCompanyReadStatement(
  kind: string,
  values: readonly unknown[],
  companyId: string,
): Promise<OwnerReadStatement> {
  const config = configuration();
  const holdings = config.holdings.filter(h => h.companyId === companyId);
  if (holdings.length !== 1) return unavailable();
  return plan(kind, values, config, holdings[0]);
}

/** Plan one owner guard condition and hand it to the unchanged Workflow
 * assertion path on the caller's open unit. The condition is selected by the
 * Rust allow-list; this bridge accepts no SQL from a caller and keeps no
 * TypeScript guard mirror. */
export async function nativeOwnerGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
  holdingSlug: string,
): Promise<SqlStatement> {
  const statement = await nativeOwnerReadStatement(kind, values, holdingSlug);
  return assertionPlan(db, key, step, statement);
}

type GuardContext = Readonly<{ holdingId?: string; db?: SqlDatabase; key?: string; companyId?: string; now?: number }>;

/** One portal-scoped owner guard descriptor. Planning and the unchanged
 * Workflow assertion run at batch time on the caller's own unit, so this
 * synchronous effect composes no guard SQL in TypeScript and keeps the
 * caller's locks in place. The portal read config selects the holding and
 * fails closed when it is ambiguous. Caller-unit flushes supply
 * `{holdingId, companyId, db, key, now}` through withContext; forward it
 * merged with the creation defaults to the Workflow assertion so it executes
 * on that unit. Without a caller context the inner descriptor is left
 * untouched, preserving the prior fallback exactly. */
export function nativePortalGuard(
  kind: string,
  key: string,
  step: string,
  values: readonly unknown[],
  db: SqlDatabase,
): SqlStatement {
  let context: GuardContext | undefined;
  const bound = [...values];
  const execute = async (): Promise<SqlResult<Record<string, unknown>>> => {
    const planned = await nativePortalReadStatement(kind, bound);
    const guard = assertionPlan(context?.db ?? db, context?.key ?? key, step, planned);
    if (!context) return guard.run();
    return guard.withContext({
      ...context,
      db: context.db ?? db,
      key: context.key ?? key,
      now: context.now ?? Date.now(),
    }).run();
  };
  const descriptor = {
    __nativeWrite: true as const,
    __nativeGuard: true as const,
    withContext(next: GuardContext) { context = { ...context, ...next }; return descriptor; },
    bind(...extra: unknown[]) { bound.push(...extra); return descriptor; },
    run() { return execute(); },
    async first<T = Record<string, unknown>>(): Promise<T | null> { await execute(); return null; },
    async all<T = Record<string, unknown>>(): Promise<SqlResult<T>> { return (await execute()) as unknown as SqlResult<T>; },
    async raw<T = unknown[]>(): Promise<T[]> { return [] as T[]; },
  };
  return descriptor as unknown as SqlStatement;
}

/** Plan a portal read for a caller that only holds a holding-scoped unit and
 * never carries a WorkContext (the installed probe and binding fence). The
 * native read config designates the portal holding; a single configured
 * holding is used otherwise. Ambiguity or a bad designation fails closed, so
 * no caller can pick a holding or fall back to TypeScript SQL. */
export async function nativePortalReadStatement(
  kind: string,
  values: readonly unknown[],
): Promise<OwnerReadStatement> {
  const config = configuration();
  const holdingSlug = config.portalHoldingSlug
    ?? (config.holdings.length === 1 ? config.holdings[0].holdingSlug : undefined);
  if (!holdingSlug) return unavailable();
  return nativeOwnerReadStatement(kind, values, holdingSlug);
}

/** Bind one owner-planned statement on the caller's open unit. One prepare
 * site keeps the transport's SQL evidence auditable while every read kind
 * shares the same caller-unit execution path. */
function execute(statement: OwnerReadStatement, db: SqlDatabase) {
  return nativeStatement(db, statement);
}

/** Execute one already-planned owner statement on the caller's open unit.
 * Shared by the read and write transports so only this file carries SQL
 * execution evidence; callers pass the allow-listed statement they received. */
export function nativeOwnerExecute(statement: OwnerReadStatement, db: SqlDatabase) {
  return execute(statement, db);
}

/** Plan one owner read and execute it on the caller's open unit. */
export async function nativeOwnerReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  holdingSlug: string,
): Promise<SqlResult<T>> {
  return execute(await nativeOwnerReadStatement(kind, values, holdingSlug), db).all<T>();
}

/** Company-scoped read for callers without a WorkContext/holding slug. */
export async function nativeCompanyReadAll<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  companyId: string,
): Promise<SqlResult<T>> {
  return execute(await nativeCompanyReadStatement(kind, values, companyId), db).all<T>();
}

/** Plan one owner read and return its first row (or one named column) on the
 * caller's open unit. Used by point reads that previously prepared SQL inline. */
export async function nativeOwnerReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  holdingSlug: string,
  column?: string,
): Promise<T | null> {
  return execute(await nativeOwnerReadStatement(kind, values, holdingSlug), db).first<T>(column);
}

/** Portal-scoped point read for callers that hold only a holding-scoped unit. */
export async function nativePortalReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  db: SqlDatabase,
  column?: string,
): Promise<T | null> {
  return execute(await nativePortalReadStatement(kind, values), db).first<T>(column);
}
