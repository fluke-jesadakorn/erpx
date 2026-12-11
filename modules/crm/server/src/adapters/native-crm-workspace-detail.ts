import 'server-only';
import { headers } from 'next/headers';
import { ApiError } from '@erpx/platform-runtime-server/public/http';
import { nativeRequest } from '@erpx/platform-runtime-server/public/native-http';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import type { Row } from '@erpx/commerce-server/public/commerce';

/**
 * Strict owner transport for the native CRM workspace/detail GET routes.
 *
 * The axum owner returns the exact `crmWorkspace` / `crmDetail` payloads
 * in the `{data, context}` envelope. This bridge carries no SQL, accepts
 * no SQL from a caller and never falls back to the retired TypeScript
 * readers: missing or invalid configuration, an unregistered Holding or
 * a malformed reply fails closed with 503.
 */
type Holding = Readonly<{ origin: string; holdingSlug: string; holdingId: string; companyId: string }>;
type Settings = Readonly<{ privateBaseUrl: string; timeoutMs: number; holdings: readonly Holding[] }>;

export type CrmPurchaseControls = Readonly<{
  newWork: boolean;
  settleExisting: boolean;
  history: boolean;
  revision: string;
}>;
export type CrmReferencePurchases = Readonly<{
  marketing: CrmPurchaseControls;
  hotel: CrmPurchaseControls;
}>;
export type CrmForecastTotals = Readonly<
  Record<string, Readonly<{ unweightedMinor: string; weightedMinor: string; wonMinor: string }>>
>;
export type CrmWorkspaceView = Readonly<{
  items: Row[];
  branches: Row[];
  campaigns: Row[];
  forecast: CrmForecastTotals;
  canCreate: boolean;
  purchase?: CrmPurchaseControls;
  referencePurchases?: CrmReferencePurchases;
}>;
export type CrmDetailView = Readonly<{
  row: Row;
  companyCurrency: string;
  recipients: Row[];
  customers: Row[];
  quotes: Row[];
  sales: Row[];
  reservations: Row[];
  guestCandidates: Row[];
  sourceOrders: Row[];
  sourceSupport: Row[];
  sourceFollowups: Row[];
  history: Row[];
  canAct: boolean;
  canManage: boolean;
  purchase?: CrmPurchaseControls;
  referencePurchases?: CrmReferencePurchases;
}>;

const unavailable = (): never => {
  throw new ApiError(503, 'CRM_NATIVE_WORKSPACE_DETAIL_UNAVAILABLE', 'The native CRM workspace service is unavailable.');
};
const record = (v: unknown): v is Record<string, unknown> => v !== null && typeof v === 'object' && !Array.isArray(v);
const identifier = (v: unknown): v is string => typeof v === 'string' && v.length > 0 && new TextEncoder().encode(v).length <= 200;
const reservedPorts = new Set([3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080]);

function configuration(raw: string | undefined): Settings {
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

function rows(value: unknown): value is Row[] {
  return Array.isArray(value) && value.every(record);
}

function controls(value: unknown): value is CrmPurchaseControls {
  return record(value) &&
    typeof value.newWork === 'boolean' && typeof value.settleExisting === 'boolean' &&
    typeof value.history === 'boolean' && identifier(value.revision);
}

function purchaseFields(data: Record<string, unknown>): boolean {
  const hasPurchase = 'purchase' in data;
  const hasReferences = 'referencePurchases' in data;
  if (hasPurchase !== hasReferences) return false;
  return !hasPurchase ||
    (controls(data.purchase) && record(data.referencePurchases) &&
      controls(data.referencePurchases.marketing) && controls(data.referencePurchases.hotel));
}

function forecast(value: unknown): value is CrmForecastTotals {
  return record(value) && Object.values(value).every((total) =>
    record(total) && identifier(total.unweightedMinor) && identifier(total.weightedMinor) && identifier(total.wonMinor));
}

function workspaceView(value: unknown): CrmWorkspaceView {
  if (!record(value) || !rows(value.items) || !rows(value.branches) || !rows(value.campaigns) ||
      !forecast(value.forecast) || typeof value.canCreate !== 'boolean' || !purchaseFields(value)) {
    return unavailable();
  }
  return value as unknown as CrmWorkspaceView;
}

function detailView(value: unknown): CrmDetailView {
  if (!record(value) || !record(value.row) || typeof value.companyCurrency !== 'string' ||
      !rows(value.recipients) || !rows(value.customers) || !rows(value.quotes) || !rows(value.sales) ||
      !rows(value.reservations) || !rows(value.guestCandidates) || !rows(value.sourceOrders) ||
      !rows(value.sourceSupport) || !rows(value.sourceFollowups) || !rows(value.history) ||
      typeof value.canAct !== 'boolean' || typeof value.canManage !== 'boolean' || !purchaseFields(value)) {
    return unavailable();
  }
  return value as unknown as CrmDetailView;
}

async function read(actor: WorkContext, path: string): Promise<Record<string, unknown>> {
  const matches = (h: Holding) => h.holdingSlug === actor.holdingSlug && h.holdingId === actor.holdingId && h.companyId === actor.companyId;
  const rawWorkspace = process.env.ERPX_NATIVE_CRM_WORKSPACE_DETAIL_CONFIG;
  const workspace = rawWorkspace === undefined ? undefined : configuration(rawWorkspace);
  const config = workspace?.holdings.some(matches) ? workspace : configuration(process.env.ERPX_NATIVE_CRM_CONFIG);
  const holding = config.holdings.find(matches);
  if (!holding) return unavailable();
  const url = new URL(`/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}${path}`, config.privateBaseUrl);
  const cookie = (await headers()).get('cookie');
  if (!cookie) throw new ApiError(401, 'UNAUTHENTICATED', 'Sign in to read CRM workspace.');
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
    throw new ApiError(response.status, err?.code ?? 'CRM_NATIVE_WORKSPACE_DETAIL_FAILED', err?.message ?? 'The native CRM workspace read was rejected.');
  }
  if (response.status !== 200 || response.headers.get('content-type')?.split(';')[0]?.trim() !== 'application/json') {
    void response.body?.cancel().catch(() => undefined);
    return unavailable();
  }
  const payload: unknown = await response.json().catch((): unknown => null);
  if (!record(payload) || !record(payload.data) || !record(payload.context)) return unavailable();
  return payload.data;
}

/** Read the scoped CRM workspace (records, branches, campaigns, forecast) from the native owner GET. */
export async function nativeCrmWorkspace(actor: WorkContext): Promise<CrmWorkspaceView> {
  return workspaceView(await read(actor, '/crm/workspace'));
}

/** Read one lead's workspace detail from the native owner GET. */
export async function nativeCrmDetail(
  actor: WorkContext,
  leadId: string,
  options: { includeSupport?: boolean } = {},
): Promise<CrmDetailView> {
  if (typeof leadId !== 'string' || !leadId || leadId.length > 200 || /[\u0000-\u001f\u007f]/.test(leadId)) {
    throw new ApiError(422, 'CRM_WORKSPACE_LEAD_INVALID', 'Choose one bounded CRM lead.');
  }
  const query = options.includeSupport === false ? '?support=0' : '';
  return detailView(await read(actor, `/crm/workspace/${encodeURIComponent(leadId)}${query}`));
}
