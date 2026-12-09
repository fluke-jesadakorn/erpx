import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));

import {
  createNativeCustomerPortalClient,
  nativeCustomerPortalConfiguration,
  NativeCustomerPortalError,
} from '../../../modules/customer-360/server/src/adapters/native-customer-portal';
import {
  LK_PORTAL_ACTIONS_SOURCE,
  RD_COMPANY_SCOPE_PORTAL_RELEASE,
  RD_PORTAL_ACTION_BY_BINDING,
  RD_PORTAL_ACTION_BY_KEY,
  RD_PORTAL_PACKAGE_OBLIGATIONS,
  nativeC360LockStatement,
  nativeC360ReadConfiguration,
  nativeC360ReadStatement,
} from '../../../modules/customer-360/server/src/adapters/native-customer-360-read';
import {
  LK_PORTAL_ACTIONS_SOURCE as SYNC_LK_PORTAL_ACTIONS_SOURCE,
  nativeC360SyncLock,
} from '../../../modules/customer-360/server/src/adapters/native-customer-360-lock';
import { customerPortalActionSourceReadLocks } from '../../../modules/customer-360/server/src/adapters/portal-source-locks';

const config = (overrides: Record<string, unknown> = {}) =>
  JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:44997',
    timeoutMs: 1000,
    holdings: [
      { origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' },
    ],
    ...overrides,
  });
const incoming = new Headers({
  host: 'acme.example.com',
  cookie: '__Host-erpx-product=session',
  origin: 'https://acme.example.com',
  'x-erpx-context-company': 'company',
  'x-erpx-workspace-branch': 'main',
  'x-erpx-untrusted-header': 'ignored',
});
const item = {
  binding_id: 'binding',
  binding_version: 2,
  order_id: 'order:1',
  number: 'SO-1',
  kind: 'sales',
  state: 'confirmed',
  due_date: '2026-12-01',
  currency: 'USD',
  updated_at: 100,
  fulfillments: [],
  actions: [],
  sharedFiles: [],
};
const projection = { items: [item], projectionVersion: 'customer-order-v1' };
const outcome = {
  id: 'customer-portal-action-1',
  bindingId: 'binding',
  orderId: 'order:1',
  action: 'acknowledge_delivery',
  status: 'recorded',
  createdAt: 100,
};
const ok = (value: unknown, status = 200) =>
  new Response(JSON.stringify(value), {
    status,
    headers: { 'content-type': 'application/json' },
  });

describe('native customer-portal transport', () => {
  it('accepts one bounded private Holding port and rejects unsafe configuration', () => {
    expect(() => nativeCustomerPortalConfiguration(config())).not.toThrow();
    for (const overrides of [
      { privateBaseUrl: 'http://127.0.0.1:3100' },
      { privateBaseUrl: 'http://127.0.0.1:3101' },
      { privateBaseUrl: 'http://127.0.0.1:3201' },
      { privateBaseUrl: 'http://localhost:44997' },
      { privateBaseUrl: 'http://127.0.0.1:44997/path' },
      { timeoutMs: 100 },
      { holdings: [] },
      { holdings: [{ origin: 'http://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' }] },
      { holdings: [{ origin: 'https://acme.example.com/path', holdingSlug: 'acme', holdingId: 'h001' }] },
      { holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'Acme', holdingId: 'h001' }] },
      {
        holdings: [
          { origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' },
          { origin: 'https://other.example.com', holdingSlug: 'acme', holdingId: 'h002' },
        ],
      },
    ])
      expect(() => nativeCustomerPortalConfiguration(config(overrides))).toThrow(
        NativeCustomerPortalError,
      );
  });

  it('forwards only bounded session and Holding authority on a projection read', async () => {
    const send = vi.fn().mockResolvedValue(ok({ data: projection }));
    const result = await createNativeCustomerPortalClient(config(), send).projection(
      incoming,
      'acme',
    );
    expect(result).toEqual(projection);
    const [url, init] = send.mock.calls[0] as [URL, RequestInit];
    expect(url.toString()).toBe(
      'http://127.0.0.1:44997/api/v1/holdings/acme/customer-portal',
    );
    expect(init.method).toBe('GET');
    const headers = init.headers as Headers;
    expect(headers.get('host')).toBe('acme.example.com');
    expect(headers.get('origin')).toBe('https://acme.example.com');
    expect(headers.get('cookie')).toBe('__Host-erpx-product=session');
    expect(headers.get('x-erpx-context-company')).toBe('company');
    expect(headers.get('x-erpx-workspace-branch')).toBe('main');
    expect(headers.get('x-erpx-untrusted-header')).toBeNull();
  });

  it('binds an exact idempotent command to the private Holding target', async () => {
    const send = vi.fn().mockResolvedValue(ok({ data: outcome }, 201));
    const input = { bindingId: 'binding', expectedBindingVersion: 2, action: 'acknowledge_delivery' };
    const result = await createNativeCustomerPortalClient(config(), send).command(
      incoming,
      'acme',
      input,
      'command-key-1',
    );
    expect(result).toEqual(outcome);
    const [url, init] = send.mock.calls[0] as [URL, RequestInit];
    expect(url.toString()).toBe(
      'http://127.0.0.1:44997/api/v1/holdings/acme/customer-portal',
    );
    expect(init.method).toBe('POST');
    expect(JSON.parse(String(init.body))).toEqual(input);
    const headers = init.headers as Headers;
    expect(headers.get('content-type')).toBe('application/json');
    expect(headers.get('idempotency-key')).toBe('command-key-1');
    expect(headers.get('cookie')).toBe('__Host-erpx-product=session');
  });

  it('rejects an unregistered host or a body over the bounded limit before transport', async () => {
    const send = vi.fn().mockResolvedValue(ok({ data: projection }));
    const client = createNativeCustomerPortalClient(config(), send);
    await expect(
      client.projection(new Headers({ host: 'foreign.example.com' }), 'acme'),
    ).rejects.toMatchObject({ code: 'NATIVE_CUSTOMER_PORTAL_AUTHORITY_INVALID' });
    await expect(client.projection(incoming, 'other')).rejects.toMatchObject({
      code: 'NATIVE_CUSTOMER_PORTAL_AUTHORITY_INVALID',
    });
    await expect(
      client.command(incoming, 'acme', { note: 'x'.repeat(50001) }, 'command-key-1'),
    ).rejects.toMatchObject({ code: 'NATIVE_CUSTOMER_PORTAL_BODY_LIMIT', status: 413 });
    expect(send).not.toHaveBeenCalled();
  });

  it('surfaces bounded owner errors and rejects malformed payloads', async () => {
    const denied = createNativeCustomerPortalClient(
      config(),
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({ error: { code: 'CUSTOMER_PORTAL_BINDING_EXPIRED', message: 'Expired.' } }),
          { status: 403, headers: { 'content-type': 'application/json' } },
        ),
      ),
    );
    await expect(denied.projection(incoming, 'acme')).rejects.toMatchObject({
      code: 'CUSTOMER_PORTAL_BINDING_EXPIRED',
      status: 403,
    });

    const malformed = createNativeCustomerPortalClient(
      config(),
      vi.fn().mockResolvedValue(ok({ data: { ...projection, projectionVersion: 'wrong' } })),
    );
    await expect(malformed.projection(incoming, 'acme')).rejects.toMatchObject({
      code: 'NATIVE_CUSTOMER_PORTAL_RESPONSE_INVALID',
    });

    const unavailable = createNativeCustomerPortalClient(
      config(),
      vi.fn().mockRejectedValue(new Error('offline')),
    );
    await expect(unavailable.projection(incoming, 'acme')).rejects.toMatchObject({
      code: 'NATIVE_CUSTOMER_PORTAL_UNAVAILABLE',
      status: 503,
    });
  });
});

const c360SrcRoot = resolve(__dirname, '../../../modules/customer-360/server/src');
const c360Src = (name: string) => readFileSync(resolve(c360SrcRoot, 'adapters', name), 'utf8');
const c360ReadOnly = (sql: string) => {
  expect(sql).toContain('SELECT ');
  expect(sql).not.toMatch(/INSERT INTO|DELETE FROM|UPDATE\s+\w+\s+SET|FOR\s+UPDATE|FOR\s+SHARE|LOCK\s+TABLE/i);
};
describe('Customer 360 package-obligation native plan', () => {
  const key = 'ERPX_NATIVE_CUSTOMER_360_READ_CONFIG';
  const configured = () => config({
    privateBaseUrl: 'http://127.0.0.1:44998',
    holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
  });
  const withConfig = async (run: () => Promise<void>) => {
    const previous = process.env[key];
    process.env[key] = configured();
    try {
      await run();
    } finally {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    }
  };
  const reply = (sql: string, values: unknown[]) => async () =>
    new Response(JSON.stringify({ data: { statement: { sql, values } } }), {
      status: 200,
      headers: { 'content-type': 'application/json' },
    });

  it('plans the whole fact UNION with one Company bind and no TypeScript composition', async () => {
    await withConfig(async () => {
      const sql = "WITH scope AS(SELECT ?::text company_id)\n SELECT 'action' kind";
      const planned = await nativeC360ReadStatement(RD_PORTAL_PACKAGE_OBLIGATIONS, ['company'], reply(sql, ['company']));
      expect(planned.sql).toBe(sql);
      expect(planned.values).toEqual(['company']);
      c360ReadOnly("SELECT 1 FROM (" + sql + ") facts");
      const obligations = c360Src('package-obligations.ts');
      expect(obligations).toContain('nativeC360ReadStatement(RD_PORTAL_PACKAGE_OBLIGATIONS,[input.companyId])');
      expect(obligations).toContain('executeNativeAll');
      expect(obligations).not.toContain('supportConclusionExists');
      expect(obligations).not.toContain('WITH scope AS${scope.sql}');
      expect(obligations).not.toContain('${actionHead.sql}');
      expect(obligations).not.toContain('${ackHead.sql}');
      expect(obligations).not.toContain('database.prepare');
      expect(obligations.match(/nativeC360ReadStatement\(/g) ?? []).toHaveLength(1);
      expect(obligations.match(/nativeC360LockStatement\(/g) ?? []).toHaveLength(1);
    });
  });

  it('plans the portal action source lock as a closed caller-unit lock kind', async () => {
    await withConfig(async () => {
      const sql = 'LOCK TABLE customer_portal_actions IN SHARE ROW EXCLUSIVE MODE';
      const planned = await nativeC360LockStatement(LK_PORTAL_ACTIONS_SOURCE, [], reply(sql, []));
      expect(planned.sql).toBe(sql);
      expect(planned.values).toEqual([]);
      await expect(nativeC360LockStatement(RD_PORTAL_PACKAGE_OBLIGATIONS, [], reply(sql, []))).rejects.toThrow();
      await expect(nativeC360ReadStatement(LK_PORTAL_ACTIONS_SOURCE, [], reply(sql, []))).rejects.toThrow();
      await expect(nativeC360LockStatement(LK_PORTAL_ACTIONS_SOURCE, [], reply('SELECT 1', []))).rejects.toThrow();
      await expect(nativeC360LockStatement(LK_PORTAL_ACTIONS_SOURCE, [], reply('LOCK TABLE customer_portal_actions; DROP TABLE x', []))).rejects.toThrow();
      const obligations = c360Src('package-obligations.ts');
      expect(obligations).toContain('executeNativeRun(database,await nativeC360LockStatement(LK_PORTAL_ACTIONS_SOURCE,[]))');
      expect(obligations).not.toContain('LOCK TABLE customer_portal_actions');
    });
  });

  it('prepares the same lock synchronously for the synchronous source-lock caller', () => {
    const prepared: Array<{ sql: string; values: unknown[] }> = [];
    const database = {
      prepare(sql: string) {
        const row = { sql, values: [] as unknown[] };
        prepared.push(row);
        return {
          bind(...values: unknown[]) {
            row.values = values;
            return this;
          },
        };
      },
    } as never;
    expect(SYNC_LK_PORTAL_ACTIONS_SOURCE).toBe(LK_PORTAL_ACTIONS_SOURCE);
    const statements = customerPortalActionSourceReadLocks(database);
    expect(statements).toHaveLength(1);
    expect(prepared).toEqual([{
      sql: 'LOCK TABLE customer_portal_actions IN SHARE ROW EXCLUSIVE MODE',
      values: [],
    }]);
    expect(() => nativeC360SyncLock(database, 'c360_lk_unknown')).toThrow('CUSTOMER_360_LOCK_PLAN_INVALID');
    const locks = c360Src('portal-source-locks.ts');
    expect(locks).toContain('nativeC360SyncLock(database,LK_PORTAL_ACTIONS_SOURCE)');
    expect(locks).not.toContain('LOCK TABLE customer_portal_actions');
    const contract = JSON.parse(c360Src('customer-360-lock-plan-sources.json')) as Record<string, string>;
    expect(contract).toEqual({ [SYNC_LK_PORTAL_ACTIONS_SOURCE]: 'LOCK TABLE customer_portal_actions IN SHARE ROW EXCLUSIVE MODE' });
  });

  it('r3/r5-r9 families, locks, native reads and cross-owner pins stay independent', () => {
    const reads = c360Src('customer-read-sources.ts');
    expect(reads).toContain('const scopedRow ='); // r5
    expect(reads).toContain('export function customerVisiblePredicate('); // r5
    expect(reads).not.toContain('companyScopeSource'); // r18: native read plan
    const timeline = c360Src('timeline.ts');
    expect(timeline).toContain('const eventSelect='); // r6
    expect(timeline).toContain('const eventRow='); // r7
    expect(reads).toContain('export const scopedProjection ='); // r13 head family
    expect(timeline).toContain('scopedProjection, timelineScope, timelineSupportVisible, timelinePurchasedSupport } from "./customer-read-sources"'); // r13
    const obligations = c360Src('package-obligations.ts');
    expect(obligations).toContain('assertPortalAuthorityPackageObligationSources');
    expect(obligations).toContain('nativeC360LockStatement(');
    expect(obligations).not.toContain('LOCK TABLE customer_portal_actions');
    expect(obligations).not.toContain('const supportConclusionExists=');
  });

  it('retirement r12: orphaned customer_portal_actions final-root projection is removed', () => {
    const ownerRoot = resolve(c360SrcRoot, '..');
    expect(existsSync(resolve(c360SrcRoot, 'adapters/final-root-owner-projection-sources.ts'))).toBe(false);
    expect(existsSync(resolve(c360SrcRoot, 'public/final-root-owner-projection-sources.ts'))).toBe(false);
    const pkg = JSON.parse(readFileSync(resolve(ownerRoot, 'package.json'), 'utf8')) as {
      exports: Record<string, unknown>;
    };
    expect(pkg.exports['./adapters/final-root-owner-projection-sources']).toBeUndefined();
    expect(pkg.exports['./public/final-root-owner-projection-sources']).toBeUndefined();
    const removed = '@erpx/customer-360-server/public/final-root-owner-projection-sources';
    const removedAdapter = '@erpx/customer-360-server/adapters/final-root-owner-projection-sources';
    const files: string[] = [];
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) files.push(path);
      }
    };
    walk(c360SrcRoot);
    walk(resolve(ownerRoot, '../../customer-authority/server/src'));
    for (const file of files) {
      const source = readFileSync(file, 'utf8');
      expect(source).not.toContain(removed);
      expect(source).not.toContain(removedAdapter);
    }
    const consumer = readFileSync(
      resolve(ownerRoot, '../../customer-authority/server/src/adapters/portal-access.ts'),
      'utf8',
    );
    expect(consumer).not.toContain('customer360ProjectionSources');
  });

  it('r15 native read plan: config is strict and unset fails closed', () => {
    const key = 'ERPX_NATIVE_CUSTOMER_360_READ_CONFIG';
    const previous = process.env[key];
    try {
      delete process.env[key];
      expect(nativeC360ReadConfiguration(process.env[key])).toBeUndefined();
      expect(() => nativeC360ReadConfiguration('{')).toThrow();
      expect(() => nativeC360ReadConfiguration(JSON.stringify({
        privateBaseUrl: 'http://127.0.0.1:3100', timeoutMs: 1000,
        holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
      }))).toThrow(); // reserved port
      expect(() => nativeC360ReadConfiguration(JSON.stringify({
        privateBaseUrl: 'http://127.0.0.1:44998', timeoutMs: 1000,
        holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
        portalHoldingSlug: 'missing',
      }))).toThrow();
      const cfg = nativeC360ReadConfiguration(JSON.stringify({
        privateBaseUrl: 'http://127.0.0.1:44998', timeoutMs: 1000,
        holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
        portalHoldingSlug: 'acme',
      }));
      expect(cfg?.portalHoldingSlug).toBe('acme');
    } finally {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    }
  });

  it('r15 native read plan: byte-pinned statements, strict admission and no TS fallback', async () => {
    const key = 'ERPX_NATIVE_CUSTOMER_360_READ_CONFIG';
    const previous = process.env[key];
    process.env[key] = config({
      privateBaseUrl: 'http://127.0.0.1:44998',
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
    });
    const send = (payload: unknown, status = 200) => async () =>
      new Response(JSON.stringify(payload), { status, headers: { 'content-type': 'application/json' } });
    try {
      const head = 'SELECT id,binding_id,order_id,action,status,created_at,request_hash,user_id FROM customer_portal_actions WHERE ';
      const byKey = await nativeC360ReadStatement(RD_PORTAL_ACTION_BY_KEY, ['request-key'], send({ data: { statement: { sql: head + 'request_key=?', values: ['request-key'] } } }));
      expect(byKey.sql).toBe(head + 'request_key=?');
      expect(byKey.values).toEqual(['request-key']);
      await expect(nativeC360ReadStatement(RD_PORTAL_ACTION_BY_BINDING, ['binding', 'acknowledge_delivery'],
        send({ data: { statement: { sql: head + 'binding_id=? AND action=?', values: ['binding', 'acknowledge_delivery'] } } }))).resolves.toMatchObject({
        sql: head + 'binding_id=? AND action=?',
      });
      await expect(nativeC360ReadStatement('c360_rd_unknown', [], send({}))).rejects.toThrow();
      await expect(nativeC360ReadStatement(RD_PORTAL_ACTION_BY_KEY, ['request-key'],
        send({ data: { statement: { sql: 'INSERT INTO customer_portal_actions VALUES (?)', values: ['x'] } } }))).rejects.toThrow();
      await expect(nativeC360ReadStatement(RD_PORTAL_ACTION_BY_KEY, ['request-key'], send({}, 503))).rejects.toThrow();
      const portal = readFileSync(resolve(c360SrcRoot, 'adapters/portal.ts'), 'utf8');
      expect(portal).toContain('nativeC360ReadStatement(');
      expect(portal).not.toContain('WHERE ${predicate}');
    } finally {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    }
  });

  it('retired fragment kinds are gone from the closed registry and TypeScript', () => {
    expect(existsSync(resolve(c360SrcRoot, 'adapters/obligation-fact-head.ts'))).toBe(false);
    const ts = c360Src('native-customer-360-read.ts');
    const rust = readFileSync(resolve(c360SrcRoot, 'adapters/native_360_read_sql.rs'), 'utf8');
    for (const gone of [
      'c360_rd_obligation_audit_exists',
      'c360_rd_obligation_action_head',
      'c360_rd_obligation_ack_head',
      'c360_rd_company_scope',
    ]) {
      const exact = new RegExp(`\\b${gone}\\b`);
      expect(ts).not.toMatch(exact);
      expect(rust).not.toMatch(exact);
    }
    expect(c360Src('native-customer-360-lock.ts')).toContain('export const LK_PORTAL_ACTIONS_SOURCE = "c360_lk_portal_actions_source";');
    expect(ts).toContain("export { LK_PORTAL_ACTIONS_SOURCE } from './native-customer-360-lock';");
    expect(ts).toContain("export const RD_PORTAL_PACKAGE_OBLIGATIONS = 'c360_rd_portal_package_obligations';");
  });

  it('r18 native company-scope release plan is admitted and byte-pinned', async () => {
    const key = 'ERPX_NATIVE_CUSTOMER_360_READ_CONFIG';
    const previous = process.env[key];
    process.env[key] = config({
      privateBaseUrl: 'http://127.0.0.1:44998',
      holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001', companyId: 'company' }],
    });
    try {
      const send = (sql: string) => async () => new Response(JSON.stringify({
        data: { statement: { sql, values: [] } },
      }), { status: 200, headers: { 'content-type': 'application/json' } });
      const release = await nativeC360ReadStatement(RD_COMPANY_SCOPE_PORTAL_RELEASE, [], send('(SELECT ?::text company_id) portal_release'));
      expect(release.sql).toBe('(SELECT ?::text company_id) portal_release');
      expect(release.values).toEqual([]);
      const reads = c360Src('customer-read-sources.ts');
      expect(reads).not.toContain('companyScopeSource');
      expect(c360Src('package-obligations.ts')).not.toContain('WITH scope AS${scope.sql}');
      expect(c360Src('portal.ts')).toContain('RD_PORTAL_RELEASE_ENG');
    } finally {
      if (previous === undefined) delete process.env[key];
      else process.env[key] = previous;
    }
  });

  it('retirement r19:ts-statements is strictly lower than BEFORE=7 (expected 4)', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const entry of readdirSync(dir, { withFileTypes: true })) {
        const path = resolve(dir, entry.name);
        if (entry.isDirectory()) walk(path);
        else if (entry.name.endsWith('.ts')) total += (readFileSync(path, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(c360SrcRoot);
    expect(total).toBe(4);
    expect(total).toBeLessThan(7);
  });
});
