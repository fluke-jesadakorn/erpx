import { access, readFile } from 'node:fs/promises';
import { describe, expect, it, vi } from 'vitest';
vi.mock('server-only', () => ({}));

// The retired owner-local evidence reader builds no SQL of its own. Mock the
// native owner port and assert the exact typed kind and positional values it
// sends; the caller's pool must never receive a TypeScript-authored SELECT.
const ownerQuery = vi.hoisted(() => vi.fn(async (_client: unknown, _kind: string, _values: unknown[]) => ({ rows: [] } as never)));
const ownerBind = vi.hoisted(() => vi.fn(async (_db: unknown, _kind: string, _values: readonly unknown[]) => ({ bind: vi.fn(), first: vi.fn(async () => ({})) })));
vi.mock('../../../modules/billing/server/src/adapters/native-billing-owner-write', () => ({
  nativeBillingOwnerQuery: ownerQuery,
  nativeBillingOwnerBind: ownerBind,
}));
vi.mock('../../../modules/commercial/server/src/adapters/native-owner-read', () => ({
  nativeCommercialOwnerRead: vi.fn(async () => 'SELECT 1 FROM billing_usage_snapshots'),
  COMMERCIAL_RD_USAGE_METER: 'usage.meter',
  COMMERCIAL_RD_USAGE_SNAPSHOT: 'usage.snapshot',
}));
const { drainBillingEvidenceScans } = await import('@erpx/billing-server/adapters/billing-attachments');
const { billingLink, applyLegacyStripeEvent } = await import('@erpx/billing-server/adapters/beta-billing');

// The adapter repositories are file-local (their only consumers are the
// entrypoints in the same file), so their typed-kind mappings are pinned at
// source level: exact TS mapping text, no exported repository, no local
// SELECT-side query call, and the same kind constant in the Rust owner.
const billingSrcRoot = new URL('../../../modules/billing/server/src/', import.meta.url);
const billingTs = (p: string) => readFile(new URL(p, billingSrcRoot), 'utf8');
const rsOwnerKinds = () => billingTs('domain/billing_owner_write.rs');

function env() {
  const query = vi.fn(async () => ({ rows: [] }));
  return {
    env: {
      CONTROL_DB: { pool: { query } },
      ERPX_DATA_DIR: '/tmp/erpx-billing-evidence-read-tail',
      ERPX_ENVIRONMENT: 'test',
    },
    query,
  };
}

describe('Billing owner-local evidence read tail', () => {
  it('reads a scan source by typed kind with only positional values and no local SQL', async () => {
    ownerQuery.mockReset();
    ownerQuery.mockResolvedValueOnce({ rows: [{ id: 'job', evidence_id: 'ev-1', attempt: 1 }] } as never);
    ownerQuery.mockResolvedValueOnce({ rows: [] } as never);
    const { env: runtime, query } = env();

    await expect(drainBillingEvidenceScans(runtime as never, 1)).rejects.toThrow('BILLING_EVIDENCE_SOURCE_MISSING');

    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'scan_claim', [expect.any(Number), expect.any(Number), expect.any(String)]);
    expect(ownerQuery).toHaveBeenCalledWith(expect.anything(), 'scan_source', ['ev-1']);
    expect(query).not.toHaveBeenCalled();
  });

  it('opens, commits and rolls back the quarantine unit through owner transaction kinds', async () => {
    const ts = await billingTs('adapters/billing-api.ts');
    const rs = await rsOwnerKinds();
    expect(ts).not.toContain('export function billingApiRepository');
    const sequence = [
      "'billing_rd_tx_begin',[]",
      "'evidence_retain', [id,holdingId,filename,mime,size,sha,actorId,now,objectKey,detected,'quarantined']",
      "'evidence_storage_ledger', [`billing-storage-${id}`,now,id]",
      "'evidence_scan_attempt', [`billing-scan-${id}`,id,now]",
      "'evidence_event_quarantined', [`billing-event-${id}`,id,holdingId,actorId,JSON.stringify({sha256:sha,bytes:size,detectedMime:detected}),now]",
      "'billing_rd_tx_commit',[]",
    ];
    const positions = sequence.map(snippet => ts.indexOf(snippet));
    for (const position of positions) expect(position).toBeGreaterThanOrEqual(0);
    expect(positions).toEqual([...positions].sort((a, b) => a - b));
    expect(ts.indexOf("'billing_rd_tx_rollback',[]")).toBeGreaterThan(positions[positions.length - 1]);
    expect(ts).toContain('finally{client.release()}');
    expect(ts).not.toContain('.query(');
    for (const kind of ['billing_rd_tx_begin', 'evidence_retain', 'evidence_storage_ledger', 'evidence_scan_attempt', 'evidence_event_quarantined', 'billing_rd_tx_commit', 'billing_rd_tx_rollback'])
      expect(rs).toContain(`"${kind}"`);
  });

  it('reads API evidence and account existence by typed kinds with only positional values and no local SQL', async () => {
    const ts = await billingTs('adapters/billing-api.ts');
    const rs = await rsOwnerKinds();
    for (const [method, kind] of [
      ['scopedEvidence:(v0,v1)=>nativeBillingOwnerQuery(database().pool,\'evidence_scoped_read\',[v0,v1])', 'evidence_scoped_read'],
      ['existingEvidence:(v0)=>nativeBillingOwnerQuery(database().pool,\'evidence_existing_read\',[v0])', 'evidence_existing_read'],
      ['billingAccountExists:(v0)=>nativeBillingOwnerQuery(database().pool,\'billing_account_exists\',[v0])', 'billing_account_exists'],
    ] as const) {
      expect(ts).toContain(method);
      expect(rs).toContain(`"${kind}"`);
    }
    expect(ts).not.toContain('.query(');
  });
});

describe('Billing beta webhook read tail', () => {
  it('routes customer, inboxState and legacyCustomer through typed owner kinds with no local SQL', async () => {
    const prepare = vi.fn();
    const runtime = {
      CONTROL_DB: { prepare, batch: vi.fn(async () => ({})) },
      BETTER_AUTH_URL: 'https://fixture.example',
      STRIPE_SECRET_KEY: 'sk_test_fixture',
      STRIPE_WEBHOOK_SECRET: 'whsec_test',
    } as never;
    ownerBind.mockReset();
    ownerBind.mockImplementation(async (_db: unknown, kind: string, _values: readonly unknown[]) => ({
      bind: vi.fn(),
      first: vi.fn(async () =>
        kind === 'beta_customer'
          ? { customer_id: 'cus_1' }
          : kind === 'beta_inbox_state'
            ? { state: 'pending' }
            : { holding_id: 'h001' },
      ),
    }));
    vi.stubGlobal('fetch', vi.fn(async () => Response.json({ url: 'https://billing.stripe.com/b/session/test' })));
    try {
      await billingLink(runtime, 'h001', 'acme', 'owner@test', 'portal');
      await applyLegacyStripeEvent(
        runtime,
        {
          id: 'evt-1',
          type: 'customer.subscription.updated',
          created: 1,
          livemode: false,
          data: { object: { customer: 'cus_1' } },
        } as never,
        async () => ({ data: [] } as never),
      );
    } finally {
      vi.unstubAllGlobals();
    }
    expect(ownerBind).toHaveBeenCalledWith(expect.anything(), 'beta_customer', ['h001']);
    expect(ownerBind).toHaveBeenCalledWith(expect.anything(), 'beta_inbox_state', ['evt-1']);
    expect(ownerBind).toHaveBeenCalledWith(expect.anything(), 'beta_legacy_customer', ['cus_1']);
    expect(prepare).not.toHaveBeenCalled();
  });
});

describe('Billing target-rollout TypeScript chain retired', () => {
  it('has no TypeScript rollout files; readiness lives in the Rust owner', async () => {
    const base = new URL('../../../modules/billing/server/src/', import.meta.url);
    for (const p of ['application/target-rollout.ts', 'domain/target-rollout.ts', 'adapters/billing-target-rollout.ts', 'public/billing-target-rollout.ts'])
      await expect(access(new URL(p, base))).rejects.toThrow();
    expect(await readFile(new URL('adapters/target_rollout.rs', base), 'utf8')).toContain('PgTargetRolloutRepository');
  });
});

describe('Billing target read-tail native kinds', () => {
  it('reads the fixed target assignment, rating, invoice, consent, cost and extras rows by typed kinds', async () => {
    const ts = await billingTs('adapters/billing-target.ts');
    const rs = await rsOwnerKinds();
    expect(ts).not.toContain('export function nativeTargetBillingRepository');
    expect(ts).not.toContain('TargetMeasuredEvidence');
    expect(ts).not.toContain('TargetRatedLine');
    for (const [method, kind] of [
      ["operatingCosts:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_target_operating_costs',[value0,value1])", 'billing_rd_target_operating_costs'],
      ["assignment:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_target_assignment',[value0,value1])", 'billing_rd_target_assignment'],
      ["approvedRating:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_target_approved_rating',[value0,value1])", 'billing_rd_target_approved_rating'],
      ["approvedInvoice:(value0)=>nativeBillingOwnerQuery(c,'billing_rd_target_approved_invoice',[value0])", 'billing_rd_target_approved_invoice'],
      ["rolloutEligibility:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_target_rollout_eligible',[value0,value1])", 'billing_rd_target_rollout_eligible'],
      ["legacyEnrollmentOverlap:(value0,value1,value2)=>nativeBillingOwnerQuery(c,'billing_rd_legacy_enrollment_overlap',[value0,value1,value2])", 'billing_rd_legacy_enrollment_overlap'],
      ["monthInvoices:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_month_invoice_exists',[value0,value1])", 'billing_rd_month_invoice_exists'],
      ["paymentConsent:(value0)=>nativeBillingOwnerQuery(c,'billing_rd_target_payment_consent',[value0])", 'billing_rd_target_payment_consent'],
      ["providerCosts:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_target_provider_costs',[value0,value1])", 'billing_rd_target_provider_costs'],
      ["approvedExtras:(value0,value1)=>nativeBillingOwnerQuery(c,'billing_rd_target_approved_extras',[value0,value1])", 'billing_rd_target_approved_extras'],
    ] as const) {
      expect(ts).toContain(method);
      expect(rs).toContain(`"${kind}"`);
    }
    expect(ts).not.toContain('.query(');
  });
});

describe('Billing selected/assigned target price read tail', () => {
  it('reads selected, current and assigned prices by typed owner kinds with no local SQL', async () => {
    const ts = await billingTs('adapters/billing.ts');
    const targetTs = await billingTs('adapters/billing-target.ts');
    const rs = await rsOwnerKinds();
    expect(ts).not.toContain('export function nativeBillingRepository');
    expect(ts).toContain("selectedTargetPrice:(value0,value1)=>nativeBillingOwnerQuery(c, 'selected_target_price', [value0,value1])");
    expect(ts).toContain("currentTargetPrice:(value0)=>nativeBillingOwnerQuery(c, 'current_target_price', [value0])");
    expect(targetTs).toContain("assignedPrice:(value0,value1)=>nativeBillingOwnerQuery(c,'selected_target_price',[value0,value1])");
    // The identical assigned-price read shares one owner kind with the
    // selected-price read; no TypeScript SELECT is left for the family.
    expect(rs).toContain('"selected_target_price"');
    expect(rs).toContain('"current_target_price"');
    expect(ts).not.toContain('.query(');
    expect(targetTs).not.toContain('.query(');
  });
});

describe('Billing target statements owner-local read tail', () => {
  it('reads approved and provider statements by one typed owner kind with only positional binds', async () => {
    const ts = await billingTs('adapters/billing-target.ts');
    const rs = await rsOwnerKinds();
    expect(ts).toContain("'target_statements',[value0,value1]");
    expect(ts.split("'target_statements'").length - 1).toBe(2);
    expect(rs).toContain('"target_statements"');
    expect(ts).not.toContain('.query(');
  });
});
