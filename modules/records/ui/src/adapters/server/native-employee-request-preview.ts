import 'server-only';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';

/**
 * Strict server-side client for the native employee-request preview. No SQL and
 * no TypeScript owner fallback: a missing transport, invalid configuration or
 * unrecognised reply fails closed.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

export type NativeRequestPreview = Readonly<{
  steps: readonly { readonly label: string; readonly person: string }[];
  blockers: readonly string[];
  setupPath?: string;
  team?: string;
}>;

const unavailable = (): never => {
  throw new ApiError(
    503,
    'RECORDS_NATIVE_REQUEST_UNAVAILABLE',
    'The native employee-request service is unavailable.',
  );
};
const record = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const identifier = (value: unknown): value is string =>
  typeof value === 'string' && value.length > 0 && new TextEncoder().encode(value).length <= 200;
const text = (value: unknown, max: number): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= max;
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(): Settings {
  const raw = process.env.ERPX_NATIVE_RECORDS_CONFIG;
  if (!raw) return unavailable();
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return unavailable();
  }
  if (!record(value) || typeof value.privateBaseUrl !== 'string' || !Array.isArray(value.holdings))
    return unavailable();
  const timeoutMs = value.timeoutMs;
  if (typeof timeoutMs !== 'number' || !Number.isSafeInteger(timeoutMs) || timeoutMs < 250 || timeoutMs > 30000)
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
    reservedPorts.has(port) ||
    (port >= 3200 && port <= 3299) ||
    base.username ||
    base.password ||
    value.privateBaseUrl !== base.origin
  )
    return unavailable();
  const holdings = value.holdings.map((item: unknown) => {
    if (!record(item) || typeof item.origin !== 'string' || typeof item.holdingSlug !== 'string' || typeof item.holdingId !== 'string' || typeof item.companyId !== 'string')
      return unavailable();
    let origin: URL;
    try {
      origin = new URL(item.origin);
    } catch {
      return unavailable();
    }
    if (origin.protocol !== 'https:' || item.origin !== origin.origin || origin.username || origin.password || !identifier(item.companyId) || !/^[a-z0-9_-]+$/.test(item.holdingSlug))
      return unavailable();
    return { origin: item.origin, holdingSlug: item.holdingSlug, holdingId: item.holdingId, companyId: item.companyId };
  });
  if (holdings.length < 1 || holdings.length > 64) return unavailable();
  return { privateBaseUrl: value.privateBaseUrl, holdings, timeoutMs };
}

function requestHeaders(actor: WorkContext, holding: Holding, cookie: string | null): Record<string, string> {
  const headers: Record<string, string> = {
    host: new URL(holding.origin).host,
    origin: holding.origin,
    accept: 'application/json',
    'content-type': 'application/json',
    'cache-control': 'no-cache',
    'x-erpx-context-company': actor.companyId,
    'x-erpx-context-assignment': actor.assignmentId,
    'x-erpx-context-revision': String(actor.authority!.revision),
    'x-erpx-context-assignment-version': String(actor.authority!.assignmentVersion),
  };
  if (cookie) headers.cookie = cookie;
  if (actor.scope.kind === 'branch') headers['x-erpx-workspace-branch'] = actor.scope.branchSlug;
  if (actor.scope.kind === 'department') {
    if (actor.scope.branchSlug) headers['x-erpx-workspace-branch'] = actor.scope.branchSlug;
    headers['x-erpx-workspace-department'] = actor.scope.departmentSlug;
  }
  return headers;
}

function preview(value: unknown): NativeRequestPreview {
  if (!record(value) || !Array.isArray(value.steps) || !Array.isArray(value.blockers))
    return unavailable();
  const steps: { label: string; person: string }[] = [];
  for (const step of value.steps) {
    if (!record(step) || !text(step.label, 200) || !text(step.person, 300)) return unavailable();
    steps.push({ label: step.label, person: step.person });
  }
  const blockers: string[] = [];
  for (const blocker of value.blockers) {
    if (!text(blocker, 1000)) return unavailable();
    blockers.push(blocker);
  }
  const result: { steps: { label: string; person: string }[]; blockers: string[]; setupPath?: string; team?: string } = { steps, blockers };
  if (value.setupPath !== undefined) {
    const path = value.setupPath;
    if (typeof path !== 'string' || !path.startsWith('/') || path.startsWith('//') || !text(path, 300) || /[\\<>]/u.test(path))
      return unavailable();
    result.setupPath = path;
  }
  if (value.team !== undefined) {
    if (!text(value.team, 300)) return unavailable();
    result.team = value.team;
  }
  return result;
}

/** Preview one employee-request route in its owner Axum slice. */
export async function nativeEmployeeRequestPreview(
  actor: WorkContext,
  id: string | null,
  input: unknown,
  cookie: string | null,
): Promise<NativeRequestPreview> {
  if (!record(input)) return unavailable();
  if (id !== null && !identifier(id)) return unavailable();
  const config = configuration();
  const holding = config.holdings.find(item => item.holdingSlug === actor.holdingSlug && item.holdingId === actor.holdingId);
  if (!holding || !actor.authority || !actor.iam) return unavailable();
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(actor.holdingSlug)}/requests/preview`,
    config.privateBaseUrl,
  );
  let response: Response;
  try {
    response = await fetch(url, {
      method: 'POST',
      headers: requestHeaders(actor, holding, cookie),
      body: JSON.stringify({ ...input, ...(id === null ? {} : { id }) }),
      redirect: 'error',
      cache: 'no-store',
      signal: AbortSignal.timeout(config.timeoutMs),
    });
  } catch {
    return unavailable();
  }
  if (response.status !== 200 || response.headers.get('content-type')?.split(';')[0]?.trim() !== 'application/json') {
    if (response.status >= 400 && response.status < 500) {
      const payload: unknown = await response.json().catch(() => null);
      const error = record(payload) && record(payload.error) ? payload.error : undefined;
      throw new ApiError(
        response.status,
        typeof error?.code === 'string' ? error.code : 'REQUEST_PREVIEW_INVALID',
        typeof error?.message === 'string' ? error.message : 'The request preview was rejected.',
      );
    }
    return unavailable();
  }
  const payload: unknown = await response.json().catch(() => null);
  if (!record(payload) || !('data' in payload)) return unavailable();
  return preview(payload.data);
}
