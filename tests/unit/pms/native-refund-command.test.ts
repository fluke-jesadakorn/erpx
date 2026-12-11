import { describe, it, expect, vi } from 'vitest';
vi.mock('server-only', () => ({}));
import {
  createNativeRefundCommandClient,
  nativeRefundCommand,
  nativeRefundSettleCommand,
  nativeStripeRefundApproveCommand,
  type NativeRefundCommandTransport,
} from '../../../modules/pms/server/src/adapters/native-refund-command';
import { REFUND_CONTEXT_CONFIG_KEY } from '../../../modules/pms/server/src/adapters/native-refund-context';

const config = (overrides: Record<string, unknown> = {}) =>
  JSON.stringify({
    privateBaseUrl: 'http://127.0.0.1:44994',
    timeoutMs: 1000,
    holdings: [{ origin: 'https://acme.example.com', holdingSlug: 'acme', holdingId: 'h001' }],
    ...overrides,
  });

const incoming = () =>
  new Headers({ host: 'acme.example.com', cookie: '__Host-erpx-session=session' });

const json = (status: number, value: unknown) =>
  new Response(JSON.stringify(value), { status, headers: { 'content-type': 'application/json' } });

describe('native PMS refund-command transport', () => {
  it('posts retry to the Rust booking-refunds route and returns only id/state', async () => {
    const calls: Array<{ url: URL; body: string; headers: Record<string, string> }> = [];
    const transport: NativeRefundCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body, headers: init.headers });
      return json(200, { data: { id: 'req-1', state: 'approved', amountMinor: 2000, effects: { postings: [], documents: [] } }, context: {} });
    };
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.command(incoming(), 'h001', 'retry', 'req-1', 'Stripe confirmed failure')).resolves.toEqual({ id: 'req-1', state: 'approved' });
    expect(String(calls[0]!.url)).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/pms/booking-refunds');
    expect(JSON.parse(calls[0]!.body)).toEqual({ action: 'retry', id: 'req-1', reason: 'Stripe confirmed failure' });
    expect(calls[0]!.headers.host).toBe('acme.example.com');
    expect(calls[0]!.headers.origin).toBe('https://acme.example.com');
    expect(calls[0]!.headers.cookie).toContain('__Host-erpx-session');
  });

  it('fails closed when the Rust provider is unavailable (503)', async () => {
    const transport: NativeRefundCommandTransport = async () =>
      json(503, { error: { code: 'PMS_REFUND_UNAVAILABLE', message: 'The native Stripe refund provider is unavailable.' } });
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.command(incoming(), 'h001', 'recover-receipt', 'req-1', 'Recover original receipt')).rejects.toMatchObject({
      status: 503,
      code: 'NATIVE_PMS_REFUND_COMMAND_UNAVAILABLE',
    });
  });

  it('passes through bounded Rust 4xx conflicts', async () => {
    const transport: NativeRefundCommandTransport = async () =>
      json(409, { error: { code: 'PMS_REFUND_RETRY_UNAVAILABLE', message: 'An independent PMS reviewer must select a failed provider refund' } });
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.command(incoming(), 'h001', 'retry', 'req-1', 'Stripe confirmed failure')).rejects.toMatchObject({
      status: 409,
      code: 'PMS_REFUND_RETRY_UNAVAILABLE',
    });
  });

  it('rejects short recovery reasons with the retained TS codes before any transport', async () => {
    const transport: NativeRefundCommandTransport = vi.fn(async () => json(200, { data: { id: 'x', state: 'approved' } }));
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.command(incoming(), 'h001', 'retry', 'req-1', 'no')).rejects.toMatchObject({ status: 422, code: 'PMS_REFUND_RETRY_INPUT' });
    await expect(client.command(incoming(), 'h001', 'recover-receipt', 'req-1', 'no')).rejects.toMatchObject({ status: 422, code: 'PMS_RECEIPT_RECOVERY_INPUT' });
    expect(transport).not.toHaveBeenCalled();
  });

  it('fails closed without configuration, on unknown holding, and on reserved ports', async () => {
    const previous = process.env[REFUND_CONTEXT_CONFIG_KEY];
    try {
      delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      await expect(nativeRefundCommand(incoming(), 'h001', 'retry', 'req-1', 'Stripe confirmed failure')).rejects.toMatchObject({
        code: 'NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_REQUIRED',
      });
      const transport: NativeRefundCommandTransport = vi.fn(async () => json(200, { data: { id: 'x', state: 'approved' } }));
      const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
      await expect(client.command(incoming(), 'h999', 'retry', 'req-1', 'Stripe confirmed failure')).rejects.toMatchObject({ status: 503 });
      expect(transport).not.toHaveBeenCalled();
      expect(() => createNativeRefundCommandClient(JSON.parse(config({ privateBaseUrl: 'http://127.0.0.1:3100' })), transport)).toThrow();
    } finally {
      if (previous === undefined) delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      else process.env[REFUND_CONTEXT_CONFIG_KEY] = previous;
    }
  });

  it('posts approve without a reason and returns only id/state (effects stripped)', async () => {
    const calls: Array<{ body: string }> = [];
    const transport: NativeRefundCommandTransport = async (_url, init) => {
      calls.push({ body: init.body });
      return json(200, { data: { id: 'req-1', state: 'approved', effects: { postings: [1], documents: [] } }, context: {} });
    };
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.command(incoming(), 'h001', 'approve', 'req-1')).resolves.toEqual({ id: 'req-1', state: 'approved' });
    expect(JSON.parse(calls[0]!.body)).toEqual({ action: 'approve', id: 'req-1' });
  });

  it('posts settle with optional now and validates every outcome in the array', async () => {
    const calls: Array<{ body: string }> = [];
    const transport: NativeRefundCommandTransport = async (_url, init) => {
      calls.push({ body: init.body });
      return json(200, { data: [{ id: 'req-1', state: 'succeeded' }, { id: 'req-2', state: 'processing' }], context: {} });
    };
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.settle(incoming(), 'h001', 'req-1', 1234)).resolves.toEqual([
      { id: 'req-1', state: 'succeeded' },
      { id: 'req-2', state: 'processing' },
    ]);
    expect(JSON.parse(calls[0]!.body)).toEqual({ action: 'settle', id: 'req-1', now: 1234 });
    const empty = createNativeRefundCommandClient(JSON.parse(config()), async () => json(200, { data: [], context: {} }));
    await expect(empty.settle(incoming(), 'h001', 'req-9')).resolves.toEqual([]);
  });

  it('settle fails closed on the Rust PMS_REFUND_UNAVAILABLE 503 and rejects bad now before transport', async () => {
    const down = createNativeRefundCommandClient(
      JSON.parse(config()),
      async () => json(503, { error: { code: 'PMS_REFUND_UNAVAILABLE', message: 'The native Stripe refund provider is unavailable.' } }),
    );
    await expect(down.settle(incoming(), 'h001', 'req-1')).rejects.toMatchObject({
      status: 503,
      code: 'NATIVE_PMS_REFUND_COMMAND_UNAVAILABLE',
    });
    const transport: NativeRefundCommandTransport = vi.fn(async () => json(200, { data: [] }));
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.settle(incoming(), 'h001', 'req-1', -1)).rejects.toMatchObject({ status: 422, code: 'PMS_REFUND_COMMAND_INVALID' });
    await expect(client.settle(incoming(), 'h001', 'req-1', 1.5)).rejects.toMatchObject({ status: 422 });
    expect(transport).not.toHaveBeenCalled();
    const badShape = createNativeRefundCommandClient(JSON.parse(config()), async () => json(200, { data: { id: 'req-1', state: 'succeeded' } }));
    await expect(badShape.settle(incoming(), 'h001', 'req-1')).rejects.toMatchObject({ status: 503, code: 'NATIVE_PMS_REFUND_COMMAND_RESPONSE_INVALID' });
  });

  it('env-bound settle fails closed without configuration (no success path)', async () => {
    const previous = process.env[REFUND_CONTEXT_CONFIG_KEY];
    try {
      delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      await expect(nativeRefundSettleCommand(incoming(), 'h001', 'req-1')).rejects.toMatchObject({
        status: 503,
        code: 'NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_REQUIRED',
      });
    } finally {
      if (previous === undefined) delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      else process.env[REFUND_CONTEXT_CONFIG_KEY] = previous;
    }
  });

  it('posts counter-Stripe approve to the stripe-refunds route and returns only id/state', async () => {
    const calls: Array<{ url: URL; body: string }> = [];
    const transport: NativeRefundCommandTransport = async (url, init) => {
      calls.push({ url, body: init.body });
      return json(200, { data: { id: 'pay-1', state: 'approved', effects: { postings: [1] } }, context: {} });
    };
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.stripeApprove(incoming(), 'h001', 'pay-1')).resolves.toEqual({ id: 'pay-1', state: 'approved' });
    expect(String(calls[0]!.url)).toBe('http://127.0.0.1:44994/api/v1/holdings/acme/pms/stripe-refunds');
    expect(JSON.parse(calls[0]!.body)).toEqual({ action: 'approve', id: 'pay-1' });
  });

  it('env-bound Stripe approve fails closed without configuration (no TS fallback)', async () => {
    const previous = process.env[REFUND_CONTEXT_CONFIG_KEY];
    try {
      delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      await expect(nativeStripeRefundApproveCommand(incoming(), 'h001', 'pay-1')).rejects.toMatchObject({
        status: 503,
        code: 'NATIVE_PMS_REFUND_COMMAND_CONFIGURATION_REQUIRED',
      });
    } finally {
      if (previous === undefined) delete process.env[REFUND_CONTEXT_CONFIG_KEY];
      else process.env[REFUND_CONTEXT_CONFIG_KEY] = previous;
    }
  });

  it('fails closed on a malformed success payload', async () => {
    const transport: NativeRefundCommandTransport = async () => json(200, { data: { id: 'req-1' } });
    const client = createNativeRefundCommandClient(JSON.parse(config()), transport);
    await expect(client.command(incoming(), 'h001', 'retry', 'req-1', 'Stripe confirmed failure')).rejects.toMatchObject({
      status: 503,
      code: 'NATIVE_PMS_REFUND_COMMAND_RESPONSE_INVALID',
    });
  });
});
