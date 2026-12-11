import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import { REFUND_CONTEXT_CONFIG_KEY } from './native-refund-context';

/**
 * Fail-closed native transport for the PMS booking-refund `approve`,
 * `retry`, `recover-receipt` and `settle` commands
 * (`POST …/pms/booking-refunds`). The Rust owner owns every statement and
 * the provider verification; its Stripe provider and refund mail are not
 * composition-usable yet (`PMS_REFUND_UNAVAILABLE`), so `settle`/`retry`/
 * `recover-receipt` fail closed there and here. No SQL and no TypeScript
 * fallback: missing/invalid configuration, an unknown Holding or any
 * unexpected payload throws, never a success path. `approve` transport
 * exists, but its consumer must wait for the composition Finance-effects
 * poster (native approve returns declarative postings/documents that
 * composition does not post yet; this client returns only `{id,state}`).
 */
export type NativeRefundCommandAction = 'approve' | 'retry' | 'recover-receipt';
export type NativeRefundCommandResult = Readonly<{ id: string; state: string }>;
export type NativeRefundCommandTransport = (
  url: URL,
  init: Readonly<{ method: string; headers: Record<string, string>; body: string }>,
  timeoutMs: number,
) => Promise<Response>;

const RESERVED_PORTS = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);
const unavailable = (code = 'NATIVE_PMS_REFUND_COMMAND_UNAVAILABLE'): never => {
  throw new ApiError(503, code, 'The native PMS refund command is unavailable.');
};
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, max = 200): value is string =>
  typeof value === 'string' && value.length > 0 && value.length <= max;
const identifier = (value: unknown): value is string =>
  text(value) && !/[\u0000-\u001f/?#\\]/.test(value as string);
const slug = (value: unknown): value is string =>
  text(value, 128) && /^[a-z0-9_-]+$/.test(value as string);

type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

function parseSettings(value: unknown): Settings {
  if (
    !record(value) ||
    typeof value.privateBaseUrl !== 'string' ||
    typeof value.timeoutMs !== 'number' ||
    !Number.isSafeInteger(value.timeoutMs) ||
    value.timeoutMs < 250 ||
    value.timeoutMs > 30_000 ||
    !Array.isArray(value.holdings) ||
    value.holdings.length < 1 ||
    value.holdings.length > 64
  )
    return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
  let base: URL;
  try {
    base = new URL(value.privateBaseUrl);
  } catch {
    return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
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
    value.privateBaseUrl !== base.origin
  )
    return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
  const holdings: Holding[] = [];
  for (const entry of value.holdings as unknown[]) {
    if (!record(entry) || !slug(entry.holdingSlug) || !identifier(entry.holdingId) || !text(entry.origin, 512))
      return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
    let origin: URL;
    try {
      origin = new URL(entry.origin);
    } catch {
      return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
    }
    if (origin.protocol !== 'https:' || origin.origin !== entry.origin || origin.username || origin.password)
      return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
    holdings.push({ origin: entry.origin, holdingSlug: entry.holdingSlug, holdingId: entry.holdingId });
  }
  return { privateBaseUrl: base.origin, timeoutMs: value.timeoutMs, holdings };
}

/** Create a client with an injectable transport for contract tests. */
export function createNativeRefundCommandClient(
  config: unknown,
  transport: NativeRefundCommandTransport = (url, init, timeoutMs) => nativeRequest(url, init, timeoutMs),
) {
  const settings = parseSettings(config);
  async function post(
    incoming: Pick<Headers, 'get'>,
    holdingId: string,
    body: Record<string, unknown>,
    segment = 'booking-refunds',
  ): Promise<unknown> {
    const holding = settings.holdings.find((item) => item.holdingId === holdingId);
    if (!holding) return unavailable('NATIVE_PMS_REFUND_COMMAND_TARGET_UNAVAILABLE');
    const url = new URL(
      `/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/pms/${segment}`,
      settings.privateBaseUrl,
    );
    const cookie = incoming.get('cookie');
    let response: Response;
    try {
      response = await transport(
        url,
        {
          method: 'POST',
          headers: {
            host: new URL(holding.origin).host,
            origin: holding.origin,
            'content-type': 'application/json',
            accept: 'application/json',
            'cache-control': 'no-cache',
            ...(cookie ? { cookie } : {}),
          },
          body: JSON.stringify(body),
        },
        settings.timeoutMs,
      );
    } catch {
      return unavailable();
    }
    if (response.status === 200) {
      const payload = await response.json().catch((): unknown => null);
      return record(payload) ? payload.data : undefined;
    }
    const payload = await response.json().catch((): unknown => null);
    const error = record(payload) && record(payload.error) ? payload.error : undefined;
    if (response.status >= 400 && response.status < 500)
      throw new ApiError(
        response.status,
        text(error?.code, 100) ? String(error!.code) : 'PMS_REFUND_COMMAND_FAILED',
        text(error?.message, 300) ? String(error!.message) : 'The native booking refund was rejected.',
      );
    return unavailable();
  }
  const single = (data: unknown): NativeRefundCommandResult => {
    if (!record(data) || !identifier(data.id) || !text(data.state, 100))
      return unavailable('NATIVE_PMS_REFUND_COMMAND_RESPONSE_INVALID');
    return { id: data.id, state: data.state };
  };
  return {
    async command(
      incoming: Pick<Headers, 'get'>,
      holdingId: string,
      action: NativeRefundCommandAction,
      id: string,
      reason = '',
    ): Promise<NativeRefundCommandResult> {
      if (action !== 'approve' && action !== 'retry' && action !== 'recover-receipt')
        throw new ApiError(422, 'PMS_REFUND_COMMAND_INVALID', 'Use one bounded booking refund command.');
      if (!identifier(holdingId) || !identifier(id))
        throw new ApiError(422, 'PMS_REFUND_COMMAND_INVALID', 'Use one bounded booking refund command.');
      if (action !== 'approve' && (typeof reason !== 'string' || reason.trim().length < 3))
        throw action === 'retry'
          ? new ApiError(422, 'PMS_REFUND_RETRY_INPUT', 'Use PMS and enter a recovery reason')
          : new ApiError(422, 'PMS_RECEIPT_RECOVERY_INPUT', 'Use company Finance and enter a recovery reason');
      const body: Record<string, unknown> = { action, id };
      if (action !== 'approve') body.reason = reason;
      return single(await post(incoming, holdingId, body));
    },
    /** Native `settle` returns one outcome per refundable request (possibly
     * none); validate every item, never collapse the array to one result. */
    async settle(
      incoming: Pick<Headers, 'get'>,
      holdingId: string,
      id: string,
      now?: number,
    ): Promise<readonly NativeRefundCommandResult[]> {
      if (!identifier(holdingId) || !identifier(id))
        throw new ApiError(422, 'PMS_REFUND_COMMAND_INVALID', 'Use one bounded booking refund command.');
      if (now !== undefined && (!Number.isSafeInteger(now) || now < 0))
        throw new ApiError(422, 'PMS_REFUND_COMMAND_INVALID', 'Use one bounded booking refund command.');
      const body: Record<string, unknown> = { action: 'settle', id };
      if (now !== undefined) body.now = now;
      const data = await post(incoming, holdingId, body);
      if (!Array.isArray(data))
        return unavailable('NATIVE_PMS_REFUND_COMMAND_RESPONSE_INVALID');
      return data.map(single);
    },
    /** Native counter-Stripe `approve` (`POST …/pms/stripe-refunds`):
     * composition `stripe_refund_approve` owns the approval and effects
     * post; this client returns only `{id,state}` like `command`. */
    async stripeApprove(
      incoming: Pick<Headers, 'get'>,
      holdingId: string,
      id: string,
    ): Promise<NativeRefundCommandResult> {
      if (!identifier(holdingId) || !identifier(id))
        throw new ApiError(422, 'PMS_REFUND_COMMAND_INVALID', 'Use one bounded Stripe refund command.');
      return single(await post(incoming, holdingId, { action: 'approve', id }, 'stripe-refunds'));
    },
  };
}

/** Env-bound entry point used by the booking-refunds route. */
export async function nativeRefundCommand(
  incoming: Pick<Headers, 'get'>,
  holdingId: string,
  action: NativeRefundCommandAction,
  id: string,
  reason = '',
): Promise<NativeRefundCommandResult> {
  const raw = process.env[REFUND_CONTEXT_CONFIG_KEY];
  if (raw === undefined) return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_REQUIRED');
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
  }
  return createNativeRefundCommandClient(parsed).command(incoming, holdingId, action, id, reason);
}

/** Env-bound settle entry: Rust provider/mail fail closed today, so this
 * rejects 503 `NATIVE_PMS_REFUND_COMMAND_UNAVAILABLE` until composition
 * wires them (mirroring Rust `PMS_REFUND_UNAVAILABLE`). */
export async function nativeRefundSettleCommand(
  incoming: Pick<Headers, 'get'>,
  holdingId: string,
  id: string,
  now?: number,
): Promise<readonly NativeRefundCommandResult[]> {
  const raw = process.env[REFUND_CONTEXT_CONFIG_KEY];
  if (raw === undefined) return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_REQUIRED');
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
  }
  return createNativeRefundCommandClient(parsed).settle(incoming, holdingId, id, now);
}

/** Env-bound counter-Stripe approve entry: same fail-closed configuration
 * gate as settle; no TypeScript writer fallback. */
export async function nativeStripeRefundApproveCommand(
  incoming: Pick<Headers, 'get'>,
  holdingId: string,
  id: string,
): Promise<NativeRefundCommandResult> {
  const raw = process.env[REFUND_CONTEXT_CONFIG_KEY];
  if (raw === undefined) return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_REQUIRED');
  let parsed: unknown;
  try {
    parsed = JSON.parse(raw);
  } catch {
    return unavailable('NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_INVALID');
  }
  return createNativeRefundCommandClient(parsed).stripeApprove(incoming, holdingId, id);
}
