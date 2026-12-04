import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
import {
  nativeCrmReadAll,
  nativeCrmReadFirst,
  CRM_RD_ACTIVE_CUSTOMER_PARTIES,
  CRM_RD_CASE_EVENT_CREATE_SNAPSHOT,
  CRM_RD_COLLAB_NOTIFICATION_LEAD,
  CRM_RD_LEAD_CAMPAIGN_OPTIONS,
  CRM_RD_LEAD_CURRENCY,
  CRM_RD_LEAD_GUEST_CANDIDATES,
  CRM_RD_LEAD_GUEST_RESERVATIONS,
  CRM_RD_LEAD_QUOTES,
  CRM_RD_LEAD_RECIPIENT_OWNERS,
  CRM_RD_LEAD_SALES,
  CRM_RD_LEAD_SOURCE_FOLLOWUPS,
  CRM_RD_LEAD_SOURCE_ORDERS,
  CRM_RD_MARKETING_ASSIGNMENT_ALLOWED,
  CRM_RD_MARKETING_CAMPAIGN_EXISTS,
  CRM_RD_MARKETING_CANDIDATE,
  CRM_RD_MARKETING_CANDIDATE_SCOPED,
  CRM_RD_OPPORTUNITY_LEAD,
  CRM_RD_PURCHASE_OPPORTUNITY_EXISTS,
  CRM_RD_PURCHASE_OPPORTUNITY_WITNESS,
} from '../../../modules/crm/server/src/adapters/native-crm-read';
import { collaborationNotificationLead } from '../../../modules/crm/server/src/adapters/collaboration-notification-lead';

const owner = resolve(__dirname, '../../../modules/crm/server/src');
const src = (name: string) => readFileSync(resolve(owner, 'adapters', name), 'utf8');

/** Every kind in the lead and purchase-witness read family, with the exact
 *  positional bind count registered by the Rust owner. */
const family = [
  [CRM_RD_LEAD_CAMPAIGN_OPTIONS, 1],
  [CRM_RD_LEAD_CURRENCY, 1],
  [CRM_RD_LEAD_RECIPIENT_OWNERS, 3],
  [CRM_RD_ACTIVE_CUSTOMER_PARTIES, 1],
  [CRM_RD_LEAD_QUOTES, 4],
  [CRM_RD_LEAD_SALES, 2],
  [CRM_RD_LEAD_GUEST_CANDIDATES, 3],
  [CRM_RD_LEAD_GUEST_RESERVATIONS, 4],
  [CRM_RD_LEAD_SOURCE_ORDERS, 6],
  [CRM_RD_LEAD_SOURCE_FOLLOWUPS, 6],
  [CRM_RD_OPPORTUNITY_LEAD, 1],
  [CRM_RD_PURCHASE_OPPORTUNITY_EXISTS, 2],
  [CRM_RD_PURCHASE_OPPORTUNITY_WITNESS, 2],
  [CRM_RD_MARKETING_ASSIGNMENT_ALLOWED, 1],
  [CRM_RD_MARKETING_CANDIDATE_SCOPED, 6],
  [CRM_RD_CASE_EVENT_CREATE_SNAPSHOT, 3],
  [CRM_RD_MARKETING_CANDIDATE, 2],
  [CRM_RD_MARKETING_CAMPAIGN_EXISTS, 2],
] as const;

const envKey = 'ERPX_NATIVE_CRM_CONFIG';
const original = process.env[envKey];
const plannedSql = 'SELECT lead_id FROM crm_lead_activities WHERE id=? AND company_id=?';
const stubFetch = (payload: unknown, status = 200) => {
  const fetchMock = vi.fn(async () => ({
    status,
    body: { cancel: vi.fn(async () => undefined) },
    json: async () => payload,
  }));
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
};

beforeEach(() => {
  process.env[envKey] = JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:44994',
    timeoutMs: 1000,
    holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
  });
});
afterEach(() => {
  if (original === undefined) delete process.env[envKey];
  else process.env[envKey] = original;
  vi.unstubAllGlobals();
});

const fakeDb = () => {
  const bound: unknown[][] = [];
  const prepared: string[] = [];
  let batched: { sql: string; values: unknown[] }[] = [];
  const db = {
    prepare(sql: string) {
      prepared.push(sql);
      return {
        bind(...values: unknown[]) { bound.push(values); return this; },
      };
    },
    async batch(statements: { __sql?: string; __values?: unknown[] }[]) {
      batched = statements.map((s) => ({ sql: s.__sql ?? prepared[0] ?? '', values: s.__values ?? bound[0] ?? [] }));
      return [{ results: [{ lead_id: 'lead-1' }], success: true, meta: { changes: 0, duration: 0 } }];
    },
    async exec() { return { count: 0, duration: 0 }; },
  };
  return { db, bound, prepared, get batched() { return batched; } };
};

describe('native CRM caller-unit read plan', () => {
  it('exposes an allow-listed CRM_RD_* kind with no SQL on the wire', () => {
    expect(CRM_RD_COLLAB_NOTIFICATION_LEAD).toBe('crm_rd_collab_notification_lead');
  });

  it('plans the owner read in Rust and runs it on the caller unit', async () => {
    const fetchMock = stubFetch({ data: { statements: [{ sql: plannedSql, values: ['activity-1', 'company'] }] } });
    const { db } = fakeDb();
    const row = await nativeCrmReadFirst<{ lead_id: string }>(CRM_RD_COLLAB_NOTIFICATION_LEAD, ['activity-1', 'company'], db as never);
    expect(row).toEqual({ lead_id: 'lead-1' });
    const [url, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    expect(String(url)).toContain('/api/v1/holdings/acme/crm/command-plan');
    const body = JSON.parse(init.body as string) as { kind: string; values: unknown[] };
    expect(body.kind).toBe('crm_rd_collab_notification_lead');
    expect(body.values).toEqual(['activity-1', 'company']);
    expect(JSON.stringify(body)).not.toContain('SELECT');
  });

  it('switched adapter carries no SQL and returns the planned row', async () => {
    stubFetch({ data: { statements: [{ sql: plannedSql, values: ['activity-1', 'company'] }] } });
    const { db, prepared } = fakeDb();
    const row = await collaborationNotificationLead(db as never, 'activity-1', 'company');
    expect(row).toEqual({ lead_id: 'lead-1' });
    expect(prepared).toEqual([plannedSql]);
  });

  it('fails closed when the native transport is not configured', async () => {
    delete process.env[envKey];
    await expect(nativeCrmReadAll(CRM_RD_COLLAB_NOTIFICATION_LEAD, ['activity-1', 'company'], fakeDb().db as never))
      .rejects.toMatchObject({ status: 503 });
  });

  it('registers every lead and purchase-witness kind in the Rust owner registry', () => {
    const rust = src('native_read_lead_sql.rs');
    for (const [kind] of family) expect(rust).toContain(`"${kind}"`);
    expect(rust.match(/bind_count: \d+ };/g)).toHaveLength(family.length);
    expect(rust).toContain('pub const READS: &[NativeReadStatement]');
  });

  it('plans a lead family read and executes it on the caller unit with the same binds', async () => {
    const planned = 'SELECT o.id,o.number,o.version,o.state FROM commerce_orders o WHERE o.company_id=? AND o.party_id=? AND o.branch_id=? AND o.department_id IS NOT DISTINCT FROM ?::text';
    const values = ['company', 'party', 'branch', null];
    const fetchMock = stubFetch({ data: { statements: [{ sql: planned, values }] } });
    const { db, prepared, bound } = fakeDb();
    await nativeCrmReadAll(CRM_RD_LEAD_QUOTES, values, db as never);
    expect(prepared).toEqual([planned]);
    expect(bound).toEqual([values]);
    const [url, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    expect(String(url)).toContain('/api/v1/holdings/acme/crm/command-plan');
    expect(JSON.parse(init.body as string)).toEqual({ kind: CRM_RD_LEAD_QUOTES, values, now: expect.any(Number) });
    expect(JSON.stringify(init.body)).not.toContain('SELECT');
  });

  it('keeps the retired SQL out of the lead and purchase adapters', () => {
    const leads = src('leads.ts'), purchases = src('purchases.ts');
    expect(leads).toContain('CRM_RD_LEAD_QUOTES');
    expect(leads).toContain('CRM_RD_LEAD_SALES');
    expect(leads).toContain('CRM_RD_LEAD_SOURCE_ORDERS');
    expect(leads).toContain('CRM_RD_LEAD_SOURCE_FOLLOWUPS');
    expect(leads).toContain('CRM_RD_OPPORTUNITY_LEAD');
    expect(leads).not.toContain('crmGuestLinkReservationSourceSql(');
    expect(leads).not.toContain('crmCommerceOrderReadSql(');
    expect(leads).not.toContain('crmScopedDescListSql(');
    expect(purchases).toContain('CRM_RD_PURCHASE_OPPORTUNITY_EXISTS');
    expect(purchases).toContain('CRM_RD_PURCHASE_OPPORTUNITY_WITNESS');
    expect(purchases).toContain('CRM_RD_MARKETING_CANDIDATE_SCOPED');
    expect(purchases).toContain('CRM_RD_CASE_EVENT_CREATE_SNAPSHOT');
    expect(purchases).not.toContain('opportunityWitnessSql');
    expect(purchases).not.toContain('crmMarketingCandidateRows');
  });

  it('pins the family bind counts next to the Rust declarations', () => {
    const rust = src('native_read_lead_sql.rs');
    for (const [kind, binds] of family) {
      const name = rust.split('\n').find(line => line.includes(`"${kind}"`))?.match(/CRM_RD_[A-Z_]+/)?.[0];
      expect(name, kind).toBeTruthy();
      const declaration = rust.split('\n').find(line => line.includes(`kind: ${name},`));
      expect(declaration, kind).toContain(`bind_count: ${binds} }`);
    }
  });
});
