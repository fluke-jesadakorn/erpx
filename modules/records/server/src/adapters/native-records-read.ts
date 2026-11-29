import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { directHttp } from '../public/native-record-context';

/**
 * Strict owner transport for the mounted native Records `command-plan` read.
 *
 * The axum owner resolves an allow-listed kind to the exact statement; this
 * bridge emits no SQL, accepts no SQL from a caller, and executes the returned
 * statement on the caller's already-open unit so the read observes the same
 * snapshot. Missing configuration or any configured failure fails closed with
 * no TypeScript SQL fallback.
 */
export const RECORDS_RD_LEGAL_REQUEST_SOURCE_IMAGE = 'records_rd_legal_request_source_image';

export type NativeRecordsReadTransport = (
  method: 'POST',
  url: URL,
  headers: Headers,
  body: string | undefined,
  signal: AbortSignal,
) => Promise<Response>;

type Holding = Readonly<{
  origin: string;
  holdingSlug: string;
  holdingId: string;
  companyId: string;
}>;

export type NativeRecordsReadPlan = Readonly<{ sql: string; values: unknown[] }>;

const reserved = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);
const identifier = (value: unknown): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= 200;
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);

const unavailable = (): never => {
  throw new ApiError(
    503,
    'NATIVE_RECORDS_READ_UNAVAILABLE',
    'The native Records reader is unavailable.',
  );
};

function configuration(raw: string): { base: URL; holdings: Holding[]; timeout: number } {
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return unavailable();
  }
  if (!record(value) || !Array.isArray(value.holdings)) return unavailable();
  if (
    typeof value.privateBaseUrl !== 'string' ||
    typeof value.timeoutMs !== 'number' ||
    !Number.isSafeInteger(value.timeoutMs) ||
    value.timeoutMs < 250 ||
    value.timeoutMs > 30_000 ||
    value.holdings.length < 1 ||
    value.holdings.length > 64
  )
    return unavailable();
  let base: URL;
  try {
    base = new URL(value.privateBaseUrl);
  } catch {
    return unavailable();
  }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    !base.port ||
    reserved.has(port) ||
    (port >= 3200 && port <= 3299) ||
    base.username ||
    base.password ||
    value.privateBaseUrl !== base.origin
  )
    return unavailable();
  const companies = new Set<string>();
  const holdings: Holding[] = [];
  for (const item of value.holdings) {
    if (!record(item) || !identifier(item.companyId)) return unavailable();
    let origin: URL;
    try {
      origin = new URL(String(item.origin));
    } catch {
      return unavailable();
    }
    if (
      origin.protocol !== 'https:' ||
      origin.port ||
      origin.username ||
      origin.password ||
      item.origin !== origin.origin ||
      !identifier(item.holdingId) ||
      typeof item.holdingSlug !== 'string' ||
      !/^[a-z0-9_-]{1,128}$/.test(item.holdingSlug) ||
      companies.has(item.companyId)
    )
      return unavailable();
    companies.add(item.companyId);
    holdings.push({
      origin: origin.origin,
      holdingSlug: item.holdingSlug,
      holdingId: item.holdingId,
      companyId: item.companyId,
    });
  }
  return { base, holdings, timeout: value.timeoutMs };
}

async function boundedJson(response: Response): Promise<unknown> {
  if (response.redirected) return unavailable();
  const contentType = response.headers.get('content-type')?.split(';')[0]?.trim();
  if (response.status !== 200 || contentType !== 'application/json') {
    void response.body?.cancel().catch(() => undefined);
    return unavailable();
  }
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (bytes.byteLength > 64 * 1024) return unavailable();
  try {
    return JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
  } catch {
    return unavailable();
  }
}

/** Plan one read from an explicit configuration. Exported for the owner tests;
 * production callers use [`nativeRecordsReadStatement`]. */
export async function nativeRecordsReadPlan(
  raw: string,
  kind: string,
  values: readonly unknown[],
  companyId: string,
  transport: NativeRecordsReadTransport = directHttp,
): Promise<NativeRecordsReadPlan> {
  const config = configuration(raw);
  const holding = config.holdings.find(item => item.companyId === companyId);
  if (!holding) return unavailable();
  const host = new URL(holding.origin).host;
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/records/command-plan`,
    config.base,
  );
  const headers = new Headers({
    host,
    origin: holding.origin,
    accept: 'application/json',
    'content-type': 'application/json',
    'cache-control': 'no-cache',
  });
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), config.timeout);
  let response: Response;
  try {
    response = await transport(
      'POST',
      url,
      headers,
      JSON.stringify({ kind, values }),
      controller.signal,
    );
  } catch {
    return unavailable();
  } finally {
    clearTimeout(timer);
  }
  const payload = await boundedJson(response);
  const data = record(payload) && record(payload.data) ? payload.data : undefined;
  const statements = data && Array.isArray(data.statements) ? data.statements : undefined;
  if (!statements || statements.length !== 1) return unavailable();
  const statement = statements[0];
  if (!record(statement) || typeof statement.sql !== 'string' || !Array.isArray(statement.values))
    return unavailable();
  const sql = statement.sql;
  if (
    !sql.startsWith('SELECT ') ||
    sql.includes(';') ||
    /(?:INSERT|UPDATE|DELETE|LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE)\b/i.test(sql) ||
    statement.values.length !== values.length ||
    JSON.stringify(statement.values) !== JSON.stringify(values)
  )
    return unavailable();
  return { sql, values: statement.values };
}

export function nativeRecordsReadStatement(
  kind: string,
  values: readonly unknown[],
  companyId: string,
): Promise<NativeRecordsReadPlan> {
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (raw === undefined) return Promise.reject(unavailable());
  return nativeRecordsReadPlan(raw, kind, values, companyId);
}

/** Execute one planned read on the caller's already-open owner unit. */
export async function nativeRecordsReadFirst<T>(
  kind: string,
  values: readonly unknown[],
  companyId: string,
  database: SqlDatabase,
  column: string,
): Promise<T | null> {
  const plan = await nativeRecordsReadStatement(kind, values, companyId);
  return database
    .prepare(plan.sql)
    .bind(...plan.values)
    .first<T>(column);
}
