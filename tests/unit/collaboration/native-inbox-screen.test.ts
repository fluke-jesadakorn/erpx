import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';

const { nativeRequest, requireWorkContext, holdingResources } = vi.hoisted(() => ({
  nativeRequest: vi.fn(), requireWorkContext: vi.fn(), holdingResources: vi.fn(),
}));
vi.mock('server-only', () => ({}));
vi.mock('@erpx/platform-runtime-server/public/native-http', () => ({ nativeRequest }));
vi.mock('@erpx/identity-access-server/public/authorization', () => ({ requireWorkContext }));
vi.mock('@erpx/platform-runtime-server/public/runtime', () => ({ holdingResources }));

const incoming = { headers: new Headers(), cookie: '' };
vi.mock('next/headers', () => ({
  headers: async () => incoming.headers,
  cookies: async () => ({ toString: () => incoming.cookie }),
}));

import {
  nativeInboxAvailable,
  nativeInboxNotificationsSSR,
  nativeInboxSummarySSR,
} from '../../../modules/collaboration/server/src/public/native-inbox-page';

const root = resolve(process.cwd());
const screen = readFileSync(
  resolve(root, 'platform/workplace/src/routes/holdings/[holdingSlug]/inbox/notifications/_screen.tsx'), 'utf8',
);
const presenter = readFileSync(
  resolve(root, 'modules/collaboration/server/src/adapters/notification-presentation.ts'), 'utf8',
);
const barrel = readFileSync(
  resolve(root, 'modules/collaboration/server/src/public/notification-presentation.ts'), 'utf8',
);
const client = readFileSync(
  resolve(root, 'modules/collaboration/server/src/public/native-inbox-page.ts'), 'utf8',
);

const ENV = 'ERPX_NATIVE_COLLABORATION_CONFIG';
const original = process.env[ENV];
const config = JSON.stringify({ privateBaseUrl: 'http://127.0.0.1:3196', timeoutMs: 1000 });
const actor = {
  holdingId: 'h001', holdingSlug: 'acme', companyId: 'selected-company', assignmentId: 'selected-assignment',
  authority: { revision: 7, assignmentVersion: 3 },
  scope: { kind: 'department', branchSlug: 'main', departmentSlug: 'ops' },
} as WorkContext;
const selectedHeaders = {
  accept: 'application/json', host: 'acme.example.test', cookie: '__Host-erpx-product=session',
  'x-erpx-context-company': 'selected-company', 'x-erpx-context-assignment': 'selected-assignment',
  'x-erpx-context-revision': '7', 'x-erpx-context-assignment-version': '3',
  'x-erpx-workspace-branch': 'main', 'x-erpx-workspace-department': 'ops',
};
const item = {
  id: 'delivery-1', eventId: 'event-1', message: 'POS source update', createdAt: 5,
  sourceType: 'collaboration_post', sourceId: 'post-1', category: 'work',
  href: null, readAt: null, archivedAt: null,
};
const page = { items: [item], nextCursor: null, hasMore: false };
const summary = { unread: 1, categories: { work: 1 } };
const ok = (data: unknown) => new Response(JSON.stringify({ data }), {
  status: 200, headers: { 'content-type': 'application/json' },
});

beforeEach(() => {
  process.env[ENV] = config;
  vi.resetAllMocks();
  incoming.headers = new Headers({
    host: 'acme.example.test', 'x-erpx-context-company': 'forged-company',
    'x-erpx-context-assignment': 'forged-assignment',
  });
  incoming.cookie = '__Host-erpx-product=session';
});
afterEach(() => {
  if (original === undefined) delete process.env[ENV];
  else process.env[ENV] = original;
  vi.unstubAllGlobals();
});

describe('workplace inbox screen native-only cut', () => {
  it('screen has no availability gate and no TS read fallback', () => {
    expect(screen).toContain('const data=await notificationWorkspace(actor,productHost)');
    expect(screen).not.toContain('nativeInboxAvailable');
    expect(screen).not.toContain('notificationWorkspace(actor,productHost):');
    expect(screen).not.toContain('notificationWorkspace(actor,productHost) :');
    expect(screen).not.toContain('inboxPage');
    expect(screen).not.toContain('inboxSummary');
    expect(screen).not.toContain('nativeInboxNotificationsSSR');
    expect(screen).not.toContain('nativeInboxSummarySSR');
  });

  it('presenter serves the native page and summary and deleted the TS SQL reads', () => {
    expect(presenter).toContain('nativeInboxNotificationsSSR(actor,"?view=unread")');
    expect(presenter).toContain('nativeInboxSummarySSR(actor)');
    expect(presenter).not.toContain('inboxPage(');
    expect(presenter).not.toContain('inboxSummary(');
    // Purchase-facts gate parity stays owner-side; only the inbox reads moved.
    expect(presenter).toContain('readCompanyPurchaseFacts(write,actor.companyId)');
    expect(presenter).toContain('"work.today","history"');
  });

  it('keeps the presenter export for SSR/test callers', () => {
    expect(barrel).toContain('export {notificationWorkspace}');
    expect(client).toContain('export async function nativeInboxNotificationsSSR');
    expect(client).toContain('export async function nativeInboxSummarySSR');
  });

  it('retirement:ts-statements: TS inbox-screen fallback reads fall 3 -> 0', () => {
    const count = (text: string, re: RegExp) => (text.match(re) ?? []).length;
    // BEFORE: 1 screen fallback behind nativeInboxAvailable() + 2 presenter
    // SQL reads (inboxPage, inboxSummary). AFTER: neither remains.
    const before = 3;
    const after = count(screen, /nativeInboxAvailable\(\)/g)
      + count(presenter, /inboxPage\(write,actor|inboxSummary\(write,actor/g);
    expect(count(screen, /notificationWorkspace\(actor,productHost\)/g)).toBe(1);
    expect(after).toBe(0);
    expect(after).toBeLessThan(before);
  });
});

describe('native inbox SSR transport', () => {
  it('reports availability from transport configuration', () => {
    expect(nativeInboxAvailable()).toBe(true);
    delete process.env[ENV];
    expect(nativeInboxAvailable()).toBe(false);
  });

  it('forwards the exact Holding Host, cookie and resolved scope on the unread page', async () => {
    nativeRequest.mockResolvedValue(ok(page));
    expect(await nativeInboxNotificationsSSR(actor, '?view=unread')).toEqual(page);
    expect(nativeRequest).toHaveBeenCalledOnce();
    const [url, init, timeout] = nativeRequest.mock.calls[0]!;
    expect(url.href).toBe('http://127.0.0.1:3196/api/v1/holdings/acme/inbox/notifications?view=unread');
    expect(init).toEqual({ method: 'GET', headers: selectedHeaders });
    expect(timeout).toBe(1000);
  });

  it('validates the summary payload and fails closed on malformed data', async () => {
    nativeRequest.mockResolvedValueOnce(ok(summary)).mockResolvedValueOnce(ok({ unread: '1', categories: {} }));
    expect(await nativeInboxSummarySSR(actor)).toEqual(summary);
    await expect(nativeInboxSummarySSR(actor)).rejects.toMatchObject({ code: 'NATIVE_COLLABORATION_FAILED', status: 503 });
  });

  it('fails closed when native transport is not configured', async () => {
    delete process.env[ENV];
    await expect(nativeInboxSummarySSR(actor)).rejects.toMatchObject({
      code: 'NATIVE_COLLABORATION_UNAVAILABLE', status: 503,
    });
  });
});


describe('public Inbox Summary native transport', () => {
  const request = () => new Request('https://acme.example.test/inbox/summary', { headers: {
    ...Object.fromEntries(incoming.headers), cookie: incoming.cookie,
  } });
  const context = () => ({ params: Promise.resolve({ holdingSlug: 'acme', path: ['summary'] }) });

  it('forwards the signed scope and reads the owner directly without looking up Holding resources', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockResolvedValue(ok(summary));
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/inbox/[[...path]]/route');
    const response = await GET(request(), context());
    expect(response.status).toBe(200);
    expect(response.headers.get('cache-control')).toBe('private, no-store');
    expect(await response.json()).toEqual({ data: summary });
    expect(requireWorkContext).toHaveBeenCalledWith('acme');
    expect(nativeRequest).toHaveBeenCalledOnce();
    const [url, init] = nativeRequest.mock.calls[0]!;
    expect(url.pathname).toBe('/api/v1/holdings/acme/inbox/summary');
    expect(init.headers).toEqual(selectedHeaders);
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('returns a native 503 when configuration is missing without opening Holding resources', async () => {
    requireWorkContext.mockResolvedValue(actor);
    delete process.env[ENV];
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/inbox/[[...path]]/route');
    const response = await GET(request(), context());
    expect(response.status).toBe(503);
    expect(await response.json()).toMatchObject({ error: { code: 'NATIVE_COLLABORATION_UNAVAILABLE' } });
    expect(requireWorkContext).toHaveBeenCalledWith('acme');
    expect(nativeRequest).not.toHaveBeenCalled();
    expect(holdingResources).not.toHaveBeenCalled();
  });
});

describe('public Inbox Notices native transport', () => {
  const list = [{ id: 'notice-1', title: 'Title', created_at: 5, accepted_count: 3, delivered_count: 2 }];
  const detail = {
    id: 'notice-1', title: 'Title', body: 'Body', created_at: 5,
    recipient_count: 3, acceptedCount: 3, completedCount: 2,
  };
  const request = () => new Request('https://acme.example.test/inbox/notices', { headers: {
    ...Object.fromEntries(incoming.headers), cookie: incoming.cookie,
  } });
  const context = (path: string[]) => ({ params: Promise.resolve({ holdingSlug: 'acme', path }) });

  it('reads list and detail from the selected owner without opening legacy SQL or double-reading delivery counts', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockResolvedValueOnce(ok(list)).mockResolvedValueOnce(ok(detail));
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/inbox/[[...path]]/route');
    const listings = await GET(request(), context(['notices']));
    expect(listings.status).toBe(200);
    expect(listings.headers.get('cache-control')).toBe('private, no-store');
    expect(await listings.json()).toEqual({ data: list });
    expect(await (await GET(request(), context(['notices', 'notice-1']))).json()).toEqual({ data: detail });
    expect(nativeRequest.mock.calls.map(([url, init]) => [url.pathname, init.headers])).toEqual([
      ['/api/v1/holdings/acme/inbox/notices', selectedHeaders],
      ['/api/v1/holdings/acme/inbox/notices/notice-1', selectedHeaders],
    ]);
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('preserves missing notice and stale selection errors and fails closed on malformed replies', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockResolvedValueOnce(ok(null))
      .mockResolvedValueOnce(Response.json({ error: { code: 'WORK_CONTEXT_CHANGED' } }, { status: 409 }))
      .mockResolvedValueOnce(ok({ ...detail, id: 'different-notice' }));
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/inbox/[[...path]]/route');
    const path = context(['notices', 'notice-1']);
    const missing = await GET(request(), path);
    expect(missing.status).toBe(404);
    expect(await missing.json()).toMatchObject({ error: { code: 'NOTICE_NOT_FOUND', message: 'Notice unavailable.' } });
    expect((await GET(request(), path)).status).toBe(409);
    expect((await GET(request(), path)).status).toBe(503);
    delete process.env[ENV];
    expect((await GET(request(), context(['notices']))).status).toBe(503);
    expect(nativeRequest).toHaveBeenCalledTimes(3);
    expect(holdingResources).not.toHaveBeenCalled();
  });
});

it('uses first query values and normalizes legacy filters before forwarding Inbox Notifications', async () => {
  requireWorkContext.mockResolvedValue(actor);
  nativeRequest.mockResolvedValue(ok(page));
  const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/inbox/[[...path]]/route');
  const params = new URLSearchParams([
    ['view', 'all'], ['view', 'unread'], ['category', 'unknown'],
    ['category', 'work'], ['cursor', ''], ['limit', '0'],
    ['search', `  ${'x'.repeat(99)}😀tail  `],
  ]);
  const request = new Request(`https://acme.example.test/inbox/notifications?${params}`, {
    headers: { ...Object.fromEntries(incoming.headers), cookie: incoming.cookie },
  });
  const response = await GET(request, {
    params: Promise.resolve({ holdingSlug: 'acme', path: ['notifications'] }),
  });

  expect(response.status).toBe(200);
  expect(await response.json()).toEqual({ data: page });
  const [url, init] = nativeRequest.mock.calls[0];
  expect(url.pathname).toBe('/api/v1/holdings/acme/inbox/notifications');
  expect(Object.fromEntries(url.searchParams)).toEqual({
    view: 'all', limit: '1', search: `${'x'.repeat(99)}�`,
  });
  expect(init.headers).toEqual(selectedHeaders);
  expect(holdingResources).not.toHaveBeenCalled();
});
