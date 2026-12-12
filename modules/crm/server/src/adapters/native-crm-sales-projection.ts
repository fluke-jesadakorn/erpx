import 'server-only';
import { headers } from 'next/headers';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';

/**
 * Strict owner transport for the native CRM sales-projection GET routes.
 *
 * The axum owner at GET
 * /api/v1/holdings/{slug}/crm/sales-projection/opportunity-counts and
 * .../open-opportunities executes the exact retired projection
 * statements (base, purchase-scoped or purchase-denied by tier) and
 * returns the exact retired rows in the `{data, context}` envelope.
 * This bridge carries no SQL, accepts no SQL from a caller and never
 * falls back to the retired TypeScript read: missing or invalid
 * configuration, an unregistered Holding or a malformed reply fails
 * closed with 503. Mirrors the sibling calendar lead-facts client
 * (`native-crm-calendar-lead-facts.ts`).
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

type CrmSalesOpportunityCountsFacts = Readonly<{
  companyId: string;
  branchId: string | null;
  departmentId: string | null;
  customerIds: readonly string[];
}>;
type CrmSalesOpenOpportunitiesFacts = Readonly<{
  companyId: string;
  branchId: string | null;
  departmentId: string | null;
  customerId: string;
}>;
type CrmSalesOpportunityCountRow = Readonly<{ customer_id: string; count: number }>;
type CrmSalesOpenOpportunityRow = Readonly<{
  id: string;
  title: string;
  due_date: string;
  stage: string;
  close_date: string;
  expected_minor: number;
  currency: string;
}>;

const unavailable = (): never => {
  throw new ApiError(503, 'CRM_NATIVE_SALES_PROJECTION_UNAVAILABLE', 'The native CRM sales-projection service is unavailable.');
};
const invalid = (): never => {
  throw new ApiError(422, 'CRM_SALES_PROJECTION_REQUEST_INVALID', 'Use one bounded CRM sales-projection read.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const byteLength = (v: string): number => new TextEncoder().encode(v).length;
const identifier = (v: unknown): v is string => typeof v === 'string' && v.length > 0 && byteLength(v) <= 200;
const optionalIdentifier = (v: unknown): v is string | null => v === null || identifier(v);
const controlFree = (v: string): boolean => !/[\u0000-\u001f\u007f]/.test(v);
const text = (v: unknown, max: number): v is string => typeof v === 'string' && byteLength(v) <= max && controlFree(v);
const nonNegative = (v: unknown): v is number => typeof v === 'number' && Number.isSafeInteger(v) && v >= 0;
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

async function read(actor: WorkContext, path: string, params: Readonly<Record<string, string>>): Promise<unknown> {
  const config = configuration();
  const holding = config.holdings.find(h =>
    h.holdingSlug === actor.holdingSlug && h.holdingId === actor.holdingId && h.companyId === actor.companyId);
  if (!holding) return unavailable();
  const cookie = (await headers()).get('cookie');
  if (!cookie) throw new ApiError(401, 'UNAUTHENTICATED', 'Sign in to read the CRM sales projection.');
  const context: Record<string, string> = {
    'x-erpx-context-company': actor.companyId,
    'x-erpx-context-holding': actor.holdingId,
  };
  if (actor.authority) {
    context['x-erpx-context-assignment'] = actor.assignmentId;
    context['x-erpx-context-revision'] = String(actor.authority.revision);
    context['x-erpx-context-assignment-version'] = String(actor.authority.assignmentVersion);
  }
  if (actor.scope.kind !== 'holding' && actor.scope.branchSlug)
    context['x-erpx-workspace-branch'] = actor.scope.branchSlug;
  if (actor.scope.kind === 'department')
    context['x-erpx-workspace-department'] = actor.scope.departmentSlug;
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}${path}`, config.privateBaseUrl);
  for (const [name, value] of Object.entries(params)) url.searchParams.set(name, value);
  let response: Response;
  try {
    response = await nativeRequest(url, {
      method: 'GET',
      headers: {
        host: new URL(holding.origin).host,
        origin: holding.origin,
        cookie,
        accept: 'application/json',
        'cache-control': 'no-cache',
        ...context,
      },
    }, config.timeoutMs);
  } catch { return unavailable(); }
  if (response.status >= 400 && response.status < 500) {
    const payload = await response.json().catch((): unknown => null);
    const err = record(payload) ? (payload as { error?: { code?: string; message?: string } }).error : undefined;
    throw new ApiError(response.status, err?.code ?? 'CRM_NATIVE_SALES_PROJECTION_FAILED', err?.message ?? 'The native CRM sales-projection read was rejected.');
  }
  if (response.status !== 200 || response.headers.get('content-type')?.split(';')[0]?.trim() !== 'application/json') {
    void response.body?.cancel().catch(() => undefined);
    return unavailable();
  }
  const payload: unknown = await response.json().catch((): unknown => null);
  if (!record(payload) || !record(payload.context) || !('data' in payload)) return unavailable();
  return payload.data;
}

function validFacts(actor: WorkContext, companyId: unknown): boolean {
  return identifier(companyId) && controlFree(companyId) && companyId === actor.companyId;
}

function validScope(facts: CrmSalesOpportunityCountsFacts | CrmSalesOpenOpportunitiesFacts): boolean {
  return optionalIdentifier(facts.branchId) && (facts.branchId === null || controlFree(facts.branchId)) &&
    optionalIdentifier(facts.departmentId) && (facts.departmentId === null || controlFree(facts.departmentId));
}

function validCountRow(value: unknown): value is CrmSalesOpportunityCountRow {
  return record(value) && identifier(value.customer_id) && controlFree(value.customer_id) &&
    nonNegative(value.count);
}

function validOpenRow(value: unknown): value is CrmSalesOpenOpportunityRow {
  return record(value) && identifier(value.id) && controlFree(value.id) &&
    text(value.title, 2000) &&
    identifier(value.due_date) && controlFree(value.due_date) &&
    identifier(value.stage) && controlFree(value.stage) &&
    identifier(value.close_date) && controlFree(value.close_date) &&
    nonNegative(value.expected_minor) &&
    identifier(value.currency) && controlFree(value.currency);
}

/** Read the CRM open-opportunity counts per customer from the native owner GET. */
export async function nativeCrmSalesOpportunityCounts(
  actor: WorkContext,
  facts: CrmSalesOpportunityCountsFacts,
): Promise<CrmSalesOpportunityCountRow[]> {
  if (!record(facts)) return invalid();
  if (Array.isArray(facts.customerIds) && facts.customerIds.length === 0) return [];
  if (!validFacts(actor, facts.companyId) || !validScope(facts) ||
      !Array.isArray(facts.customerIds) || facts.customerIds.length > 1024 ||
      !facts.customerIds.every(id => identifier(id) && controlFree(id) && !id.includes(',')) ||
      byteLength(facts.customerIds.join(',')) > 8192) {
    return invalid();
  }
  const params: Record<string, string> = {
    company: facts.companyId,
    customers: facts.customerIds.join(','),
  };
  if (facts.branchId !== null) params.branch = facts.branchId;
  if (facts.departmentId !== null) params.department = facts.departmentId;
  const data = await read(actor, '/crm/sales-projection/opportunity-counts', params);
  if (!Array.isArray(data) || data.length > facts.customerIds.length || !data.every(validCountRow)) return unavailable();
  return data.map(row => ({ customer_id: row.customer_id, count: row.count }));
}

/** Read the CRM open opportunities for one customer from the native owner GET. */
export async function nativeCrmSalesOpenOpportunities(
  actor: WorkContext,
  facts: CrmSalesOpenOpportunitiesFacts,
): Promise<CrmSalesOpenOpportunityRow[]> {
  if (!record(facts) || !validFacts(actor, facts.companyId) || !validScope(facts) ||
      !identifier(facts.customerId) || !controlFree(facts.customerId)) {
    return invalid();
  }
  const params: Record<string, string> = { company: facts.companyId, customer: facts.customerId };
  if (facts.branchId !== null) params.branch = facts.branchId;
  if (facts.departmentId !== null) params.department = facts.departmentId;
  const data = await read(actor, '/crm/sales-projection/open-opportunities', params);
  if (!Array.isArray(data) || data.length > 30 || !data.every(validOpenRow)) return unavailable();
  return data.map(row => ({
    id: row.id,
    title: row.title,
    due_date: row.due_date,
    stage: row.stage,
    close_date: row.close_date,
    expected_minor: row.expected_minor,
    currency: row.currency,
  }));
}

