import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('server-only', () => ({}));
const nativeRequestMock = vi.hoisted(() => ({ request: vi.fn() }));
vi.mock('@erpx/platform-runtime-server/public/native-http', () => ({ nativeRequest: nativeRequestMock.request }));
vi.mock('@erpx/identity-access-server/public/authorization', () => ({
  requireWorkContext: async () => ({ holdingId: 'h001', holdingSlug: 'acme' }),
}));
vi.mock('@erpx/manage-erpx-server/public/public-origin', () => ({
  requestPublicOrigin: () => 'https://acme.example.com',
}));

import { POST } from '../../../modules/pms/ui/src/routes/api/v1/holdings/[holdingSlug]/pms/booking-changes/route';
import { REFUND_CONTEXT_CONFIG_KEY } from '../../../modules/pms/server/src/adapters/native-refund-command';

const CONFIG_KEY = REFUND_CONTEXT_CONFIG_KEY;
const config = (overrides: Record<string, unknown> = {}) =>
  JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:44994',
    timeoutMs: 1000,
    holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' }],
    ...overrides,
  });
const json = (status: number, value: unknown) =>
  new Response(JSON.stringify(value), { status, headers: { 'content-type': 'application/json' } });
const params = { params: Promise.resolve({ holdingSlug: 'acme' }) };
const request = (body: unknown, headers: Record<string, string> = {}) =>
  new Request('https://acme.example.com/api/v1/holdings/acme/pms/booking-changes', {
    method: 'POST',
    headers: { origin: 'https://acme.example.com', 'content-type': 'application/json', cookie: '__Host-erpx-session=session', ...headers },
    body: JSON.stringify(body),
  });
const BODY = { action: 'change-quote', reservationId: 'res-1', reason: 'Guest asked', items: [{ stayId: 'stay-1', room: { typeId: 't1' } }] };

beforeEach(() => {
  nativeRequestMock.request.mockReset();
  process.env[CONFIG_KEY] = config();
});
afterEach(() => {
  delete process.env[CONFIG_KEY];
});

describe('staff booking-changes native bridge', () => {
  it('posts the raw body and idempotency key to the native booking-changes route and returns its data', async () => {
    const calls: Array<{ url: URL; init: { method?: string; headers: Record<string, string>; body?: string } }> = [];
    nativeRequestMock.request.mockImplementation(async (url: URL, init: never) => {
      calls.push({ url, init });
      return json(200, { data: { proposal: { reservationId: 'res-1' }, token: 'signed' }, context: {} });
    });
    const response = await POST(request(BODY, { 'Idempotency-Key': 'key-1' }), params);
    expect(response.status).toBe(200);
    expect(await response.json()).toEqual({ data: { proposal: { reservationId: 'res-1' }, token: 'signed' } });
    expect(String(calls[0]!.url)).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/pms/booking-changes');
    expect(calls[0]!.init.method).toBe('POST');
    expect(JSON.parse(calls[0]!.init.body!)).toEqual(BODY);
    expect(calls[0]!.init.headers.host).toBe('acme.example.com');
    expect(calls[0]!.init.headers.origin).toBe('https://acme.example.com');
    expect(calls[0]!.init.headers['idempotency-key']).toBe('key-1');
    expect(calls[0]!.init.headers.cookie).toContain('__Host-erpx-session');
    expect(response.headers.get('cache-control')).toBe('private, no-store');
  });

  it('omits the idempotency header when the browser sent none (native collapses it to empty)', async () => {
    nativeRequestMock.request.mockResolvedValue(json(200, { data: { proposal: {}, token: 't' }, context: {} }));
    const response = await POST(request({ action: 'cancel-quote', reservationId: 'res-1', reason: 'Guest asked' }), params);
    expect(response.status).toBe(200);
    expect(nativeRequestMock.request.mock.calls[0][1].headers).not.toHaveProperty('idempotency-key');
  });

  it('fails closed with 503 before transport when native configuration is absent or invalid', async () => {
    delete process.env[CONFIG_KEY];
    let response = await POST(request(BODY), params);
    expect(response.status).toBe(503);
    expect((await response.json()).error.code).toBe('NATIVE_PMS_STAFF_BOOKING_CHANGE_CONFIGURATION_REQUIRED');
    process.env[CONFIG_KEY] = config({ privateBaseUrl: 'http://127.0.0.1:3100' });
    response = await POST(request(BODY), params);
    expect(response.status).toBe(503);
    expect((await response.json()).error.code).toBe('NATIVE_PMS_STAFF_BOOKING_CHANGE_CONFIGURATION_INVALID');
    process.env[CONFIG_KEY] = config({ holdings: [{ origin: 'https://other.example.com', holdingSlug: 'other', holdingId: 'h999' }] });
    response = await POST(request(BODY), params);
    expect(response.status).toBe(503);
    expect((await response.json()).error.code).toBe('NATIVE_PMS_STAFF_BOOKING_CHANGE_TARGET_UNAVAILABLE');
    expect(nativeRequestMock.request).not.toHaveBeenCalled();
  });

  it('keeps the exact-origin gate before any native call', async () => {
    const response = await POST(new Request('https://acme.example.com/api/v1/holdings/acme/pms/booking-changes', {
      method: 'POST',
      headers: { origin: 'https://attacker.example', 'content-type': 'application/json' },
      body: JSON.stringify(BODY),
    }), params);
    expect(response.status).toBe(403);
    expect((await response.json()).error.code).toBe('ORIGIN_FORBIDDEN');
    expect(nativeRequestMock.request).not.toHaveBeenCalled();
  });

  it('passes through bounded native 4xx and fails closed on native 5xx and malformed success', async () => {
    nativeRequestMock.request.mockResolvedValueOnce(json(422, { error: { code: 'PMS_STAFF_BOOKING_CHANGE_INVALID', message: 'Use one bounded staff booking change request.' } }));
    let response = await POST(request({ action: 'change-quote', reservationId: 'res-1', reason: 'Guest asked', extra: 1 }), params);
    expect(response.status).toBe(422);
    expect((await response.json()).error.code).toBe('PMS_STAFF_BOOKING_CHANGE_INVALID');
    nativeRequestMock.request.mockResolvedValueOnce(json(503, { error: { code: 'PMS_STAFF_BOOKING_CHANGE_UNAVAILABLE', message: 'The native staff booking change is unavailable.' } }));
    response = await POST(request(BODY), params);
    expect(response.status).toBe(503);
    expect((await response.json()).error.code).toBe('NATIVE_PMS_STAFF_BOOKING_CHANGE_UNAVAILABLE');
    nativeRequestMock.request.mockResolvedValueOnce(json(200, { data: undefined, context: {} }));
    response = await POST(request(BODY), params);
    expect(response.status).toBe(503);
    expect((await response.json()).error.code).toBe('NATIVE_PMS_STAFF_BOOKING_CHANGE_RESPONSE_INVALID');
    nativeRequestMock.request.mockRejectedValueOnce(new Error('connect refused'));
    response = await POST(request(BODY), params);
    expect(response.status).toBe(503);
  });
});
