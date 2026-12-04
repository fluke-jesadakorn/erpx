import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
const workflow = vi.hoisted(() => ({ assertion: vi.fn(), assertionPlan: vi.fn() }));
vi.mock('@erpx/workflow-server/public/command-assertions', () => ({ assertion: workflow.assertion, assertionPlan: workflow.assertionPlan }));
import { purchasedCapabilityPredicate } from '@erpx/commercial-server/public/purchased-capability-sql';
import { assignmentReadSql } from '@erpx/identity-access-server/public/record-source-authority';
import { salesRecipientEligibility } from '@erpx/sales-server/public/sales-recipient';
import {
  nativeCrmReadAll,
  nativeCrmReadFirst,
  nativeCrmGuard,
  CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION,
  CRM_GUARD_ATTACHMENT_FILE_ACCOUNT_SOURCE,
  CRM_GUARD_ATTACHMENT_FILE_AUTHORITY,
  CRM_GUARD_ATTACHMENT_FILE_OPPORTUNITY_SOURCE,
  CRM_GUARD_ATTACHMENT_OPPORTUNITY_VERSION,
  CRM_RD_ANALYTICS_PROPERTY_OPTIONS,
  CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED,
  CRM_RD_ATTACHMENT_ACCOUNT_IMAGE,
  CRM_RD_ATTACHMENT_ACCOUNT_SOURCE,
  CRM_RD_ATTACHMENT_OPPORTUNITY_IMAGE,
  CRM_RD_ATTACHMENT_OPPORTUNITY_SOURCE,
  CRM_RD_NATIVE_IDENTITY_EXISTS,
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
import { actorScopeSql, crmAccountCreatedByScopeSql, crmAssignmentScopeExistsSql, crmClockCteSql, crmPurchaseAccountRows, crmPurchaseOpportunityRows } from '../../../modules/crm/server/src/adapters/purchases';
import { crmClockedReadSql } from '../../../modules/crm/server/src/adapters/read-tail-r39-sql';
import { crmJsonbAggregateSql } from '../../../modules/crm/server/src/adapters/read-tail-r49-sql';
import { crmOpportunityOwnerGuardSql } from '../../../modules/crm/server/src/adapters/read-tail-r27-sql';
import { crmAccountAttachmentSourceSql, crmAccountImageReadSql, crmAccountVersionGuardSql } from '../../../modules/crm/server/src/adapters/read-tail-r29-sql';
import { crmOpportunitySourceAnchorSql } from '../../../modules/crm/server/src/adapters/read-tail-r36-sql';
import { crmScalarSubquerySql } from '../../../modules/crm/server/src/adapters/read-tail-r43-sql';
import { crmSelectExprSql } from '../../../modules/crm/server/src/adapters/read-tail-r50-sql';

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

/* ------------------------------------------------------------------------- *
 * Workspace read and guard family (identities, records, attachments, analytics)
 * ------------------------------------------------------------------------- */

const relatedAgg = (alias: string, from: string) =>
  `${crmJsonbAggregateSql(`${alias}) ORDER BY ${alias}.id) FROM ${from}`)}`;
const nativeImage = (rows: string, predicate: string) =>
  `'native',(${crmJsonbAggregateSql(`native)) FROM (${rows}) native WHERE ${predicate}`)})`;
const accountImage = crmAccountImageReadSql(
  relatedAgg('contact', 'crm_contacts contact WHERE contact.account_id=account.id AND contact.company_id=account.company_id'),
  relatedAgg('lead', 'crm_leads lead WHERE lead.account_id=account.id AND lead.company_id=account.company_id'),
  nativeImage(crmPurchaseAccountRows, 'native.id=account.id AND native.company_id=account.company_id'),
);
const opportunityImage = crmOpportunitySourceAnchorSql(
  `jsonb_build_object('opportunity',to_jsonb(opportunity),'lead',to_jsonb(lead),'account',to_jsonb(account),'contact',to_jsonb(contact),
  'guestLinks',(${relatedAgg('link', 'crm_guest_links link WHERE link.company_id=lead.company_id AND link.contact_id=lead.contact_id')}),
  ${nativeImage(crmPurchaseOpportunityRows, 'native.id=lead.id AND native.company_id=lead.company_id')})::text image,
  opportunity.customer_id,opportunity.quote_id,opportunity.sales_id,opportunity.reservation_id`,
  `
  LEFT JOIN crm_accounts account ON account.id=lead.account_id AND account.company_id=lead.company_id
  LEFT JOIN crm_contacts contact ON contact.id=lead.contact_id AND contact.account_id=account.id AND contact.company_id=lead.company_id
  WHERE opportunity.id=? AND lead.company_id=?`,
);
const opportunitySource = crmOpportunitySourceAnchorSql(
  `jsonb_build_object('opportunity',to_jsonb(opportunity)-'version'-'updated_at','lead',to_jsonb(lead)-'version'-'updated_at','native',native.witness)::text\n`,
  ` JOIN (${crmPurchaseOpportunityRows}) native ON native.id=lead.id AND native.company_id=lead.company_id
 WHERE opportunity.id=? AND lead.company_id=? AND (?::text IS NULL OR lead.branch_id=?) AND (?::text IS NULL OR lead.department_id=?)`,
);
const accountSource = crmAccountAttachmentSourceSql(crmPurchaseAccountRows, `${crmAccountCreatedByScopeSql}`);
const clock = `report_clock${crmClockCteSql}`;
const propertyOptions = (access: boolean) => crmClockedReadSql(clock, `property.id,property.name FROM pms_properties property CROSS JOIN report_clock WHERE property.company_id=? AND (?::text IS NULL OR property.branch_id=?) ${access ? `AND ${purchasedCapabilityPredicate('property.company_id', 'pms.reservations', 'history', 'report_clock.now_ms')} AND ${crmAssignmentScopeExistsSql('property.company_id,property.branch_id,?::text department_id', 'hotel_scope', 'pms.read')}` : ''} ORDER BY property.name`);
const nativeIdentity = 'SELECT 1 FROM (SELECT id FROM crm_leads UNION ALL SELECT id FROM crm_lead_activities UNION ALL SELECT id FROM crm_opportunities UNION ALL SELECT id FROM crm_accounts UNION ALL SELECT id FROM crm_contacts UNION ALL SELECT id FROM crm_guest_links) actual WHERE id=?';
const opportunityGuard = crmOpportunityOwnerGuardSql(salesRecipientEligibility('l', 'l.owner_id'));
const accountGuard = crmAccountVersionGuardSql(`${crmAccountCreatedByScopeSql}`);
const authorityGuard = crmScalarSubquerySql(assignmentReadSql('crm_file_scope', 'commerce.sales'), `${actorScopeSql} crm_file_scope`);

const workspaceReads = [
  ['ATTACHMENT_ACCOUNT_IMAGE', CRM_RD_ATTACHMENT_ACCOUNT_IMAGE, accountImage, 2],
  ['ATTACHMENT_OPPORTUNITY_IMAGE', CRM_RD_ATTACHMENT_OPPORTUNITY_IMAGE, opportunityImage, 2],
  ['ATTACHMENT_ACCOUNT_SOURCE', CRM_RD_ATTACHMENT_ACCOUNT_SOURCE, crmSelectExprSql(`${accountSource}) witness`), 7],
  ['ATTACHMENT_OPPORTUNITY_SOURCE', CRM_RD_ATTACHMENT_OPPORTUNITY_SOURCE, crmSelectExprSql(`${opportunitySource}) witness`), 6],
  ['ANALYTICS_PROPERTY_OPTIONS', CRM_RD_ANALYTICS_PROPERTY_OPTIONS, propertyOptions(false), 3],
  ['ANALYTICS_PROPERTY_OPTIONS_SCOPED', CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED, propertyOptions(true), 7],
  ['NATIVE_IDENTITY_EXISTS', CRM_RD_NATIVE_IDENTITY_EXISTS, nativeIdentity, 1],
] as const;
const workspaceGuards = [
  ['ATTACHMENT_ACCOUNT_VERSION', CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION, accountGuard, 8],
  ['ATTACHMENT_OPPORTUNITY_VERSION', CRM_GUARD_ATTACHMENT_OPPORTUNITY_VERSION, opportunityGuard, 8],
  ['ATTACHMENT_FILE_AUTHORITY', CRM_GUARD_ATTACHMENT_FILE_AUTHORITY, authorityGuard, 6],
  ['ATTACHMENT_FILE_ACCOUNT_SOURCE', CRM_GUARD_ATTACHMENT_FILE_ACCOUNT_SOURCE, `(${accountSource})::jsonb=?::jsonb`, 8],
  ['ATTACHMENT_FILE_OPPORTUNITY_SOURCE', CRM_GUARD_ATTACHMENT_FILE_OPPORTUNITY_SOURCE, `(${opportunitySource})::jsonb=?::jsonb`, 7],
] as const;

const readLiteral = (suffix: string) =>
  src('native_read_workspace_sql.rs').match(new RegExp(`const SQL_${suffix}: &str = r#"([\\s\\S]*?)"#;`))?.[1] ?? '';
const guardLiteral = (suffix: string) =>
  src('native_guard_sql.rs').match(new RegExp(`kind: CRM_GUARD_${suffix},[\\s\\S]*?condition: r#"([\\s\\S]*?)"#,`))?.[1] ?? '';

describe('native CRM workspace read registry', () => {
  beforeEach(() => {
    workflow.assertionPlan.mockReset();
    workflow.assertionPlan.mockReturnValue({
      withContext() { return this; },
      async run() { return { results: [], success: true, meta: { changes: 1, duration: 0 } }; },
    });
  });

  it('registers every workspace read kind with its exact bind count', () => {
    const registry = src('native_read_workspace_sql.rs');
    for (const [suffix, kind, , binds] of workspaceReads) {
      expect(kind).toBe(`crm_rd_${suffix.toLowerCase()}`);
      expect(registry).toContain(`pub const CRM_RD_${suffix}: &str = "${kind}";`);
      expect(registry).toMatch(new RegExp(`kind: CRM_RD_${suffix}, sql: SQL_${suffix}, bind_count: ${binds} \\};`));
      expect(readLiteral(suffix).split('?').length - 1).toBe(binds);
    }
  });

  it('registers every workspace guard kind with its exact bind count', () => {
    const registry = src('native_guard_sql.rs');
    for (const [suffix, kind, , binds] of workspaceGuards) {
      expect(kind).toBe(`crm_guard_${suffix.toLowerCase()}`);
      expect(registry).toContain(`pub const CRM_GUARD_${suffix}: &str = "${kind}";`);
      expect(registry).toMatch(new RegExp(`kind: CRM_GUARD_${suffix},[\\s\\S]*?bind_count: ${binds},`));
      expect(guardLiteral(suffix).split('?').length - 1).toBe(binds);
    }
  });

  it('keeps every retired literal byte-identical to the TypeScript renderer', () => {
    for (const [suffix, , sql, binds] of workspaceReads) {
      expect(readLiteral(suffix), suffix).toBe(sql);
      expect(readLiteral(suffix).split('?').length - 1).toBe(binds);
    }
    for (const [suffix, , sql, binds] of workspaceGuards) {
      expect(guardLiteral(suffix), suffix).toBe(sql);
      expect(guardLiteral(suffix).split('?').length - 1).toBe(binds);
    }
  });

  it('plans the owner read in Rust and runs it on the caller unit with the same binds', async () => {
    const values = ['company', 'branch', 'branch', 'department', 'assignment', 'user', 'role'];
    const fetchMock = stubFetch({ data: { statements: [{ sql: plannedSql, values }] } });
    const { db, prepared, bound } = fakeDb();
    await nativeCrmReadAll(CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED, values, db as never);
    expect(prepared).toEqual([plannedSql]);
    expect(bound).toEqual([values]);
    const [url, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    expect(String(url)).toContain('/api/v1/holdings/acme/crm/command-plan');
    expect(JSON.parse(init.body as string)).toEqual({ kind: CRM_RD_ANALYTICS_PROPERTY_OPTIONS_SCOPED, values, now: expect.any(Number) });
    expect(JSON.stringify(init.body)).not.toContain('SELECT');
  });

  it('plans the guard condition and hands it to the caller-unit assertion path', async () => {
    const values = ['account-1', 'company', 3, 'branch', 'user', 'branch', 'department', 'department'];
    const planned = 'EXISTS(SELECT 1 FROM crm_accounts account WHERE account.id=? AND account.company_id=? AND account.version=?)';
    const fetchMock = stubFetch({ data: { statements: [{ sql: planned, values }] } });
    const { db } = fakeDb();
    const guard = nativeCrmGuard(CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION, 'command-1', 'attachment-owner-0', values, db as never, 'company');
    await guard.run();
    expect(workflow.assertionPlan).toHaveBeenCalledWith(db, 'command-1', 'attachment-owner-0', { sql: planned, values });
    const [url, init] = fetchMock.mock.calls[0] as unknown as [URL, RequestInit];
    expect(String(url)).toContain('/api/v1/holdings/acme/crm/command-plan');
    expect(JSON.parse(init.body as string)).toEqual({ kind: CRM_GUARD_ATTACHMENT_ACCOUNT_VERSION, values, now: expect.any(Number) });
  });

  it('leaves no retired attachment, identity or analytics SQL in the adapters', () => {
    const read = src('attachment-read.ts');
    const purchase = src('attachment-purchases.ts');
    const service = src('attachments-service-facts.ts');
    const identities = src('identities.ts');
    const analytics = src('analytics.ts');
    expect(read).not.toContain('crmAccountImageReadSql');
    expect(read).not.toContain('crmOpportunitySourceAnchorSql');
    expect(purchase).not.toContain('database.prepare(crmSelectExprSql');
    expect(service).not.toContain('assertion(');
    expect(service).not.toContain('crmSelectOneSql');
    expect(identities).not.toContain('activeCustomerPartiesSql');
    expect(analytics).not.toContain('crmClockedReadSql(clock,`property.id');
  });
});
