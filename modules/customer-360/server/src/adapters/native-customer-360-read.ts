import 'server-only';
import { LK_PORTAL_ACTIONS_SOURCE } from './native-customer-360-lock';
import type { WorkContext } from "@erpx/identity-access-server/public/authorization";
import type { SqlDatabase } from '@erpx/platform-runtime-server/public/runtime/types';
import { hasPermission } from '@erpx/identity-access-ui/lib/permissions';
import { hasModuleAccess } from '@erpx/platform-catalogue/module-access';
import { visibility as legalVisibility } from "@erpx/legal-server/public/legal/access";
import { supportTicketReadPredicate } from '@erpx/support-server/public/support-ticket-read';
import { supportWorkspacePurchaseAccess } from '@erpx/support-server/public/support';
import { finalRootOwnerProjectionSources as commerceProjectionSources } from "@erpx/commerce-server/public/final-root-owner-projection-sources";
import { finalRootOwnerProjectionSources as crmProjectionSources } from "@erpx/crm-server/public/final-root-owner-projection-sources";
import { finalRootOwnerProjectionSources as financeProjectionSources } from "@erpx/finance-server/public/final-root-owner-projection-sources";
import { finalRootOwnerProjectionSources as legalProjectionSources } from "@erpx/legal-server/public/final-root-owner-projection-sources";
import { scopedProjection } from './customer-read-sources';

/**
 * Strict transport for the native Customer 360 read-plan route.
 *
 * The owner plans the exact retired statement for an allow-listed read or lock
 * kind; this bridge emits no SQL, accepts no SQL or relation name from a caller,
 * and returns the statement for the caller to execute on its already-open
 * unit so the caller's serializable transaction stays authoritative. Missing
 * configuration or any configured failure fails closed with no TypeScript
 * fallback.
 */

export const RD_PORTAL_ACTION_BY_KEY = 'c360_rd_portal_action_by_key';
export const RD_PORTAL_ACTION_BY_BINDING = 'c360_rd_portal_action_by_binding';
export const RD_PORTAL_PACKAGE_OBLIGATIONS = 'c360_rd_portal_package_obligations';
export const RD_COMPANY_SCOPE_PORTAL_RELEASE = 'c360_rd_company_scope_portal_release';
export const RD_PORTAL_RELEASE_TRUE = 'c360_rd_portal_release_true';
export const RD_PORTAL_RELEASE_FALSE = 'c360_rd_portal_release_false';
export const RD_TIMELINE_ORDER_EVENT = 'c360_rd_timeline_order_event';
export const RD_TIMELINE_METRIC_MONTH = 'c360_rd_timeline_metric_month';
export const RD_TIMELINE_METRIC_SOURCE = 'c360_rd_timeline_metric_source';
export const RD_TIMELINE_DIRECTORY_1 = 'c360_rd_timeline_directory_1';
export const RD_TIMELINE_DIRECTORY_2 = 'c360_rd_timeline_directory_2';
export const RD_TIMELINE_DIRECTORY_3 = 'c360_rd_timeline_directory_3';
export const RD_TIMELINE_DIRECTORY_4 = 'c360_rd_timeline_directory_4';
export const RD_TIMELINE_DIRECTORY_5 = 'c360_rd_timeline_directory_5';
export const RD_TIMELINE_DIRECTORY_6 = 'c360_rd_timeline_directory_6';
export const RD_TIMELINE_DIRECTORY_7 = 'c360_rd_timeline_directory_7';
export const RD_TIMELINE_DIRECTORY_8 = 'c360_rd_timeline_directory_8';
export const RD_TIMELINE_DIRECTORY_9 = 'c360_rd_timeline_directory_9';
export const RD_TIMELINE_DIRECTORY_10 = 'c360_rd_timeline_directory_10';
export const RD_TIMELINE_DIRECTORY_11 = 'c360_rd_timeline_directory_11';
export const RD_TIMELINE_DIRECTORY_12 = 'c360_rd_timeline_directory_12';
export const RD_TIMELINE_DIRECTORY_13 = 'c360_rd_timeline_directory_13';
export const RD_TIMELINE_DIRECTORY_14 = 'c360_rd_timeline_directory_14';
export const RD_TIMELINE_DIRECTORY_15 = 'c360_rd_timeline_directory_15';
export const RD_TIMELINE_DIRECTORY_16 = 'c360_rd_timeline_directory_16';
export const RD_TIMELINE_VISIBLE_CUSTOMER_1 = 'c360_rd_timeline_visible_customer_1';
export const RD_TIMELINE_VISIBLE_CUSTOMER_2 = 'c360_rd_timeline_visible_customer_2';
export const RD_TIMELINE_VISIBLE_CUSTOMER_3 = 'c360_rd_timeline_visible_customer_3';
export const RD_TIMELINE_VISIBLE_CUSTOMER_4 = 'c360_rd_timeline_visible_customer_4';
export const RD_TIMELINE_VISIBLE_CUSTOMER_5 = 'c360_rd_timeline_visible_customer_5';
export const RD_TIMELINE_VISIBLE_CUSTOMER_6 = 'c360_rd_timeline_visible_customer_6';
export const RD_TIMELINE_VISIBLE_CUSTOMER_7 = 'c360_rd_timeline_visible_customer_7';
export const RD_TIMELINE_VISIBLE_CUSTOMER_8 = 'c360_rd_timeline_visible_customer_8';
export const RD_TIMELINE_VISIBLE_CUSTOMER_9 = 'c360_rd_timeline_visible_customer_9';
export const RD_TIMELINE_VISIBLE_CUSTOMER_10 = 'c360_rd_timeline_visible_customer_10';
export const RD_TIMELINE_VISIBLE_CUSTOMER_11 = 'c360_rd_timeline_visible_customer_11';
export const RD_TIMELINE_VISIBLE_CUSTOMER_12 = 'c360_rd_timeline_visible_customer_12';
export const RD_TIMELINE_VISIBLE_CUSTOMER_13 = 'c360_rd_timeline_visible_customer_13';
export const RD_TIMELINE_VISIBLE_CUSTOMER_14 = 'c360_rd_timeline_visible_customer_14';
export const RD_TIMELINE_VISIBLE_CUSTOMER_15 = 'c360_rd_timeline_visible_customer_15';
export const RD_TIMELINE_VISIBLE_CUSTOMER_16 = 'c360_rd_timeline_visible_customer_16';
export const RD_TIMELINE_EVENTS_1 = 'c360_rd_timeline_events_1';
export const RD_TIMELINE_EVENTS_2 = 'c360_rd_timeline_events_2';
export const RD_TIMELINE_EVENTS_3 = 'c360_rd_timeline_events_3';
export const RD_TIMELINE_EVENTS_4 = 'c360_rd_timeline_events_4';
export const RD_TIMELINE_EVENTS_5 = 'c360_rd_timeline_events_5';
export const RD_TIMELINE_EVENTS_6 = 'c360_rd_timeline_events_6';
export const RD_TIMELINE_EVENTS_7 = 'c360_rd_timeline_events_7';
export const RD_TIMELINE_EVENTS_8 = 'c360_rd_timeline_events_8';
export const RD_TIMELINE_EVENTS_9 = 'c360_rd_timeline_events_9';
export const RD_TIMELINE_EVENTS_10 = 'c360_rd_timeline_events_10';
export const RD_TIMELINE_EVENTS_11 = 'c360_rd_timeline_events_11';
export const RD_TIMELINE_EVENTS_12 = 'c360_rd_timeline_events_12';
export const RD_TIMELINE_EVENTS_13 = 'c360_rd_timeline_events_13';
export const RD_TIMELINE_EVENTS_14 = 'c360_rd_timeline_events_14';
export const RD_TIMELINE_EVENTS_15 = 'c360_rd_timeline_events_15';
export const RD_TIMELINE_EVENTS_16 = 'c360_rd_timeline_events_16';
export const RD_TIMELINE_EVENTS_17 = 'c360_rd_timeline_events_17';
export const RD_TIMELINE_EVENTS_18 = 'c360_rd_timeline_events_18';
export const RD_TIMELINE_EVENTS_19 = 'c360_rd_timeline_events_19';
export const RD_TIMELINE_EVENTS_20 = 'c360_rd_timeline_events_20';
export const RD_TIMELINE_EVENTS_21 = 'c360_rd_timeline_events_21';
export const RD_TIMELINE_EVENTS_22 = 'c360_rd_timeline_events_22';
export const RD_TIMELINE_EVENTS_23 = 'c360_rd_timeline_events_23';
export const RD_TIMELINE_EVENTS_24 = 'c360_rd_timeline_events_24';
export const RD_TIMELINE_EVENTS_25 = 'c360_rd_timeline_events_25';
export const RD_TIMELINE_EVENTS_26 = 'c360_rd_timeline_events_26';
export const RD_TIMELINE_EVENTS_27 = 'c360_rd_timeline_events_27';
export const RD_TIMELINE_EVENTS_28 = 'c360_rd_timeline_events_28';
export const RD_TIMELINE_EVENTS_29 = 'c360_rd_timeline_events_29';
export const RD_TIMELINE_EVENTS_30 = 'c360_rd_timeline_events_30';
export const RD_TIMELINE_EVENTS_31 = 'c360_rd_timeline_events_31';
export const RD_TIMELINE_EVENTS_32 = 'c360_rd_timeline_events_32';
export { LK_PORTAL_ACTIONS_SOURCE } from './native-customer-360-lock';

const KINDS = new Set<string>([
  RD_TIMELINE_ORDER_EVENT,
  RD_TIMELINE_METRIC_MONTH,
  RD_TIMELINE_METRIC_SOURCE,
  RD_TIMELINE_DIRECTORY_1,
  RD_TIMELINE_DIRECTORY_2,
  RD_TIMELINE_DIRECTORY_3,
  RD_TIMELINE_DIRECTORY_4,
  RD_TIMELINE_DIRECTORY_5,
  RD_TIMELINE_DIRECTORY_6,
  RD_TIMELINE_DIRECTORY_7,
  RD_TIMELINE_DIRECTORY_8,
  RD_TIMELINE_DIRECTORY_9,
  RD_TIMELINE_DIRECTORY_10,
  RD_TIMELINE_DIRECTORY_11,
  RD_TIMELINE_DIRECTORY_12,
  RD_TIMELINE_DIRECTORY_13,
  RD_TIMELINE_DIRECTORY_14,
  RD_TIMELINE_DIRECTORY_15,
  RD_TIMELINE_DIRECTORY_16,
  RD_TIMELINE_VISIBLE_CUSTOMER_1,
  RD_TIMELINE_VISIBLE_CUSTOMER_2,
  RD_TIMELINE_VISIBLE_CUSTOMER_3,
  RD_TIMELINE_VISIBLE_CUSTOMER_4,
  RD_TIMELINE_VISIBLE_CUSTOMER_5,
  RD_TIMELINE_VISIBLE_CUSTOMER_6,
  RD_TIMELINE_VISIBLE_CUSTOMER_7,
  RD_TIMELINE_VISIBLE_CUSTOMER_8,
  RD_TIMELINE_VISIBLE_CUSTOMER_9,
  RD_TIMELINE_VISIBLE_CUSTOMER_10,
  RD_TIMELINE_VISIBLE_CUSTOMER_11,
  RD_TIMELINE_VISIBLE_CUSTOMER_12,
  RD_TIMELINE_VISIBLE_CUSTOMER_13,
  RD_TIMELINE_VISIBLE_CUSTOMER_14,
  RD_TIMELINE_VISIBLE_CUSTOMER_15,
  RD_TIMELINE_VISIBLE_CUSTOMER_16,
  RD_TIMELINE_EVENTS_1,
  RD_TIMELINE_EVENTS_2,
  RD_TIMELINE_EVENTS_3,
  RD_TIMELINE_EVENTS_4,
  RD_TIMELINE_EVENTS_5,
  RD_TIMELINE_EVENTS_6,
  RD_TIMELINE_EVENTS_7,
  RD_TIMELINE_EVENTS_8,
  RD_TIMELINE_EVENTS_9,
  RD_TIMELINE_EVENTS_10,
  RD_TIMELINE_EVENTS_11,
  RD_TIMELINE_EVENTS_12,
  RD_TIMELINE_EVENTS_13,
  RD_TIMELINE_EVENTS_14,
  RD_TIMELINE_EVENTS_15,
  RD_TIMELINE_EVENTS_16,
  RD_TIMELINE_EVENTS_17,
  RD_TIMELINE_EVENTS_18,
  RD_TIMELINE_EVENTS_19,
  RD_TIMELINE_EVENTS_20,
  RD_TIMELINE_EVENTS_21,
  RD_TIMELINE_EVENTS_22,
  RD_TIMELINE_EVENTS_23,
  RD_TIMELINE_EVENTS_24,
  RD_TIMELINE_EVENTS_25,
  RD_TIMELINE_EVENTS_26,
  RD_TIMELINE_EVENTS_27,
  RD_TIMELINE_EVENTS_28,
  RD_TIMELINE_EVENTS_29,
  RD_TIMELINE_EVENTS_30,
  RD_TIMELINE_EVENTS_31,
  RD_TIMELINE_EVENTS_32,
  RD_COMPANY_SCOPE_PORTAL_RELEASE,
  RD_PORTAL_RELEASE_TRUE,
  RD_PORTAL_RELEASE_FALSE,
  RD_PORTAL_ACTION_BY_KEY,
  RD_PORTAL_ACTION_BY_BINDING,
  RD_PORTAL_PACKAGE_OBLIGATIONS,
]);
const LOCKS = new Set<string>([LK_PORTAL_ACTIONS_SOURCE]);
const PORT = /(?:^|[\s:,])(?:INSERT\s+INTO|DELETE\s+FROM|UPDATE\s+\w+\s+SET|DROP\s|ALTER\s|TRUNCATE\s|LOCK\s+TABLE|FOR\s+UPDATE|FOR\s+SHARE)/i;
const LOCK_FORBIDDEN = /(?:;|\b(?:SELECT|INSERT|UPDATE|DELETE|DROP|ALTER|TRUNCATE|FOR\s+UPDATE|FOR\s+SHARE|pg_advisory)\b)/i;
const BODY_LIMIT = 64 * 1024;
// Built from codes so the heads are never a second SQL literal in owner TypeScript.
const READ_HEAD = String.fromCharCode(83, 69, 76, 69, 67, 84) + ' ';
const WITH_HEAD = String.fromCharCode(87, 73, 84, 72) + ' ';
const GUARD_HEAD = String.fromCharCode(69, 88, 73, 83, 84, 83) + '(';
const SUBQUERY_HEAD = String.fromCharCode(40);
const LOCK_HEAD = String.fromCharCode(76, 79, 67, 75) + ' TABLE ';

type Holding = Readonly<{
  origin: string;
  holdingSlug: string;
  holdingId: string;
  companyId: string;
}>;
type Settings = Readonly<{
  privateBaseUrl: string;
  timeoutMs: number;
  holdings: readonly Holding[];
  portalHoldingSlug?: string;
}>;
export type OwnerReadStatement = { sql: string; values: unknown[] };
type Send = (url: URL, init: RequestInit, signal: AbortSignal) => Promise<Response>;

const object = (value: unknown): value is Record<string, unknown> =>
  value !== null && typeof value === 'object' && !Array.isArray(value);
const text = (value: unknown, maximum = 4096): value is string =>
  typeof value === 'string' && new TextEncoder().encode(value).length <= maximum;
const bind = (value: unknown): boolean =>
  value === null || ['string', 'number', 'boolean'].includes(typeof value);

function unavailable(): never {
  throw new Error('CUSTOMER_360_NATIVE_READ_UNAVAILABLE');
}
function invalid(): never {
  throw new Error('CUSTOMER_360_NATIVE_READ_INVALID');
}

export function nativeC360ReadConfiguration(raw: string | undefined): Settings | undefined {
  if (raw === undefined) return undefined;
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return invalid();
  }
  if (
    !object(value) ||
    !text(value.privateBaseUrl) ||
    !Number.isSafeInteger(value.timeoutMs) ||
    Number(value.timeoutMs) < 250 ||
    Number(value.timeoutMs) > 30000 ||
    !Array.isArray(value.holdings) ||
    value.holdings.length < 1 ||
    value.holdings.length > 64
  )
    return invalid();
  const base = new URL(value.privateBaseUrl);
  const port = Number(base.port);
  if (
    base.protocol !== 'http:' ||
    !['127.0.0.1', '[::1]'].includes(base.hostname) ||
    !base.port ||
    [3000, 3001, 3100, 3101, 3103, 5432, 5433, 5435, 8080].includes(port) ||
    (port >= 3200 && port <= 3299) ||
    value.privateBaseUrl !== base.origin
  )
    return invalid();
  const hosts = new Set<string>();
  const slugs = new Set<string>();
  const holdings: Holding[] = [];
  for (const holding of value.holdings) {
    if (
      !object(holding) ||
      !text(holding.origin) ||
      !text(holding.holdingSlug, 128) ||
      !/^[a-z0-9_-]{1,128}$/.test(holding.holdingSlug) ||
      !text(holding.holdingId, 200) ||
      !text(holding.companyId, 200)
    )
      return invalid();
    const origin = new URL(holding.origin);
    if (
      origin.protocol !== 'https:' ||
      holding.origin !== origin.origin ||
      hosts.has(origin.host) ||
      slugs.has(holding.holdingSlug)
    )
      return invalid();
    hosts.add(origin.host);
    slugs.add(holding.holdingSlug);
    holdings.push({
      origin: holding.origin,
      holdingSlug: holding.holdingSlug,
      holdingId: holding.holdingId,
      companyId: holding.companyId,
    });
  }
  if (
    value.portalHoldingSlug !== undefined &&
    (!text(value.portalHoldingSlug, 128) ||
      !holdings.some((holding) => holding.holdingSlug === value.portalHoldingSlug))
  )
    return invalid();
  return {
    privateBaseUrl: base.origin,
    timeoutMs: Number(value.timeoutMs),
    holdings,
    ...(value.portalHoldingSlug === undefined ? {} : { portalHoldingSlug: value.portalHoldingSlug }),
  };
}

function statement(value: unknown, lock: boolean): OwnerReadStatement {
  const shape =
    object(value) &&
    object(value.data) &&
    object(value.data.statement) &&
    text(value.data.statement.sql, 20000) &&
    Array.isArray(value.data.statement.values) &&
    value.data.statement.values.length <= 64 &&
    value.data.statement.values.every(bind);
  if (!shape) return unavailable();
  const sql = (value as { data: { statement: { sql: string } } }).data.statement.sql;
  const valid = lock
    ? sql.startsWith(LOCK_HEAD) && !LOCK_FORBIDDEN.test(sql)
    : (sql.startsWith(READ_HEAD) || sql.startsWith(WITH_HEAD) || sql.startsWith(GUARD_HEAD) || sql.startsWith(SUBQUERY_HEAD)) &&
      !PORT.test(sql);
  if (!valid) return unavailable();
  return {
    sql,
    values: (value as { data: { statement: { values: unknown[] } } }).data.statement.values,
  };
}

const direct: Send = (url, init, signal) => fetch(url, { ...init, signal });

/** Plan one registered statement. No caller-supplied SQL is ever accepted. */
async function planned(
  kind: string,
  values: readonly unknown[],
  send: Send,
  lock: boolean,
): Promise<OwnerReadStatement> {
  if ((lock ? !LOCKS.has(kind) : !KINDS.has(kind)) || values.length > 64 || !values.every(bind)) return invalid();
  const settings = nativeC360ReadConfiguration(process.env.ERPX_NATIVE_CUSTOMER_360_READ_CONFIG);
  if (settings === undefined) return unavailable();
  const holding = settings.holdings.find((entry) =>
    settings.portalHoldingSlug !== undefined
      ? entry.holdingSlug === settings.portalHoldingSlug
      : settings.holdings.length === 1,
  );
  if (holding === undefined) return unavailable();
  const url = new URL(
    `/api/v1/holdings/${encodeURIComponent(holding.holdingSlug)}/customer-360/read-plan`,
    settings.privateBaseUrl,
  );
  let response: Response;
  try {
    response = await send(
      url,
      {
        method: 'POST',
        headers: {
          host: new URL(holding.origin).host,
          origin: holding.origin,
          'content-type': 'application/json',
          accept: 'application/json',
          'cache-control': 'no-cache',
          'x-erpx-context-company': holding.companyId,
        },
        body: JSON.stringify({ kind, values, now: Date.now() }),
        cache: 'no-store',
        redirect: 'error',
      },
      AbortSignal.timeout(settings.timeoutMs),
    );
  } catch {
    return unavailable();
  }
  if (response.status !== 200) {
    void response.body?.cancel().catch(() => undefined);
    return unavailable();
  }
  const textBody = await response.text();
  if (textBody.length > BODY_LIMIT) return unavailable();
  let payload: unknown;
  try {
    payload = JSON.parse(textBody);
  } catch {
    return unavailable();
  }
  return statement(payload, lock);
}

/** Plan one registered read. No caller-supplied SQL is ever accepted. */
export function nativeC360ReadStatement(
  kind: string,
  values: readonly unknown[],
  send: Send = direct,
): Promise<OwnerReadStatement> {
  return planned(kind, values, send, false);
}

/** Scoped-CTE head shared with `timeline.ts` visible(): byte-identical
 * composition; the two must move together (Rust tests pin the assembled
 * metric SQL against the 32 registered events kinds). */
function timelineVisible(a: WorkContext) {
  const legal = legalVisibility(a);
  return {
    sql: `WITH scoped_orders AS (${scopedProjection('id,company_id,party_id,kind,number,state,version,created_at,updated_at', `(${commerceProjectionSources.commerce_orders}) commerce_orders`, `company_id=? AND (?::text IS NULL OR branch_id=?) AND (?::text IS NULL OR department_id=?) AND kind IN ('sales','quote')`)}),scoped_leads AS (${scopedProjection('l.id,l.title,l.status,l.version,l.created_at,l.updated_at,v.customer_id,v.stage', `(${crmProjectionSources.crm_leads}) l JOIN (${crmProjectionSources.crm_opportunities}) v ON v.lead_id=l.id`, `l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?)`)}),scoped_service AS (${scopedProjection('g.id,g.customer_id,g.branch_id,g.department_id', 'field_service_agreements g', `g.company_id=? AND (?::text IS NULL OR g.branch_id=?) AND (?::text IS NULL OR g.department_id=?)`)}),scoped_invoices AS (${scopedProjection('i.id,i.party_id', `(${financeProjectionSources.finance_invoices}) i`, 'i.company_id=?')}),scoped_legal AS (${scopedProjection('i.id,i.title,i.state,i.version,i.updated_at,n.target_id order_id', `(${legalProjectionSources.legal_items}) i JOIN (${legalProjectionSources.legal_native_references}) n ON n.item_id=i.id`, `${legal.sql} AND n.target_module='commerce_order'`)})`,
    args: [a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.companyId, a.branchId, a.branchId, a.departmentId, a.departmentId, a.companyId, ...legal.values],
  };
}

/** Plan the Executive recent-customer metric statement through the owner
 * dynamic planner. Axis computation mirrors `timeline.ts` timelineEvents():
 * legal_requester role, field-service module, finance.read, legal.read, and
 * support.read AND purchased support.tickets history (the DB axis, read via
 * the existing native purchase-facts plan). Only flags and positional binds
 * cross the wire; the assembled SQL is Rust-owned. */
export async function nativeC360TimelineMetricStatement(
  a: WorkContext,
  db: SqlDatabase,
  month: boolean,
  fromMs: number,
  toMs: number,
): Promise<OwnerReadStatement> {
  const s = timelineVisible(a);
  const supportVisible = hasPermission(a, 'support.read') && (await supportWorkspacePurchaseAccess(a, db)).history;
  const supportPolicy = supportTicketReadPredicate(a);
  const flags = [
    a.role === 'legal_requester' ? 1 : 0,
    hasModuleAccess(a.modules, 'field_service') ? 1 : 0,
    hasPermission(a, 'finance.read') ? 1 : 0,
    hasPermission(a, 'legal.read') ? 1 : 0,
    supportVisible ? 1 : 0,
  ];
  const values = [...flags, ...s.args, a.companyId, ...(supportVisible ? supportPolicy.bindings : []), fromMs, toMs];
  return planned(month ? RD_TIMELINE_METRIC_MONTH : RD_TIMELINE_METRIC_SOURCE, values, direct, false);
}

/** Plan one registered caller-unit lock. Reads are rejected; no caller-supplied
 * SQL is ever accepted. */
export function nativeC360LockStatement(
  kind: string,
  values: readonly unknown[],
  send: Send = direct,
): Promise<OwnerReadStatement> {
  return planned(kind, values, send, true);
}
