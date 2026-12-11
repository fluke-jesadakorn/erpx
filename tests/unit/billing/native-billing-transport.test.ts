import { access, readFile } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';

// Pass-3 census cut: the configuration/transport/command types, the evidence
// event type and the error class had zero production consumers (only these
// transport-injection tests pinned them), so they are internal now. The
// factories stay exported for the retained page; the Rust owner routers in
// billing_http.rs / invoice_http.rs / access_event_http.rs are the authority.
const ts = (path: string) =>
  readFile(new URL(`../../../modules/billing/server/src/${path}`, import.meta.url), 'utf8');
const adapter = () => ts('adapters/native-billing.ts');
const page = () => ts('public/native-billing-page.ts');

describe('native billing client surface', () => {
  it('does not export the configuration type', async () => {
    expect(await adapter()).not.toContain('export type NativeBillingConfiguration');
  });

  it('does not export the transport type', async () => {
    expect(await adapter()).not.toContain('export type NativeBillingTransport');
  });

  it('does not export the command input type', async () => {
    expect(await adapter()).not.toContain('export type NativeBillingCommandInput');
  });

  it('does not export the evidence access event type', async () => {
    expect(await adapter()).not.toContain('export type NativeEvidenceAccessEvent');
  });

  it('does not export the error class', async () => {
    expect(await adapter()).not.toContain('export class NativeBillingError');
  });

  it('keeps the error class internal for the failure policy', async () => {
    const text = await adapter();
    expect(text).toContain('class NativeBillingError extends Error');
    expect(text).toContain('error instanceof NativeBillingError');
  });

  it('exports the billing client factory for the retained page', async () => {
    expect(await adapter()).toContain('export function createNativeBillingClient(');
  });

  it('exports the evidence access client factory for the retained page', async () => {
    expect(await adapter()).toContain('export function createNativeEvidenceAccessClient(');
  });

  it('exports the availability probe', async () => {
    expect(await adapter()).toContain('export function nativeBillingAvailable(');
  });

  it('exports the configuration parser', async () => {
    expect(await adapter()).toContain('export function nativeBillingConfiguration(');
  });

  it('exports the failure policy', async () => {
    expect(await adapter()).toContain('export function nativeBillingFailure(');
  });

  it('exports the command request mapping', async () => {
    expect(await adapter()).toContain('export function nativeBillingCommandRequest(');
  });

  it('exports the page context and read input types', async () => {
    const text = await adapter();
    expect(text).toContain('export type NativeBillingPageContext');
    expect(text).toContain('export type NativeBillingReadInput');
  });

  it('returns no forecast method from the client factory', async () => {
    const text = await adapter();
    expect(text).toContain('return { billing, command, invoice, holding };');
    expect(text).not.toContain('const forecast = async');
  });

  it('retires the public native-billing barrel entirely', async () => {
    await expect(access(new URL('../../../modules/billing/server/src/public/native-billing.ts', import.meta.url))).rejects.toThrow();
    expect(await ts('domain/forecast.ts')).toContain('SeatForecastBaseline');
  });

  it('imports the adapter directly from the retained page', async () => {
    const text = await page();
    expect(text).toContain("from '../adapters/native-billing'");
    expect(text).not.toContain("from './native-billing'");
  });

  it('wires billing, command and invoice through the client', async () => {
    const text = await page();
    for (const call of ['instance.billing(', 'instance.command(', 'instance.invoice('])
      expect(text).toContain(call);
    expect(text).toContain('createNativeEvidenceAccessClient(');
    expect(text).toContain('nativeBillingCommandRequest(input)');
  });

  it('registers the billing workspace and cost routes in Rust', async () => {
    const rust = await ts('adapters/billing_http.rs');
    for (const route of [
      '/api/v1/holdings/{holding_slug}/billing',
      '/api/v1/holdings/{holding_slug}/billing/costs/record',
      '/api/v1/holdings/{holding_slug}/billing/costs/delete',
      '/api/v1/holdings/{holding_slug}/billing/costs/complete',
    ])
      expect(rust).toContain(route);
  });

  it('registers the invoice and evidence-access routes in Rust', async () => {
    expect(await ts('adapters/invoice_http.rs')).toContain(
      '/api/v1/holdings/{holding_slug}/billing/invoices',
    );
    expect(await ts('adapters/invoice_http.rs')).toContain(
      '/api/v1/holdings/{holding_slug}/billing/invoices/{invoice_id}/void',
    );
    expect(await ts('adapters/access_event_http.rs')).toContain(
      '/api/v1/holdings/{holding_slug}/billing/evidence/access',
    );
  });
});
