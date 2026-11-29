import 'server-only';
import { Agent, request as httpRequest } from 'node:http';
import { Readable } from 'node:stream';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import {
  nativeOperationsConfiguration,
  type NativeOperationsConfiguration,
} from './native-operations';

/**
 * Strict private-loopback transport for the native guided-intake route. The
 * retained Next route forwards the caller's Host, Origin, session cookie and
 * selected Work context; no TypeScript SQL or writer fallback is attempted.
 */

type Holding = Readonly<{ holdingSlug: string; origin: string }>;
type Configuration = Readonly<{ base: URL; holdings: Map<string, Holding>; timeoutMs: number }>;
type Schema = Readonly<{ message: string; contextPath?: string }>;

const reserved = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);
const contextHeaders = [
  'x-erpx-context-company',
  'x-erpx-context-assignment',
  'x-erpx-context-revision',
  'x-erpx-context-assignment-version',
] as const;

const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, max = 4096): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= max;
const slug = (value: unknown): value is string =>
  text(value, 128) && /^[a-z0-9_-]+$/.test(value);

function unavailable(): never {
  throw new ApiError(503, 'NATIVE_GUIDED_INTAKE_UNAVAILABLE', 'The native guided intake is unavailable.');
}
function invalid(): never {
  throw new ApiError(422, 'GUIDED_INTAKE_REQUEST_INVALID', 'Review the guided-intake request.');
}

function configuration(raw: string | undefined): Configuration {
  if (raw === undefined) return unavailable();
  let value: NativeOperationsConfiguration;
  try {
    value = nativeOperationsConfiguration(raw);
  } catch {
    return unavailable();
  }
  if (!value.privateBaseUrl || !Number.isSafeInteger(value.timeoutMs) || value.timeoutMs < 250 || value.timeoutMs > 30_000)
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
  const holdings = new Map<string, Holding>();
  for (const holding of value.holdings) {
    let origin: URL;
    try {
      origin = new URL(holding.origin);
    } catch {
      return unavailable();
    }
    if (
      origin.protocol !== 'https:' ||
      holding.origin !== origin.origin ||
      origin.username ||
      origin.password ||
      !slug(holding.holdingSlug) ||
      !text(holding.holdingId, 200) ||
      holdings.has(origin.host)
    )
      return unavailable();
    holdings.set(origin.host, { holdingSlug: holding.holdingSlug, origin: holding.origin });
  }
  return { base, holdings, timeoutMs: value.timeoutMs };
}

async function boundedBytes(response: Response, limit: number): Promise<Uint8Array> {
  if (!response.body) return new Uint8Array();
  const reader = response.body.getReader();
  const chunks: Uint8Array[] = [];
  let bytes = 0;
  try {
    for (;;) {
      const next = await reader.read();
      if (next.done) break;
      bytes += next.value.byteLength;
      if (bytes > limit) {
        await reader.cancel();
        return invalid();
      }
      chunks.push(next.value);
    }
  } finally {
    reader.releaseLock();
  }
  const data = new Uint8Array(bytes);
  let offset = 0;
  for (const chunk of chunks) {
    data.set(chunk, offset);
    offset += chunk.length;
  }
  return data;
}

async function reply(response: Response): Promise<unknown> {
  const contentType = response.headers.get('content-type')?.split(';')[0]?.trim();
  if (response.status !== 200) {
    const body = await boundedBytes(response, 64 * 1024);
    let code: string | undefined;
    let message: string | undefined;
    if (contentType === 'application/json') {
      try {
        const value: unknown = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(body));
        if (record(value) && record(value.error)) {
          if (text(value.error.code, 200)) code = value.error.code;
          if (text(value.error.message, 2000)) message = value.error.message;
        }
      } catch {
        // A malformed owner error keeps the bounded transport failure.
      }
    }
    throw new ApiError(
      response.status >= 400 && response.status <= 599 ? response.status : 502,
      code ?? 'NATIVE_GUIDED_INTAKE_UNAVAILABLE',
      message ?? 'The native guided intake is unavailable.',
    );
  }
  if (contentType !== 'application/json') return unavailable();
  const body = await boundedBytes(response, 64 * 1024);
  try {
    const value: unknown = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(body));
    if (!record(value) || Object.keys(value).length !== 1 || !Object.hasOwn(value, 'data'))
      return unavailable();
    return value.data;
  } catch {
    return unavailable();
  }
}

/** Fresh bounded socket; bypasses patched fetch, HMR and ambient proxies. */
function direct(url: URL, headers: Headers, body: Uint8Array, signal: AbortSignal): Promise<Response> {
  return new Promise((resolve, reject) => {
    const agent = new Agent({
      keepAlive: false,
      maxSockets: 1,
      maxTotalSockets: 1,
      proxyEnv: {} as import('node:http').ProxyEnv,
    });
    const outgoing = httpRequest(
      url,
      {
        method: body.length === 0 ? 'GET' : 'POST',
        agent,
        headers: { ...Object.fromEntries(headers) },
        signal,
        maxHeaderSize: 8192,
      },
      (incoming) => {
        incoming.once('close', () => agent.destroy());
        try {
          const status = incoming.statusCode ?? 502;
          const values = new Headers();
          for (let i = 0; i < incoming.rawHeaders.length; i += 2)
            values.append(incoming.rawHeaders[i]!, incoming.rawHeaders[i + 1]!);
          resolve(
            new Response(Readable.toWeb(incoming) as unknown as ReadableStream<Uint8Array>, {
              status: status >= 200 && status <= 599 ? status : 502,
              headers: values,
            }),
          );
        } catch (error) {
          incoming.destroy();
          agent.destroy();
          reject(error);
        }
      },
    );
    outgoing.once('error', (error) => {
      agent.destroy();
      reject(error);
    });
    outgoing.end(body);
  });
}

async function call(
  request: Request,
  holdingSlug: string,
  input: Schema | undefined,
  key: string | undefined,
): Promise<unknown> {
  const config = configuration(process.env.ERPX_NATIVE_OPERATIONS_CONFIG);
  if (!slug(holdingSlug)) return invalid();
  if (input !== undefined && (!text(input.message, 4000) || input.message.trim().length < 3)) return invalid();
  if (input !== undefined && input.contextPath !== undefined && !text(input.contextPath, 1500)) return invalid();
  if (key !== undefined && !/^[A-Za-z0-9_-]{8,100}$/.test(key)) return invalid();
  const host = request.headers.get('host');
  const holding = host ? config.holdings.get(host) : undefined;
  if (!holding || holding.holdingSlug !== holdingSlug)
    throw new ApiError(404, 'NOT_FOUND', 'Assistant intake not found.');
  const origin = request.headers.get('origin');
  if (origin !== holding.origin)
    throw new ApiError(403, 'ORIGIN_FORBIDDEN', 'Use the application origin.');
  const headers = new Headers({
    host: host!,
    origin,
    accept: 'application/json',
    'cache-control': 'no-cache',
  });
  for (const name of contextHeaders) {
    const value = request.headers.get(name);
    if (value === null || !text(value, 200))
      throw new ApiError(409, 'WORK_CONTEXT_CHANGED', 'Your work role changed. Reload before retrying.');
    headers.set(name, value);
  }
  const cookie = request.headers.get('cookie');
  if (cookie) {
    if (new TextEncoder().encode(cookie).length > 8192)
      throw new ApiError(431, 'NATIVE_GUIDED_INTAKE_COOKIE_LIMIT', 'Use a smaller session cookie.');
    headers.set('cookie', cookie);
  }
  let body = new Uint8Array();
  if (input !== undefined) {
    headers.set('content-type', 'application/json');
    headers.set('idempotency-key', key!);
    body = new TextEncoder().encode(JSON.stringify({
      message: input.message,
      contextPath: input.contextPath ?? '/home',
    }));
    if (body.byteLength > 16_000) return invalid();
  }
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(holdingSlug)}/assistant/intake`,
    config.base,
  );
  const controller = new AbortController();
  const cancel = () => controller.abort();
  request.signal.addEventListener('abort', cancel, { once: true });
  if (request.signal.aborted) controller.abort();
  const timer = setTimeout(cancel, config.timeoutMs);
  try {
    return await reply(await direct(url, headers, body, controller.signal));
  } catch (error) {
    if (error instanceof ApiError) throw error;
    return unavailable();
  } finally {
    clearTimeout(timer);
    request.signal.removeEventListener('abort', cancel);
  }
}

export async function nativeGuidedIntakeOptions(
  request: Request,
  holdingSlug: string,
): Promise<unknown> {
  return call(request, holdingSlug, undefined, undefined);
}

export async function nativeGuidedIntakePrepare(
  request: Request,
  holdingSlug: string,
  input: Schema,
  key: string,
): Promise<unknown> {
  return call(request, holdingSlug, input, key);
}

export function nativeGuidedIntakeAvailable(): boolean {
  return process.env.ERPX_NATIVE_OPERATIONS_CONFIG !== undefined;
}
