import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import {
  createNativePublicBookingCommandClient,
  nativeBookingPaymentStatusCommand,
  nativeCreateReservationCommand,
  nativePublicChangeConfirmCommand,
  nativePublicChangeQuoteCommand,
  nativePublicOffersCommand,
  nativePublicQuoteCommand,
  nativeReconcileBookingCommand,
  type NativePublicBookingCommandTransport,
} from '../../../modules/pms/server/src/adapters/native-public-booking-command';
import { REFUND_CONTEXT_CONFIG_KEY } from '../../../modules/pms/server/src/adapters/native-refund-command';

const config = (overrides: Record<string, unknown> = {}) => ({
  privateBaseUrl: 'http://127.0.0.1:44994',
  timeoutMs: 1000,
  holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' }],
  ...overrides,
});

const incoming = () =>
  new Headers({ host: 'acme.example.com', cookie: '__Host-erpx-session=session' });

const json = (status: number, value: unknown) =>
  new Response(JSON.stringify(value), { status, headers: { 'content-type': 'application/json' } });

describe('native public-booking change commands', () => {
  it('posts change-quote with the presented Bearer token and returns proposal/token', async () => {
    const calls: Array<{ url: URL; body: string; headers: Record<string, string> }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '', headers: init.headers });
      return json(200, {
        data: { proposal: { kind: 'change', dueNow: 0 }, token: 'payload.sig' },
        context: {},
      });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    const raw = { items: [{ stayId: 'stay-1', room: { typeId: 'type-1' } }] };
    await expect(client.changeQuote(incoming(), 'acme', 'tok-1', 'change', raw)).resolves.toEqual({
      proposal: { kind: 'change', dueNow: 0 },
      token: 'payload.sig',
    });
    expect(String(calls[0]!.url)).toBe(
      'http://127.0.0.1:44994/api/v1/holdings/acme/pms/public-booking/change-quote',
    );
    expect(JSON.parse(calls[0]!.body)).toEqual(raw);
    expect(calls[0]!.headers.authorization).toBe('Bearer tok-1');
    expect(calls[0]!.headers.origin).toBe('https://acme.example.com');
  });

  it('routes cancel-quote and returns only proposal/token', async () => {
    const calls: Array<{ url: URL }> = [];
    const transport: NativePublicBookingCommandTransport = async (url) => {
      calls.push({ url });
      return json(200, { data: { proposal: { kind: 'cancel' }, token: 't' }, context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(
      client.changeQuote(incoming(), 'acme', 'tok-1', 'cancel', { items: [{ stayId: 's' }] }),
    ).resolves.toEqual({ proposal: { kind: 'cancel' }, token: 't' });
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/cancel-quote');
  });

  it('posts change-confirm with Bearer token and idempotency key to the kind path', async () => {
    const calls: Array<{ url: URL; body: string; headers: Record<string, string> }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '', headers: init.headers });
      return json(200, {
        data: { id: 'res-1', state: 'payment_pending', attemptToken: 'a.sig' },
        context: {},
      });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(
      client.changeConfirm(incoming(), 'acme', 'tok-1', 'prop.tok', 'key-1', 'cancel'),
    ).resolves.toMatchObject({ id: 'res-1', state: 'payment_pending' });
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/cancel-confirm');
    expect(JSON.parse(calls[0]!.body)).toEqual({ proposalToken: 'prop.tok' });
    expect(calls[0]!.headers.authorization).toBe('Bearer tok-1');
    expect(calls[0]!.headers['idempotency-key']).toBe('key-1');
  });

  it('posts whole-booking cancel with an empty object body', async () => {
    const calls: Array<{ url: URL; body: string }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '' });
      return json(200, { data: { id: 'res-1', state: 'cancelled' }, context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(client.cancelReservation(incoming(), 'acme', 'tok-1')).resolves.toMatchObject({
      id: 'res-1',
      state: 'cancelled',
    });
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/cancel');
    expect(JSON.parse(calls[0]!.body)).toEqual({});
  });

  it('rejects unbounded tokens, proposal tokens and keys before any transport', async () => {
    const transport = vi.fn(async () => json(200, { data: { id: 'x', state: 'confirmed' } }));
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(
      client.changeQuote(incoming(), 'acme', 'has space', 'change', { items: [] }),
    ).rejects.toMatchObject({ status: 422, code: 'PMS_PUBLIC_BOOKING_REQUEST_INVALID' });
    await expect(
      client.changeConfirm(incoming(), 'acme', 'tok', '', 'key-1', 'change'),
    ).rejects.toMatchObject({ status: 422 });
    await expect(
      client.changeConfirm(incoming(), 'acme', 'tok', 'prop', '', 'change'),
    ).rejects.toMatchObject({ status: 422 });
    await expect(client.cancelReservation(incoming(), 'acme', 'x'.repeat(201))).rejects.toMatchObject({
      status: 422,
    });
    expect(transport).not.toHaveBeenCalled();
  });

  it('fails closed on malformed success payloads and unknown holdings', async () => {
    const badQuote = createNativePublicBookingCommandClient(config(), async () =>
      json(200, { data: { proposal: { kind: 'change' } }, context: {} }),
    );
    await expect(
      badQuote.changeQuote(incoming(), 'acme', 'tok', 'change', { items: [] }),
    ).rejects.toMatchObject({ status: 503, code: 'NATIVE_PMS_PUBLIC_BOOKING_RESPONSE_INVALID' });

    const transport = vi.fn(async () => json(200, { data: { id: 'x', state: 'confirmed' } }));
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(client.cancelReservation(incoming(), 'unknown', 'tok')).rejects.toMatchObject({
      status: 503,
      code: 'NATIVE_PMS_PUBLIC_BOOKING_TARGET_UNAVAILABLE',
    });
    expect(transport).not.toHaveBeenCalled();
  });

  it('passes through bounded Rust 4xx conflicts', async () => {
    const client = createNativePublicBookingCommandClient(
      config(),
      async () =>
        json(409, {
          error: { code: 'PMS_PROPOSAL_STALE', message: 'Booking or quote changed. Review a new proposal' },
        }),
    );
    await expect(
      client.changeConfirm(incoming(), 'acme', 'tok', 'prop', 'key-1', 'change'),
    ).rejects.toMatchObject({ status: 409, code: 'PMS_PROPOSAL_STALE' });
  });

  it('env-bound change entries fail closed without configuration (no TS fallback)', async () => {
    const previous = process.env[REFUND_CONTEXT_CONFIG_KEY];
    try {
      delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      await expect(
        nativePublicChangeQuoteCommand(incoming(), 'acme', 'tok', 'change', { items: [] }),
      ).rejects.toMatchObject({ status: 503, code: 'NATIVE_PMS_PUBLIC_BOOKING_CONFIGURATION_REQUIRED' });
      await expect(
        nativePublicChangeConfirmCommand(incoming(), 'acme', 'tok', 'prop', 'key-1', 'change'),
      ).rejects.toMatchObject({ status: 503, code: 'NATIVE_PMS_PUBLIC_BOOKING_CONFIGURATION_REQUIRED' });
    } finally {
      if (previous === undefined) delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      else process.env[REFUND_CONTEXT_CONFIG_KEY] = previous;
    }
  });
});

describe('native public-booking quote/offers/reservation/poll commands (route-dispatched)', () => {
  it('posts quote with propertyId/rooms and returns quote/token', async () => {
    const calls: Array<{ url: URL; body: string }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '' });
      return json(200, { data: { quote: { total: 100 }, token: 'q.sig' }, context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    const rooms = [{ typeId: 'type-1', rateId: 'rate-1' }];
    await expect(client.quote(incoming(), 'acme', 'prop-1', rooms)).resolves.toEqual({
      quote: { total: 100 },
      token: 'q.sig',
    });
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/quote');
    expect(JSON.parse(calls[0]!.body)).toEqual({ propertyId: 'prop-1', rooms });
  });

  it('posts offers with search/propertyId and returns hotel/offers entries', async () => {
    const calls: Array<{ url: URL; body: string }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '' });
      return json(200, { data: [{ hotel: { id: 'prop-1' }, offers: [] }], context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    const search = { arrival: '2026-09-10', adults: 2 };
    await expect(client.offers(incoming(), 'acme', search, 'prop-1')).resolves.toEqual([
      { hotel: { id: 'prop-1' }, offers: [] },
    ]);
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/offers');
    expect(JSON.parse(calls[0]!.body)).toEqual({ search, propertyId: 'prop-1' });
  });

  it('GETs payment-status with the encoded attempt and requires a state', async () => {
    const calls: Array<{ url: URL }> = [];
    const transport: NativePublicBookingCommandTransport = async (url) => {
      calls.push({ url });
      return json(200, { data: { id: 'res-1', state: 'confirmed' }, context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(client.paymentStatus(incoming(), 'acme', 'pay.sig')).resolves.toMatchObject({
      state: 'confirmed',
    });
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/payment-status?attempt=pay.sig');
  });

  it('posts reservation create with the idempotency key header', async () => {
    const calls: Array<{ url: URL; body: string; headers: Record<string, string> }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '', headers: init.headers });
      return json(200, { data: { id: 'res-1', state: 'payment_pending' }, context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    const raw = { propertyId: 'prop-1', quoteToken: 'q.sig' };
    await expect(client.createReservation(incoming(), 'acme', raw, 'key-1')).resolves.toMatchObject({
      id: 'res-1',
      state: 'payment_pending',
    });
    expect(String(calls[0]!.url)).toContain('/pms/public-booking/reservations');
    expect(JSON.parse(calls[0]!.body)).toEqual(raw);
    expect(calls[0]!.headers['idempotency-key']).toBe('key-1');
  });

  it('rejects unbounded quote/offers/poll/create inputs before any transport', async () => {
    const transport = vi.fn(async () => json(200, { data: { id: 'x', state: 'confirmed' } }));
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(client.quote(incoming(), 'acme', 'prop-1', [])).rejects.toMatchObject({ status: 422 });
    await expect(client.offers(incoming(), 'acme', 'not-a-record')).rejects.toMatchObject({ status: 422 });
    await expect(client.paymentStatus(incoming(), 'acme', 'has space')).rejects.toMatchObject({ status: 422 });
    await expect(client.createReservation(incoming(), 'acme', { propertyId: 'p' }, '')).rejects.toMatchObject({
      status: 422,
    });
    expect(transport).not.toHaveBeenCalled();
  });

  it('env-bound quote/offers/poll/create entries fail closed without configuration (no TS fallback)', async () => {
    const previous = process.env[REFUND_CONTEXT_CONFIG_KEY];
    try {
      delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      const fail = { status: 503, code: 'NATIVE_PMS_PUBLIC_BOOKING_CONFIGURATION_REQUIRED' };
      await expect(nativePublicQuoteCommand(incoming(), 'acme', 'prop-1', [{ typeId: 't' }])).rejects.toMatchObject(fail);
      await expect(nativePublicOffersCommand(incoming(), 'acme', { arrival: '2026-09-10' })).rejects.toMatchObject(fail);
      await expect(nativeBookingPaymentStatusCommand(incoming(), 'acme', 'pay.sig')).rejects.toMatchObject(fail);
      await expect(
        nativeCreateReservationCommand(incoming(), 'acme', { propertyId: 'prop-1' }, 'key-1'),
      ).rejects.toMatchObject(fail);
    } finally {
      if (previous === undefined) delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      else process.env[REFUND_CONTEXT_CONFIG_KEY] = previous;
    }
  });
});

describe('native public-booking reconcile command (POS drain caller)', () => {
  it('posts reconcile by holdingId with paymentId and returns status/paid', async () => {
    const calls: Array<{ url: URL; body: string; headers: Record<string, string> }> = [];
    const transport: NativePublicBookingCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body ?? '', headers: init.headers });
      return json(200, { data: { status: 'confirmed', paid: true }, context: {} });
    };
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(client.reconcileBooking(incoming(), 'h001', 'pay-1')).resolves.toEqual({
      status: 'confirmed',
      paid: true,
    });
    expect(String(calls[0]!.url)).toBe(
      'http://127.0.0.1:44994/api/v1/holdings/acme/pms/public-booking/reconcile',
    );
    expect(JSON.parse(calls[0]!.body)).toEqual({ paymentId: 'pay-1' });
    expect(calls[0]!.headers.origin).toBe('https://acme.example.com');
    expect(calls[0]!.headers.host).toBe('acme.example.com');
  });

  it('rejects unbounded ids and unknown holdings before any transport, and malformed success payloads', async () => {
    const transport = vi.fn(async () => json(200, { data: { status: 'confirmed', paid: true } }));
    const client = createNativePublicBookingCommandClient(config(), transport);
    await expect(client.reconcileBooking(incoming(), 'h001', 'has space')).rejects.toMatchObject({
      status: 422,
      code: 'PMS_PUBLIC_BOOKING_REQUEST_INVALID',
    });
    await expect(client.reconcileBooking(incoming(), 'h001', 'x'.repeat(129))).rejects.toMatchObject({
      status: 422,
    });
    await expect(client.reconcileBooking(incoming(), 'unknown', 'pay-1')).rejects.toMatchObject({
      status: 503,
      code: 'NATIVE_PMS_PUBLIC_BOOKING_TARGET_UNAVAILABLE',
    });
    expect(transport).not.toHaveBeenCalled();

    const bad = createNativePublicBookingCommandClient(
      config(),
      async () => json(200, { data: { status: 'confirmed' }, context: {} }),
    );
    await expect(bad.reconcileBooking(incoming(), 'h001', 'pay-1')).rejects.toMatchObject({
      status: 503,
      code: 'NATIVE_PMS_PUBLIC_BOOKING_RESPONSE_INVALID',
    });
  });

  it('env-bound reconcile entry fails closed without configuration (no TS fallback)', async () => {
    const previous = process.env[REFUND_CONTEXT_CONFIG_KEY];
    try {
      delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      await expect(nativeReconcileBookingCommand(incoming(), 'h001', 'pay-1')).rejects.toMatchObject({
        status: 503,
        code: 'NATIVE_PMS_PUBLIC_BOOKING_CONFIGURATION_REQUIRED',
      });
    } finally {
      if (previous === undefined) delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      else process.env[REFUND_CONTEXT_CONFIG_KEY] = previous;
    }
  });
});
