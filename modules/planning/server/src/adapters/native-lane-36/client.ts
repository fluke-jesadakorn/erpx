import 'server-only';
import { headers } from 'next/headers';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import type { Row } from '@erpx/commerce-server/public/commerce';

/**
 * Strict private transport for the owner-local Planning lane-36 scoped reads.
 * The mounted axum owner route is the sole read authority: it owns the SQL,
 * the projection and the Company/branch scope. This bridge emits no SQL,
 * accepts no SQL from a caller and fails closed when the native service is not
 * configured or returns anything other than the exact bounded envelope.
 *
 * Every registered Holding is supported. The target is selected from the
 * exact incoming Host. There is no first-Holding default and an unknown
 * target never reaches the private service.
 */
type Holding = Readonly<{
  origin: string;
  host: string;
  holdingId: string;
  holdingSlug: string;
}>;
type Config = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

const ENV = 'ERPX_NATIVE_PLANNING_LANE36_CONFIG';
const RESERVED_PORTS = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

const fail = (
  code = 'NATIVE_PLANNING_LANE36_UNAVAILABLE',
  status = 503,
  message = 'The native Planning scoped read is unavailable.',
): never => {
  throw new ApiError(status, code, message);
};
const record = (value: unknown): value is Row =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, max = 4096): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= max;
const identifier = (value: unknown): value is string => text(value, 200) && value.length > 0;
const hostId = (value: unknown): value is string =>
  text(value, 512) && value.length > 0 && !/[\s/?#@]/.test(String(value));

function settings(raw: string): Config {
  let value: unknown;
  try { value = JSON.parse(raw); } catch { return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID'); }
  if (
    !record(value) || !text(value.privateBaseUrl, 512) ||
    !Number.isSafeInteger(value.timeoutMs) ||
    (value.timeoutMs as number) < 250 || (value.timeoutMs as number) > 30_000 ||
    !Array.isArray(value.holdings) || value.holdings.length < 1 || value.holdings.length > 64
  ) return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID');
  let base: URL;
  try { base = new URL(value.privateBaseUrl as string); } catch { return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID'); }
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' || !['127.0.0.1', '[::1]'].includes(base.hostname) || !base.port ||
    RESERVED_PORTS.has(port) || (port >= 3200 && port <= 3299) ||
    base.username || base.password || base.origin !== value.privateBaseUrl
  ) return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID');
  const holdings: Holding[] = [];
  const hosts = new Set<string>();
  const ids = new Set<string>();
  for (const item of value.holdings) {
    if (
      !record(item) || !text(item.origin, 512) || !hostId(item.host) ||
      !identifier(item.holdingId) ||
      !text(item.holdingSlug, 128) || !/^[a-z0-9_-]+$/.test(String(item.holdingSlug))
    ) return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID');
    let origin: URL;
    try { origin = new URL(String(item.origin)); } catch { return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID'); }
    if (
      origin.protocol !== 'https:' || origin.origin !== item.origin ||
      origin.username || origin.password || origin.host !== String(item.host) ||
      hosts.has(String(item.host)) || ids.has(String(item.holdingId))
    ) return fail('NATIVE_PLANNING_LANE36_CONFIG_INVALID');
    hosts.add(String(item.host));
    ids.add(String(item.holdingId));
    holdings.push({
      origin: origin.origin,
      host: String(item.host),
      holdingSlug: String(item.holdingSlug),
      holdingId: String(item.holdingId),
    });
  }
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs as number, holdings };
}

/** Selector presence only; an absent configuration never probes the service. */
export function nativePlanningLane36Configured(
  environment: Readonly<Record<string, string | undefined>> = process.env,
): boolean {
  return environment[ENV] !== undefined;
}

/** Resolve exactly one registered Holding by exact incoming Host. No default. */
async function targetFor(config: Config): Promise<Holding> {
  const incoming = await headers().catch(() => null);
  const host = incoming?.get('host') ?? null;
  const target = host === null ? undefined : config.holdings.find(holding => holding.host === host);
  if (!target) return fail('WORK_CONTEXT_CHANGED', 409);
  return target;
}

export type NativePlanningPlan = Readonly<{ sql: string; values: readonly unknown[] }>;

const planValue = (value: unknown): boolean =>
  value === null
  || (typeof value === 'string' && new TextEncoder().encode(value).length <= 4096)
  || (typeof value === 'number' && Number.isSafeInteger(value))
  || typeof value === 'boolean';

/** Resolve one registered owner read, guard or version-step plan. The mounted
 * owner route is the sole SQL authority: this bridge sends only the closed kind
 * and positional values, validates the exact single-statement envelope and
 * never executes it. */
export async function nativePlanningPlan(
  kind: string,
  values: readonly unknown[],
): Promise<NativePlanningPlan> {
  const raw = process.env[ENV];
  if (raw === undefined) return fail('NATIVE_PLANNING_LANE36_CONFIG_REQUIRED');
  if (
    !/^[a-z0-9][a-z0-9.-]{2,159}$/.test(kind) ||
    values.length > 64 ||
    !values.every(planValue)
  ) return fail('PLANNING_READ_PLAN_INVALID', 422);
  const config = settings(raw);
  const target = await targetFor(config);
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(target.holdingSlug)}/planning/read-plan`,
    config.privateBaseUrl,
  );
  let response: Response;
  try {
    response = await nativeRequest(url, {
      method: 'POST',
      headers: {
        host: target.host,
        accept: 'application/json',
        'content-type': 'application/json',
        'cache-control': 'no-cache',
      },
      body: JSON.stringify({ kind, values }),
    }, config.timeoutMs);
  } catch {
    return fail();
  }
  if (response.status === 403 || response.status === 404) return fail('PLANNING_READ_PLAN_NOT_FOUND', response.status);
  if (response.headers.get('content-type')?.split(';')[0]?.trim() !== 'application/json')
    return fail();
  let parsed: unknown;
  try { parsed = JSON.parse(await response.text()); } catch { return fail('NATIVE_PLANNING_LANE36_RESPONSE_INVALID', 502); }
  if (!record(parsed)) return fail('NATIVE_PLANNING_LANE36_RESPONSE_INVALID', 502);
  if (record(parsed.error)) {
    const code = parsed.error.code;
    const message = parsed.error.message;
    return fail(
      text(code, 100) ? String(code) : undefined,
      response.status >= 400 && response.status < 500 ? response.status : 503,
      text(message, 300) ? String(message) : undefined,
    );
  }
  if (!response.ok) return fail();
  if (!record(parsed.data)) return fail('NATIVE_PLANNING_LANE36_RESPONSE_INVALID', 502);
  const statements = parsed.data.statements;
  if (!Array.isArray(statements) || statements.length !== 1) return fail('NATIVE_PLANNING_LANE36_RESPONSE_INVALID', 502);
  const statement = statements[0];
  if (!record(statement) || !text(statement.sql, 16_384) || !Array.isArray(statement.values) ||
    statement.values.length !== values.length || !statement.values.every(planValue))
    return fail('NATIVE_PLANNING_LANE36_RESPONSE_INVALID', 502);
  return { sql: String(statement.sql), values: statement.values as readonly unknown[] };
}
