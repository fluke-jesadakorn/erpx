import { nativeMessagingFileContent, nativeMessagingHistory, nativeMessagingWorkspaceSSR } from '@erpx/collaboration-server/public/native-messaging-page';
import type { WorkContext } from '@erpx/identity-access-server/public/authorization';
import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const root = resolve(process.cwd(), 'modules/collaboration/server/src');

describe('Private Messaging attachment reader retirement', () => {
  it('removes both TypeScript entrypoints, package exports and plan-only kinds', () => {
    for (const directory of ['adapters', 'public'])
      expect(existsSync(resolve(root, directory, 'messaging-attachment-read.ts'))).toBe(false);

    const exports = JSON.parse(readFileSync(resolve(root, '../package.json'), 'utf8')).exports;
    expect(exports).not.toHaveProperty('./adapters/messaging-attachment-read');
    expect(exports).not.toHaveProperty('./public/messaging-attachment-read');
    const planner = readFileSync(resolve(root, 'adapters/notification_statement.rs'), 'utf8');
    expect(planner).not.toContain('"messaging_attachment_image_head" =>');
    expect(planner).not.toContain('"messaging_attachment_files" =>');
  });
});

describe('retirement:ts-statements', () => {
  it('keeps attachment reads below the retirement ceiling', () => {
    let total = 0;
    const walk = (dir: string) => {
      for (const e of readdirSync(dir, { withFileTypes: true })) {
        const p = resolve(dir, e.name);
        if (e.isDirectory()) walk(p);
        else if (e.name.endsWith('.ts')) total += (readFileSync(p, 'utf8').match(/SELECT /g) ?? []).length;
      }
    };
    walk(root);
    expect(total).toBeLessThanOrEqual(210);
  });
});

const { headers, cookies, nativeRequest, requireWorkContext, holdingResources } = vi.hoisted(() => ({
  headers: vi.fn(),
  cookies: vi.fn(),
  nativeRequest: vi.fn(),
  requireWorkContext: vi.fn(),
  holdingResources: vi.fn(),
}));
vi.mock('server-only', () => ({}));
vi.mock('next/headers', () => ({ headers, cookies }));
vi.mock('@erpx/platform-runtime-server/public/native-http', () => ({ nativeRequest }));

vi.mock('@erpx/identity-access-server/public/authorization', () => ({ requireWorkContext }));
vi.mock('@erpx/platform-runtime-server/public/runtime', () => ({ holdingResources }));

const actor = {
  holdingSlug: 'acme',
  companyId: 'company-1',
  assignmentId: 'selected-assignment',
  authority: { revision: 14, assignmentVersion: 20 },
  scope: { kind: 'department', branchSlug: 'main', departmentSlug: 'support' },
} as WorkContext;

it('downloads bytes through the registered Host and resolved selection', async () => {
  vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:41705', timeoutMs: 1200,
  }));
  const headers = {
    host: 'acme.example.test', cookie: 'session=explicit',
    'x-erpx-context-company': 'untrusted',
    'x-erpx-context-assignment': 'untrusted',
    'x-erpx-context-revision': '3',
    'x-erpx-workspace-branch': 'untrusted',
  };
  nativeRequest.mockResolvedValueOnce(new Response('file bytes', {
    headers: {
      'content-type': 'image/webp',
      'content-security-policy': "default-src 'none'",
      'set-cookie': 'unexpected=1',
    },
  }));
  try {
    const response = await nativeMessagingFileContent(
      new Request('https://acme.example.test/api/files', { headers }),
      actor, 'file/one', 'preview',
    );
    expect(nativeRequest).toHaveBeenLastCalledWith(
      new URL('http://127.0.0.1:41705/api/v1/holdings/acme/messaging/files/file%2Fone?variant=preview'),
      { method: 'GET', headers: {
        host: 'acme.example.test', cookie: 'session=explicit',
        'x-erpx-context-company': 'company-1',
        'x-erpx-context-assignment': 'selected-assignment',
        'x-erpx-context-revision': '14',
        'x-erpx-context-assignment-version': '20',
        'x-erpx-workspace-branch': 'main',
        'x-erpx-workspace-department': 'support',
      } },
      1200,
    );
    expect(await response.text()).toBe('file bytes');
    expect(response.headers.get('content-security-policy')).toBe("default-src 'none'");
    expect(response.headers.get('set-cookie')).toBeNull();
  } finally {
    vi.unstubAllEnvs();
  }
});
const room = {
  id: 'r-1', name: 'Sales', kind: 'channel', organizationNodeId: 'node',
  teamId: 't-1', ownerId: 'manager', private: false, version: 2,
  lastSeq: 1, unread: 0, preview: 'Hello', updatedAt: 10,
};
const overview = {
  rooms: [room],
  teams: [{ id: 't-1', name: 'Business', ownerId: 'manager', organizationManaged: true, version: 1 }],
  purchase: { newWork: false, settleExisting: true, history: true, revision: 'r9' },
};
const history = {
  room,
  messages: [{
    id: 'm1', seq: 1, senderId: 'manager', senderName: 'Manager',
    body: 'Hello', createdAt: 10,
    files: [{ id: 'f1', name: 'evidence.txt', type: 'text/plain', bytes: 10 }],
  }],
  hasMore: false,
};

describe('Messaging SSR native transport', () => {
  afterEach(() => vi.unstubAllEnvs());
  beforeEach(() => {
    vi.resetAllMocks();
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:41705', timeoutMs: 1200,
    }));
    headers.mockResolvedValue(new Headers({
      host: 'acme.example.test',
      'x-erpx-context-assignment': 'untrusted-assignment',
      'x-erpx-workspace-branch': 'untrusted-branch',
    }));
    cookies.mockResolvedValue({ toString: () => '__Host-erpx-product=session' });
  });

  it('captures one selected scope for the Overview and visible History and maps the native DTO', async () => {
    nativeRequest.mockResolvedValueOnce(Response.json({ data: overview }));
    nativeRequest.mockResolvedValueOnce(Response.json({ data: history }));
    const result = await nativeMessagingWorkspaceSSR(actor, 'r-1');
    const forwarded = {
      accept: 'application/json', host: 'acme.example.test', cookie: '__Host-erpx-product=session',
      'x-erpx-context-company': 'company-1', 'x-erpx-context-assignment': 'selected-assignment',
      'x-erpx-context-revision': '14', 'x-erpx-context-assignment-version': '20',
      'x-erpx-workspace-branch': 'main', 'x-erpx-workspace-department': 'support',
    };
    expect(nativeRequest.mock.calls.map(([url, init, timeout]) => [url.pathname, init, timeout])).toEqual([
      ['/api/v1/holdings/acme/messaging', { method: 'GET', headers: forwarded }, 1200],
      ['/api/v1/holdings/acme/messaging/rooms/r-1/messages', { method: 'GET', headers: forwarded }, 1200],
    ]);
    expect(result.overview).toMatchObject({
      rooms: [{ organization_node_id: 'node', owner_id: 'manager', team_id: 't-1' }],
      teams: [{ organization_managed: true, owner_id: 'manager' }],
      purchase: overview.purchase,
    });
    expect(result.history?.messages[0]).toMatchObject({
      sender_id: 'manager', sender_name: 'Manager', created_at: 10,
      files: [{ original_name: 'evidence.txt', media_type: 'text/plain' }],
    });
  });

  it('normalizes browser History cursors and binds them to the resolved assignment', async () => {
    nativeRequest.mockImplementation(async () => Response.json({ data: history }));
    const request = new Request('https://acme.example.test/messaging', {
      headers: {
        host: 'acme.example.test',
        cookie: '__Host-erpx-product=session',
        'x-erpx-context-company': 'forged-company',
        'x-erpx-context-assignment-version': '999',
        'x-erpx-workspace-department': 'forged-department',
      },
    });
    expect(await nativeMessagingHistory(request, actor, 'r-1', 12)).toMatchObject({
      room: { id: 'r-1' },
      messages: [{ sender_id: 'manager', files: [{ original_name: 'evidence.txt', media_type: 'text/plain' }] }],
      hasMore: false,
    });
    await nativeMessagingHistory(request, actor, 'r-1', undefined, 0);
    expect(nativeRequest.mock.calls.map(([url]) => url.search)).toEqual(['?before=12', '?after=0']);
    expect(nativeRequest.mock.calls[0][1].headers).toMatchObject({
      'x-erpx-context-company': 'company-1',
      'x-erpx-context-assignment-version': '20',
      'x-erpx-workspace-department': 'support',
    });
  });

  it('returns a service error when browser History has no native transport', async () => {
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', undefined);
    const request = new Request('https://acme.example.test/messaging', {
      headers: { host: 'acme.example.test' },
    });
    await expect(nativeMessagingHistory(request, actor, 'r-1'))
      .rejects.toMatchObject({ status: 503, code: 'NATIVE_COLLABORATION_UNAVAILABLE' });
    expect(nativeRequest).not.toHaveBeenCalled();
  });

  it('serves the registered GET History branch without opening legacy Holding resources', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockImplementation(async () => Response.json({ data: history }));
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route');
    const context = { params: Promise.resolve({ holdingSlug: 'acme', path: ['rooms', 'r-1', 'messages'] }) };
    const request = (query: string) => new Request(`https://acme.example.test/messaging${query}`, {
      headers: { host: 'acme.example.test' },
    });
    const response = await GET(request('?after=0&unrelated=1'), context);
    expect(response.status).toBe(200);
    expect(response.headers.get('cache-control')).toBe('private, no-store');
    expect(await response.json()).toMatchObject({ data: { messages: [{ id: 'm1' }] } });
    expect(nativeRequest.mock.calls[0][0].search).toBe('?after=0');
    const invalid = await GET(request('?before=1&after=2'), context);
    expect(invalid.status).toBe(422);
    expect(await invalid.json()).toMatchObject({ error: { code: 'CURSOR_INVALID' } });
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', undefined);
    expect((await GET(request(''), context)).status).toBe(503);
    expect(nativeRequest).toHaveBeenCalledTimes(1);
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('marks a room read only through the selected native assignment', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockImplementation(async () => Response.json({ data: { id: 'r-1', status: 'read', seq: 5 } }));
    const { POST } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route');
    const context = { params: Promise.resolve({ holdingSlug: 'acme', path: ['rooms', 'r-1', 'read'] }) };
    const request = () => new Request('https://acme.example.test/api/messaging', {
      method: 'POST', body: JSON.stringify({ seq: 5 }),
      headers: { host: 'acme.example.test', 'idempotency-key': 'reader-5', 'x-erpx-context-company': 'forged' },
    });
    const response = await POST(request(), context);
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ data: { ok: true } });
    expect(nativeRequest).toHaveBeenCalledWith(
      new URL('http://127.0.0.1:41705/api/v1/holdings/acme/messaging/rooms/r-1/read'),
      expect.objectContaining({
        method: 'POST', body: '{"seq":5}', headers: expect.objectContaining({
          host: 'acme.example.test', 'idempotency-key': 'reader-5',
          'x-erpx-context-company': 'company-1', 'x-erpx-context-revision': '14',
        }),
      }),
      1200,
    );
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', undefined);
    expect((await POST(request(), context)).status).toBe(503);
    expect(nativeRequest).toHaveBeenCalledTimes(1);
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('returns the General room from a native Team create without executing a legacy writer', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockImplementation(async () => Response.json({ data: { id: 'team-team-key', status: 'created' } }));
    const { POST } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route');
    const context = { params: Promise.resolve({ holdingSlug: 'acme', path: ['teams'] }) };
    const request = () => new Request('https://acme.example.test/api/messaging', {
      method: 'POST', body: JSON.stringify({ name: '  Team  ', members: ['b', 'a', 'b'] }),
      headers: { host: 'acme.example.test', 'idempotency-key': 'team-key', 'x-erpx-context-company': 'forged' },
    });
    expect(await (await POST(request(), context)).json()).toEqual({
      data: { id: 'team-team-key', roomId: 'general-team-key' },
    });
    expect(nativeRequest).toHaveBeenCalledWith(
      new URL('http://127.0.0.1:41705/api/v1/holdings/acme/messaging/teams'),
      expect.objectContaining({
        method: 'POST', body: '{"name":"Team","members":["a","b"]}',
        headers: expect.objectContaining({
          host: 'acme.example.test', 'idempotency-key': 'team-key',
          'x-erpx-context-company': 'company-1', 'x-erpx-context-revision': '14',
        }),
      }),
      1200,
    );
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', undefined);
    expect((await POST(request(), context)).status).toBe(503);
    expect(nativeRequest).toHaveBeenCalledTimes(1);
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('serves room and team Members with the resolved selection and no legacy Holding resources', async () => {
    requireWorkContext.mockResolvedValue(actor);
    const member = { id: 'member-1', name: 'Member', email: 'member@example.test' };
    const roomDetail = {
      id: 'r-1', companyId: 'company-1', kind: 'channel', name: 'Sales', ownerId: 'manager',
      version: 2, createdAt: 10, lastSeq: 4, teamId: 't-1', organizationNodeId: null,
      directKey: null, private: true,
    };
    const teamDetail = {
      id: 't-1', companyId: 'company-1', kind: 'team', name: 'Teams', ownerId: 'manager',
      version: 2, createdAt: 10, organizationManaged: true,
    };
    nativeRequest.mockResolvedValueOnce(Response.json({
      data: { id: 'r-1', isTeam: false, members: [member], detail: roomDetail },
    }));
    nativeRequest.mockResolvedValueOnce(Response.json({
      data: { id: 't-1', isTeam: true, members: [member], detail: teamDetail },
    }));
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route');
    const request = new Request('https://acme.example.test/messaging', {
      headers: {
        host: 'acme.example.test', cookie: '__Host-erpx-product=session',
        'x-erpx-context-company': 'forged-company', 'x-erpx-context-assignment': 'forged-assignment',
      },
    });
    const room = await GET(request, { params: Promise.resolve({
      holdingSlug: 'acme', path: ['rooms', 'r-1', 'members'],
    }) });
    expect(room.status).toBe(200);
    expect(room.headers.get('cache-control')).toBe('private, no-store');
    expect(await room.json()).toMatchObject({ data: {
      ...roomDetail, isTeam: false, members: [member],
      company_id: 'company-1', owner_id: 'manager', team_id: 't-1', last_seq: 4,
      organization_node_id: null, direct_key: null, created_at: 10,
    } });
    const team = await GET(request, { params: Promise.resolve({
      holdingSlug: 'acme', path: ['teams', 't-1', 'members'],
    }) });
    expect(team.status).toBe(200);
    expect(await team.json()).toMatchObject({ data: {
      ...teamDetail, isTeam: true, members: [member], organization_managed: true,
    } });
    expect(nativeRequest.mock.calls.map(([url]) => url.pathname)).toEqual([
      '/api/v1/holdings/acme/messaging/rooms/r-1/members',
      '/api/v1/holdings/acme/messaging/teams/t-1/members',
    ]);
    for (const [, options] of nativeRequest.mock.calls)
      expect(options.headers).toMatchObject({
        'x-erpx-context-company': 'company-1', 'x-erpx-context-assignment': 'selected-assignment',
        'x-erpx-context-revision': '14', 'x-erpx-context-assignment-version': '20',
        'x-erpx-workspace-branch': 'main', 'x-erpx-workspace-department': 'support',
      });
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('preserves native Members denial and rejects malformed or unavailable rosters', async () => {
    requireWorkContext.mockResolvedValue(actor);
    nativeRequest.mockResolvedValueOnce(Response.json({
      error: { code: 'PACKAGE_REQUIRED', message: 'Purchase is required.' },
    }, { status: 403 }));
    nativeRequest.mockResolvedValueOnce(Response.json({
      data: { id: 'another-team', isTeam: true, members: [], detail: {} },
    }));
    nativeRequest.mockResolvedValueOnce(Response.json({ data: {
      id: 't-1', isTeam: true, members: [],
      detail: {
        id: 't-1', companyId: 'another-company', kind: 'team', name: 'Teams',
        ownerId: 'manager', version: 2, createdAt: 10, organizationManaged: true,
      },
    } }));
    const { GET } = await import('../../../products/apps/ui/src/routes/api/v1/holdings/[holdingSlug]/messaging/[[...path]]/route');
    const request = new Request('https://acme.example.test/messaging', {
      headers: { host: 'acme.example.test' },
    });
    const context = { params: Promise.resolve({ holdingSlug: 'acme', path: ['teams', 't-1', 'members'] }) };
    const denied = await GET(request, context);
    expect(denied.status).toBe(403);
    expect(await denied.json()).toMatchObject({ error: { code: 'PACKAGE_REQUIRED' } });
    expect((await GET(request, context)).status).toBe(503);
    const wrongCompany = await GET(request, context);
    expect(wrongCompany.status).toBe(503);
    expect(await wrongCompany.json()).toMatchObject({ error: { code: 'NATIVE_COLLABORATION_FAILED' } });
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', undefined);
    expect((await GET(request, context)).status).toBe(503);
    expect(nativeRequest).toHaveBeenCalledTimes(3);
    expect(holdingResources).not.toHaveBeenCalled();
  });

  it('skips History when the Overview cannot see the room', async () => {
    nativeRequest.mockResolvedValueOnce(Response.json({ data: { ...overview, rooms: [] } }));
    expect((await nativeMessagingWorkspaceSSR(actor, 'other-room')).history).toBeUndefined();
    expect(nativeRequest).toHaveBeenCalledTimes(1);
  });

  it('fails closed on unconfigured, unselected or malformed reads', async () => {
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', undefined);
    await expect(nativeMessagingWorkspaceSSR(actor)).rejects.toMatchObject({ status: 503 });
    await expect(nativeMessagingWorkspaceSSR({ ...actor, authority: undefined }))
      .rejects.toMatchObject({ status: 409, code: 'WORK_CONTEXT_CHANGED' });
    expect(nativeRequest).not.toHaveBeenCalled();
    vi.stubEnv('ERPX_NATIVE_COLLABORATION_CONFIG', JSON.stringify({
      privateBaseUrl: 'http://127.0.0.1:41705', timeoutMs: 1200,
    }));
    nativeRequest.mockResolvedValueOnce(Response.json({ data: { rooms: [null], teams: [] } }));
    await expect(nativeMessagingWorkspaceSSR(actor))
      .rejects.toMatchObject({ status: 503, code: 'NATIVE_COLLABORATION_FAILED' });
  });
});
