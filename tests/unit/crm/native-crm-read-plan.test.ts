import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
vi.mock('server-only', () => ({}));
const workflow = vi.hoisted(() => ({ assertion: vi.fn(), assertionPlan: vi.fn() }));
vi.mock('@erpx/workflow-server/public/command-assertions', () => ({ assertion: workflow.assertion, assertionPlan: workflow.assertionPlan }));
vi.mock('@erpx/commercial-server/public/purchase-command-boundary', async importOriginal => {
  const actual = await importOriginal<Record<string, unknown>>();
  return { ...actual, commercePackageEnforcementMode: async () => 'enforced' };
});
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
  CRM_RD_ANALYTICS_OWNER_OPTIONS,
  CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED,
  CRM_RD_ANALYTICS_EVENTS,
  CRM_RD_ANALYTICS_EVENTS_SCOPED,
  CRM_RD_ANALYTICS_OVERDUE,
  CRM_RD_ANALYTICS_OVERDUE_SCOPED,
  CRM_RD_ANALYTICS_QUALIFICATION_EVENTS,
  CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED,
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
  CRM_RD_ATTACHMENT_ACCOUNT_POLICY,
  CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY,
  CRM_RD_COMMAND_RECEIPT_EXISTS,
  CRM_RD_OPPORTUNITY_LEAD_EXISTS,
  CRM_RD_PURCHASE_SOURCE_LEAD,
  CRM_RD_PURCHASE_SOURCE_ACTIVITY,
  CRM_RD_PURCHASE_SOURCE_ACCOUNT,
  CRM_RD_PURCHASE_SOURCE_CONTACT,
  CRM_RD_PURCHASE_SOURCE_GUEST_LINK,
  CRM_RD_LEAD_ELIGIBLE_OWNER,
  CRM_RD_LEAD_ACTIVITY_ELIGIBLE_OWNER,
  CRM_RD_HOTEL_RESERVATION_EXISTS,
  CRM_RD_OPPORTUNITY_SALES_SOURCE,
  CRM_RD_OPPORTUNITY_RESERVATION_SOURCE,
  CRM_RD_WORKSPACE_RECORD_SOURCE,
  CRM_RD_LEAD_BRANCH_OPTIONS,
  CRM_RD_ANALYTICS_BRANCH_OPTIONS,
  CRM_RD_LEAD_OPPORTUNITY_EVIDENCE,
  CRM_RD_METRIC_SCOPE_ALLOWED,
  CRM_RD_ANALYTICS_CURRENT_COMMERCE_READ,
  CRM_RD_ANALYTICS_CURRENT_RECORDS_MARKETING,
  CRM_RD_ANALYTICS_CURRENT_PMS_READ,
  CRM_RD_ANALYTICS_CURRENT_FINANCE_READ,
  CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_READ,
  CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_SALES,
  CRM_RD_ASSIGNMENT_ALLOWED_RECORDS_READ,
  CRM_RD_ASSIGNMENT_ALLOWED_RECORDS_WRITE,
  CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_APPROVE,
  CRM_RD_ASSIGNMENT_ALLOWED_PMS_READ,
  CRM_RD_REFERENCE_ALLOWED_COMMERCE_READ,
  CRM_RD_REFERENCE_ALLOWED_RECORDS_READ,
  CRM_RD_REFERENCE_ALLOWED_PMS_READ,
  CRM_RD_MARKETING_CANDIDATE_EXISTS,
} from '../../../modules/crm/server/src/adapters/native-crm-read';
import { collaborationNotificationLead } from '../../../modules/crm/server/src/adapters/collaboration-notification-lead';
import { actorScopeSql, crmAccountCreatedByScopeSql, crmAssignmentModuleExists, crmAssignmentScopeExistsSql, crmClockCteSql, crmPurchaseAccountRows, crmPurchaseActivityRows, crmPurchaseContactRows, crmPurchaseGuestLinkRows, crmPurchaseLeadRows, crmPurchaseOpportunityRows, crmHotelReservationProbeSql, crmOpportunityExistsSql, crmOpportunityLeadSql, crmLeadVersionProjection, crmBranchOptionsSql } from '../../../modules/crm/server/src/adapters/purchases';
import { crmAssignmentModuleExistsSql } from '../../../modules/crm/server/src/adapters/read-tail-r35-sql';
import { crmClockedReadSql } from '../../../modules/crm/server/src/adapters/read-tail-r39-sql';
import { crmCurrentScopeAllowedSql } from '../../../modules/crm/server/src/adapters/read-tail-r30-sql';
import { crmMarketingCandidateSources } from '@erpx/marketing-server/public/crm-purchase-sources';
import { crmJsonbAggregateSql } from '../../../modules/crm/server/src/adapters/read-tail-r49-sql';
import { crmOpportunityOwnerGuardSql, crmOpportunityOwnerReadSql } from '../../../modules/crm/server/src/adapters/read-tail-r27-sql';
import { crmOpportunityProbeSql } from '../../../modules/crm/server/src/adapters/read-tail-r28-sql';
import { crmAccountAttachmentSourceSql, crmAccountImageReadSql, crmAccountPolicyReadSql, crmAccountVersionGuardSql } from '../../../modules/crm/server/src/adapters/read-tail-r29-sql';
import { crmOwnedSourceRowSql } from '../../../modules/crm/server/src/adapters/read-tail-r34-sql';
import { crmCreatorLeadScopeSql } from '../../../modules/crm/server/src/adapters/read-tail-r24-sql';
import { crmDistinctOwnerSql, crmLeadRowSourceSql } from '../../../modules/crm/server/src/adapters/read-tail-r40-sql';
import { crmUnionAllSql } from '../../../modules/crm/server/src/adapters/read-tail-r44-sql';
import { crmOpportunitySourceAnchorSql } from '../../../modules/crm/server/src/adapters/read-tail-r36-sql';
import { crmScalarSubquerySql } from '../../../modules/crm/server/src/adapters/read-tail-r43-sql';
import { crmSelectExprSql } from '../../../modules/crm/server/src/adapters/read-tail-r50-sql';
import { crmHotelReservationSources } from '@erpx/pms-server/public/crm-purchase-sources';
import { crmCommerceOrderSources } from '@erpx/commerce-server/public/crm-purchase-sources';
import { crmCaseEventLeadReadSql } from '../../../modules/crm/server/src/adapters/read-tail-r26-sql';
import { crmLeadProjectionScope } from '../../../modules/crm/server/src/adapters/record-purchases';
import { audit } from '../../../scripts/testing/ts-sql-execution-audit';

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

/* ------------------------------------------------------------------------- *
 * Purchase source, reference and policy read family
 * ------------------------------------------------------------------------- */

const purchaseReads = [
  ['ATTACHMENT_ACCOUNT_POLICY', CRM_RD_ATTACHMENT_ACCOUNT_POLICY, 7],
  ['ATTACHMENT_OPPORTUNITY_POLICY', CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY, 6],
  ['COMMAND_RECEIPT_EXISTS', CRM_RD_COMMAND_RECEIPT_EXISTS, 5],
  ['OPPORTUNITY_LEAD_EXISTS', CRM_RD_OPPORTUNITY_LEAD_EXISTS, 1],
  ['PURCHASE_SOURCE_LEAD', CRM_RD_PURCHASE_SOURCE_LEAD, 6],
  ['PURCHASE_SOURCE_ACTIVITY', CRM_RD_PURCHASE_SOURCE_ACTIVITY, 6],
  ['PURCHASE_SOURCE_ACCOUNT', CRM_RD_PURCHASE_SOURCE_ACCOUNT, 7],
  ['PURCHASE_SOURCE_CONTACT', CRM_RD_PURCHASE_SOURCE_CONTACT, 7],
  ['PURCHASE_SOURCE_GUEST_LINK', CRM_RD_PURCHASE_SOURCE_GUEST_LINK, 7],
  ['LEAD_ELIGIBLE_OWNER', CRM_RD_LEAD_ELIGIBLE_OWNER, 2],
  ['LEAD_ACTIVITY_ELIGIBLE_OWNER', CRM_RD_LEAD_ACTIVITY_ELIGIBLE_OWNER, 2],
  ['HOTEL_RESERVATION_EXISTS', CRM_RD_HOTEL_RESERVATION_EXISTS, 3],
  ['OPPORTUNITY_SALES_SOURCE', CRM_RD_OPPORTUNITY_SALES_SOURCE, 7],
  ['OPPORTUNITY_RESERVATION_SOURCE', CRM_RD_OPPORTUNITY_RESERVATION_SOURCE, 4],
  ['WORKSPACE_RECORD_SOURCE', CRM_RD_WORKSPACE_RECORD_SOURCE, 2],
  ['LEAD_BRANCH_OPTIONS', CRM_RD_LEAD_BRANCH_OPTIONS, 3],
  ['ANALYTICS_BRANCH_OPTIONS', CRM_RD_ANALYTICS_BRANCH_OPTIONS, 3],
  ['LEAD_OPPORTUNITY_EVIDENCE', CRM_RD_LEAD_OPPORTUNITY_EVIDENCE, 6],
] as const;

const purchaseScope = '(?::text IS NULL OR actual.branch_id=?) AND (?::text IS NULL OR actual.department_id=?)';
const purchaseSourceRows: Record<string, string> = {
  lead: crmPurchaseLeadRows, activity: crmPurchaseActivityRows, account: crmPurchaseAccountRows,
  contact: crmPurchaseContactRows, 'guest-link': crmPurchaseGuestLinkRows,
};
const purchaseSourceLiteral = (kind: string) => {
  const identity = kind === 'account' ? 'l.account_id' : 'l.contact_id';
  const scope = kind === 'lead' || kind === 'activity' ? purchaseScope
    : crmCreatorLeadScopeSql('actual', 'l', `${identity}=${kind === 'guest-link' ? crmScalarSubquerySql('contact_id', 'crm_guest_links WHERE id=actual.id') : 'actual.id'}`, 'l.company_id=actual.company_id');
  return crmOwnedSourceRowSql('id,company_id,branch_id,department_id,witness::text witness', purchaseSourceRows[kind]!, 'actual', ` AND ${scope}`);
};
const purchaseLiterals: Record<string, string> = {
  ATTACHMENT_ACCOUNT_POLICY: crmAccountPolicyReadSql(crmAccountCreatedByScopeSql),
  ATTACHMENT_OPPORTUNITY_POLICY: crmOpportunityOwnerReadSql(salesRecipientEligibility('l', 'l.owner_id')),
  COMMAND_RECEIPT_EXISTS: "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?",
  OPPORTUNITY_LEAD_EXISTS: crmOpportunityProbeSql('1', 'lead_id=?'),
  PURCHASE_SOURCE_LEAD: purchaseSourceLiteral('lead'),
  PURCHASE_SOURCE_ACTIVITY: purchaseSourceLiteral('activity'),
  PURCHASE_SOURCE_ACCOUNT: purchaseSourceLiteral('account'),
  PURCHASE_SOURCE_CONTACT: purchaseSourceLiteral('contact'),
  PURCHASE_SOURCE_GUEST_LINK: purchaseSourceLiteral('guest-link'),
  LEAD_ELIGIBLE_OWNER: `SELECT 1 FROM crm_leads l WHERE l.id=? AND l.company_id=? AND ${salesRecipientEligibility('l', 'l.owner_id')}`,
  LEAD_ACTIVITY_ELIGIBLE_OWNER: `SELECT 1 FROM crm_lead_activities c JOIN crm_leads l ON l.id=c.lead_id AND l.company_id=c.company_id WHERE c.id=? AND c.company_id=? AND ${salesRecipientEligibility('l', 'c.owner_id')}`,
  HOTEL_RESERVATION_EXISTS: `${crmHotelReservationProbeSql} WHERE id=? AND company_id=? AND branch_id=?`,
  OPPORTUNITY_SALES_SOURCE: crmOwnedSourceRowSql('id', crmCommerceOrderSources, 'actual', ' AND (?::text IS NULL OR branch_id=?) AND kind=? AND (?::text IS NULL OR department_id=?)'),
  OPPORTUNITY_RESERVATION_SOURCE: crmOwnedSourceRowSql('id', crmHotelReservationSources, 'actual', ' AND (?::text IS NULL OR branch_id=?) '),
  LEAD_BRANCH_OPTIONS: crmBranchOptionsSql('', true),
  ANALYTICS_BRANCH_OPTIONS: crmBranchOptionsSql(' name', false),
  LEAD_OPPORTUNITY_EVIDENCE: `${crmLeadVersionProjection}v.stage,v.expected_minor,v.currency,v.close_date,v.version opportunity_version
 FROM crm_opportunities v JOIN crm_leads l ON l.id=v.lead_id WHERE l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?) AND v.id=? LIMIT 1`,
  WORKSPACE_RECORD_SOURCE: (() => {
    const validLeads = crmLeadRowSourceSql(`FROM (${crmPurchaseLeadRows}) lead WHERE NOT EXISTS(${crmOpportunityLeadSql}lead.id) OR EXISTS(${crmOpportunityExistsSql}opportunity.id=lead.id AND opportunity.company_id=lead.company_id)`);
    const recordRows = `SELECT lead.id,'lead' kind,lead.id target_id,lead.company_id,lead.branch_id,lead.department_id,NULL::text created_by,NULL::text account_id,NULL::text contact_id FROM (${validLeads}) lead
 ${crmUnionAllSql(`activity.id,'activity',activity.id,activity.company_id,activity.branch_id,activity.department_id,NULL,NULL,NULL FROM (${crmPurchaseActivityRows}) activity JOIN (${validLeads}) lead ON lead.id=${crmScalarSubquerySql('lead_id', 'crm_lead_activities WHERE id=activity.id')} AND lead.company_id=activity.company_id`)}
 ${crmUnionAllSql(`opportunity.id,'lead',lead.id,lead.company_id,lead.branch_id,lead.department_id,NULL,NULL,NULL FROM crm_opportunities opportunity JOIN (${validLeads}) lead ON lead.id=opportunity.lead_id`)}
 ${crmUnionAllSql(`account.id,'account',account.id,account.company_id,NULL,NULL,account.created_by,account.id,NULL FROM (${crmPurchaseAccountRows}) account`)}
 ${crmUnionAllSql(`contact.id,'contact',contact.id,contact.company_id,NULL,NULL,contact.created_by,NULL,contact.id FROM (${crmPurchaseContactRows}) contact`)}
 ${crmUnionAllSql(`link.id,'guest-link',link.id,link.company_id,link.branch_id,NULL,link.created_by,NULL,native.contact_id FROM (${crmPurchaseGuestLinkRows}) link JOIN crm_guest_links native ON native.id=link.id`)}`;
    return crmOwnedSourceRowSql('kind,target_id', recordRows, 'actual');
  })(),
};

describe('native CRM purchase and policy read registry', () => {
  it('registers every retired purchase and policy kind with its exact bind count', () => {
    const registry = src('native_read_workspace_sql.rs');
    for (const [suffix, kind, binds] of purchaseReads) {
      expect(kind).toBe(`crm_rd_${suffix.toLowerCase()}`);
      expect(registry).toContain(`pub const CRM_RD_${suffix}: &str = "${kind}";`);
      expect(registry).toMatch(new RegExp(`kind: CRM_RD_${suffix}, sql: SQL_${suffix}, bind_count: ${binds} \\};`));
    }
  });

  it('keeps every retired purchase and policy literal byte-identical', () => {
    for (const [suffix] of purchaseReads) {
      expect(readLiteral(suffix), suffix).toBe(purchaseLiterals[suffix]);
    }
  });

  it('leaves no retired purchase, record or policy SQL in the adapters', () => {
    const purchases = src('purchases.ts');
    const record = src('record-purchases.ts');
    const policy = src('attachments-policy-facts.ts');
    expect(purchases).not.toContain('SELECT 1 FROM command_receipts WHERE command_id=?');
    expect(purchases).not.toContain('crmOpportunityProbeSql(');
    expect(purchases).not.toContain("crmOwnedSourceRowSql('id,company_id,branch_id,department_id,witness::text witness'");
    expect(purchases).not.toContain("crmOwnedSourceRowSql('id',rows,'actual'");
    expect(purchases).not.toContain('${crmHotelReservationProbeSql} WHERE id=?');
    expect(purchases).not.toMatch(/\$\{crmLeadActivityExists\}\? AND c\.company_id=\?/);
    for (const [suffix, kind] of purchaseReads) {
      if (['ATTACHMENT_ACCOUNT_POLICY', 'ATTACHMENT_OPPORTUNITY_POLICY', 'LEAD_BRANCH_OPTIONS', 'ANALYTICS_BRANCH_OPTIONS', 'LEAD_OPPORTUNITY_EVIDENCE'].includes(suffix)) continue;
      expect(purchases + record).toContain(`CRM_RD_${suffix}`);
    }
    expect(record).not.toContain("crmOwnedSourceRowSql('kind,target_id'");
    expect(policy).toContain('CRM_RD_ATTACHMENT_ACCOUNT_POLICY');
    expect(policy).toContain('CRM_RD_ATTACHMENT_OPPORTUNITY_POLICY');
    expect(policy).not.toContain('crmAccountPolicyReadSql(');
    expect(policy).not.toContain('crmOpportunityOwnerReadSql(');
    expect(src('leads.ts')).toContain('CRM_RD_LEAD_BRANCH_OPTIONS');
    expect(src('leads.ts')).toContain('CRM_RD_LEAD_OPPORTUNITY_EVIDENCE');
    expect(src('analytics.ts')).toContain('CRM_RD_ANALYTICS_BRANCH_OPTIONS');
  });
});

/* ------------------------------------------------------------------------- *
 * Access-guard read family (current assignment scope, references, candidate)
 * ------------------------------------------------------------------------- */

const accessLiteral = (suffix: string) =>
  src('native_read_access_sql.rs').match(new RegExp(`const SQL_${suffix}: &str = r#"([\\s\\S]*?)"#;`))?.[1] ?? '';
const scopeRead = (alias: string, permission: string, tail = '') =>
  crmCurrentScopeAllowedSql(assignmentReadSql(alias, permission), actorScopeSql, alias, tail);
const accessReads = [
  ['METRIC_SCOPE_ALLOWED', CRM_RD_METRIC_SCOPE_ALLOWED, 7, scopeRead('crm_metric_scope', 'commerce.read', ` AND ${crmAssignmentModuleExistsSql('', "'crm'::text)))")}`)],
  ['ANALYTICS_CURRENT_COMMERCE_READ', CRM_RD_ANALYTICS_CURRENT_COMMERCE_READ, 6, scopeRead('report_scope', 'commerce.read')],
  ['ANALYTICS_CURRENT_RECORDS_MARKETING', CRM_RD_ANALYTICS_CURRENT_RECORDS_MARKETING, 8, scopeRead('report_scope', 'records.read', ` AND ${crmAssignmentModuleExists}?::text)))`)],
  ['ANALYTICS_CURRENT_PMS_READ', CRM_RD_ANALYTICS_CURRENT_PMS_READ, 6, scopeRead('report_scope', 'pms.read')],
  ['ANALYTICS_CURRENT_FINANCE_READ', CRM_RD_ANALYTICS_CURRENT_FINANCE_READ, 6, scopeRead('report_scope', 'finance.read')],
  ['ASSIGNMENT_ALLOWED_COMMERCE_READ', CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_READ, 6, scopeRead('crm_scope', 'commerce.read')],
  ['ASSIGNMENT_ALLOWED_COMMERCE_SALES', CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_SALES, 6, scopeRead('crm_scope', 'commerce.sales')],
  ['ASSIGNMENT_ALLOWED_RECORDS_READ', CRM_RD_ASSIGNMENT_ALLOWED_RECORDS_READ, 6, scopeRead('crm_scope', 'records.read')],
  ['ASSIGNMENT_ALLOWED_RECORDS_WRITE', CRM_RD_ASSIGNMENT_ALLOWED_RECORDS_WRITE, 6, scopeRead('crm_scope', 'records.write')],
  ['ASSIGNMENT_ALLOWED_COMMERCE_APPROVE', CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_APPROVE, 6, scopeRead('crm_scope', 'commerce.approve')],
  ['ASSIGNMENT_ALLOWED_PMS_READ', CRM_RD_ASSIGNMENT_ALLOWED_PMS_READ, 6, scopeRead('crm_scope', 'pms.read')],
  ['REFERENCE_ALLOWED_COMMERCE_READ', CRM_RD_REFERENCE_ALLOWED_COMMERCE_READ, 6, scopeRead('crm_reference', 'commerce.read')],
  ['REFERENCE_ALLOWED_RECORDS_READ', CRM_RD_REFERENCE_ALLOWED_RECORDS_READ, 6, scopeRead('crm_reference', 'records.read')],
  ['REFERENCE_ALLOWED_PMS_READ', CRM_RD_REFERENCE_ALLOWED_PMS_READ, 6, scopeRead('crm_reference', 'pms.read')],
  ['MARKETING_CANDIDATE_EXISTS', CRM_RD_MARKETING_CANDIDATE_EXISTS, 5, crmOwnedSourceRowSql('1', crmMarketingCandidateSources, 'candidate', ' AND branch_id=? AND (?::text IS NULL OR department_id=?)')],
] as const;

describe('native CRM access-guard read registry', () => {
  it('registers every access kind with its exact Rust declaration and bind count', () => {
    const registry = src('native_read_access_sql.rs');
    for (const [suffix, kind, binds] of accessReads) {
      expect(kind).toBe(`crm_rd_${suffix.toLowerCase()}`);
      expect(registry).toContain(`pub const CRM_RD_${suffix}: &str = "${kind}";`);
      expect(registry).toMatch(new RegExp(`kind: CRM_RD_${suffix}, sql: SQL_${suffix}, bind_count: ${binds} \\};`));
      expect(accessLiteral(suffix).split('?').length - 1).toBe(binds);
    }
  });

  it('keeps every retired access literal byte-identical to the TypeScript renderer', () => {
    for (const [suffix, , , sql] of accessReads) expect(accessLiteral(suffix), suffix).toBe(sql);
  });

  it('hands the retired access guards to native reads', () => {
    const purchases = src('purchases.ts');
    const metric = src('metric-purchases.ts');
    const analytics = src('analytics-purchases.ts');
    expect(metric).toContain('CRM_RD_METRIC_SCOPE_ALLOWED');
    expect(metric).not.toContain('crmCurrentScopeAllowedSql');
    expect(analytics).toContain('CRM_RD_ANALYTICS_CURRENT_COMMERCE_READ');
    expect(analytics).not.toContain('crmCurrentScopeAllowedSql');
    expect(purchases).toContain('CRM_RD_ASSIGNMENT_ALLOWED_COMMERCE_READ');
    expect(purchases).toContain('CRM_RD_REFERENCE_ALLOWED_COMMERCE_READ');
    expect(purchases).toContain('CRM_RD_MARKETING_CANDIDATE_EXISTS');
    expect(purchases).not.toContain('crmAssignmentAllowedSql');
    expect(purchases).not.toContain('crmSourceExistsSql');
  });
});

/* ------------------------------------------------------------------------- *
 * Analytics owner-scope read family (owner options, events, overdue, qualify)
 * ------------------------------------------------------------------------- */

const analyticsRust = src('native_read_analytics_sql.rs');
const analyticsScopeMacro = analyticsRust.match(/macro_rules! crm_projection_scope \{\s*\(\) => \{\s*r#"([\s\S]*?)"#\s*\};\s*\}/)?.[1] ?? '';
const analyticsLegacyLiteral = (suffix: string) =>
  analyticsRust.match(new RegExp(`const SQL_ANALYTICS_${suffix}: &str = r#"([\\s\\S]*?)"#;`))?.[1] ?? '';
const analyticsScopedLiteral = (suffix: string) => {
  const match = analyticsRust.match(new RegExp(`const SQL_ANALYTICS_${suffix}_SCOPED: &str = concat!\\(\\s*r#"([\\s\\S]*?)"#,\\s*crm_projection_scope!\\(\\),\\s*r#"([\\s\\S]*?)"#,?\\s*\\);`));
  return match ? match[1] + analyticsScopeMacro + match[2] : '';
};
const HR_PEOPLE = 'SELECT "id","user_id","company_id","legal_name","preferred_name","email","phone","country_code","status","version","created_by","created_at","updated_at","merged_into_id","work_email","work_phone" FROM hr_people';
const ownerScopeSql = (where: string) =>
  crmDistinctOwnerSql(`l.owner_id id,COALESCE(person.legal_name,l.owner_id) name FROM crm_leads l LEFT JOIN (${HR_PEOPLE}) person ON person.user_id=l.owner_id AND person.company_id=l.company_id AND person.merged_into_id IS NULL WHERE l.company_id=? AND (?::text IS NULL OR l.branch_id=?) AND ${where} ORDER BY name`);
const eventScopeSql = (where: string) =>
  crmCaseEventLeadReadSql('event.lead_id,event.opportunity_id,event.action,event.snapshot_json,event.created_at', 'event.created_at<=? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR l.department_id=?)', where, ' ORDER BY event.created_at,event.id');
const overdueScopeSql = (where: string) =>
  `SELECT activity.id,activity.lead_id FROM crm_lead_activities activity JOIN crm_leads l ON l.id=activity.lead_id AND l.company_id=activity.company_id WHERE activity.company_id=? AND activity.status='open' AND activity.due_date<? AND (?::text IS NULL OR l.branch_id=?) AND (?::text IS NULL OR activity.owner_id=?) AND ${where}`;
const qualificationScopeSql = (where: string) =>
  crmCaseEventLeadReadSql('DISTINCT event.lead_id', "event.action='qualify' AND event.created_at<=?", where);

const analyticsReads = [
  ['OWNER_OPTIONS', CRM_RD_ANALYTICS_OWNER_OPTIONS, CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED, 3, 6, ownerScopeSql],
  ['EVENTS', CRM_RD_ANALYTICS_EVENTS, CRM_RD_ANALYTICS_EVENTS_SCOPED, 6, 9, eventScopeSql],
  ['OVERDUE', CRM_RD_ANALYTICS_OVERDUE, CRM_RD_ANALYTICS_OVERDUE_SCOPED, 6, 9, overdueScopeSql],
  ['QUALIFICATION_EVENTS', CRM_RD_ANALYTICS_QUALIFICATION_EVENTS, CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED, 2, 5, qualificationScopeSql],
] as const;

describe('native CRM analytics scope read registry', () => {
  it('registers every analytics scope kind with its exact bind count', () => {
    for (const [suffix, kind, scopedKind, binds, scopedBinds] of analyticsReads) {
      expect(analyticsRust).toMatch(new RegExp(`pub const CRM_RD_ANALYTICS_${suffix}: &str\\s*=\\s*"${kind}";`));
      expect(analyticsRust).toMatch(new RegExp(`pub const CRM_RD_ANALYTICS_${suffix}_SCOPED: &str\\s*=\\s*"${scopedKind}";`));
      expect(analyticsRust).toMatch(new RegExp(`kind: CRM_RD_ANALYTICS_${suffix},\\s*sql: SQL_ANALYTICS_${suffix},\\s*bind_count: ${binds},`));
      expect(analyticsRust).toMatch(new RegExp(`kind: CRM_RD_ANALYTICS_${suffix}_SCOPED,\\s*sql: SQL_ANALYTICS_${suffix}_SCOPED,\\s*bind_count: ${scopedBinds},`));
      expect(analyticsLegacyLiteral(suffix).split('?').length - 1).toBe(binds);
      expect(analyticsScopedLiteral(suffix).split('?').length - 1).toBe(scopedBinds);
    }
    expect(analyticsRust).toContain('pub const READS: &[NativeReadStatement]');
  });

  it('keeps both closed scope variants byte-identical to the retired renderers', async () => {
    const actor = {
      companyId: 'company', branchId: 'branch', departmentId: 'department', assignmentId: 'assignment',
      userId: 'user', role: 'owner', permissions: ['commerce.read'], modules: ['crm'],
    } as never;
    const crm = await crmLeadProjectionScope({} as never, actor, 'l');
    expect(crm.args).toEqual(['assignment', 'user', 'owner']);
    expect(analyticsScopeMacro).toBe(crm.where);
    for (const [suffix, , , , , render] of analyticsReads) {
      expect(analyticsLegacyLiteral(suffix), suffix).toBe(render('TRUE'));
      expect(analyticsScopedLiteral(suffix), suffix).toBe(render(crm.where));
    }
  });

  it('routes the retired analytics reads through the closed variants', () => {
    const analytics = src('analytics.ts');
    expect(analytics).toContain('crm.args.length===0?CRM_RD_ANALYTICS_OWNER_OPTIONS:CRM_RD_ANALYTICS_OWNER_OPTIONS_SCOPED');
    expect(analytics).toContain('crm.args.length===0?CRM_RD_ANALYTICS_EVENTS:CRM_RD_ANALYTICS_EVENTS_SCOPED');
    expect(analytics).toContain('crm.args.length===0?CRM_RD_ANALYTICS_OVERDUE:CRM_RD_ANALYTICS_OVERDUE_SCOPED');
    expect(analytics).toContain('crm.args.length===0?CRM_RD_ANALYTICS_QUALIFICATION_EVENTS:CRM_RD_ANALYTICS_QUALIFICATION_EVENTS_SCOPED');
    expect(analytics).toContain('CRM_RD_ANALYTICS_CAMPAIGN_OPTIONS_ENFORCED');
    expect(analytics).toContain('CRM_RD_ANALYTICS_REVENUE_SCOPED');
    expect(analytics).toContain('CRM_RD_ANALYTICS_CANDIDATES_ENFORCED');
    expect(analytics).toContain('CRM_RD_ANALYTICS_TOUCHES_ENFORCED_PMS_DENIED');
    expect(analytics).toContain('CRM_RD_ANALYTICS_COSTS_SHADOW');
    expect(analytics).toContain('CRM_RD_ANALYTICS_BASE_ROWS_SCOPED');
    expect(analytics).not.toContain('crmClockedReadSql');
    expect(src('executive-metric-projections.ts')).toContain('CRM_RD_ANALYTICS_METRIC_OPPORTUNITY_PIPELINE_ENFORCED');
    expect(src('executive-metric-projections.ts')).not.toContain('crmMetricBreakdownSql');
    expect(src('record-purchases.ts')).toContain('CRM_RD_ANALYTICS_WORK_FILTER_SALES_DENIED');
    expect(src('record-purchases.ts')).not.toContain('crmSalesOpportunitySql');
    expect(src('sales-projection.ts')).toContain('CRM_RD_ANALYTICS_SALES_OPPORTUNITY_COUNTS_DENIED');
    expect(src('sales-projection.ts')).not.toContain('crmSalesOpportunitySql');
    expect(analytics).not.toContain('crmCampaignOptionsSql');
    expect(analytics).not.toContain('crmRevenueJournalHeadSql');
    expect(analytics).not.toContain('crmScopedDescListSql');
    expect(analytics).not.toContain('crmDistinctOwnerSql');
    expect(analytics).not.toContain('crmCaseEventLeadReadSql');
    expect(analytics).not.toContain('peopleProjectionSources');
  });

  it('leaves only the closed dynamic cross-owner residuals', () => {
    const findings = audit().filter(finding => finding.path.startsWith('modules/crm/'));
    expect(findings).toHaveLength(2);
    const counts = Object.fromEntries([...new Set(findings.map(finding => finding.path))].sort().map(path => [
      path.replace('modules/crm/server/src/adapters/', ''),
      findings.filter(finding => finding.path === path).length,
    ]));
    expect(counts).toEqual({
      'attachment-read.ts': 1,
      'attachments-service-facts.ts': 1,
    });
    for (const finding of findings) {
      expect(finding.snippet).not.toMatch(/LOCK TABLE|FOR UPDATE|FOR SHARE|pg_advisory/i);
    }
  }, 180_000);
});
