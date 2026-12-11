import 'server-only';
import { createHash } from 'node:crypto';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { executeNativeBatch, nativeStatement } from '@erpx/platform-runtime-server/public/native-plan';
import type { SqlDatabase, SqlResult, SqlStatement } from '@erpx/platform-runtime-server/public/runtime/types';

/**
 * Strict owner transport for the native Assets `read-plan` route.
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

export const ASSETS_RD_FS_ASSET_SOURCE_ROWS = 'field-service-asset-source-rows';
export const ASSETS_RD_FS_ASSET_ATTACHMENT_IMAGE = 'field-service-asset-attachment-image';
export const ASSETS_RD_PKG_ASSET_SOURCES = 'package-asset-sources';
export const ASSETS_RD_PKG_LINKS = 'package-finance-links';
export const ASSETS_RD_OBLIGATIONS_BASE = 'package-obligations-base';
export const ASSETS_RD_OBLIGATIONS_PREVENTIVE = 'package-obligations-preventive';
export const ASSETS_RD_OBLIGATIONS_PARTS = 'package-obligations-parts';
export const ASSETS_RD_PACKAGE_CLOCK = 'package-clock-now-ms';
export const ASSETS_RD_ATTACHMENT_DESCRIPTOR = 'asset-attachment-descriptor';
export const ASSETS_RD_FINANCIAL_PHYSICAL_SOURCE = 'asset-financial-physical-source';
export const ASSETS_RD_FINANCIAL_PHYSICAL_LINKS = 'asset-financial-physical-links';
export const ASSETS_RD_METRIC_PERMISSION = 'asset-metric-permission';
export const ASSETS_RD_PURCHASE_PERMISSION_READ = 'asset-purchase-permission-read';
export const ASSETS_RD_PURCHASE_PERMISSION_WRITE = 'asset-purchase-permission-write';
export const ASSETS_RD_ASSET_EXISTS = 'asset-source-exists';
export const ASSETS_RD_WORK_EXISTS = 'maintenance-work-source-exists';
export const ASSETS_RD_PLAN_EXISTS = 'maintenance-plan-source-exists';
export const ASSETS_RD_RECORD_ASSET_SOURCE = 'asset-record-source-read';
export const ASSETS_RD_RECORD_WORK_SOURCE = 'maintenance-work-record-source-read';
export const ASSETS_RD_RECORD_PLAN_SOURCE = 'maintenance-plan-record-source-read';
export const ASSETS_RD_OWNER_SOURCE = 'asset-owner-source';
export const ASSETS_RD_OWNER_FILE_SOURCE = 'asset-owner-file-source';
export const ASSETS_RD_WORK_OWNER_SOURCE = 'maintenance-work-owner-source';
export const ASSETS_RD_WORK_OWNER_FILE_SOURCE = 'maintenance-work-owner-file-source';
export const ASSETS_RD_PLAN_OWNER_SOURCE = 'maintenance-plan-owner-source';
export const ASSETS_RD_PLAN_OWNER_FILE_SOURCE = 'maintenance-plan-owner-file-source';
/** Executive metric breakdown kinds shared with the Rust registry in
 * `native_read.rs` (mode x collapsed label). Active-assets and
 * asset-condition-location share the in-service branch; the retirements
 * RETIRED label serves the department breakdown and every other unhandled
 * breakdown. Retirements range bounds ride fromMs/toMs epoch milliseconds. */
export const ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEFAULT = 'asset-exec-metric-in-service-open-default';
export const ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_BRANCH = 'asset-exec-metric-in-service-open-branch';
export const ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEPARTMENT = 'asset-exec-metric-in-service-open-department';
export const ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEFAULT = 'asset-exec-metric-in-service-enforced-default';
export const ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_BRANCH = 'asset-exec-metric-in-service-enforced-branch';
export const ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEPARTMENT = 'asset-exec-metric-in-service-enforced-department';
export const ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_DEFAULT = 'asset-exec-metric-retirements-open-default';
export const ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_BRANCH = 'asset-exec-metric-retirements-open-branch';
export const ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_RETIRED = 'asset-exec-metric-retirements-open-retired';
export const ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_DEFAULT = 'asset-exec-metric-retirements-enforced-default';
export const ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_BRANCH = 'asset-exec-metric-retirements-enforced-branch';
export const ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_RETIRED = 'asset-exec-metric-retirements-enforced-retired';
/** Private attachment actor-current probe kinds (authority x HR appointment).
 * Nullable version/revision/epoch channels bind SQL NULL when absent behind
 * their guards; revision is required on the authority variants. */
export const ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_BASE = 'asset-attachment-actor-current-base';
export const ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_AUTHORITY = 'asset-attachment-actor-current-authority';
export const ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_HR = 'asset-attachment-actor-current-hr';
export const ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_AUTHORITY_HR = 'asset-attachment-actor-current-authority-hr';
export const ASSETS_GD_FILE_AUTHORITY = 'asset-file-authority-guard';
export const ASSETS_GD_OWNER_SOURCE = 'asset-owner-source-guard';
export const ASSETS_GD_OWNER_FILE_SOURCE = 'asset-owner-file-source-guard';
export const ASSETS_GD_WORK_OWNER_SOURCE = 'maintenance-work-owner-source-guard';
export const ASSETS_GD_WORK_OWNER_FILE_SOURCE = 'maintenance-work-owner-file-source-guard';
export const ASSETS_GD_PLAN_OWNER_SOURCE = 'maintenance-plan-owner-source-guard';
export const ASSETS_GD_PLAN_OWNER_FILE_SOURCE = 'maintenance-plan-owner-file-source-guard';
export const ASSETS_LK_ASSIGNMENT = 'asset-lock-assignment';
export const ASSETS_LK_ATTACHMENT_READ = 'asset-lock-attachment-read';
export const ASSETS_LK_PACKAGE_OBLIGATION = 'asset-lock-package-obligation';
export const ASSETS_LK_PURCHASE = 'asset-lock-purchase';
export const ASSETS_LK_FINANCE_ASSET = 'asset-lock-finance-asset';

/** Wire order mirrors the owner `BindField` registry. */
export type NativeAssetsReadScope = Readonly<{
  assetId?: string;
  companyId?: string;
  /** `packageId === 'assets'`; bound as a PG boolean. */
  isBase?: boolean;
  targetId?: string;
  assignmentId?: string;
  userId?: string;
  role?: string;
  branchId?: string | null;
  departmentId?: string | null;
  financeAssetId?: string;
  witness?: string;
  /** Executive retirements range lower bound, epoch milliseconds. */
  fromMs?: number;
  /** Executive retirements range upper bound (exclusive), epoch milliseconds. */
  toMs?: number;
  /** Optional assignment version; absent binds SQL `NULL` behind its guard. */
  assignmentVersion?: number;
  /** Optional role revision; absent binds SQL `NULL` behind its guard. */
  roleRevision?: number;
  /** Optional work-context session id; absent binds SQL `NULL`. */
  sessionId?: string;
  /** Optional identity version; absent binds SQL `NULL` behind its guard. */
  identityVersion?: number;
  /** Optional emergency expiry, epoch milliseconds; absent binds SQL `NULL`. */
  emergencyUntil?: number;
  /** Current work-context revision; required on authority variants. */
  revision?: number;
  /** Optional HR appointment version; absent binds SQL `NULL`. */
  hrAppointmentVersion?: number;
}>;

export type NativeAssetsPlan = Readonly<{
  kind: string;
  caller: string;
  sql: string;
  values: readonly (string | null)[];
}>;

const KINDS = new Set<string>([
  ASSETS_RD_FS_ASSET_SOURCE_ROWS,
  ASSETS_RD_FS_ASSET_ATTACHMENT_IMAGE,
  ASSETS_RD_PKG_ASSET_SOURCES,
  ASSETS_RD_PKG_LINKS,
  ASSETS_RD_OBLIGATIONS_BASE,
  ASSETS_RD_OBLIGATIONS_PREVENTIVE,
  ASSETS_RD_OBLIGATIONS_PARTS,
  ASSETS_RD_PACKAGE_CLOCK,
  ASSETS_RD_ATTACHMENT_DESCRIPTOR,
  ASSETS_RD_FINANCIAL_PHYSICAL_SOURCE,
  ASSETS_RD_FINANCIAL_PHYSICAL_LINKS,
  ASSETS_RD_METRIC_PERMISSION,
  ASSETS_RD_PURCHASE_PERMISSION_READ,
  ASSETS_RD_PURCHASE_PERMISSION_WRITE,
  ASSETS_RD_ASSET_EXISTS,
  ASSETS_RD_WORK_EXISTS,
  ASSETS_RD_PLAN_EXISTS,
  ASSETS_RD_RECORD_ASSET_SOURCE,
  ASSETS_RD_RECORD_WORK_SOURCE,
  ASSETS_RD_RECORD_PLAN_SOURCE,
  ASSETS_RD_OWNER_SOURCE,
  ASSETS_RD_OWNER_FILE_SOURCE,
  ASSETS_RD_WORK_OWNER_SOURCE,
  ASSETS_RD_WORK_OWNER_FILE_SOURCE,
  ASSETS_RD_PLAN_OWNER_SOURCE,
  ASSETS_RD_PLAN_OWNER_FILE_SOURCE,
  ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEFAULT,
  ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_BRANCH,
  ASSETS_RD_EXEC_METRIC_IN_SERVICE_OPEN_DEPARTMENT,
  ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEFAULT,
  ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_BRANCH,
  ASSETS_RD_EXEC_METRIC_IN_SERVICE_ENFORCED_DEPARTMENT,
  ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_DEFAULT,
  ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_BRANCH,
  ASSETS_RD_EXEC_METRIC_RETIREMENTS_OPEN_RETIRED,
  ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_DEFAULT,
  ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_BRANCH,
  ASSETS_RD_EXEC_METRIC_RETIREMENTS_ENFORCED_RETIRED,
  ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_BASE,
  ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_AUTHORITY,
  ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_HR,
  ASSETS_RD_ATTACHMENT_ACTOR_CURRENT_AUTHORITY_HR,
]);
const GUARDS = new Set<string>([
  ASSETS_GD_FILE_AUTHORITY,
  ASSETS_GD_OWNER_SOURCE,
  ASSETS_GD_OWNER_FILE_SOURCE,
  ASSETS_GD_WORK_OWNER_SOURCE,
  ASSETS_GD_WORK_OWNER_FILE_SOURCE,
  ASSETS_GD_PLAN_OWNER_SOURCE,
  ASSETS_GD_PLAN_OWNER_FILE_SOURCE,
]);
const LOCKS = new Set<string>([
  ASSETS_LK_ASSIGNMENT,
  ASSETS_LK_ATTACHMENT_READ,
  ASSETS_LK_PACKAGE_OBLIGATION,
  ASSETS_LK_PURCHASE,
  ASSETS_LK_FINANCE_ASSET,
]);
const SCOPE_FIELDS = [
  'assetId', 'companyId', 'targetId', 'assignmentId', 'userId', 'role',
  'branchId', 'departmentId', 'financeAssetId', 'witness', 'sessionId',
] as const;

const unavailable = (): never => {
  throw new ApiError(503, 'ASSETS_NATIVE_READ_UNAVAILABLE', 'The native Assets read service is unavailable.');
};
const invalid = (): never => {
  throw new ApiError(503, 'ASSETS_NATIVE_READ_CONFIG_INVALID', 'The native Assets read transport is misconfigured.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

/** Selector presence only; an absent configuration never probes the service. */
export function nativeAssetsReadConfigured(): boolean {
  return process.env.ERPX_NATIVE_ASSETS_READ_CONFIG !== undefined
    || process.env.ERPX_NATIVE_ASSETS_CONFIG !== undefined;
}

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_ASSETS_READ_CONFIG ?? process.env.ERPX_NATIVE_ASSETS_CONFIG;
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

type Route = 'read' | 'guard' | 'lock';
const ROUTES: Record<Route, Readonly<{
  path: string;
  kinds: ReadonlySet<string>;
  sql: (sql: string) => boolean;
}>> = {
  read: { path: 'read-plan', kinds: KINDS, sql: sql => /^\s*(?:SELECT|WITH)\s/.test(sql) },
  guard: { path: 'guard-plan', kinds: GUARDS, sql: sql => /^\s*(?:\(|EXISTS\s*\()/.test(sql) },
  lock: { path: 'lock-plan', kinds: LOCKS, sql: sql => /^\s*(?:SELECT|LOCK\s+TABLE)\s/.test(sql) },
};

function planScopeValid(scope: NativeAssetsReadScope): boolean {
  if (scope.isBase !== undefined && typeof scope.isBase !== 'boolean') return false;
  for (const value of [scope.fromMs, scope.toMs, scope.assignmentVersion, scope.roleRevision, scope.identityVersion, scope.emergencyUntil, scope.revision, scope.hrAppointmentVersion]) {
    if (value !== undefined && !Number.isSafeInteger(value)) return false;
  }
  for (const field of SCOPE_FIELDS) {
    const value = scope[field];
    if (value === undefined) continue;
    if (field === 'branchId' || field === 'departmentId') {
      if (value !== null && (typeof value !== 'string' || value.length === 0 || value.length > 200)) return false;
      continue;
    }
    if (typeof value !== 'string' || value.length === 0 || value.length > 200) return false;
  }
  return true;
}

async function planRoute(route: Route, kind: string, scope: NativeAssetsReadScope): Promise<NativeAssetsPlan> {
  const selected = ROUTES[route];
  if (!selected.kinds.has(kind) || !planScopeValid(scope)) {
    throw new ApiError(503, 'ASSETS_READ_PLAN_INVALID', 'Review the Assets owner read plan.');
  }
  const config = configuration();
  const holding = config.holdings[0]!;
  const key = `ast-${route}-` + createHash('sha256').update(kind).update('\u0000').update(JSON.stringify(scope)).digest('hex').slice(0, 32);
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/assets/${selected.path}`, config.base);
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
        typeof err?.code === 'string' ? err.code : 'ASSETS_NATIVE_READ_FAILED',
        typeof err?.message === 'string' ? err.message : 'The native Assets read was rejected.',
      );
    }
    return unavailable();
  }
  const payload: unknown = await response.json().catch((): unknown => null);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  if (!data || data.kind !== kind || typeof data.caller !== 'string') return unavailable();
  const statement = record(data.statement) ? data.statement : undefined;
  if (!statement || typeof statement.sql !== 'string') return unavailable();
  const sql = statement.sql;
  // Guard the response by route shape without embedding owner query text.
  if (!selected.sql(sql) || sql.length > 64 * 1024) return unavailable();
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

/** Ask the owner to plan one exact registered read on the selected Holding. */
export async function nativeAssetsPlan(kind: string, scope: NativeAssetsReadScope = {}): Promise<NativeAssetsPlan> {
  return planRoute('read', kind, scope);
}

/** Ask the owner to plan one fixed guard predicate for the caller's unit. */
export async function nativeAssetsGuard(kind: string, scope: NativeAssetsReadScope = {}): Promise<NativeAssetsPlan> {
  return planRoute('guard', kind, scope);
}

/** Ask the owner to plan one fixed caller-unit lock for the caller's unit. */
export async function nativeAssetsLock(
  kind: string,
  scope: NativeAssetsReadScope,
  db: SqlDatabase,
): Promise<SqlStatement> {
  const planned = await planRoute('lock', kind, scope);
  return nativeStatement(db, planned);
}

/**
 * Plan the cross-owner package clock scalar on the owner. The caller embeds the
 * returned statement as a materialized CTE body; no statement text is built or
 * retained in this package, and any owner/transport failure fails closed.
 */
export async function nativeAssetsClockScalar(): Promise<string> {
  const planned = await nativeAssetsPlan(ASSETS_RD_PACKAGE_CLOCK);
  if (planned.values.length !== 0) return unavailable();
  const sql = planned.sql;
  // Structural guard only: never embed owner query text in the transport.
  if (sql.length > 256 || sql.includes(';') || sql.includes('?') ||
      !sql.endsWith(' now_ms') || !sql.includes('clock_timestamp()') ||
      !/^[A-Za-z]+\s/.test(sql)) return unavailable();
  return sql;
}

/** Plan on the owner, then execute on the caller's open unit. */
export async function nativeAssetsReadAll<T>(
  kind: string,
  scope: NativeAssetsReadScope,
  db: SqlDatabase,
): Promise<SqlResult<T>> {
  const planned = await nativeAssetsPlan(kind, scope);
  const results = await executeNativeBatch<T>(db, [planned]);
  return results[0] ?? { results: [], success: true, meta: { changes: 0, duration: 0 } };
}

export async function nativeAssetsReadFirst<T>(
  kind: string,
  scope: NativeAssetsReadScope,
  db: SqlDatabase,
): Promise<T | null> {
  const result = await nativeAssetsReadAll<T>(kind, scope, db);
  return result.results[0] ?? null;
}
