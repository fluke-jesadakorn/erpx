import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';
vi.mock('server-only', () => ({}));
const workflow = vi.hoisted(() => {
  const run = vi.fn(async () => ({ results: [], success: true, meta: { changes: 1, duration: 0 } }));
  const withContext = vi.fn(() => ({ run }));
  return { assertionPlan: vi.fn(() => ({ withContext, run })), run, withContext };
});
vi.mock('@erpx/workflow-server/public/command-assertions', () => ({
  assertionPlan: workflow.assertionPlan,
}));
import {
  nativeMarketingGuardPlan,
  nativeMarketingPlan,
  nativeMarketingReadAll,
  MARKETING_RD_ASSET_POINT,
  MARKETING_RD_FORM_CONTENT_ROW,
  MARKETING_RD_CAMPAIGN_EXISTS,
  MARKETING_RD_PACKAGE_OBLIGATIONS,
  MARKETING_RD_COMMAND_RECEIPT_PRIOR,
  MARKETING_RD_FORM_LOCK,
  MARKETING_RD_FORM_LOCK_VERSIONED,
  MARKETING_RD_FORM_ASSET_ROW,
  MARKETING_RD_CANDIDATE_POINT,
  MARKETING_RD_ATTACHMENT_SOURCE_ASSET,
  MARKETING_RD_ATTACHMENT_SOURCE_CAMPAIGN,
  MARKETING_RD_SOURCE_EXISTS,
  MARKETING_RD_FORM_IMAGE_FORM,
  MARKETING_RD_FORM_IMAGE_CONTENT,
  MARKETING_RD_FORM_IMAGE_RECEIPT,
  MARKETING_RD_ATTACHMENT_IMAGE_ASSET,
  MARKETING_RD_ATTACHMENT_IMAGE_CAMPAIGN,
  MARKETING_RD_ATTACHMENT_FACT_ASSET,
  MARKETING_RD_ATTACHMENT_FACT_CAMPAIGN,
  MARKETING_RD_MODULE_MEMBER_ALLOWED,
  MARKETING_RD_WORK_PENDING,
  MARKETING_RD_WORK_PENDING_PURCHASED,
  MARKETING_RD_EVIDENCE_CANDIDATE,
  MARKETING_RD_EVIDENCE_EVENT,
  MARKETING_GUARD_FORM_CONTENT_EXISTS,
  MARKETING_ATTACHMENT_ASSET_VERSION_STEP,
  MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP,
  nativeMarketingStatement,
  nativeMarketingStatementPlan,
} from '../../../modules/marketing/server/src/adapters/native-marketing-read';
import { nativeMarketingGuard } from '../../../modules/marketing/server/src/adapters/native-marketing-guard';
import { OperationalAttachmentMarketingFacts } from '../../../modules/marketing/server/src/adapters/attachments-operational-facts';
import { attachmentServiceMarketingFacts } from '../../../modules/marketing/server/src/adapters/attachments-service-facts';

const CONFIG_KEY = 'ERPX_NATIVE_MARKETING_READ_CONFIG';
const FALLBACK_KEY = 'ERPX_NATIVE_MARKETING_CONFIG';
const originals = new Map([CONFIG_KEY, FALLBACK_KEY].map((key) => [key, process.env[key]]));
const ok = (value: unknown) => new Response(JSON.stringify(value), {
  status: 200,
  headers: { 'content-type': 'application/json' },
});

const statement = { sql: 'SELECT * FROM marketing_assets WHERE id=? AND company_id=?', values: ['asset-1', 'company-1'] };

describe('native Marketing read-plan transport', () => {
  beforeEach(() => {
    process.env[CONFIG_KEY] = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44994',
      timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' }],
    });
  });
  afterEach(() => {
    for (const [key, value] of originals) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
    vi.unstubAllGlobals();
  });

  it('posts the closed kind and bounded scope to the exact Holding route', async () => {
    let url = '';
    let init: RequestInit | undefined;
    vi.stubGlobal('fetch', vi.fn(async (u: URL, i: RequestInit) => {
      url = String(u);
      init = i;
      return ok({ data: { kind: MARKETING_RD_ASSET_POINT, caller: 'marketing.workspace.asset', statement } });
    }));
    const planned = await nativeMarketingPlan(MARKETING_RD_ASSET_POINT, {
      assetId: 'asset-1', companyId: 'company-1',
    });
    expect(planned.sql).toBe(statement.sql);
    expect(planned.values).toEqual(['asset-1', 'company-1']);
    expect(url).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/marketing/read-plan');
    expect(init?.method).toBe('POST');
    expect((init?.headers as Headers).get('host')).toBe('acme.example.com');
    expect((init?.headers as Headers).get('origin')).toBe('https://acme.example.com');
    expect(JSON.parse(String(init?.body))).toEqual({
      kind: MARKETING_RD_ASSET_POINT,
      scope: { assetId: 'asset-1', companyId: 'company-1' },
    });
  });

  it('accepts the registered package-obligations kind and binds only the company', async () => {
    let body: unknown;
    vi.stubGlobal('fetch', vi.fn(async (u: URL, i: RequestInit) => {
      body = JSON.parse(String(i.body));
      return ok({ data: { kind: MARKETING_RD_PACKAGE_OBLIGATIONS, caller: 'marketing.package-obligations', statement } });
    }));
    const planned = await nativeMarketingPlan(MARKETING_RD_PACKAGE_OBLIGATIONS, { companyId: 'company-1' });
    expect(planned.kind).toBe('marketing-package-obligations');
    expect(body).toEqual({
      kind: MARKETING_RD_PACKAGE_OBLIGATIONS,
      scope: { companyId: 'company-1' },
    });
  });

  it('plans the command-receipt prior guard with five ordered scope values', async () => {
    let body: unknown;
    const sql = "SELECT 1 FROM command_receipts WHERE command_id=? AND operation=? AND record_id=? AND actor_id=? AND authority_json::jsonb->>'companyId'=?";
    vi.stubGlobal('fetch', vi.fn(async (u: URL, i: RequestInit) => {
      body = JSON.parse(String(i.body));
      return ok({ data: { kind: MARKETING_RD_COMMAND_RECEIPT_PRIOR, caller: 'marketing.purchase.prior-receipt', statement: { sql, values: ['command-1', 'marketing.asset.activate', 'record-1', 'actor-1', 'company-1'] } } });
    }));
    const planned = await nativeMarketingPlan(MARKETING_RD_COMMAND_RECEIPT_PRIOR, {
      commandId: 'command-1', operation: 'marketing.asset.activate', recordId: 'record-1',
      actorId: 'actor-1', companyId: 'company-1',
    });
    expect(body).toEqual({
      kind: MARKETING_RD_COMMAND_RECEIPT_PRIOR,
      scope: { commandId: 'command-1', operation: 'marketing.asset.activate', recordId: 'record-1', actorId: 'actor-1', companyId: 'company-1' },
    });
    expect(planned.sql).toBe(sql);
    expect(planned.values).toEqual(['command-1', 'marketing.asset.activate', 'record-1', 'actor-1', 'company-1']);
  });

  it('plans both form lock heads and leaves FOR SHARE to the caller', async () => {
    const sqlPlain = 'SELECT id FROM marketing_assets WHERE id=? AND company_id=?';
    const sqlVersioned = "SELECT id FROM marketing_assets WHERE id=? AND company_id=? AND version=? AND status='active'";
    vi.stubGlobal('fetch', vi.fn(async (u: URL, i: RequestInit) => {
      const { kind } = JSON.parse(String(i.body));
      const sql = kind === MARKETING_RD_FORM_LOCK_VERSIONED ? sqlVersioned : sqlPlain;
      const values = sql === sqlPlain ? ['asset-1', 'company-1'] : ['asset-1', 'company-1', '3'];
      return ok({ data: { kind, caller: 'public-form.lock', statement: { sql, values } } });
    }));
    const plain = await nativeMarketingPlan(MARKETING_RD_FORM_LOCK, { assetId: 'asset-1', companyId: 'company-1' });
    expect(plain.sql).toBe(sqlPlain);
    expect(plain.sql).not.toContain('FOR SHARE');
    const versioned = await nativeMarketingPlan(MARKETING_RD_FORM_LOCK_VERSIONED, { assetId: 'asset-1', companyId: 'company-1', version: 3 });
    expect(versioned.sql).toBe(sqlVersioned);
    expect(versioned.sql).not.toContain('FOR SHARE');
  });

  it('plans the read-family-2 kinds with their owner scope order', async () => {
    const cases = [
      [MARKETING_RD_FORM_ASSET_ROW, { assetId: 'asset-1', companyId: 'company-1' }],
      [MARKETING_RD_CANDIDATE_POINT, { recordId: 'candidate-1', companyId: 'company-1' }],
      [MARKETING_RD_ATTACHMENT_SOURCE_ASSET, { recordId: 'asset-1', companyId: 'company-1' }],
      [MARKETING_RD_ATTACHMENT_SOURCE_CAMPAIGN, { recordId: 'campaign-1', companyId: 'company-1' }],
      [MARKETING_RD_SOURCE_EXISTS, { recordId: 'asset-1' }],
      [MARKETING_RD_FORM_IMAGE_FORM, { assetId: 'form-1' }],
      [MARKETING_RD_FORM_IMAGE_CONTENT, { assetId: 'content-1', companyId: 'company-1' }],
      [MARKETING_RD_FORM_IMAGE_RECEIPT, { companyId: 'company-1', assetId: 'form-1', submissionKey: 'key-1' }],
    ] as const;
    const bodies: unknown[] = [];
    vi.stubGlobal('fetch', vi.fn(async (_url: URL, init: RequestInit) => {
      const body = JSON.parse(String(init.body));
      bodies.push(body);
      return ok({ data: { kind: body.kind, caller: 'test.plan', statement: { sql: 'SELECT ?', values: ['x'] } } });
    }));
    for (const [kind, scope] of cases) {
      expect((await nativeMarketingPlan(kind, scope)).kind).toBe(kind);
    }
    expect(bodies).toEqual(cases.map(([kind, scope]) => ({ kind, scope })));
  });

  it('plans the attachment and selected-module read kinds', async () => {
    const cases = [
      [MARKETING_RD_ATTACHMENT_IMAGE_ASSET, { recordId: 'asset-1', companyId: 'company-1' }],
      [MARKETING_RD_ATTACHMENT_IMAGE_CAMPAIGN, { recordId: 'campaign-1', companyId: 'company-1' }],
      [MARKETING_RD_ATTACHMENT_FACT_ASSET, { recordId: 'asset-1', companyId: 'company-1' }],
      [MARKETING_RD_ATTACHMENT_FACT_CAMPAIGN, { recordId: 'campaign-1', companyId: 'company-1' }],
      [MARKETING_RD_MODULE_MEMBER_ALLOWED, { assignmentId: 'assignment-1' }],
    ] as const;
    const bodies: unknown[] = [];
    vi.stubGlobal('fetch', vi.fn(async (_url: URL, init: RequestInit) => {
      const body = JSON.parse(String(init.body));
      bodies.push(body);
      return ok({ data: { kind: body.kind, caller: 'test.plan', statement: { sql: 'SELECT ?', values: ['x'] } } });
    }));
    for (const [kind, scope] of cases) {
      expect((await nativeMarketingPlan(kind, scope)).kind).toBe(kind);
    }
    expect(bodies).toEqual(cases.map(([kind, scope]) => ({ kind, scope })));
  });

  it('plans the workspace work and evidence kinds with their owner scope order', async () => {
    const workScope = { companyId: 'company-1', branchId: 'branch-1', departmentId: 'department-1' };
    const cases = [
      [MARKETING_RD_WORK_PENDING, workScope],
      [MARKETING_RD_WORK_PENDING_PURCHASED, workScope],
      [MARKETING_RD_EVIDENCE_CANDIDATE, { recordId: 'record-1', companyId: 'company-1', branchId: 'branch-1', departmentId: 'department-1' }],
      [MARKETING_RD_EVIDENCE_EVENT, { recordId: 'record-1', companyId: 'company-1', branchId: 'branch-1', departmentId: 'department-1', userId: '1750000000000', role: '1750003600000' }],
    ] as const;
    const bodies: unknown[] = [];
    vi.stubGlobal('fetch', vi.fn(async (_url: URL, init: RequestInit) => {
      const body = JSON.parse(String(init.body));
      bodies.push(body);
      return ok({ data: { kind: body.kind, caller: 'test.plan', statement: { sql: 'SELECT ?', values: ['x'] } } });
    }));
    for (const [kind, scope] of cases) {
      expect((await nativeMarketingPlan(kind, scope)).kind).toBe(kind);
    }
    expect(bodies).toEqual(cases.map(([kind, scope]) => ({ kind, scope })));
  });

  it('plans one fixed guard condition and rejects a non-guard response', async () => {
    let body: unknown;
    vi.stubGlobal('fetch', vi.fn(async (url: URL, init: RequestInit) => {
      expect(String(url)).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/marketing/read-plan');
      body = JSON.parse(String(init.body));
      return ok({
        data: {
          kind: MARKETING_GUARD_FORM_CONTENT_EXISTS,
          caller: 'marketing.owner-guard',
          condition: "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?)",
          binds: 3,
        },
      });
    }));
    const planned = await nativeMarketingGuardPlan(MARKETING_GUARD_FORM_CONTENT_EXISTS);
    expect(body).toEqual({ kind: MARKETING_GUARD_FORM_CONTENT_EXISTS });
    expect(planned.condition).toBe(
      "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?)",
    );
    expect(planned.binds).toBe(3);
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: { kind: MARKETING_GUARD_FORM_CONTENT_EXISTS, caller: 'x', condition: 'SELECT 1', binds: 0 },
    })));
    await expect(nativeMarketingGuardPlan(MARKETING_GUARD_FORM_CONTENT_EXISTS))
      .rejects.toMatchObject({ code: 'MARKETING_NATIVE_READ_UNAVAILABLE' });
    await expect(nativeMarketingGuardPlan('marketing_guard_unknown'))
      .rejects.toMatchObject({ code: 'MARKETING_GUARD_PLAN_INVALID' });
  });

  it('executes the owner statement on the caller unit, not on the transport', async () => {
    const prepares: string[] = [];
    const binds: unknown[][] = [];
    const db = {
      prepare(sql: string) {
        prepares.push(sql);
        return {
          bind(...values: unknown[]) {
            binds.push(values);
            return { sql, values };
          },
        };
      },
      batch: async () => [{ results: [{ id: 'asset-1' }], success: true }],
    } as never;
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: { kind: MARKETING_RD_ASSET_POINT, caller: 'marketing.workspace.asset', statement },
    })));
    const result = await nativeMarketingReadAll<{ id: string }>(MARKETING_RD_ASSET_POINT, {
      assetId: 'asset-1', companyId: 'company-1',
    }, db);
    expect(result.results).toEqual([{ id: 'asset-1' }]);
    expect(prepares).toEqual([statement.sql]);
    expect(binds).toEqual([['asset-1', 'company-1']]);
  });

  it('fails closed for unknown kinds, absent config and rejected or malformed responses', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('must not fetch'); }));
    await expect(nativeMarketingPlan('bogus.read')).rejects.toMatchObject({
      code: 'MARKETING_READ_PLAN_INVALID',
    });
    await expect(nativeMarketingPlan(MARKETING_RD_ASSET_POINT, { assetId: 'x'.repeat(201) }))
      .rejects.toMatchObject({ code: 'MARKETING_READ_PLAN_INVALID' });
    delete process.env[CONFIG_KEY];
    delete process.env[FALLBACK_KEY];
    await expect(nativeMarketingPlan(MARKETING_RD_FORM_CONTENT_ROW))
      .rejects.toMatchObject({ code: 'MARKETING_NATIVE_READ_UNAVAILABLE', status: 503 });
    process.env[CONFIG_KEY] = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44994',
      timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme' }],
    });
    vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify({
      error: { code: 'ORIGIN_FORBIDDEN', message: 'Use the registered application origin.' },
    }), { status: 403 })));
    await expect(nativeMarketingPlan(MARKETING_RD_CAMPAIGN_EXISTS))
      .rejects.toMatchObject({ code: 'ORIGIN_FORBIDDEN', status: 403 });
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: { kind: MARKETING_RD_CAMPAIGN_EXISTS, caller: 'campaigns.assertion',
        statement: { sql: 'DROP TABLE marketing_assets', values: [] } },
    })));
    await expect(nativeMarketingPlan(MARKETING_RD_CAMPAIGN_EXISTS))
      .rejects.toMatchObject({ code: 'MARKETING_NATIVE_READ_UNAVAILABLE' });
  });

  it('rejects malformed configuration before any fetch', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => { throw new Error('must not fetch'); }));
    process.env[CONFIG_KEY] = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:3100', timeoutMs: 1000,
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme' }],
    });
    await expect(nativeMarketingPlan(MARKETING_RD_ASSET_POINT))
      .rejects.toMatchObject({ code: 'MARKETING_NATIVE_READ_CONFIG_INVALID' });
    process.env[CONFIG_KEY] = JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:44994', timeoutMs: 1000,
      holdings: [{ origin: 'http://acme.example.com', holdingSlug: 'acme' }],
    });
    await expect(nativeMarketingPlan(MARKETING_RD_ASSET_POINT))
      .rejects.toMatchObject({ code: 'MARKETING_NATIVE_READ_CONFIG_INVALID' });
  });

  it('plans the owner guard and runs the assertion on the caller unit', async () => {
    const condition =
      "EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND kind='content' AND status='active' AND version=?)";
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: { kind: MARKETING_GUARD_FORM_CONTENT_EXISTS, caller: 'marketing.owner-guard', condition, binds: 3 },
    })));
    workflow.assertionPlan.mockClear();
    workflow.withContext.mockClear();
    workflow.run.mockClear();
    const db = { prepare: vi.fn() } as never;
    const statement = nativeMarketingGuard(db, 'key-1', 'form-content', MARKETING_GUARD_FORM_CONTENT_EXISTS, [
      'content-1', 'company-1', 2,
    ]);
    statement.withContext({ db, companyId: 'company-1' });
    await statement.run();
    expect(workflow.assertionPlan).toHaveBeenCalledWith(db, 'key-1', 'form-content', {
      sql: condition,
      values: ['content-1', 'company-1', 2],
    });
    expect(workflow.withContext).toHaveBeenCalledWith({ db, companyId: 'company-1', key: 'key-1', now: expect.any(Number) });
    expect(workflow.run).toHaveBeenCalledTimes(1);
  });

  it('fails closed when the owner guard bind count does not match', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: {
        kind: MARKETING_GUARD_FORM_CONTENT_EXISTS,
        caller: 'marketing.owner-guard',
        condition: 'EXISTS(SELECT 1 FROM marketing_assets WHERE id=? AND company_id=? AND version=?)',
        binds: 3,
      },
    })));
    workflow.assertionPlan.mockClear();
    const statement = nativeMarketingGuard({} as never, 'key-1', 'form-content', MARKETING_GUARD_FORM_CONTENT_EXISTS, [
      'content-1', 'company-1',
    ]);
    await expect(statement.run()).rejects.toMatchObject({ code: 'MARKETING_NATIVE_GUARD_INVALID' });
    expect(workflow.assertionPlan).not.toHaveBeenCalled();
  });

  it('plans the exact attachment asset version step and rejects other shapes', async () => {
    const sql = 'UPDATE marketing_assets SET version=version+1,updated_at=? WHERE id=? AND version=?';
    expect(sql.split('?').length - 1).toBe(3);
    let body: unknown;
    vi.stubGlobal('fetch', vi.fn(async (url: URL, init: RequestInit) => {
      expect(String(url)).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/marketing/read-plan');
      body = JSON.parse(String(init.body));
      return ok({
        data: { kind: MARKETING_ATTACHMENT_ASSET_VERSION_STEP, caller: 'marketing.owner-statement', sql, binds: 3 },
      });
    }));
    const planned = await nativeMarketingStatementPlan(MARKETING_ATTACHMENT_ASSET_VERSION_STEP);
    expect(body).toEqual({ kind: MARKETING_ATTACHMENT_ASSET_VERSION_STEP });
    expect(planned.sql).toBe(sql);
    expect(planned.binds).toBe(3);
    await expect(nativeMarketingStatementPlan('marketing_statement_unknown'))
      .rejects.toMatchObject({ code: 'MARKETING_STATEMENT_PLAN_INVALID' });
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: { kind: MARKETING_ATTACHMENT_ASSET_VERSION_STEP, caller: 'x', sql: 'SELECT 1', binds: 0 },
    })));
    await expect(nativeMarketingStatementPlan(MARKETING_ATTACHMENT_ASSET_VERSION_STEP))
      .rejects.toMatchObject({ code: 'MARKETING_NATIVE_READ_UNAVAILABLE' });
  });

  it('keeps the version step deferred until the caller-unit descriptor runs', async () => {
    const sql = 'UPDATE marketing_assets SET version=version+1,updated_at=? WHERE id=? AND version=?';
    const fetchFn = vi.fn(async () => ok({
      data: { kind: MARKETING_ATTACHMENT_ASSET_VERSION_STEP, caller: 'marketing.owner-statement', sql, binds: 3 },
    }));
    vi.stubGlobal('fetch', fetchFn);
    const prepares: string[] = [];
    const binds: unknown[][] = [];
    const db = {
      prepare(got: string) {
        prepares.push(got);
        return {
          bind(...values: unknown[]) {
            binds.push(values);
            return { sql: got, values, run: async () => ({ results: [], success: true, meta: { changes: 1, duration: 0 } }) };
          },
        };
      },
    } as never;

    const statement = nativeMarketingStatement(db, MARKETING_ATTACHMENT_ASSET_VERSION_STEP, [42, 'asset-1', 3]);
    expect(statement.__nativeWrite).toBe(true);
    expect(fetchFn).not.toHaveBeenCalled();
    expect(prepares).toEqual([]);
    await statement.run();
    expect(fetchFn).toHaveBeenCalledTimes(1);
    expect(prepares).toEqual([sql]);
    expect(binds).toEqual([[42, 'asset-1', 3]]);

    const short = nativeMarketingStatement(db, MARKETING_ATTACHMENT_ASSET_VERSION_STEP, [42]);
    await expect(short.run()).rejects.toMatchObject({ code: 'MARKETING_NATIVE_STATEMENT_INVALID' });
    expect(prepares).toEqual([sql]);
  });

  it('routes only the marketing_asset operational version step to the native statement', async () => {
    const sql = 'UPDATE marketing_assets SET version=version+1,updated_at=? WHERE id=? AND version=?';
    vi.stubGlobal('fetch', vi.fn(async () => ok({
      data: { kind: MARKETING_ATTACHMENT_ASSET_VERSION_STEP, caller: 'marketing.owner-statement', sql, binds: 3 },
    })));
    const prepares: string[] = [];
    const binds: unknown[][] = [];
    const db = {
      prepare(got: string) {
        prepares.push(got);
        return {
          bind(...values: unknown[]) {
            binds.push(values);
            return { sql: got, values, run: async () => ({ results: [], success: true, meta: { changes: 1, duration: 0 } }) };
          },
        };
      },
    } as never;
    const facts = OperationalAttachmentMarketingFacts(db);
    const step = facts.versionStep('marketing_asset', 'asset-1', 3, 42);
    expect(step).not.toBeNull();
    expect((step as unknown as { __nativeWrite?: boolean }).__nativeWrite).toBe(true);
    expect(facts.versionStep('marketing_campaign', 'asset-1', 3, 42)).toBeNull();
    expect(facts.versionStep('unknown', 'asset-1', 3, 42)).toBeNull();
    expect(prepares).toEqual([]);
    await step!.run();
    expect(prepares).toEqual([sql]);
    expect(binds).toEqual([[42, 'asset-1', 3]]);
  });

  it('plans the exact attachment campaign version step with two binds', async () => {
    const sql = 'UPDATE marketing_campaigns SET version=version+1 WHERE id=? AND version=?';
    expect(sql.split('?').length - 1).toBe(2);
    let body: unknown;
    vi.stubGlobal('fetch', vi.fn(async (url: URL, init: RequestInit) => {
      expect(String(url)).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/marketing/read-plan');
      body = JSON.parse(String(init.body));
      return ok({
        data: { kind: MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP, caller: 'marketing.owner-statement', sql, binds: 2 },
      });
    }));
    const planned = await nativeMarketingStatementPlan(MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP);
    expect(body).toEqual({ kind: MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP });
    expect(planned.sql).toBe(sql);
    expect(planned.binds).toBe(2);
  });

  it('routes only the marketing_campaign service version step to the native statement', async () => {
    const sql = 'UPDATE marketing_campaigns SET version=version+1 WHERE id=? AND version=?';
    const fetchFn = vi.fn(async () => ok({
      data: { kind: MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP, caller: 'marketing.owner-statement', sql, binds: 2 },
    }));
    vi.stubGlobal('fetch', fetchFn);
    const prepares: string[] = [];
    const binds: unknown[][] = [];
    const db = {
      prepare(got: string) {
        prepares.push(got);
        return {
          bind(...values: unknown[]) {
            binds.push(values);
            return { sql: got, values, run: async () => ({ results: [], success: true, meta: { changes: 1, duration: 0 } }) };
          },
        };
      },
    } as never;
    const facts = attachmentServiceMarketingFacts(db);
    const step = facts.versionStep('marketing_campaign', 'campaign-1', 3, 42);
    expect(step).not.toBeNull();
    expect((step as unknown as { __nativeWrite?: boolean }).__nativeWrite).toBe(true);
    expect(facts.versionStep('marketing_asset', 'campaign-1', 3, 42)).toBeNull();
    expect(facts.versionStep('unknown', 'campaign-1', 3, 42)).toBeNull();
    expect(fetchFn).not.toHaveBeenCalled();
    expect(prepares).toEqual([]);
    await step!.run();
    expect(fetchFn).toHaveBeenCalledTimes(1);
    expect(prepares).toEqual([sql]);
    // The campaign CAS binds no timestamp: `now` (42) never reaches the wire.
    expect(binds).toEqual([['campaign-1', 3]]);

    const short = nativeMarketingStatement(db, MARKETING_ATTACHMENT_CAMPAIGN_VERSION_STEP, ['campaign-1']);
    await expect(short.run()).rejects.toMatchObject({ code: 'MARKETING_NATIVE_STATEMENT_INVALID' });
    expect(prepares).toEqual([sql]);
  });
});
